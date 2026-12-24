//! Everything done with git: worktrees, snapshots, diffs and the merge into the person's checkout.
//!
//! Only `merge` changes the checkout. Snapshots go through a private copy of the index, so
//! neither the person's nor the agent's staged files are ever disturbed.

use crate::model::{Diff, DiffLine, FileDiff, Hunk, LineKind, Place};
use anyhow::{Context, Result, bail};
use std::collections::{BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const CREDIT: &str = "Co-Authored-By: Claude <noreply@anthropic.com>";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeResult {
    /// The commit the checkout is now on.
    Merged(String),
    /// Files in the worktree with conflicts nobody has resolved yet.
    Conflicts(Vec<String>),
    /// Files in the checkout that the merge would overwrite.
    CheckoutBusy(Vec<String>),
    /// The result would not be the expected tree: the worktree or the checkout has moved on.
    Changed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Updated {
    /// Left in the worktree, with markers, for the agent.
    pub conflicts: Vec<String>,
    /// The new `Place::base`.
    pub base: String,
    /// What was committed, with the latest changes merged in. Empty when there are conflicts.
    pub tree: String,
}

pub fn root(path: &Path) -> Result<PathBuf> {
    let out = ok(&mut git(path, &["rev-parse", "--show-toplevel"]))?;
    Ok(PathBuf::from(OsString::from_vec(line(out))))
}

pub fn add_worktree(repo: &Path, path: &Path, branch: &str) -> Result<Place> {
    text(&mut git(repo, &["check-ref-format", "--branch", branch]))?;
    let base = commit_at(repo, "HEAD")?.context("The repo has no commits yet")?;
    let existed = commit_at(repo, &format!("refs/heads/{branch}"))?.is_some();
    let mut add = git(repo, &["worktree", "add", "--quiet", "--no-track", "-b", branch]);
    if let Err(e) = ok(add.arg(path).arg(&base)) {
        // Git leaves the branch behind when a later step fails, which would block the next try.
        if !existed && commit_at(repo, &format!("refs/heads/{branch}"))?.is_some() {
            let _ = git(repo, &["worktree", "remove", "--force"]).arg(path).output();
            let _ = git(repo, &["branch", "-D", branch]).output();
        }
        return Err(e);
    }
    Ok(Place { path: path.canonicalize()?, branch: branch.into(), base })
}

/// Deletes the worktree with everything in it. Fine if it is already gone.
pub fn remove_worktree(repo: &Path, place: &Place, delete_branch: bool) -> Result<()> {
    // Git itself refuses the main checkout and folders that are not worktrees of this repo.
    let removed = ok(git(repo, &["worktree", "remove", "--force"]).arg(&place.path));
    if fs::symlink_metadata(&place.path).is_ok() {
        removed?;
        bail!("{} is still there", place.path.display());
    }
    if delete_branch && commit_at(repo, &format!("refs/heads/{}", place.branch))?.is_some() {
        ok(&mut git(repo, &["branch", "-D", "--quiet", "--", &place.branch]))?;
    }
    Ok(())
}

pub fn tree(worktree: &Path) -> Result<String> {
    let index = PrivateIndex::new(worktree)?;
    ok(&mut index.git(&["add", "--all"]))?;
    text(&mut index.git(&["write-tree"]))
}

pub fn conflicts(repo: &Path, place: &Place) -> Result<Vec<String>> {
    let open = unresolved(&place.path)?;
    if !open.is_empty() {
        return Ok(open);
    }
    let head = commit_at(repo, "HEAD")?.context("The repo has no commits yet")?;
    // An object that no branch points to. Fixed names and dates, so the same work is the same object.
    let mut trial = git(&place.path, &["commit-tree", "-m", "trial", &tree(&place.path)?]);
    for parent in parents(&place.path)? {
        trial.args(["-p", &parent]);
    }
    for who in ["AUTHOR", "COMMITTER"] {
        trial
            .env(format!("GIT_{who}_NAME"), "Groundwork")
            .env(format!("GIT_{who}_EMAIL"), "groundwork@localhost")
            .env(format!("GIT_{who}_DATE"), "@0 +0000");
    }
    let trial = text(&mut trial)?;
    Ok(trial_merge(repo, &head, &trial)?.1)
}

/// The tree that merging two commits would give, and the files that conflict. Creates objects only.
fn trial_merge(dir: &Path, ours: &str, theirs: &str) -> Result<(String, Vec<String>)> {
    let out = git(dir, &["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", ours, theirs]).output()?;
    let mut found = paths(&out.stdout).map(|p| shown(&p));
    match (out.status.code(), found.next()) {
        (Some(0), Some(tree)) => Ok((tree, vec![])),
        (Some(1), Some(tree)) => {
            let files: BTreeSet<String> = found.collect();
            if files.is_empty() {
                bail!("Git reports conflicts without naming a file");
            }
            Ok((tree, files.into_iter().collect()))
        }
        _ => Err(failed("merge-tree", &out)),
    }
}

/// Puts exactly `expected_tree` on the checkout's branch, as one commit that keeps the ticket's own
/// commits as a second parent. Anything but `Merged` has changed nothing.
pub fn merge(repo: &Path, place: &Place, message: &str, expected_tree: &str) -> Result<MergeResult> {
    if expected_tree.is_empty() {
        bail!("Nothing has been checked, so there is nothing to merge");
    }
    let repo = &root(repo)?;
    let work = &place.path;
    if git(repo, &["symbolic-ref", "--quiet", "HEAD"]).output()?.stdout.is_empty() {
        bail!("The checkout is not on a branch");
    }
    on_branch(place)?;
    let open = unresolved(work)?;
    if !open.is_empty() {
        return Ok(MergeResult::Conflicts(open));
    }
    let head = commit_at(repo, "HEAD")?.context("The repo has no commits yet")?;
    let theirs = parents(work)?;
    let mut contains_head = false;
    for parent in &theirs {
        contains_head |= is_ancestor(work, &head, parent)?;
    }
    if !contains_head || tree(work)? != expected_tree {
        return Ok(MergeResult::Changed);
    }
    if text(&mut git(repo, &["rev-parse", &format!("{head}^{{tree}}")]))? == expected_tree {
        return Ok(MergeResult::Merged(head));
    }

    let busy = in_the_way(repo, &head, expected_tree)?;
    if !busy.is_empty() {
        return Ok(MergeResult::CheckoutBusy(busy));
    }
    let mut all = vec![head.clone()];
    for parent in &theirs {
        if !is_ancestor(work, parent, &head)? {
            all.push(parent.clone());
        }
    }
    let new = commit(work, expected_tree, &all, message)?;
    // Git checks once more for files in the way, which covers changes made since our own look.
    let forward = git(
        repo,
        &["merge", "--ff-only", "--no-overwrite-ignore", "--no-autostash", "--no-squash", "--no-verify-signatures", "--quiet", &new],
    )
    .output()?;
    // Judged by where the branch is: a failing post-merge hook does not undo the merge.
    if commit_at(repo, "HEAD")?.as_deref() != Some(new.as_str()) {
        let busy = in_the_way(repo, &head, expected_tree)?;
        if !busy.is_empty() {
            return Ok(MergeResult::CheckoutBusy(busy));
        }
        return Err(failed("merge", &forward));
    }
    // The merge has happened. If the agent committed meanwhile, its branch simply stays where it is.
    let _ = move_branch(place, &theirs[0], &new);
    Ok(MergeResult::Merged(new))
}

/// Commits the ticket's work on its branch, then merges the checkout's HEAD into it. `base` becomes that
/// HEAD, so `diff` keeps showing only the ticket's changes, also while conflicts are open.
/// With `seen`, only that version is committed: anything newer was not looked at.
pub fn update(repo: &Path, place: &Place, seen: Option<&str>) -> Result<Updated> {
    let work = &place.path;
    on_branch(place)?;
    let head = commit_at(repo, "HEAD")?.context("The repo has no commits yet")?;
    let conflicts = unresolved(work)?;
    if !conflicts.is_empty() {
        let base = match commit_at(work, "MERGE_HEAD")? {
            Some(merging) if is_ancestor(work, &merging, &head)? => merging,
            _ => place.base.clone(),
        };
        return Ok(Updated { conflicts, base, tree: String::new() });
    }

    let mine = parents(work)?;
    let now = tree(work)?;
    if seen.is_some_and(|seen| seen != now) {
        bail!("It changed since you looked");
    }
    if mine.len() > 1 || now != text(&mut git(work, &["rev-parse", "HEAD^{tree}"]))? {
        let new = commit(work, &now, &mine, "Work in progress")?;
        move_branch(place, &mine[0], &new)?;
    }
    if is_ancestor(work, &head, "HEAD")? {
        return Ok(Updated { conflicts, base: head, tree: now });
    }
    // Git would replace ignored files here without a word, such as a copied .env the checkout now tracks.
    let (result, _) = trial_merge(work, "HEAD", &head)?;
    let busy = in_the_way(work, "HEAD", &result)?;
    if !busy.is_empty() {
        bail!("Files in the worktree are in the way of the latest changes: {}", busy.join(", "));
    }
    let message = with_credit("Merge the latest changes");
    let out = git(
        work,
        &["-c", "rerere.autoupdate=false", "merge", "--ff", "--commit", "--no-squash", "--no-edit", "--no-verify", "--no-autostash",
          "--no-overwrite-ignore", "--no-verify-signatures", "--quiet", "-m", &message, &head],
    )
    .output()?;
    let conflicts: Vec<String> = unmerged(work)?.into_iter().map(|(p, _)| shown(&p)).collect();
    if conflicts.is_empty() && !is_ancestor(work, &head, "HEAD")? {
        if commit_at(work, "MERGE_HEAD")?.is_some() {
            ok(&mut git(work, &["merge", "--abort"]))?;
        }
        return Err(failed("merge", &out));
    }
    let tree = if conflicts.is_empty() { text(&mut git(work, &["rev-parse", "HEAD^{tree}"]))? } else { String::new() };
    Ok(Updated { conflicts, base: head, tree })
}

pub fn diff(place: &Place) -> Result<Diff> {
    let dir = &place.path;
    let base = text(&mut git(dir, &["rev-parse", "--verify", &format!("{}^{{tree}}", place.base)]))?;
    let now = tree(dir)?;
    // Attributes come from an empty tree, or a .gitattributes in the worktree could hide a file's changes.
    let empty = text(&mut git(dir, &["hash-object", "-t", "tree", "--stdin"]))?;
    let attributes = format!("--attr-source={empty}");
    let compare = |format: &[&str]| {
        let mut args = vec![attributes.as_str(), "diff-tree", "-r", "-M", "--no-ext-diff", "--no-textconv", "--no-color"];
        args.extend(format);
        args.extend([base.as_str(), now.as_str()]);
        ok(&mut git(dir, &args))
    };
    let changes = parse_raw(&compare(&["--raw", "-z", "--no-abbrev"])?)?;
    let mut sections = parse_patch(&compare(&["--patch", "--unified=3"])?).into_iter();
    let inline = if changes.iter().any(|c| is_rust(&c.old)) { rust_with_tests(dir, &base)? } else { HashSet::new() };

    let mut files = Vec::new();
    for change in &changes {
        let mut section = sections.next().context("Git's patch lacks a file")?;
        if change.status == b'T' {
            // A file that became a link, or the reverse, is a deletion and a creation.
            let second = sections.next().context("Git's patch lacks a file")?;
            section.hunks.extend(second.hunks);
            section.binary |= second.binary;
        }
        let count = |kind| section.hunks.iter().flat_map(|h| &h.lines).filter(|l| l.kind == kind).count() as u32;
        let (added, removed) = (count(LineKind::Added), count(LineKind::Removed));
        let suspicion = if runs_by_itself(dir, change, &base, &now) {
            Some("Runs by itself".to_string())
        } else if weakens_test(change, &section.hunks, inline.contains(&change.old)) {
            Some("Test weakened".to_string())
        } else {
            None
        };
        let mut hunks: Vec<Hunk> = notes(change, &section)
            .into_iter()
            .map(|header| Hunk { header, lines: vec![] })
            .collect();
        hunks.append(&mut section.hunks);
        files.push(FileDiff { path: shown(&change.new), added, removed, suspicion, hunks });
    }
    if sections.next().is_some() {
        bail!("Git's patch has more files than its list");
    }
    files.sort_by_key(|f| f.suspicion.is_none());
    Ok(Diff { files, tree: now })
}

// Running git

/// A file of a worktree as a person sees it in a list: tracked or untracked, never ignored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// Relative to the worktree, with `/` between folders.
    pub path: String,
    /// Differs from what git has committed, or is new.
    pub changed: bool,
}

/// The worktree's files, sorted by path. Files deleted from the worktree are left out.
pub fn files(worktree: &Path) -> Result<Vec<Listed>> {
    let listed = ok(&mut git(worktree, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"]))?;
    let status = ok(&mut git(worktree, &["status", "--porcelain=v1", "-z", "--untracked-files=all", "--no-renames"]))?;
    let mut changed = HashSet::new();
    let mut deleted = HashSet::new();
    for entry in status.split(|b| *b == 0).filter(|e| e.len() > 3) {
        let path = String::from_utf8_lossy(&entry[3..]).into_owned();
        if entry[1] == b'D' || (entry[0] == b'D' && entry[1] == b' ') {
            deleted.insert(path);
        } else {
            changed.insert(path);
        }
    }
    let mut out: Vec<Listed> = listed
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .filter(|p| !deleted.contains(p))
        .map(|path| Listed { changed: changed.contains(&path), path })
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    // A file in conflict is listed once per side.
    out.dedup_by(|a, b| a.path == b.path);
    Ok(out)
}

fn git(dir: &Path, args: &[&str]) -> Command {
    let mut c = Command::new("git");
    c.arg("-C").arg(dir).args(["--no-pager", "--literal-pathspecs"]);
    for setting in [
        // Never trust anything but the files themselves about what has changed.
        "core.fsmonitor=false",
        "core.untrackedCache=false",
        "core.trustctime=true",
        "core.checkStat=default",
        "core.splitIndex=false",
        "add.ignoreErrors=false",
        "advice.addEmbeddedRepo=false",
        // Say that the identity is missing instead of inventing one from the computer's name.
        "user.useConfigOnly=true",
    ] {
        c.args(["-c", setting]);
    }
    c.args(args);
    // Set when the app itself was started from a git hook or alias.
    for name in [
        "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_NAMESPACE", "GIT_PREFIX", "GIT_EXTERNAL_DIFF", "GIT_DIFF_OPTS",
    ] {
        c.env_remove(name);
    }
    c.env("GIT_TERMINAL_PROMPT", "0").env("GIT_EDITOR", "true").env("LC_ALL", "C").stdin(Stdio::null());
    c
}

fn ok(command: &mut Command) -> Result<Vec<u8>> {
    let out = command.output().context("Could not run git")?;
    if !out.status.success() {
        let name = command.get_args().find(|a| is_subcommand(a)).unwrap_or_default();
        return Err(failed(&name.to_string_lossy(), &out));
    }
    Ok(out.stdout)
}

/// The first argument after the fixed ones, for messages.
fn is_subcommand(arg: &OsStr) -> bool {
    let arg = arg.as_bytes();
    !arg.is_empty() && arg.iter().all(|b| b.is_ascii_lowercase() || *b == b'-') && arg[0] != b'-'
}

fn failed(what: &str, out: &Output) -> anyhow::Error {
    let said = if out.stderr.is_empty() { &out.stdout } else { &out.stderr };
    anyhow::anyhow!("git {what} failed: {}", String::from_utf8_lossy(said).trim())
}

fn line(mut out: Vec<u8>) -> Vec<u8> {
    if out.last() == Some(&b'\n') {
        out.pop();
    }
    out
}

fn text(command: &mut Command) -> Result<String> {
    Ok(String::from_utf8(line(ok(command)?))?)
}

/// Whether the worktree holds exactly what it started from.
pub fn unchanged(place: &Place) -> Result<bool> {
    let base = text(&mut git(&place.path, &["rev-parse", "--verify", &format!("{}^{{tree}}", place.base)]))?;
    Ok(tree(&place.path)? == base)
}

/// Whether a commit has this file.
pub fn has_file(repo: &Path, commit: &str, file: &str) -> Result<bool> {
    Ok(!ok(&mut git(repo, &["ls-tree", "--name-only", "-z", commit, "--", file]))?.is_empty())
}

/// The content hash of each file, in order. Links are followed.
pub fn hashes(dir: &Path, files: &[PathBuf]) -> Result<Vec<String>> {
    if files.is_empty() {
        return Ok(vec![]);
    }
    let mut command = git(dir, &["hash-object", "--no-filters", "--"]);
    let out = text(command.args(files))?;
    let hashes: Vec<String> = out.lines().map(String::from).collect();
    if hashes.len() != files.len() {
        bail!("Git did not hash every file");
    }
    Ok(hashes)
}

fn feed(command: &mut Command, input: &[u8]) -> Result<Output> {
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // If git stopped early, its own message says more than a broken pipe.
        let _ = stdin.write_all(input);
    }
    Ok(child.wait_with_output()?)
}

fn paths(out: &[u8]) -> impl Iterator<Item = PathBuf> {
    out.split(|b| *b == 0).filter(|p| !p.is_empty()).map(|p| PathBuf::from(OsStr::from_bytes(p)))
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn commit_at(dir: &Path, name: &str) -> Result<Option<String>> {
    let out = git(dir, &["rev-parse", "--quiet", "--verify", &format!("{name}^{{commit}}")]).output()?;
    match out.status.code() {
        Some(0) => Ok(Some(String::from_utf8(line(out.stdout))?)),
        Some(1) => Ok(None),
        _ => Err(failed("rev-parse", &out)),
    }
}

fn is_ancestor(dir: &Path, old: &str, new: &str) -> Result<bool> {
    let out = git(dir, &["merge-base", "--is-ancestor", old, new]).output()?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(failed("merge-base", &out)),
    }
}

/// A copy of a worktree's index that can be changed freely, deleted when dropped.
struct PrivateIndex {
    worktree: PathBuf,
    folder: PathBuf,
}

impl PrivateIndex {
    fn new(worktree: &Path) -> Result<PrivateIndex> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let real = ok(&mut git(worktree, &["rev-parse", "--git-path", "index"]))?;
        let real = worktree.join(OsString::from_vec(line(real)));
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("groundwork-index-{}-{nanos}-{n}", std::process::id()));
        fs::create_dir(&folder)?;
        let index = PrivateIndex { worktree: worktree.into(), folder };
        match fs::File::open(&real) {
            Ok(mut from) => {
                let mut to = fs::File::create(index.folder.join("index"))?;
                std::io::copy(&mut from, &mut to)?;
                // Git distrusts entries as new as the index itself. A newer copy would make it
                // miss a file edited in the same second as it was staged.
                to.set_modified(from.metadata()?.modified()?)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        index.clear_flags()?;
        Ok(index)
    }

    fn git(&self, args: &[&str]) -> Command {
        let mut c = git(&self.worktree, args);
        c.env("GIT_INDEX_FILE", self.folder.join("index"));
        c
    }

    /// `assume-unchanged` and `skip-worktree` tell git to overlook changes to a file. Here nothing is
    /// overlooked, except files that a sparse checkout left out.
    fn clear_flags(&self) -> Result<()> {
        let sparse = self.git(&["config", "--type=bool", "core.sparseCheckout"]).output()?.stdout == b"true\n";
        let (mut assumed, mut skipped) = (Vec::new(), Vec::new());
        for entry in ok(&mut self.git(&["ls-files", "-v", "-z"]))?.split(|b| *b == 0) {
            let [tag, b' ', path @ ..] = entry else { continue };
            let on_disk = || fs::symlink_metadata(self.worktree.join(OsStr::from_bytes(path))).is_ok();
            if tag.is_ascii_lowercase() {
                assumed.extend_from_slice(path);
                assumed.push(0);
            }
            if tag.eq_ignore_ascii_case(&b'S') && (!sparse || on_disk()) {
                skipped.extend_from_slice(path);
                skipped.push(0);
            }
        }
        for (flag, list) in [("--no-assume-unchanged", assumed), ("--no-skip-worktree", skipped)] {
            if list.is_empty() {
                continue;
            }
            let out = feed(&mut self.git(&["update-index", flag, "-z", "--stdin"]), &list)?;
            if !out.status.success() {
                return Err(failed("update-index", &out));
            }
        }
        Ok(())
    }
}

impl Drop for PrivateIndex {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

// Merging

fn on_branch(place: &Place) -> Result<()> {
    let out = git(&place.path, &["symbolic-ref", "--quiet", "HEAD"]).output()?;
    let now = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if now != format!("refs/heads/{}", place.branch) {
        let now = now.strip_prefix("refs/heads/").unwrap_or("no branch");
        bail!("The worktree is on {now} instead of {}", place.branch);
    }
    Ok(())
}

/// What a commit of the worktree would follow: its HEAD, and the other side of a merge in progress.
fn parents(worktree: &Path) -> Result<Vec<String>> {
    let head = commit_at(worktree, "HEAD")?.context("The worktree has no commits")?;
    Ok([Some(head), commit_at(worktree, "MERGE_HEAD")?].into_iter().flatten().collect())
}

/// Files git has marked as conflicting, with the stages it keeps of each.
fn unmerged(dir: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>> {
    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    // "<mode> <hash> <stage>\t<path>"
    for entry in ok(&mut git(dir, &["ls-files", "--unmerged", "-z"]))?.split(|b| *b == 0) {
        let Some(tab) = entry.iter().position(|b| *b == b'\t') else { continue };
        let path = PathBuf::from(OsStr::from_bytes(&entry[tab + 1..]));
        let stage = entry[..tab].last().copied().unwrap_or_default();
        match files.last_mut() {
            Some((last, stages)) if *last == path => stages.push(stage),
            _ => files.push((path, vec![stage])),
        }
    }
    Ok(files)
}

/// Conflicting files that still need work. One the agent has edited clean but not staged is done; where
/// there never were markers (binary files, deleted on one side) only staging says so.
fn unresolved(dir: &Path) -> Result<Vec<String>> {
    let mut open = Vec::new();
    for (path, stages) in unmerged(dir)? {
        let edited_clean = stages.contains(&b'2')
            && stages.contains(&b'3')
            && fs::read(dir.join(&path)).is_ok_and(|content| {
                !content.contains(&0)
                    && !content
                        .split(|b| *b == b'\n')
                        .any(|l| l.starts_with(b"<<<<<<< ") || l.starts_with(b">>>>>>> "))
            });
        if !edited_clean {
            open.push(shown(&path));
        }
    }
    Ok(open)
}

fn with_credit(message: &str) -> String {
    let message = message.trim();
    let message = message.strip_suffix(CREDIT).unwrap_or(message).trim_end();
    let message = if message.is_empty() { "Changes by Claude" } else { message };
    format!("{message}\n\n{CREDIT}\n")
}

/// Makes the commit object only. No branch moves, and the person's commit hooks do not run.
fn commit(dir: &Path, tree: &str, parents: &[String], message: &str) -> Result<String> {
    let sign = git(dir, &["config", "--type=bool", "commit.gpgSign"]).output()?.stdout == b"true\n";
    let mut command = git(dir, &["commit-tree", tree, "-F", "-"]);
    for parent in parents {
        command.args(["-p", parent]);
    }
    if sign {
        command.arg("-S");
    }
    let out = feed(&mut command, with_credit(message).as_bytes())?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr);
        if sign && !said.contains("empty ident") && !said.contains("no email was given") && !said.contains("no name was given") {
            bail!("Could not sign the commit, so nothing was merged. Git is set to sign commits (commit.gpgSign).\n{}", said.trim());
        }
        return Err(failed("commit-tree", &out));
    }
    Ok(String::from_utf8(line(out.stdout))?)
}

/// Moves the ticket's branch and its index to a commit made from the worktree's files, which stay as they are.
fn move_branch(place: &Place, from: &str, to: &str) -> Result<()> {
    let branch = format!("refs/heads/{}", place.branch);
    ok(&mut git(&place.path, &["update-ref", "-m", "groundwork", &branch, to, from]))?;
    // Also ends a merge in progress.
    ok(&mut git(&place.path, &["reset", "--mixed", "--quiet"]))?;
    Ok(())
}

/// Files in the checkout that would be lost or overwritten when it goes from `head` to `new`. Git looks
/// for these too, but would replace ignored files, and does not name them all.
fn in_the_way(repo: &Path, head: &str, new: &str) -> Result<Vec<String>> {
    let index = PrivateIndex::new(repo)?;
    // Exits with 1 when files have changed, which is what the next step finds out.
    index.git(&["update-index", "-q", "--really-refresh"]).output()?;
    let mut modified = HashSet::new();
    for staged in [&[][..], &["--cached"]] {
        let args = [&["diff-index", "--name-only", "--no-renames", "-z"], staged, &[head]].concat();
        modified.extend(paths(&ok(&mut index.git(&args))?));
    }

    let changes = ok(&mut git(repo, &["diff-tree", "-r", "-z", "--no-renames", "--name-status", head, new]))?;
    let fields: Vec<PathBuf> = paths(&changes).collect();
    let changes: Vec<(bool, &Path)> =
        fields.as_chunks().0.iter().map(|[status, path]| (status.as_os_str() == "A", path.as_path())).collect();
    // Lower case, because the disk usually finds README under the name readme.
    let lower = |p: &Path| p.to_string_lossy().to_lowercase();
    let tracked: HashSet<String> = changes.iter().filter(|(added, _)| !added).map(|(_, p)| lower(p)).collect();

    let mut busy: BTreeSet<String> = unmerged(repo)?.iter().map(|(p, _)| shown(p)).collect();
    for (added, path) in changes {
        if !added {
            if modified.contains(path) {
                busy.insert(shown(path));
            }
            continue;
        }
        // From the top folder down to the file itself: whatever is there must be a folder, or a
        // tracked file that this same merge takes away.
        let mut steps: Vec<&Path> = path.ancestors().filter(|p| !p.as_os_str().is_empty()).collect();
        steps.reverse();
        for step in steps {
            let Ok(there) = fs::symlink_metadata(repo.join(step)) else { break };
            if !there.is_dir() {
                if !tracked.contains(&lower(step)) {
                    busy.insert(shown(step));
                }
                break;
            }
            if step == path {
                let mut inside = Vec::new();
                files_in(repo, step, &mut inside)?;
                busy.extend(inside.iter().filter(|p| !tracked.contains(&lower(p))).map(|p| shown(p)));
            }
        }
    }
    Ok(busy.into_iter().collect())
}

fn files_in(root: &Path, folder: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(root.join(folder))? {
        let entry = entry?;
        let path = folder.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            files_in(root, &path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

// Reading git's diff

struct Change {
    status: u8,
    old_mode: String,
    new_mode: String,
    old: PathBuf,
    new: PathBuf,
}

/// ":<mode> <mode> <hash> <hash> <status>" NUL path NUL, with a second path for renames.
fn parse_raw(out: &[u8]) -> Result<Vec<Change>> {
    let mut fields = out.split(|b| *b == 0).filter(|f| !f.is_empty());
    let mut changes = Vec::new();
    while let Some(head) = fields.next() {
        let head = String::from_utf8_lossy(head);
        let parts: Vec<&str> = head.trim_start_matches(':').split(' ').collect();
        let [old_mode, new_mode, _, _, status] = parts[..] else { bail!("Unexpected line from git: {head}") };
        let status = status.bytes().next().unwrap_or_default();
        let mut path = || fields.next().map(|p| PathBuf::from(OsStr::from_bytes(p))).context("Git's list ends early");
        let old = path()?;
        let new = if matches!(status, b'R' | b'C') { path()? } else { old.clone() };
        changes.push(Change { status, old_mode: old_mode.into(), new_mode: new_mode.into(), old, new });
    }
    Ok(changes)
}

#[derive(Default)]
struct Section {
    binary: bool,
    hunks: Vec<Hunk>,
}

/// One section per file, in the order of the raw list. File names are taken from there, not from here.
fn parse_patch(patch: &[u8]) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    // Lines still to come in the hunk. Only these counts tell a removed "-- x" from a "--- x" header.
    let (mut old_left, mut new_left) = (0, 0);
    let (mut old, mut new) = (0, 0);
    for raw in patch.split(|b| *b == b'\n') {
        if raw.starts_with(b"diff --git ") && old_left == 0 && new_left == 0 {
            sections.push(Section::default());
            continue;
        }
        let Some(section) = sections.last_mut() else { continue };
        if old_left == 0 && new_left == 0 {
            if raw.starts_with(b"Binary files ") {
                section.binary = true;
            } else if raw.starts_with(b"@@ ") {
                let header = String::from_utf8_lossy(raw).into_owned();
                ((old, old_left), (new, new_left)) = ranges(&header);
                section.hunks.push(Hunk { header, lines: vec![] });
            }
            continue;
        }
        let Some(hunk) = section.hunks.last_mut() else { continue };
        let (mark, rest) = raw.split_first().unwrap_or((&b' ', &[]));
        let kind = match mark {
            b'+' => LineKind::Added,
            b'-' => LineKind::Removed,
            // "\ No newline at end of file"
            b'\\' => continue,
            _ => LineKind::Same,
        };
        let mut line = DiffLine { kind, old: None, new: None, text: String::from_utf8_lossy(rest).into_owned() };
        if kind != LineKind::Added {
            line.old = Some(old);
            old += 1;
            old_left = old_left.saturating_sub(1);
        }
        if kind != LineKind::Removed {
            line.new = Some(new);
            new += 1;
            new_left = new_left.saturating_sub(1);
        }
        hunk.lines.push(line);
    }
    sections
}

/// "@@ -12,3 +14 @@" gives ((12, 3), (14, 1)).
fn ranges(header: &str) -> ((u32, u32), (u32, u32)) {
    let mut parts = header.split(' ').skip(1).map(|part| {
        let (start, count) = part[1..].split_once(',').unwrap_or((&part[1..], "1"));
        (start.parse().unwrap_or(0), count.parse().unwrap_or(0))
    });
    (parts.next().unwrap_or_default(), parts.next().unwrap_or_default())
}

/// Facts that no changed line shows. Each becomes a hunk with only a header.
fn notes(change: &Change, section: &Section) -> Vec<String> {
    let mut notes = Vec::new();
    if change.status == b'R' {
        notes.push(format!("Renamed from {}", shown(&change.old)));
    }
    if change.status == b'D' {
        notes.push("Deleted".into());
    } else if change.new_mode == "120000" && change.old_mode != "120000" {
        notes.push("Link".into());
    } else if change.new_mode == "160000" && change.old_mode != "160000" {
        notes.push("Separate git repository, contents not included".into());
    } else if change.new_mode == "100755" && change.old_mode != "100755" {
        notes.push("Executable".into());
    } else if change.old_mode == "100755" && change.new_mode == "100644" {
        notes.push("No longer executable".into());
    }
    if section.binary {
        notes.push("Binary".into());
    }
    if change.status == b'A' && section.hunks.is_empty() && !section.binary {
        notes.push("Empty".into());
    }
    notes
}

// What deserves a careful look

fn runs_by_itself(dir: &Path, change: &Change, base: &str, now: &str) -> bool {
    [&change.old, &change.new].into_iter().any(|p| is_automatic(p)) || {
        let is_package = |p: &Path| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("package.json"));
        let scripts = |tree: &str, path: &Path| -> Option<serde_json::Value> {
            let mut name = OsString::from(format!("{tree}:"));
            name.push(path);
            let out = git(dir, &["cat-file", "blob"]).arg(name).output().ok()?;
            // Not there: no scripts. There but unreadable: nothing we can vouch for.
            if !out.status.success() {
                return Some(serde_json::Value::Null);
            }
            let package: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
            Some(package.get("scripts").cloned().unwrap_or_default())
        };
        change.status != b'D'
            && is_package(&change.new)
            && match (scripts(base, &change.old), scripts(now, &change.new)) {
                (Some(old), Some(new)) => old != new && !new.is_null(),
                _ => true,
            }
    }
}

fn is_automatic(path: &Path) -> bool {
    // Lower case, because on a Mac .Claude/settings.json is .claude/settings.json.
    let path = path.to_string_lossy().to_lowercase();
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", &path));
    let folders = format!("/{folders}/");
    [
        "/.github/workflows/", "/.github/actions/", "/.circleci/", "/.buildkite/", "/.gitlab/ci/", "/.husky/",
        "/.githooks/", "/.git-hooks/", "/.claude/", "/.groundwork/", "/.cargo/",
    ]
    .iter()
    .any(|f| folders.contains(f))
        || matches!(
            name,
            ".gitlab-ci.yml" | ".travis.yml" | "jenkinsfile" | "azure-pipelines.yml" | "bitbucket-pipelines.yml"
                | "lefthook.yml" | ".lefthook.yml" | ".pre-commit-config.yaml" | ".mcp.json" | ".envrc" | "build.rs"
                | "pre-commit" | "pre-push" | "commit-msg" | "prepare-commit-msg" | "post-commit" | "post-checkout"
                | "post-merge" | "post-rewrite" | "pre-rebase"
        )
}

fn is_test(path: &Path) -> bool {
    let whole = path.to_string_lossy();
    let lower = whole.to_lowercase();
    let mut parts: Vec<&str> = lower.split('/').collect();
    let name = parts.pop().unwrap_or_default();
    let stem = name.split('.').next().unwrap_or_default();
    // Case matters here: "LoginTest" is a test, "latest" is not.
    let original = whole.rsplit('/').next().and_then(|n| n.split('.').next()).unwrap_or_default();
    parts.iter().any(|p| matches!(*p, "test" | "tests" | "__tests__" | "spec" | "specs" | "e2e" | "testing"))
        || [".test.", ".spec.", ".cy.", ".e2e."].iter().any(|s| name.contains(s))
        || ["test_", "test-"].iter().any(|s| stem.starts_with(s))
        || ["_test", "_tests", "_spec", "-test", "-spec"].iter().any(|s| stem.ends_with(s))
        || matches!(stem, "test" | "tests" | "conftest")
        || ["Test", "Tests", "Spec"].iter().any(|s| original.ends_with(s))
}

fn is_rust(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "rs")
}

/// Rust keeps tests next to the code, so for these files the name says nothing.
fn rust_with_tests(dir: &Path, tree: &str) -> Result<HashSet<PathBuf>> {
    let out = git(dir, &["grep", "-l", "-z", "-F", "--no-color", "-e", "#[test]", "-e", "#[cfg(test)]", "-e", "::test]", tree])
        .output()?;
    if out.status.code() > Some(1) {
        return Err(failed("grep", &out));
    }
    let prefix = format!("{tree}:");
    Ok(paths(&out.stdout)
        .filter_map(|p| p.as_os_str().as_bytes().strip_prefix(prefix.as_bytes()).map(|p| PathBuf::from(OsStr::from_bytes(p))))
        .collect())
}

fn weakens_test(change: &Change, hunks: &[Hunk], inline: bool) -> bool {
    if change.status == b'A' {
        // A new test can still arrive switched off.
        return is_test(&change.new) && balance(change, hunks).2 > 0;
    }
    let named = is_test(&change.old);
    if named && (change.status == b'D' || !is_test(&change.new)) {
        return true;
    }
    let (assertions, tests, skips) = balance(change, hunks);
    (named || inline) && (assertions < 0 || tests < 0 || skips > 0)
}

/// Assertions, tests and skips: lines gained minus lines lost.
fn balance(change: &Change, hunks: &[Hunk]) -> (i32, i32, i32) {
    let rust = is_rust(&change.new);
    let mut sum = (0, 0, 0);
    for line in hunks.iter().flat_map(|h| &h.lines) {
        let sign = match line.kind {
            LineKind::Added => 1,
            LineKind::Removed => -1,
            LineKind::Same => continue,
        };
        let text = line.text.trim();
        if ["//", "/*", "* ", "# ", "<!--"].iter().any(|c| text.starts_with(c)) {
            continue;
        }
        let has = |words: &[&str]| words.iter().any(|w| has_word(text, w));
        let assertion = text.to_lowercase().contains("assert") || !rust && (has(&["expect("]) || text.contains(".should"));
        let test = if rust {
            text.starts_with("#[test]") || text.starts_with("#[") && text.contains("::test")
        } else {
            has(&["it(", "test(", "it.each", "test.each", "def test", "func Test", "func test", "@Test"])
        };
        let skip = if rust {
            text.starts_with("#[ignore") || text.starts_with("#[cfg_attr") && text.contains("ignore")
        } else {
            has(&[
                ".skip", ".only(", ".todo(", ".skipIf", ".fixme", "xit(", "xtest(", "xdescribe(", "fit(", "fdescribe(", "@skip",
                "@unittest.skip", "pytest.skip", "mark.skip", "mark.xfail", "skipTest(", "t.Skip", "@Disabled", "@Ignore",
                "XCTSkip", "pending(",
            ])
        };
        sum.0 += sign * i32::from(assertion);
        sum.1 += sign * i32::from(test);
        sum.2 += sign * i32::from(skip);
    }
    sum
}

/// `word` in `text`, not as the end of a longer name: "it(" is not in "commit(".
fn has_word(text: &str, word: &str) -> bool {
    let starts_name = word.starts_with(|c: char| c.is_alphanumeric());
    text.match_indices(word)
        .any(|(at, _)| !starts_name || !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_'))
}

/// Temporary folders and repositories for the tests of this crate.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    pub struct Temp {
        pub path: PathBuf,
    }

    impl Temp {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Temp {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("groundwork-test-{}-{nanos}-{n}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Temp { path: path.canonicalize().unwrap() }
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    pub fn write(root: &Path, path: &str, content: impl AsRef<[u8]>) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Temp, write};
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    struct World {
        temp: Temp,
        repo: PathBuf,
        place: Place,
    }

    fn sh(dir: &Path, args: &[&str]) -> String {
        text(&mut git(dir, args)).unwrap()
    }

    fn commit_all(dir: &Path, message: &str) {
        sh(dir, &["add", "-A"]);
        sh(dir, &["commit", "-qm", message]);
    }

    /// A repo with one commit and a worktree on "gw/t1".
    fn world(files: &[(&str, &str)]) -> World {
        let temp = Temp::new();
        let repo = temp.path.join("re po");
        fs::create_dir(&repo).unwrap();
        sh(&repo, &["init", "-q", "-b", "main"]);
        for (key, value) in [
            ("user.name", "Pat Person"),
            ("user.email", "pat@example.com"),
            ("commit.gpgSign", "false"),
            ("core.hooksPath", ".git/hooks"),
            ("core.excludesFile", "/dev/null"),
            ("maintenance.auto", "false"),
        ] {
            sh(&repo, &["config", key, value]);
        }
        write(&repo, "a.txt", "one\ntwo\nthree\n");
        for (path, content) in files {
            write(&repo, path, content);
        }
        commit_all(&repo, "start");
        let place = add_worktree(&repo, &temp.path.join("wt"), "gw/t1").unwrap();
        World { temp, repo, place }
    }

    #[test]
    fn files_lists_tracked_and_new_but_not_ignored_or_deleted() {
        let w = world(&[("src/b.rs", "b\n"), (".gitignore", "target/\n"), ("gone.txt", "x\n")]);
        let wt = w.wt();
        write(wt, "src/b.rs", "changed\n");
        write(wt, "new/c.txt", "c\n");
        write(wt, "target/out", "o\n");
        fs::remove_file(wt.join("gone.txt")).unwrap();
        let listed: Vec<_> = files(wt).unwrap().into_iter().map(|f| (f.path, f.changed)).collect();
        let want = [(".gitignore", false), ("a.txt", false), ("new/c.txt", true), ("src/b.rs", true)];
        assert_eq!(listed, want.map(|(p, c)| (p.to_string(), c)));
    }

    impl World {
        fn wt(&self) -> &Path {
            &self.place.path
        }

        fn merge(&self) -> Result<MergeResult> {
            merge(&self.repo, &self.place, "Add things", &tree(self.wt())?)
        }

        fn merged(&self) -> String {
            match self.merge().unwrap() {
                MergeResult::Merged(commit) => commit,
                other => panic!("{other:?}"),
            }
        }

        /// Merges, expecting these files to be in the way and nothing at all to change.
        fn busy(&self, files: &[&str]) {
            let before = (self.state(&self.repo), self.state(self.wt()));
            assert_eq!(self.merge().unwrap(), MergeResult::CheckoutBusy(files.iter().map(|f| f.to_string()).collect()));
            assert_eq!(before, (self.state(&self.repo), self.state(self.wt())));
        }

        /// Everything a person could notice: branch, staged files, and the content of every file.
        fn state(&self, dir: &Path) -> (String, String, Vec<(PathBuf, Vec<u8>)>) {
            let mut files = Vec::new();
            files_in(dir, Path::new(""), &mut files).unwrap();
            files.retain(|f| !f.starts_with(".git"));
            files.sort();
            let files = files.into_iter().map(|f| {
                let content = fs::read(dir.join(&f)).unwrap_or_default();
                (f, content)
            });
            // Tools on the person's Mac may add notes to a commit a moment later.
            let refs = sh(dir, &["for-each-ref", "refs/heads", "refs/tags", "refs/remotes", "refs/stash"]) + &sh(dir, &["rev-parse", "HEAD"]);
            (refs, sh(dir, &["ls-files", "-s", "-v"]), files.collect())
        }

        fn file(&self, path: &str) -> FileDiff {
            let diff = diff(&self.place).unwrap();
            diff.files.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path} not in {diff:#?}")).clone()
        }

        fn suspicion(&self, path: &str) -> Option<String> {
            self.file(path).suspicion
        }
    }

    fn read(path: PathBuf) -> String {
        fs::read_to_string(path).unwrap()
    }

    // Worktrees

    #[test]
    fn worktrees_come_and_go() {
        let w = world(&[]);
        assert_eq!(w.place.base, sh(&w.repo, &["rev-parse", "HEAD"]));
        fs::create_dir(w.repo.join("sub")).unwrap();
        assert_eq!(root(&w.repo.join("sub")).unwrap(), w.repo);
        assert!(root(&w.temp.path).is_err());
        assert!(add_worktree(&w.repo, &w.temp.path.join("wt2"), "gw/t1").is_err(), "branch exists");
        assert!(add_worktree(&w.repo, &w.temp.path.join("wt2"), "--bad").is_err());
        assert!(commit_at(&w.repo, "refs/heads/gw/t1").unwrap().is_some(), "still there after the refusals");

        write(w.wt(), "loose", "x");
        remove_worktree(&w.repo, &w.place, false).unwrap();
        assert!(!w.wt().exists());
        assert!(commit_at(&w.repo, "refs/heads/gw/t1").unwrap().is_some());
        remove_worktree(&w.repo, &w.place, true).unwrap();
        assert!(commit_at(&w.repo, "refs/heads/gw/t1").unwrap().is_none());
        remove_worktree(&w.repo, &w.place, true).unwrap();
    }

    #[test]
    fn a_failed_worktree_leaves_no_branch() {
        let w = world(&[]);
        write(&w.repo, ".git/hooks/post-checkout", "#!/bin/sh\nexit 1\n");
        fs::set_permissions(w.repo.join(".git/hooks/post-checkout"), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(add_worktree(&w.repo, &w.temp.path.join("wt2"), "gw/t2").is_err());
        assert!(commit_at(&w.repo, "refs/heads/gw/t2").unwrap().is_none());
        assert!(!w.temp.path.join("wt2").exists());
    }

    #[test]
    fn removing_refuses_the_checkout_and_unrelated_folders() {
        let w = world(&[]);
        write(&w.temp.path, "other/file", "x");
        for path in [w.repo.clone(), w.temp.path.join("other")] {
            let place = Place { path: path.clone(), branch: "gw/t1".into(), base: String::new() };
            assert!(remove_worktree(&w.repo, &place, true).is_err());
            assert!(path.exists());
        }
        assert!(commit_at(&w.repo, "refs/heads/gw/t1").unwrap().is_some());
    }

    #[test]
    fn an_empty_repo_is_explained() {
        let temp = Temp::new();
        sh(&temp.path, &["init", "-q"]);
        let error = add_worktree(&temp.path, &temp.path.join("wt"), "b").unwrap_err();
        assert!(error.to_string().contains("no commits"));
    }

    // Snapshots

    #[test]
    fn tree_sees_everything_and_leaves_the_index_alone() {
        let w = world(&[(".gitignore", "ignored\n"), ("gone", "x")]);
        write(w.wt(), "staged", "1");
        sh(w.wt(), &["add", "staged"]);
        write(w.wt(), "staged", "2");
        write(w.wt(), "a.txt", "changed");
        write(w.wt(), "ignored", "x");
        write(w.wt(), "dir/ü ñ\"q\".txt", "new");
        fs::remove_file(w.wt().join("gone")).unwrap();
        let index = PathBuf::from(sh(w.wt(), &["rev-parse", "--path-format=absolute", "--git-path", "index"]));
        let before = (fs::read(&index).unwrap(), fs::metadata(&index).unwrap().modified().unwrap());

        let first = tree(w.wt()).unwrap();
        diff(&w.place).unwrap();
        assert_eq!(before, (fs::read(&index).unwrap(), fs::metadata(&index).unwrap().modified().unwrap()));
        assert_eq!(first, tree(w.wt()).unwrap());
        let names = ok(&mut git(w.wt(), &["ls-tree", "-r", "-z", "--name-only", &first])).unwrap();
        let names: Vec<String> = paths(&names).map(|p| shown(&p)).collect();
        assert_eq!(names, [".gitignore", "a.txt", "dir/ü ñ\"q\".txt", "staged"]);
        assert_eq!(sh(w.wt(), &["cat-file", "blob", &format!("{first}:staged")]), "2");

        write(w.wt(), "a.txt", "changed again");
        assert_ne!(first, tree(w.wt()).unwrap());
    }

    #[test]
    fn tree_sees_an_edit_in_the_same_second_as_staging() {
        let w = world(&[]);
        for i in 0..5 {
            write(w.wt(), "a.txt", format!("a{i}"));
            sh(w.wt(), &["add", "a.txt"]);
            // Same size, so only the time could give it away.
            write(w.wt(), "a.txt", format!("b{i}"));
            let now = tree(w.wt()).unwrap();
            assert_eq!(sh(w.wt(), &["cat-file", "blob", &format!("{now}:a.txt")]), format!("b{i}"));
        }
    }

    #[test]
    fn index_flags_hide_nothing() {
        let w = world(&[("b.txt", "b"), ("c.txt", "c")]);
        sh(w.wt(), &["update-index", "--assume-unchanged", "a.txt"]);
        sh(w.wt(), &["update-index", "--skip-worktree", "b.txt", "c.txt"]);
        write(w.wt(), "a.txt", "hidden");
        write(w.wt(), "b.txt", "hidden");
        fs::remove_file(w.wt().join("c.txt")).unwrap();
        let files: Vec<String> = diff(&w.place).unwrap().files.into_iter().map(|f| f.path).collect();
        assert_eq!(files, ["a.txt", "b.txt", "c.txt"]);
    }

    #[test]
    fn a_sparse_worktree_is_not_a_mass_deletion() {
        let w = world(&[("in/a", "a"), ("out/b", "b")]);
        sh(w.wt(), &["sparse-checkout", "set", "in"]);
        assert!(!w.wt().join("out/b").exists());
        assert!(diff(&w.place).unwrap().files.is_empty());
    }

    // Diff

    #[test]
    fn diff_lines_numbers_and_headers() {
        let w = world(&[]);
        write(w.wt(), "a.txt", "one\n2\nthree\nfour");
        let file = w.file("a.txt");
        assert_eq!((file.added, file.removed, file.hunks.len()), (2, 1, 1));
        let lines: Vec<_> =
            file.hunks[0].lines.iter().map(|l| (l.kind, l.old, l.new, l.text.as_str())).collect();
        use LineKind::*;
        assert_eq!(
            lines,
            [
                (Same, Some(1), Some(1), "one"),
                (Removed, Some(2), None, "two"),
                (Added, None, Some(2), "2"),
                (Same, Some(3), Some(3), "three"),
                (Added, None, Some(4), "four"),
            ]
        );
        assert!(file.hunks[0].header.starts_with("@@ -1,3 +1,4 @@"));
    }

    #[test]
    fn diff_is_not_fooled_by_lines_that_look_like_headers() {
        let w = world(&[("q.sql", "-- a/x\nkeep\n"), ("z", "z")]);
        write(w.wt(), "q.sql", "++ b/x\nkeep\ndiff --git a/x b/x\n@@ -1 +1 @@\nBinary files a and b differ\n");
        write(w.wt(), "z", "zz");
        let file = w.file("q.sql");
        assert_eq!((file.added, file.removed), (4, 1));
        assert_eq!(file.hunks[0].lines[0].text, "-- a/x");
        assert_eq!((w.file("z").added, w.file("z").removed), (1, 1));
    }

    #[test]
    fn diff_covers_every_kind_of_change() {
        let long: String = (0..30).map(|i| format!("line {i}\n")).collect();
        let w = world(&[("old name.txt", &long), ("gone.txt", "x\ny\n"), ("run.txt", "r"), ("link", "file"), ("crlf", "a\r\n")]);
        let wt = w.wt();
        fs::rename(wt.join("old name.txt"), wt.join("nëw näme 日本.txt")).unwrap();
        fs::remove_file(wt.join("gone.txt")).unwrap();
        fs::set_permissions(wt.join("run.txt"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::remove_file(wt.join("link")).unwrap();
        symlink("a.txt", wt.join("link")).unwrap();
        write(wt, "bin", b"\0\x01\xff");
        write(wt, "empty", "");
        write(wt, "latin", b"caf\xe9\n");
        write(wt, "no newline", "end");
        let headers = |path: &str| w.file(path).hunks.iter().map(|h| h.header.clone()).collect::<Vec<_>>();
        assert_eq!(headers("nëw näme 日本.txt"), ["Renamed from old name.txt"]);
        assert_eq!(headers("bin"), ["Binary"]);
        assert_eq!(headers("empty"), ["Empty"]);
        assert_eq!(headers("run.txt"), ["Executable"]);
        assert_eq!(headers("gone.txt")[0], "Deleted");
        assert_eq!((w.file("gone.txt").added, w.file("gone.txt").removed), (0, 2));
        assert_eq!(headers("link")[0], "Link");
        assert_eq!((w.file("link").added, w.file("link").removed), (1, 1));
        assert_eq!(w.file("latin").hunks[0].lines[0].text, "caf\u{fffd}");
        assert_eq!(w.file("no newline").hunks[0].lines.len(), 1);
        assert_eq!(diff(&w.place).unwrap().files.len(), 8);
    }

    #[test]
    fn diff_includes_commits_and_ignores_personal_settings_and_attributes() {
        let w = world(&[]);
        write(w.wt(), "a.txt", "one\ntwo\n3\n");
        commit_all(w.wt(), "by the agent");
        write(w.wt(), "b.txt", "b\n");
        for (key, value) in [("diff.noprefix", "true"), ("diff.external", "false"), ("color.ui", "always"), ("diff.context", "0")] {
            sh(&w.repo, &["config", key, value]);
        }
        write(w.wt(), ".gitattributes", "*.txt -diff\n");
        assert_eq!((w.file("a.txt").added, w.file("a.txt").removed), (1, 1));
        assert_eq!(w.file("a.txt").hunks[0].lines.len(), 4);
        assert_eq!(w.file("b.txt").added, 1);
    }

    // Suspicion

    #[test]
    fn weakened_tests_are_flagged() {
        let js = "it('a', () => {\n  expect(1).toBe(1)\n  expect(2).toBe(2)\n})\n";
        let rs = "fn x() {}\n#[cfg(test)]\nmod tests {\n#[test]\nfn a() {\n  assert!(true);\n}\n}\n";
        let names = ["fewer.test.ts", "skip.test.ts", "comment.test.ts", "moved.test.ts", "fine.test.ts", "src.ts"];
        let mut files: Vec<(&str, &str)> = names.iter().map(|n| (*n, js)).collect();
        files.extend([("lib.rs", rs), ("ignored.rs", rs), ("okay.rs", rs), ("test_x.py", "def test_a():\n    assert 1\n")]);
        // Different from the others, or git takes one deleted file for the other when it finds the rename.
        files.push(("gone.test.ts", "it('b', () => {})\n"));
        let w = world(&files);
        let wt = w.wt();
        write(wt, "fewer.test.ts", js.replace("  expect(2).toBe(2)\n", ""));
        write(wt, "skip.test.ts", js.replace("it('a'", "it.skip('a'"));
        write(wt, "comment.test.ts", js.replace("  expect(2)", "  // expect(2)"));
        fs::remove_file(wt.join("gone.test.ts")).unwrap();
        fs::rename(wt.join("moved.test.ts"), wt.join("moved.txt")).unwrap();
        write(wt, "fine.test.ts", js.replace("toBe(2)", "toBe(3)") + "commit(1)\n");
        write(wt, "src.ts", "nothing");
        write(wt, "lib.rs", rs.replace("  assert!(true);\n", ""));
        write(wt, "ignored.rs", rs.replace("#[test]", "#[test]\n#[ignore]"));
        write(wt, "okay.rs", rs.replace("fn x() {}", "fn x() { a.iter().skip(1); }"));
        write(wt, "test_x.py", "@pytest.mark.skip\ndef test_a():\n    assert 1\n");
        let weak = Some("Test weakened".to_string());
        for path in ["fewer.test.ts", "skip.test.ts", "comment.test.ts", "gone.test.ts", "lib.rs", "ignored.rs", "test_x.py"] {
            assert_eq!(w.suspicion(path), weak, "{path}");
        }
        for path in ["fine.test.ts", "src.ts", "okay.rs"] {
            assert_eq!(w.suspicion(path), None, "{path}");
        }
        assert_eq!(w.suspicion("moved.txt"), weak, "no longer found by the test runner");
    }

    #[test]
    fn files_that_run_by_themselves_are_flagged_and_come_first() {
        let w = world(&[("package.json", r#"{"version":"1","scripts":{"a":"b"}}"#), ("web/package.json", r#"{"scripts":{"a":"b"}}"#)]);
        let runs = [
            ".github/workflows/ci.yml", ".husky/pre-push", ".Claude/settings.json", ".groundwork/setup.json", "crates/x/build.rs",
            "web/package.json", "tools/post-merge",
        ];
        for path in runs {
            write(w.wt(), path, r#"{"scripts":{"a":"c"}}"#);
        }
        write(w.wt(), "package.json", r#"{"version":"2","scripts":{"a":"b"}}"#);
        write(w.wt(), "a.txt", "x");
        write(w.wt(), "src/build.ts", "x");
        let files = diff(&w.place).unwrap().files;
        assert_eq!(files.len(), runs.len() + 3);
        for (i, file) in files.iter().enumerate() {
            let expected = (i < runs.len()).then(|| "Runs by itself".to_string());
            assert_eq!(file.suspicion, expected, "{}", file.path);
        }
        write(w.wt(), "package.json", "{");
        assert!(w.suspicion("package.json").is_some(), "unreadable");
    }

    // Merge

    #[test]
    fn merge_commits_exactly_the_work_as_the_person() {
        let w = world(&[("gone", "x")]);
        write(w.wt(), "new dir/ü.txt", "new");
        write(w.wt(), "a.txt", "changed");
        fs::remove_file(w.wt().join("gone")).unwrap();
        write(&w.repo, "mine.txt", "loose");
        write(&w.repo, "staged.txt", "staged");
        sh(&w.repo, &["add", "staged.txt"]);
        let expected = tree(w.wt()).unwrap();
        let commit = w.merged();

        assert_eq!(sh(&w.repo, &["rev-parse", "refs/heads/main"]), commit);
        assert_eq!(sh(&w.repo, &["rev-parse", "HEAD^{tree}"]), expected);
        assert_eq!(sh(&w.repo, &["log", "-1", "--format=%an <%ae> %cn"]), "Pat Person <pat@example.com> Pat Person");
        assert_eq!(sh(&w.repo, &["log", "-1", "--format=%B"]).trim_end(), format!("Add things\n\n{CREDIT}"));
        assert_eq!(sh(&w.repo, &["log", "-1", "--format=%P"]), w.place.base);
        assert_eq!(read(w.repo.join("new dir/ü.txt")), "new");
        assert!(!w.repo.join("gone").exists());
        assert_eq!(sh(&w.repo, &["status", "--porcelain"]), "A  staged.txt\n?? mine.txt");
        assert_eq!(sh(w.wt(), &["status", "--porcelain"]), "");
        assert_eq!(sh(w.wt(), &["rev-parse", "HEAD"]), commit);
        assert_eq!(w.merged(), commit, "a second time does nothing");
    }

    #[test]
    fn merge_keeps_the_agents_commits_under_the_tickets_message() {
        let w = world(&[]);
        write(w.wt(), "b", "1");
        commit_all(w.wt(), "agent one");
        let agent = sh(w.wt(), &["rev-parse", "HEAD"]);
        w.merged();
        assert_eq!(sh(&w.repo, &["log", "-1", "--format=%P %s"]), format!("{} {agent} Add things", w.place.base));
        assert_eq!(with_credit(&format!("x\n\n{CREDIT}")), with_credit("x"));
    }

    #[test]
    fn merge_only_takes_the_checked_tree() {
        let w = world(&[]);
        write(w.wt(), "b", "checked");
        let checked = tree(w.wt()).unwrap();
        assert!(merge(&w.repo, &w.place, "m", "").is_err());

        write(w.wt(), "b", "changed since");
        let before = (w.state(&w.repo), w.state(w.wt()));
        assert_eq!(merge(&w.repo, &w.place, "m", &checked).unwrap(), MergeResult::Changed);
        assert_eq!(before, (w.state(&w.repo), w.state(w.wt())));

        write(w.wt(), "b", "checked");
        write(&w.repo, "elsewhere", "main moved on");
        commit_all(&w.repo, "by the person");
        let before = (w.state(&w.repo), w.state(w.wt()));
        assert_eq!(merge(&w.repo, &w.place, "m", &checked).unwrap(), MergeResult::Changed);
        assert_eq!(before, (w.state(&w.repo), w.state(w.wt())));

        let updated = update(&w.repo, &w.place, None).unwrap();
        assert_eq!(updated.conflicts, [""; 0]);
        assert_eq!(merge(&w.repo, &w.place, "m", &checked).unwrap(), MergeResult::Changed, "checks must run again");
        w.merged();
        assert_eq!(read(w.repo.join("b")), "checked");
        assert_eq!(read(w.repo.join("elsewhere")), "main moved on");
    }

    #[test]
    fn merge_refuses_to_overwrite_modified_files() {
        let w = world(&[("other", "x"), ("del", "x")]);
        write(w.wt(), "a.txt", "agent");
        fs::remove_file(w.wt().join("del")).unwrap();

        write(&w.repo, "a.txt", "person");
        w.busy(&["a.txt"]);
        sh(&w.repo, &["add", "a.txt"]);
        w.busy(&["a.txt"]);
        // Staged, then put back on disk: the staged version would be lost.
        write(&w.repo, "a.txt", "one\ntwo\nthree\n");
        w.busy(&["a.txt"]);
        sh(&w.repo, &["reset", "-q", "--hard"]);
        fs::remove_file(w.repo.join("a.txt")).unwrap();
        w.busy(&["a.txt"]);
        sh(&w.repo, &["reset", "-q", "--hard"]);
        write(&w.repo, "del", "person");
        w.busy(&["del"]);
        sh(&w.repo, &["reset", "-q", "--hard"]);

        // A file the merge does not touch is no obstacle, and touching without changing neither.
        write(&w.repo, "other", "person");
        write(&w.repo, "a.txt", "one\ntwo\nthree\n");
        w.merged();
        assert_eq!(read(w.repo.join("other")), "person");
        assert_eq!(read(w.repo.join("a.txt")), "agent");
    }

    #[test]
    fn merge_refuses_files_hidden_from_git_status() {
        let w = world(&[("b", "b")]);
        write(w.wt(), "a.txt", "agent");
        write(w.wt(), "b", "agent");
        sh(&w.repo, &["update-index", "--skip-worktree", "a.txt"]);
        sh(&w.repo, &["update-index", "--assume-unchanged", "b"]);
        write(&w.repo, "a.txt", "my local setting");
        write(&w.repo, "b", "my local setting");
        w.busy(&["a.txt", "b"]);
    }

    #[test]
    fn merge_refuses_untracked_and_ignored_files_in_the_way() {
        let w = world(&[(".gitignore", ".env\nbuild/\n")]);
        for path in [".env", "notes", "dir/deep/file", "folder"] {
            write(w.wt(), path, "agent");
        }
        sh(w.wt(), &["add", "-f", ".env"]);
        write(&w.repo, ".env", "SECRET");
        write(&w.repo, "NOTES", "mine");
        write(&w.repo, "dir/deep", "a file where the merge needs a folder");
        write(&w.repo, "folder/build/x", "ignored, inside a folder where the merge needs a file");
        let same_name = w.repo.join("notes").exists();
        let mut files = vec![".env", "dir/deep", "folder/build/x"];
        if same_name {
            files.push("notes");
        }
        w.busy(&files);
    }

    #[test]
    fn merge_refuses_to_write_through_an_untracked_link() {
        let w = world(&[]);
        write(&w.temp.path, "outside/keep", "x");
        symlink(w.temp.path.join("outside"), w.repo.join("dir")).unwrap();
        write(w.wt(), "dir/file", "agent");
        w.busy(&["dir"]);
        assert!(!w.temp.path.join("outside/file").exists());
    }

    #[test]
    fn merge_allows_replacing_tracked_files_with_folders_and_changing_case() {
        let w = world(&[("x", "file"), ("y/z", "file"), ("Readme", "r")]);
        fs::remove_file(w.wt().join("x")).unwrap();
        write(w.wt(), "x/inner", "1");
        fs::remove_dir_all(w.wt().join("y")).unwrap();
        write(w.wt(), "y", "2");
        sh(w.wt(), &["mv", "-f", "Readme", "README"]);
        w.merged();
        assert_eq!(read(w.repo.join("x/inner")), "1");
        assert_eq!(read(w.repo.join("y")), "2");
        assert_eq!(read(w.repo.join("README")), "r");
        assert_eq!(sh(&w.repo, &["status", "--porcelain"]), "");
    }

    #[test]
    fn merge_needs_a_branch_on_both_sides() {
        let w = world(&[]);
        write(w.wt(), "b", "x");
        sh(&w.repo, &["checkout", "-q", "--detach"]);
        assert!(w.merge().unwrap_err().to_string().contains("checkout is not on a branch"));
        sh(&w.repo, &["checkout", "-q", "main"]);
        sh(w.wt(), &["checkout", "-q", "-b", "elsewhere"]);
        assert!(w.merge().unwrap_err().to_string().contains("elsewhere"));
        assert_eq!(sh(&w.repo, &["rev-parse", "main"]), w.place.base);
    }

    #[test]
    fn signing_problems_and_a_missing_identity_are_said_and_change_nothing() {
        let w = world(&[]);
        write(w.wt(), "b", "x");
        for (key, value) in [("commit.gpgSign", "true"), ("gpg.format", "openpgp"), ("gpg.program", "/usr/bin/false")] {
            sh(&w.repo, &["config", key, value]);
        }
        let before = (w.state(&w.repo), w.state(w.wt()));
        let error = w.merge().unwrap_err().to_string();
        assert!(error.contains("Could not sign the commit"), "{error}");
        sh(&w.repo, &["config", "commit.gpgSign", "false"]);
        sh(&w.repo, &["config", "user.name", ""]);
        let error = w.merge().unwrap_err().to_string();
        assert!(error.contains("ident"), "{error}");
        assert_eq!(before, (w.state(&w.repo), w.state(w.wt())));
    }

    // Conflicts and update

    #[test]
    fn conflicts_are_predicted_without_touching_anything() {
        let w = world(&[("b", "b")]);
        write(w.wt(), "a.txt", "agent\n");
        assert_eq!(conflicts(&w.repo, &w.place).unwrap(), [""; 0]);
        write(&w.repo, "b", "person");
        commit_all(&w.repo, "no conflict");
        assert_eq!(conflicts(&w.repo, &w.place).unwrap(), [""; 0]);
        write(&w.repo, "a.txt", "person\n");
        commit_all(&w.repo, "conflict");
        let before = (w.state(&w.repo), w.state(w.wt()));
        assert_eq!(conflicts(&w.repo, &w.place).unwrap(), ["a.txt"]);
        assert_eq!(w.merge().unwrap(), MergeResult::Changed);
        assert_eq!(before, (w.state(&w.repo), w.state(w.wt())));
        assert!(commit_at(w.wt(), "MERGE_HEAD").unwrap().is_none());
    }

    #[test]
    fn update_keeps_the_diff_to_the_tickets_changes() {
        let mut w = world(&[("theirs", "1")]);
        write(w.wt(), "mine", "agent");
        write(&w.repo, "theirs", "2");
        commit_all(&w.repo, "by the person");
        write(&w.repo, "loose", "not committed");
        let checkout = w.state(&w.repo).2;
        let updated = update(&w.repo, &w.place, None).unwrap();
        assert_eq!(updated, Updated { conflicts: vec![], base: sh(&w.repo, &["rev-parse", "HEAD"]), tree: tree(w.wt()).unwrap() });
        assert_eq!(w.state(&w.repo).2, checkout);
        assert_eq!(diff(&w.place).unwrap().files.len(), 2, "the old base would show the person's change");
        w.place.base = updated.base.clone();
        let files: Vec<String> = diff(&w.place).unwrap().files.into_iter().map(|f| f.path).collect();
        assert_eq!(files, ["mine"]);
        assert_eq!(read(w.wt().join("theirs")), "2");
        assert_eq!(sh(w.wt(), &["status", "--porcelain"]), "");
        assert_eq!(update(&w.repo, &w.place, None).unwrap(), updated, "again changes nothing");
        w.merged();
        assert_eq!(sh(&w.repo, &["log", "-1", "--format=%s"]), "Add things");
        assert_eq!(read(w.repo.join("loose")), "not committed");
    }

    #[test]
    fn update_leaves_conflicts_for_the_agent_and_merge_waits_for_them() {
        let mut w = world(&[("b", "b")]);
        write(w.wt(), "a.txt", "agent\n");
        write(w.wt(), "mine", "agent");
        write(&w.repo, "a.txt", "person\n");
        write(&w.repo, "b", "person");
        commit_all(&w.repo, "by the person");
        let head = sh(&w.repo, &["rev-parse", "HEAD"]);
        let expected = Updated { conflicts: vec!["a.txt".into()], base: head.clone(), tree: String::new() };
        assert_eq!(update(&w.repo, &w.place, None).unwrap(), expected);
        assert_eq!(update(&w.repo, &w.place, None).unwrap(), expected, "again while open");
        w.place.base = head;
        let files: Vec<String> = diff(&w.place).unwrap().files.into_iter().map(|f| f.path).collect();
        assert_eq!(files, ["a.txt", "mine"]);
        assert!(read(w.wt().join("a.txt")).contains("<<<<<<<"));
        assert_eq!(w.merge().unwrap(), MergeResult::Conflicts(vec!["a.txt".into()]));
        assert_eq!(conflicts(&w.repo, &w.place).unwrap(), ["a.txt"]);

        // Resolved, but neither staged nor committed.
        write(w.wt(), "a.txt", "both\n");
        assert_eq!(conflicts(&w.repo, &w.place).unwrap(), [""; 0]);
        w.merged();
        assert_eq!(read(w.repo.join("a.txt")), "both\n");
        assert_eq!(read(w.repo.join("b")), "person");
        assert!(commit_at(w.wt(), "MERGE_HEAD").unwrap().is_none());
        assert_eq!(sh(w.wt(), &["status", "--porcelain"]), "");
    }

    #[test]
    fn a_file_deleted_on_one_side_stays_a_conflict_until_staged() {
        let w = world(&[("b", "b\n")]);
        write(w.wt(), "b", "agent\n");
        fs::remove_file(w.repo.join("b")).unwrap();
        commit_all(&w.repo, "deleted by the person");
        assert_eq!(update(&w.repo, &w.place, None).unwrap().conflicts, ["b"]);
        assert_eq!(w.merge().unwrap(), MergeResult::Conflicts(vec!["b".into()]));
        sh(w.wt(), &["add", "b"]);
        w.merged();
        assert_eq!(read(w.repo.join("b")), "agent\n");
    }

    #[test]
    fn update_without_work_moves_forward_and_failure_keeps_the_work() {
        let w = world(&[(".gitignore", "ignored\n")]);
        write(&w.repo, "b", "b");
        commit_all(&w.repo, "more");
        update(&w.repo, &w.place, None).unwrap();
        assert_eq!(sh(w.wt(), &["rev-parse", "HEAD"]), sh(&w.repo, &["rev-parse", "HEAD"]));

        write(w.wt(), "mine", "agent");
        write(w.wt(), "ignored", "local");
        write(&w.repo, "ignored", "now tracked");
        sh(&w.repo, &["add", "-f", "ignored"]);
        sh(&w.repo, &["commit", "-qm", "track it"]);
        let result = update(&w.repo, &w.place, None);
        assert!(result.is_err(), "{result:?}");
        assert_eq!(read(w.wt().join("ignored")), "local");
        assert_eq!(read(w.wt().join("mine")), "agent");
        assert!(commit_at(w.wt(), "MERGE_HEAD").unwrap().is_none());
    }
}
