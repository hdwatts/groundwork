//! Makes a fresh worktree usable, as described by the repo's `.groundwork/setup.json`.

use crate::checks;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::{CString, OsString, c_char};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const RUN_TIMEOUT: Duration = Duration::from_secs(30 * 60);

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub copy: Vec<String>,
    pub clone: Vec<String>,
    pub run: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub checks: Vec<String>,
    pub app: Option<String>,
    pub at_once: usize,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup {
            copy: vec![],
            clone: vec![],
            run: vec![],
            env: BTreeMap::new(),
            checks: vec![],
            app: None,
            at_once: 2,
        }
    }
}

/// Replaces `{repo}`, `{worktree}` and `{ticket}`. `checks` and `app` need this before they run.
pub fn fill(text: &str, repo: &Path, worktree: &Path, ticket: &str) -> String {
    let values = [
        ("{repo}", repo.to_string_lossy()),
        ("{worktree}", worktree.to_string_lossy()),
        ("{ticket}", ticket.into()),
    ];
    // One pass, so that a folder named "{ticket}" is not replaced in turn.
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match values.iter().find(|(name, _)| rest.starts_with(name)) {
            Some((name, value)) => {
                out.push_str(value);
                rest = &rest[name.len()..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

impl Setup {
    /// Everything in the file that runs, or changes what runs, as shown when asking for trust.
    pub fn commands(&self) -> Vec<String> {
        let env = self.env.iter().map(|(k, v)| format!("{k}={v}"));
        env.chain(self.run.iter().cloned()).chain(self.checks.iter().cloned()).chain(self.app.iter().cloned()).collect()
    }

    pub fn load(repo: &Path) -> Result<Setup> {
        let path = repo.join(".groundwork/setup.json");
        let text = match fs::read(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Setup::default()),
            Err(e) => return Err(e).with_context(|| format!("Could not read {}", path.display())),
        };
        let mut setup: Setup =
            serde_json::from_slice(&text).with_context(|| format!("{} is not valid", path.display()))?;
        setup.at_once = setup.at_once.max(1);
        Ok(setup)
    }

    pub fn env(&self, repo: &Path, worktree: &Path, ticket: &str) -> Vec<(String, String)> {
        self.env.iter().map(|(k, v)| (k.clone(), fill(v, repo, worktree, ticket))).collect()
    }

    /// Never replaces anything already in the worktree, so it can safely run again.
    pub fn prepare(&self, repo: &Path, worktree: &Path, ticket: &str, progress: &dyn Fn(&str)) -> Result<()> {
        let env = self.env(repo, worktree, ticket);
        let run: Vec<String> = self.run.iter().map(|c| fill(c, repo, worktree, ticket)).collect();

        // All paths are judged before the first one is copied.
        let real_repo = repo.canonicalize().with_context(|| format!("No folder {}", repo.display()))?;
        let real_worktree =
            worktree.canonicalize().with_context(|| format!("No folder {}", worktree.display()))?;
        let mut jobs = Vec::new();
        for (verb, paths) in [("Copying", &self.copy), ("Cloning", &self.clone)] {
            for path in paths {
                let path = fill(path, &real_repo, &real_worktree, ticket);
                if let Some((from, to)) = resolve(&real_repo, &real_worktree, &path)? {
                    jobs.push((format!("{verb} {path}"), from, to));
                }
            }
        }
        for (what, from, to) in jobs {
            progress(&what);
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent)?;
            }
            add_missing(&from, &to).with_context(|| format!("{what} failed"))?;
        }

        for command in &run {
            progress(&format!("Running {command}"));
            let ran = checks::run(command, worktree, &env, RUN_TIMEOUT, &AtomicBool::new(false))?;
            if !ran.ok {
                let how = if ran.timed_out { "timed out" } else { "failed" };
                bail!("{command} {how}\n{}", ran.output.trim_end());
            }
        }
        Ok(())
    }
}

/// Source and destination for one path of `copy` or `clone`. None if the source does not exist.
fn resolve(repo: &Path, worktree: &Path, path: &str) -> Result<Option<(PathBuf, PathBuf)>> {
    let given = Path::new(path);
    let mut inside = PathBuf::new();
    for part in given.strip_prefix(repo).unwrap_or(given).components() {
        match part {
            Component::CurDir => {}
            // The worktree has its own `.git`, which must keep pointing at itself.
            Component::Normal(name) if !name.eq_ignore_ascii_case(".git") => inside.push(name),
            _ => bail!("setup.json: {path:?} is not a path inside the repo"),
        }
    }
    if inside.as_os_str().is_empty() {
        bail!("setup.json: {path:?} is not a path inside the repo");
    }
    let (from, to) = (repo.join(&inside), worktree.join(&inside));
    if fs::symlink_metadata(&from).is_err() {
        return Ok(None);
    }
    // A link can lead outside although the text of the path does not.
    let real = from.canonicalize().with_context(|| format!("setup.json: {path:?}"))?;
    if !real.starts_with(repo) {
        bail!("setup.json: {path:?} leads outside the repo, to {}", real.display());
    }
    if worktree.starts_with(&real) {
        bail!("setup.json: {path:?} contains the worktree itself");
    }
    if let Some(existing) = to.ancestors().skip(1).find(|p| fs::symlink_metadata(p).is_ok()) {
        let real = existing.canonicalize().with_context(|| format!("setup.json: {path:?}"))?;
        if !real.starts_with(worktree) {
            bail!("setup.json: {path:?} leads outside the worktree, to {}", real.display());
        }
    }
    Ok(Some((from, to)))
}

/// Copies `from` to `to`, going into folders that exist on both sides and leaving existing files alone.
fn add_missing(from: &Path, to: &Path) -> Result<()> {
    let Ok(there) = fs::symlink_metadata(to) else {
        return copy(from, to, &[clone_whole, clone_each, plain_copy]);
    };
    if there.is_dir() && fs::symlink_metadata(from)?.is_dir() {
        for entry in fs::read_dir(from)? {
            let name = entry?.file_name();
            add_missing(&from.join(&name), &to.join(&name))?;
        }
    }
    Ok(())
}

type Way = fn(&Path, &Path) -> Result<()>;

/// Tries each way until one works. `to` must not exist, and only appears once it is complete.
fn copy(from: &Path, to: &Path, ways: &[Way]) -> Result<()> {
    let (Some(folder), Some(name)) = (to.parent(), to.file_name()) else {
        bail!("Not a path to copy to: {}", to.display());
    };
    // A fixed name, so that what an interrupted run left is found and cleared by the next.
    let mut part = OsString::from(".groundwork-part-");
    part.push(name);
    let part = folder.join(part);
    let mut result = Ok(());
    for way in ways {
        clear(&part)?;
        result = way(from, &part);
        if result.is_ok() {
            return Ok(fs::rename(&part, to)?);
        }
    }
    clear(&part)?;
    result
}

fn clear(part: &Path) -> Result<()> {
    match fs::symlink_metadata(part) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(part)?,
        Ok(_) => fs::remove_file(part)?,
        Err(_) => {}
    }
    Ok(())
}

unsafe extern "C" {
    fn clonefile(from: *const c_char, to: *const c_char, flags: u32) -> i32;
}
const CLONE_NOFOLLOW: u32 = 1;

/// A whole folder in one call: hundreds of times faster than file by file. Same APFS volume only.
fn clone_whole(from: &Path, to: &Path) -> Result<()> {
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both are NUL-terminated strings that outlive the call.
    if unsafe { clonefile(from.as_ptr(), to.as_ptr(), CLONE_NOFOLLOW) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

fn clone_each(from: &Path, to: &Path) -> Result<()> {
    cp(&["-c", "-R", "-p"], from, to)
}

fn plain_copy(from: &Path, to: &Path) -> Result<()> {
    cp(&["-R", "-p"], from, to)
}

fn cp(flags: &[&str], from: &Path, to: &Path) -> Result<()> {
    let out = Command::new("/bin/cp").args(flags).arg("--").arg(from).arg(to).stdin(Stdio::null()).output()?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::testing::{Temp, write};
    use std::cell::RefCell;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn folders() -> (Temp, PathBuf, PathBuf) {
        let temp = Temp::new();
        let (repo, worktree) = (temp.path.join("re po"), temp.path.join("wt"));
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&worktree).unwrap();
        (temp, repo, worktree)
    }

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn text(path: PathBuf) -> String {
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn loads_defaults_values_and_reports_mistakes() {
        let (_temp, repo, worktree) = folders();
        assert_eq!(Setup::load(&repo).unwrap(), Setup::default());
        write(&repo, ".groundwork/setup.json", r#"{"clone":["target"],"env":{"T":"{worktree}/{ticket}/{x}"},"at_once":0}"#);
        let setup = Setup::load(&repo).unwrap();
        assert_eq!((setup.clone.clone(), setup.at_once), (strings(&["target"]), 1));
        let expected = format!("{}/t1/{{x}}", worktree.display());
        assert_eq!(setup.env(&repo, &worktree, "t1"), [("T".to_string(), expected)]);
        write(&repo, ".groundwork/setup.json", "{");
        assert!(format!("{:#}", Setup::load(&repo).unwrap_err()).contains("setup.json"));
        assert_eq!(fill("{ticket}{repo}", Path::new("/{ticket}"), &worktree, "é"), "é/{ticket}");
    }

    #[test]
    fn copies_clones_and_runs() {
        let (_temp, repo, worktree) = folders();
        write(&repo, ".env.local", "secret");
        write(&repo, "a/node modules/x", "x");
        let setup = Setup {
            copy: strings(&[".env.local", "missing"]),
            clone: strings(&["{repo}/a/node modules"]),
            run: strings(&["echo \"$T\" > ran"]),
            env: [("T".to_string(), "{ticket}".to_string())].into(),
            ..Setup::default()
        };
        let said = RefCell::new(vec![]);
        // Twice: running again must not nest or fail.
        for _ in 0..2 {
            setup.prepare(&repo, &worktree, "t1", &|s| said.borrow_mut().push(s.to_string())).unwrap();
        }
        assert_eq!(said.borrow().len(), 6);
        assert_eq!(text(worktree.join(".env.local")), "secret");
        assert_eq!(text(worktree.join("a/node modules/x")), "x");
        assert!(!worktree.join("a/node modules/node modules").exists());
        assert_eq!(text(worktree.join("ran")), "t1\n");
    }

    #[test]
    fn every_way_of_copying_gives_an_independent_equal_folder() {
        for way in [clone_whole as Way, clone_each, plain_copy] {
            let (_temp, repo, worktree) = folders();
            write(&repo, "dir/bin/tool", "#!/bin/sh");
            fs::set_permissions(repo.join("dir/bin/tool"), fs::Permissions::from_mode(0o755)).unwrap();
            write(&repo, "dir/é ü/data", "data");
            symlink("bin/tool", repo.join("dir/link")).unwrap();
            symlink("/nowhere", repo.join("dir/broken")).unwrap();
            // Left by a run that was interrupted.
            write(&worktree, ".groundwork-part-dir/junk", "junk");

            let (from, to) = (repo.join("dir"), worktree.join("dir"));
            copy(&from, &to, &[way]).unwrap();
            assert_eq!(fs::read_dir(&worktree).unwrap().count(), 1, "only the finished folder");
            assert!(!to.join("junk").exists());
            assert_eq!(text(to.join("bin/tool")), "#!/bin/sh");
            assert_eq!(text(to.join("é ü/data")), "data");
            let (a, b) = (fs::metadata(from.join("bin/tool")).unwrap(), fs::metadata(to.join("bin/tool")).unwrap());
            assert_eq!(b.permissions().mode() & 0o777, 0o755);
            // Build tools compare times to decide what to rebuild.
            assert_eq!(a.modified().unwrap(), b.modified().unwrap());
            assert_eq!(fs::read_link(to.join("link")).unwrap(), Path::new("bin/tool"));
            assert_eq!(fs::read_link(to.join("broken")).unwrap(), Path::new("/nowhere"));

            write(&to, "bin/tool", "from the clone");
            write(&from, "é ü/data", "from the source");
            assert_eq!(text(from.join("bin/tool")), "#!/bin/sh");
            assert_eq!(text(to.join("é ü/data")), "data");
        }
    }

    #[test]
    fn falls_back_when_a_way_fails_half_way() {
        fn half(_: &Path, to: &Path) -> Result<()> {
            fs::create_dir(to)?;
            fs::write(to.join("half"), "")?;
            bail!("not supported")
        }
        let (_temp, repo, worktree) = folders();
        write(&repo, "dir/file", "x");
        copy(&repo.join("dir"), &worktree.join("dir"), &[half, plain_copy]).unwrap();
        assert_eq!(text(worktree.join("dir/file")), "x");
        assert!(!worktree.join("dir/half").exists() && !worktree.join("dir/dir").exists());
        assert!(copy(&repo.join("dir"), &worktree.join("other"), &[half]).is_err());
        assert_eq!(fs::read_dir(&worktree).unwrap().count(), 1, "nothing half done stays");
    }

    #[test]
    fn never_replaces_work_in_the_worktree() {
        let (_temp, repo, worktree) = folders();
        write(&repo, "dir/mine", "old");
        write(&repo, "dir/sub/new", "new");
        write(&worktree, "dir/mine", "work");
        let setup = Setup { clone: strings(&["dir"]), copy: strings(&["dir/mine"]), ..Setup::default() };
        setup.prepare(&repo, &worktree, "t", &|_| {}).unwrap();
        assert_eq!(text(worktree.join("dir/mine")), "work");
        assert_eq!(text(worktree.join("dir/sub/new")), "new");
    }

    #[test]
    fn refuses_paths_that_leave_and_then_copies_nothing() {
        let (temp, repo, worktree) = folders();
        write(&temp.path, "outside/secret", "s");
        write(&repo, "ok", "ok");
        write(&repo, ".git/config", "c");
        write(&repo, "linked/file", "f");
        symlink(temp.path.join("outside"), repo.join("link")).unwrap();
        symlink(temp.path.join("outside"), worktree.join("linked")).unwrap();
        let outside = temp.path.join("outside").to_string_lossy().into_owned();
        let bad = [
            "../outside", "a/../../outside", &outside, "link", "link/secret", "linked/file", ".", "", ".git",
            ".GIT/config", "{repo}",
        ];
        for bad in bad {
            for setup in [
                Setup { copy: strings(&["ok", bad]), ..Setup::default() },
                Setup { copy: strings(&["ok"]), clone: strings(&[bad]), ..Setup::default() },
            ] {
                assert!(setup.prepare(&repo, &worktree, "t", &|_| {}).is_err(), "{bad:?}");
                assert!(!worktree.join("ok").exists(), "{bad:?}");
            }
        }
        assert_eq!(fs::read_dir(temp.path.join("outside")).unwrap().count(), 1);

        let inner = repo.join("trees/one");
        fs::create_dir_all(&inner).unwrap();
        let setup = Setup { clone: strings(&["trees"]), ..Setup::default() };
        assert!(setup.prepare(&repo, &inner, "t", &|_| {}).is_err());
    }

    #[test]
    fn a_failing_command_stops_with_its_output() {
        let (_temp, repo, worktree) = folders();
        let setup = Setup { run: strings(&["echo broken; exit 1", "touch later"]), ..Setup::default() };
        let error = setup.prepare(&repo, &worktree, "t", &|_| {}).unwrap_err().to_string();
        assert!(error.contains("broken"), "{error}");
        assert!(!worktree.join("later").exists());
    }

    /// GROUNDWORK_MEASURE=<folder> cargo test measure -- --ignored --nocapture
    #[test]
    #[ignore = "a measurement"]
    fn measure() {
        let from = PathBuf::from(std::env::var_os("GROUNDWORK_MEASURE").unwrap());
        let to = Path::new(env!("CARGO_MANIFEST_DIR")).join("measured-clone");
        assert!(!to.exists());
        let started = std::time::Instant::now();
        let result = copy(&from, &to, &[clone_whole]);
        println!("cloned in {:?}: {result:?}", started.elapsed());
        clear(&to).unwrap();
        result.unwrap();
    }
}
