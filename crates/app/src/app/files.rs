//! The files of the ticket's own folder: a tree and a finder on the left, open files on the right.
//!
//! Nothing here reads the disk while drawing. Listing, reading and writing run on the background
//! executor and report back. What a person typed lives in the editors, which are kept per ticket
//! until the ticket is gone, and is never replaced by what an agent wrote.

use super::icons::{self, icon};
use super::look::*;
use super::parts::{Tone, btn, exact, icon_btn};
use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::input::{Editor, EditorState, Input};
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use groundwork_core::{git, lsp};
use super::servers::Below;
use std::collections::{HashMap as Map, HashSet};
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

const ROW: f32 = 26.;
/// Larger files are not opened.
pub const LARGEST: u64 = 2 * 1024 * 1024;
/// How many matches the finder keeps.
const SHOWN: usize = 200;
/// How often open files are compared with the disk.
pub const POLL: Duration = Duration::from_secs(1);
/// How often the list of files is asked of git again while it is on screen.
const LIST_EVERY: Duration = Duration::from_secs(4);

pub const OUTSIDE: &str = "Outside the folder";
pub const DELETED: &str = "Deleted";

/// What this tab holds for one ticket, kept while another tab or ticket is open.
pub struct Files {
    pub root: PathBuf,
    tree: Option<Result<Arc<Tree>, String>>,
    listing: bool,
    pub listed: Option<Instant>,
    /// Folders shown open, by path.
    open_dirs: HashSet<String>,
    /// Nodes of the tree on screen, in order.
    rows: Vec<usize>,
    scroll: UniformListScrollHandle,
    finder: Entity<InputState>,
    /// Files that match what is typed in the finder, best first.
    found: Vec<usize>,
    chosen: usize,
    pub docs: Vec<Doc>,
    pub current: Option<usize>,
    checking: bool,
    /// Errors or callers, under the editor.
    pub below: Option<Below>,
    _events: Vec<Subscription>,
}

/// An open file.
pub struct Doc {
    pub path: String,
    pub body: Body,
    /// Where the caret goes once the file is read.
    pub go: Option<lsp::Position>,
}

pub enum Body {
    Loading,
    /// Shown but not editable, with the reason.
    Not(&'static str),
    Text(Box<Text>),
}

pub struct Text {
    pub editor: Entity<EditorState>,
    /// What the file held when it was last read or written.
    saved: Arc<String>,
    /// The file on disk when it held `saved`.
    stamp: Option<Stamp>,
    /// The file on disk when it was last looked at.
    pub seen: Option<Stamp>,
    pub dirty: bool,
    /// The file changed on disk since it was read. `None` inside: it is gone.
    pub conflict: Option<Option<Arc<String>>>,
    pub problem: Option<String>,
    saving: bool,
    /// What its language server reports, and the report it came from.
    pub problems: Vec<lsp::Diagnostic>,
    pub generation: Option<u64>,
    /// Why the file has no language server.
    pub server: Option<String>,
    _changed: Subscription,
}

/// Enough of a file's metadata to notice that someone wrote it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stamp {
    modified: Option<SystemTime>,
    len: u64,
    ino: u64,
}

impl Stamp {
    fn of(meta: &fs::Metadata) -> Stamp {
        Stamp {
            modified: meta.modified().ok(),
            len: meta.len(),
            ino: meta.ino(),
        }
    }
}

pub struct Tree {
    nodes: Vec<Node>,
    /// The file nodes, with their paths in lower case and where the name starts, for the finder.
    files: Vec<(usize, String, usize)>,
    /// The same for the folder nodes.
    dirs: Vec<(usize, String, usize)>,
    /// Folder nodes by path.
    dir_at: Map<String, usize>,
}

struct Node {
    name: String,
    path: String,
    dir: bool,
    depth: usize,
    changed: bool,
    children: Vec<usize>,
}

impl Tree {
    /// Folders first, then files, each by name.
    pub fn build(listed: Vec<git::Listed>) -> Tree {
        let mut nodes = vec![Node {
            name: String::new(),
            path: String::new(),
            dir: true,
            depth: 0,
            changed: false,
            children: vec![],
        }];
        let mut dirs: Map<String, usize> = Map::new();
        let mut files = Vec::with_capacity(listed.len());
        let mut found_dirs = Vec::new();
        for item in listed {
            let mut parent = 0;
            let mut at = 0;
            let parts: Vec<&str> = item.path.split('/').collect();
            for (i, part) in parts.iter().enumerate() {
                at += part.len();
                let last = i + 1 == parts.len();
                let path = &item.path[..at];
                if last {
                    let ix = nodes.len();
                    nodes.push(Node {
                        name: part.to_string(),
                        path: item.path.clone(),
                        dir: false,
                        depth: i,
                        changed: item.changed,
                        children: vec![],
                    });
                    nodes[parent].children.push(ix);
                    let lower = item.path.to_lowercase();
                    let name_at = lower.rfind('/').map_or(0, |n| n + 1);
                    files.push((ix, lower, name_at));
                } else {
                    let ix = match dirs.get(path) {
                        Some(ix) => *ix,
                        None => {
                            let ix = nodes.len();
                            nodes.push(Node {
                                name: part.to_string(),
                                path: path.to_string(),
                                dir: true,
                                depth: i,
                                changed: false,
                                children: vec![],
                            });
                            nodes[parent].children.push(ix);
                            dirs.insert(path.to_string(), ix);
                            found_dirs.push((ix, path.to_lowercase(), at - part.len()));
                            ix
                        }
                    };
                    if item.changed {
                        nodes[ix].changed = true;
                    }
                    parent = ix;
                }
                at += 1;
            }
        }
        for ix in 0..nodes.len() {
            let mut children = std::mem::take(&mut nodes[ix].children);
            children.sort_by(|a, b| {
                let (a, b) = (&nodes[*a], &nodes[*b]);
                b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            nodes[ix].children = children;
        }
        Tree { nodes, files, dirs: found_dirs, dir_at: dirs }
    }

    /// The nodes on screen when these folders are open.
    fn rows(&self, open: &HashSet<String>) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack: Vec<usize> = self.nodes[0].children.iter().rev().copied().collect();
        while let Some(ix) = stack.pop() {
            out.push(ix);
            let node = &self.nodes[ix];
            if node.dir && open.contains(&node.path) {
                stack.extend(node.children.iter().rev());
            }
        }
        out
    }

    /// Files whose paths hold every part typed, best first.
    pub fn find(&self, query: &str) -> Vec<usize> {
        self.rank(query, &[&self.files])
    }

    /// Files and folders whose paths hold every part typed, best first.
    pub fn find_any(&self, query: &str) -> Vec<usize> {
        self.rank(query, &[&self.files, &self.dirs])
    }

    fn rank(&self, query: &str, lists: &[&Vec<(usize, String, usize)>]) -> Vec<usize> {
        let parts: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if parts.is_empty() {
            return vec![];
        }
        let mut hits: Vec<(i64, usize)> = lists
            .iter()
            .flat_map(|l| l.iter())
            .filter_map(|(ix, lower, name_at)| Some((score(lower, *name_at, &parts)?, *ix)))
            .collect();
        let by = |a: &(i64, usize), b: &(i64, usize)| {
            b.0.cmp(&a.0).then_with(|| self.nodes[a.1].path.cmp(&self.nodes[b.1].path))
        };
        if hits.len() > SHOWN {
            hits.select_nth_unstable_by(SHOWN, by);
            hits.truncate(SHOWN);
        }
        hits.sort_by(by);
        hits.into_iter().map(|(_, ix)| ix).collect()
    }

    /// What a folder holds, folders first. `""` is the top. None if there is no such folder.
    pub fn children(&self, dir: &str) -> Option<&[usize]> {
        let ix = if dir.is_empty() { 0 } else { *self.dir_at.get(dir)? };
        Some(&self.nodes[ix].children)
    }

    pub fn is_dir(&self, node: usize) -> bool {
        self.nodes[node].dir
    }

    pub fn path(&self, node: usize) -> &str {
        &self.nodes[node].path
    }
}

/// How well a path fits the parts typed. A part in the file name counts most, then one at the
/// start of a folder, then one anywhere, then its letters in order. Shorter paths win ties.
fn score(path: &str, name_at: usize, parts: &[String]) -> Option<i64> {
    let name = &path[name_at..];
    let mut total = 0;
    for part in parts {
        total += if name == part {
            500
        } else if name.starts_with(part.as_str()) {
            300
        } else if name.contains(part.as_str()) {
            200
        } else if let Some(at) = path.find(part.as_str()) {
            if at == 0 || path.as_bytes()[at - 1] == b'/' { 120 } else { 80 }
        } else if in_order(path, part) {
            10
        } else {
            return None;
        };
    }
    Some(total * 10_000 - path.len() as i64)
}

fn in_order(text: &str, part: &str) -> bool {
    let mut rest = text.chars();
    part.chars().all(|ch| rest.any(|c| c == ch))
}

/// The real place of a file in the folder, or why there is none. Links may point anywhere
/// inside the folder, never out of it.
pub fn inside(root: &Path, rel: &str) -> Result<PathBuf, &'static str> {
    let plain = !rel.is_empty()
        && Path::new(rel)
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
    if !plain {
        return Err(OUTSIDE);
    }
    let root = root.canonicalize().map_err(|_| DELETED)?;
    let path = root.join(rel);
    match path.canonicalize() {
        Ok(real) if real.starts_with(&root) => Ok(real),
        Ok(_) => Err(OUTSIDE),
        // A link to nothing could be made to point anywhere.
        Err(_) if fs::symlink_metadata(&path).is_ok() => Err(OUTSIDE),
        Err(_) => Err(DELETED),
    }
}

/// Where a file is written: its real place, or a new file in a folder inside.
fn target(root: &Path, rel: &str) -> Result<PathBuf, &'static str> {
    match inside(root, rel) {
        Err(DELETED) => {
            let (dir, name) = rel.rsplit_once('/').map_or((None, rel), |(d, n)| (Some(d), n));
            let dir = match dir {
                Some(d) => inside(root, d)?,
                None => root.canonicalize().map_err(|_| DELETED)?,
            };
            Ok(dir.join(name))
        }
        other => other,
    }
}

pub enum Read {
    Text(String, Stamp),
    Not(&'static str),
}

pub fn stat(root: &Path, rel: &str) -> Option<Stamp> {
    let path = inside(root, rel).ok()?;
    fs::metadata(path).ok().map(|m| Stamp::of(&m))
}

pub fn read(root: &Path, rel: &str) -> Read {
    let path = match inside(root, rel) {
        Ok(p) => p,
        Err(why) => return Read::Not(why),
    };
    let Ok(meta) = fs::metadata(&path) else {
        return Read::Not(DELETED);
    };
    if meta.is_dir() {
        return Read::Not("Folder");
    }
    if meta.len() > LARGEST {
        return Read::Not("Over 2 MB");
    }
    // Taken before reading, so a write in between is noticed the next time.
    let stamp = Stamp::of(&meta);
    let Ok(bytes) = fs::read(&path) else {
        return Read::Not("Unreadable");
    };
    if bytes.len() as u64 > LARGEST {
        return Read::Not("Over 2 MB");
    }
    if bytes[..bytes.len().min(8_000)].contains(&0) {
        return Read::Not("Binary");
    }
    match String::from_utf8(bytes) {
        Ok(text) => Read::Text(text, stamp),
        Err(_) => Read::Not("Not UTF-8"),
    }
}

/// Writes a temporary file next to the real one, with its permissions, then renames it over.
pub fn write(root: &Path, rel: &str, text: &str) -> Result<Stamp, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = target(root, rel).map_err(str::to_string)?;
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(OUTSIDE.into());
    };
    let permissions = fs::metadata(&path).ok().map(|m| m.permissions());
    let temp = dir.join(format!(
        ".{}.groundwork-{}-{}",
        name.to_string_lossy(),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let written = (|| -> std::io::Result<Stamp> {
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
        file.write_all(text.as_bytes())?;
        if let Some(p) = permissions {
            file.set_permissions(p)?;
        }
        file.sync_all()?;
        fs::rename(&temp, &path)?;
        Ok(Stamp::of(&fs::metadata(&path)?))
    })();
    written.map_err(|e| {
        let _ = fs::remove_file(&temp);
        e.to_string()
    })
}

pub enum Saved {
    Done(Stamp),
    /// The disk holds something else than what was read. `None`: the file is gone.
    Changed(Option<String>),
    Failed(String),
}

/// Writes `text` unless the file no longer holds `expected`.
pub fn save(root: &Path, rel: &str, text: &str, expected: Option<&str>) -> Saved {
    if let Some(expected) = expected {
        match read(root, rel) {
            Read::Text(now, _) if now == expected => {}
            Read::Text(now, _) => return Saved::Changed(Some(now)),
            Read::Not(DELETED) => return Saved::Changed(None),
            Read::Not(why) => return Saved::Failed(why.into()),
        }
    }
    match write(root, rel, text) {
        Ok(stamp) => Saved::Done(stamp),
        Err(e) => Saved::Failed(e),
    }
}

/// The kit's name for the colouring of a file.
fn language(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name {
        "Makefile" | "makefile" | "GNUmakefile" => return "make".into(),
        "Gemfile" | "Rakefile" => return "ruby".into(),
        _ => {}
    }
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e).to_lowercase();
    match ext.as_str() {
        "jsx" | "mjs" | "cjs" => "javascript".into(),
        "mts" | "cts" => "typescript".into(),
        "zsh" => "bash".into(),
        "htm" => "html".into(),
        "" => "text".into(),
        _ => ext,
    }
}

impl Files {
    fn new(root: PathBuf, window: &mut Window, cx: &mut Context<Shell>) -> Files {
        let finder = cx.new(|cx| InputState::new(window, cx).placeholder("Find"));
        let on_type = cx.subscribe_in(&finder, window, |this, finder, event: &InputEvent, window, cx| {
            let Some(id) = this.open.clone() else { return };
            match event {
                InputEvent::Change => {
                    let query = finder.read(cx).value().to_string();
                    if let Some(f) = this.files.get_mut(&id) {
                        f.find(&query);
                        cx.notify();
                    }
                }
                InputEvent::PressEnter { .. } => this.open_chosen(window, cx),
                _ => {}
            }
        });
        Files {
            root,
            tree: None,
            listing: false,
            listed: None,
            open_dirs: HashSet::new(),
            rows: vec![],
            scroll: UniformListScrollHandle::new(),
            finder,
            found: vec![],
            chosen: 0,
            docs: vec![],
            current: None,
            checking: false,
            below: None,
            _events: vec![on_type],
        }
    }

    fn arrange(&mut self) {
        self.rows = match &self.tree {
            Some(Ok(tree)) => tree.rows(&self.open_dirs),
            _ => vec![],
        };
    }

    fn find(&mut self, query: &str) {
        self.found = match &self.tree {
            Some(Ok(tree)) => tree.find(query),
            _ => vec![],
        };
        self.chosen = 0;
    }

    fn query(&self, cx: &App) -> String {
        self.finder.read(cx).value().trim().to_string()
    }

    #[cfg(test)]
    pub fn finder_text(&self, cx: &App) -> String {
        self.finder.read(cx).value().to_string()
    }

    /// Whether git sees the file as changed, once listed.
    #[cfg(test)]
    pub fn is_changed(&self, path: &str) -> Option<bool> {
        let Some(Ok(tree)) = &self.tree else { return None };
        tree.nodes.iter().find(|n| n.path == path).map(|n| n.changed)
    }

    fn text(&mut self, path: &str) -> Option<&mut Text> {
        match &mut self.docs.iter_mut().find(|d| d.path == path)?.body {
            Body::Text(t) => Some(t),
            _ => None,
        }
    }
}

impl Shell {
    /// The Files of the open ticket, made the first time it is needed. None without a folder.
    fn files_here(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<TicketId> {
        let t = self.current()?;
        let root = t.place.as_ref()?.path.clone();
        let id = t.id.clone();
        if !self.files.contains_key(&id) {
            let made = Files::new(root, window, cx);
            self.files.insert(id.clone(), made);
        }
        if self.files_poll.is_none() {
            self.files_poll = Some(cx.spawn_in(window, async move |this, cx| {
                loop {
                    cx.background_executor().timer(POLL).await;
                    if this.update_in(cx, |this, window, cx| this.refresh_files(window, cx)).is_err() {
                        return;
                    }
                }
            }));
        }
        Some(id)
    }

    /// Lists the folder again if it is on screen and the list is old, and looks for open files
    /// that changed on disk.
    pub fn refresh_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tab != Tab::Files {
            return;
        }
        let Some(id) = self.files_here(window, cx) else { return };
        let now = cx.background_executor().now();
        let Some(f) = self.files.get_mut(&id) else { return };
        if !f.listing && f.listed.is_none_or(|at| now.saturating_duration_since(at) >= LIST_EVERY) {
            f.listing = true;
            let root = f.root.clone();
            let ticket = id.clone();
            cx.spawn(async move |this, cx| {
                let tree = cx
                    .background_executor()
                    .spawn(async move { git::files(&root).map(|l| Arc::new(Tree::build(l))).map_err(|e| e.to_string()) })
                    .await;
                this.update(cx, |this, cx| {
                    let now = cx.background_executor().now();
                    let Some(f) = this.files.get_mut(&ticket) else { return };
                    let query = f.query(cx);
                    f.listing = false;
                    f.listed = Some(now);
                    f.tree = Some(tree);
                    f.arrange();
                    let chosen = f.chosen;
                    f.find(&query);
                    f.chosen = chosen.min(f.found.len().saturating_sub(1));
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        self.check_docs(&id, window, cx);
        self.take_diagnostics(&id, cx);
    }

    /// Reads again the open files that someone else wrote. An unedited one takes the new text.
    fn check_docs(&mut self, id: &TicketId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.files.get_mut(id) else { return };
        if f.checking {
            return;
        }
        let watched: Vec<(String, Option<Stamp>)> = f
            .docs
            .iter()
            .filter_map(|d| match &d.body {
                Body::Text(t) if !t.saving => Some((d.path.clone(), t.seen)),
                _ => None,
            })
            .collect();
        if watched.is_empty() {
            return;
        }
        f.checking = true;
        let root = f.root.clone();
        let ticket = id.clone();
        cx.spawn_in(window, async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    watched
                        .into_iter()
                        .filter(|(path, seen)| *seen != stat(&root, path) || seen.is_none())
                        .map(|(path, _)| {
                            let read = read(&root, &path);
                            (path, read)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            this.update_in(cx, |this, window, cx| {
                let Some(f) = this.files.get_mut(&ticket) else { return };
                f.checking = false;
                // Files that took what is on disk, for their servers.
                let mut taken = vec![];
                for (path, read) in found {
                    let Some(doc) = f.docs.iter_mut().find(|d| d.path == path) else { continue };
                    let Body::Text(t) = &mut doc.body else { continue };
                    if t.saving {
                        continue;
                    }
                    match read {
                        Read::Text(text, stamp) => {
                            t.seen = Some(stamp);
                            if text == *t.saved {
                                t.stamp = Some(stamp);
                            } else if !t.dirty {
                                t.editor.update(cx, |e, cx| e.set_value(text.clone(), window, cx));
                                taken.push((path.clone(), text.clone()));
                                t.saved = Arc::new(text);
                                t.stamp = Some(stamp);
                                t.conflict = None;
                            }
                        }
                        Read::Not(why) if !t.dirty => doc.body = Body::Not(why),
                        Read::Not(_) => t.seen = None,
                    }
                }
                for (path, text) in taken {
                    this.sync_doc(&ticket, &path, text, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn open_file(&mut self, path: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.files_here(window, cx) else { return };
        let Some(f) = self.files.get_mut(&id) else { return };
        if let Some(at) = f.docs.iter().position(|d| d.path == path) {
            f.current = Some(at);
            if let Body::Text(t) = &f.docs[at].body {
                t.editor.update(cx, |e, cx| e.focus(window, cx));
            }
            cx.notify();
            return;
        }
        f.docs.push(Doc { path: path.clone(), body: Body::Loading, go: None });
        f.current = Some(f.docs.len() - 1);
        let root = f.root.clone();
        // The editor takes the keys once it is there, unless the person went somewhere else meanwhile.
        let asked_from = window.focused(cx);
        cx.spawn_in(window, async move |this, cx| {
            let wanted = path.clone();
            let read = cx.background_executor().spawn(async move { read(&root, &wanted) }).await;
            this.update_in(cx, |this, window, cx| {
                let body = match read {
                    Read::Not(why) => Body::Not(why),
                    Read::Text(text, stamp) => {
                        let lang = language(&path);
                        let value = text.clone();
                        let editor = cx.new(|cx| EditorState::new(window, cx).language(lang).default_value(value));
                        let (ticket, file) = (id.clone(), path.clone());
                        let _changed = cx.subscribe_in(&editor, window, move |this, editor, event: &InputEvent, _, cx| {
                            if !matches!(event, InputEvent::Change) {
                                return;
                            }
                            let now = editor.read(cx).value();
                            if let Some(t) = this.files.get_mut(&ticket).and_then(|f| f.text(&file)) {
                                let dirty = now.as_ref() != t.saved.as_str();
                                if t.dirty && !dirty {
                                    // Back to what was read: take whatever the disk holds now.
                                    t.seen = None;
                                }
                                t.dirty = dirty;
                                cx.notify();
                            }
                            // The server sees what is typed, saved or not.
                            this.sync_doc(&ticket, &file, now.to_string(), cx);
                        });
                        Body::Text(Box::new(Text {
                            editor,
                            saved: Arc::new(text),
                            stamp: Some(stamp),
                            seen: Some(stamp),
                            dirty: false,
                            conflict: None,
                            problem: None,
                            saving: false,
                            problems: vec![],
                            generation: None,
                            server: None,
                            _changed,
                        }))
                    }
                };
                let Some(f) = this.files.get_mut(&id) else { return };
                let Some(at) = f.docs.iter().position(|d| d.path == path) else { return };
                f.docs[at].body = body;
                let editor = match &f.docs[at].body {
                    Body::Text(t) => Some(t.editor.clone()),
                    _ => None,
                };
                let root = f.root.clone();
                let go = f.docs[at].go.take();
                if let Some(editor) = editor {
                    this.attach(&id, root, &path, &editor, cx);
                    if let Some(go) = go {
                        this.open_at(path.clone(), Some(go), window, cx);
                    }
                }
                let Some(f) = this.files.get_mut(&id) else { return };
                if f.current == Some(at)
                    && this.open.as_ref() == Some(&id)
                    && this.tab == Tab::Files
                    && let Body::Text(t) = &f.docs[at].body
                    && window.focused(cx) == asked_from
                {
                    t.editor.update(cx, |e, cx| e.focus(window, cx));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Closes an open file. One with unsaved text asks first.
    fn close_file(&mut self, path: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.open.clone() else { return };
        self.guard(After::Close(id, path), window, cx);
    }

    fn drop_doc(&mut self, id: &TicketId, path: &str, cx: &mut Context<Self>) {
        self.lsp.close(id, path);
        let Some(f) = self.files.get_mut(id) else { return };
        let Some(at) = f.docs.iter().position(|d| d.path == path) else { return };
        f.docs.remove(at);
        f.current = match f.current {
            _ if f.docs.is_empty() => None,
            Some(c) if c > at => Some(c - 1),
            Some(c) => Some(c.min(f.docs.len() - 1)),
            None => None,
        };
        cx.notify();
    }

    /// The unsaved files that `then` would lose, by ticket and path.
    pub fn unsaved(&self, then: &After) -> Vec<(TicketId, String)> {
        let mut out: Vec<(TicketId, String)> = self
            .files
            .iter()
            .filter(|(id, _)| match then {
                After::Merge(t, _) | After::Discard(t) | After::Close(t, _) => *id == t,
                After::CloseWindow | After::Quit => true,
            })
            .flat_map(|(id, f)| {
                f.docs
                    .iter()
                    .filter(|d| matches!(&d.body, Body::Text(t) if t.dirty))
                    .filter(|d| !matches!(then, After::Close(_, path) if *path != d.path))
                    .map(|d| (id.clone(), d.path.clone()))
            })
            .collect();
        out.sort();
        out
    }

    /// Does `then` at once, or first asks about the unsaved files it would lose.
    pub fn guard(&mut self, then: After, window: &mut Window, cx: &mut Context<Self>) {
        if self.unsaved(&then).is_empty() {
            self.go_on(then, window, cx);
        } else {
            self.open_sheet(Sheet::Unsaved(then), window, cx);
        }
    }

    fn go_on(&mut self, then: After, window: &mut Window, cx: &mut Context<Self>) {
        match then {
            After::Merge(id, seen) => self.send(Command::Merge(id, seen)),
            After::Discard(id) => self.send(Command::Discard(id)),
            After::Close(id, path) => self.drop_doc(&id, &path, cx),
            After::CloseWindow => window.remove_window(),
            After::Quit => {
                #[cfg(test)]
                {
                    self.quits += 1;
                }
                cx.quit();
            }
        }
    }

    /// Saves every file the sheet names, then goes on. A file that can't be saved as it is
    /// is shown instead.
    pub fn save_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Sheet::Unsaved(then)) = self.sheet.clone() else { return };
        let tasks: Vec<Task<()>> = self
            .unsaved(&then)
            .into_iter()
            .filter_map(|(id, path)| self.save_doc(&id, &path, false, window, cx))
            .collect();
        cx.spawn_in(window, async move |this, cx| {
            for task in tasks {
                task.await;
            }
            this.update_in(cx, |this, window, cx| {
                if this.sheet != Some(Sheet::Unsaved(then.clone())) {
                    return;
                }
                let left = this.unsaved(&then);
                if left.is_empty() {
                    this.close_sheet(window, cx);
                    return this.go_on(then, window, cx);
                }
                let stuck = left.into_iter().find(|(id, path)| {
                    this.files
                        .get_mut(id)
                        .and_then(|f| f.text(path))
                        .is_some_and(|t| t.conflict.is_some() || t.problem.is_some())
                });
                if let Some((id, path)) = stuck {
                    this.close_sheet(window, cx);
                    if this.open.as_ref() != Some(&id) {
                        this.show(Some(id), window, cx);
                    }
                    this.show_tab(Tab::Files, window, cx);
                    this.open_file(path, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Goes on with what was asked, leaving the unsaved text behind.
    pub fn dont_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Sheet::Unsaved(then)) = self.sheet.clone() else { return };
        for (id, path) in self.unsaved(&then) {
            self.drop_doc(&id, &path, cx);
        }
        self.close_sheet(window, cx);
        self.go_on(then, window, cx);
    }

    /// For the window's close button: false while the sheet asks.
    pub fn may_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.unsaved(&After::CloseWindow).is_empty() {
            return true;
        }
        self.guard(After::CloseWindow, window, cx);
        false
    }

    /// Writes the file on screen. If someone else changed it meanwhile, asks first unless `force`.
    pub fn save_file(&mut self, force: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.covered() || self.tab != Tab::Files {
            return;
        }
        let Some(id) = self.open.clone() else { return };
        let Some(path) = self.files.get(&id).and_then(|f| Some(f.docs.get(f.current?)?.path.clone())) else {
            return;
        };
        if let Some(task) = self.save_doc(&id, &path, force, window, cx) {
            task.detach();
        }
    }

    /// Writes one open file. None when there is nothing to write.
    fn save_doc(
        &mut self,
        id: &TicketId,
        path: &str,
        force: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Task<()>> {
        let f = self.files.get_mut(id)?;
        let root = f.root.clone();
        let t = f.text(path)?;
        if t.saving || !(t.dirty || force) {
            return None;
        }
        t.saving = true;
        t.problem = None;
        let text = t.editor.read(cx).value().to_string();
        let expected = (!force).then(|| t.saved.clone());
        let written = text.clone();
        let (id, path) = (id.clone(), path.to_string());
        let file = path.clone();
        Some(cx.spawn_in(window, async move |this, cx| {
            let saved = cx
                .background_executor()
                .spawn(async move { save(&root, &file, &written, expected.as_deref().map(String::as_str)) })
                .await;
            this.update_in(cx, |this, _, cx| {
                let Some(f) = this.files.get_mut(&id) else { return };
                let Some(t) = f.text(&path) else { return };
                t.saving = false;
                match saved {
                    Saved::Done(stamp) => {
                        t.dirty = t.editor.read(cx).value().as_ref() != text.as_str();
                        t.saved = Arc::new(text);
                        t.stamp = Some(stamp);
                        t.seen = Some(stamp);
                        t.conflict = None;
                        // The changed marks follow.
                        f.listed = None;
                        this.send(Command::Saved(id.clone()));
                    }
                    Saved::Changed(now) => t.conflict = Some(now.map(Arc::new)),
                    Saved::Failed(why) => t.problem = Some(why),
                }
                cx.notify();
            })
            .ok();
        }))
    }

    /// Takes what the disk holds and drops what was typed.
    fn reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.open.as_ref().and_then(|id| self.files.get_mut(id)) else { return };
        let Some(doc) = f.current.and_then(|c| f.docs.get_mut(c)) else { return };
        let Body::Text(t) = &mut doc.body else { return };
        match t.conflict.take() {
            Some(Some(now)) => {
                t.editor.update(cx, |e, cx| e.set_value(now.as_str().to_string(), window, cx));
                t.saved = now;
                t.dirty = false;
                t.seen = None;
            }
            Some(None) => doc.body = Body::Not(DELETED),
            None => {}
        }
        cx.notify();
    }

    pub fn find_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.covered() || self.open.is_none() {
            return;
        }
        self.show_tab(Tab::Files, window, cx);
        if let Some(id) = self.files_here(window, cx)
            && let Some(f) = self.files.get(&id)
        {
            f.finder.update(cx, |s, cx| s.focus(window, cx));
        }
    }

    fn choose(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(f) = self.open.as_ref().and_then(|id| self.files.get_mut(id)) else { return };
        if f.found.is_empty() {
            return;
        }
        f.chosen = f.chosen.saturating_add_signed(by).min(f.found.len() - 1);
        f.scroll.scroll_to_item(f.chosen, ScrollStrategy::Center);
        cx.notify();
    }

    fn open_chosen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.open.as_ref().and_then(|id| self.files.get(id)) else { return };
        let (Some(Ok(tree)), Some(node)) = (&f.tree, f.found.get(f.chosen)) else { return };
        let path = tree.path(*node).to_string();
        let finder = f.finder.clone();
        finder.update(cx, |s, cx| s.set_value("", window, cx));
        if let Some(f) = self.open.as_ref().and_then(|id| self.files.get_mut(id)) {
            f.found.clear();
            f.chosen = 0;
        }
        self.open_file(path, window, cx);
    }

    fn toggle_dir(&mut self, path: String, cx: &mut Context<Self>) {
        let Some(f) = self.open.as_ref().and_then(|id| self.files.get_mut(id)) else { return };
        if !f.open_dirs.remove(&path) {
            f.open_dirs.insert(path);
        }
        f.arrange();
        cx.notify();
    }

    pub(super) fn files_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let empty = |id: &'static str, text: &'static str| {
            div()
                .id(id)
                .role(Role::Note)
                .test_support()
                .aria_label(text)
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(c(DIM))
                .child(text)
                .into_any_element()
        };
        let Some(id) = self.files_here(window, cx) else {
            return empty("no-files", "No files yet");
        };
        if self.files.get(&id).is_some_and(|f| f.tree.is_none() && !f.listing) {
            self.refresh_files(window, cx);
        }
        h_resizable("files-panes")
            .child(
                resizable_panel()
                    .size(px(272.))
                    .size_range(px(180.)..px(480.))
                    .fixed()
                    .child(self.file_list(&id, cx)),
            )
            .child(resizable_panel().child(self.doc_pane(&id, cx)))
            .into_any_element()
    }

    fn file_list(&self, id: &TicketId, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(f) = self.files.get(id) else { return div() };
        let finding = !f.query(cx).is_empty();
        let count = if finding { f.found.len() } else { f.rows.len() };
        let body = match &f.tree {
            Some(Err(problem)) => div().p(px(12.)).text_color(c(DIM)).child(exact(problem)).into_any_element(),
            _ => div()
                .id("file-tree")
                .flex_1()
                .min_h_0()
                .relative()
                .child(
                    uniform_list(
                        if finding { "found" } else { "nodes" },
                        count,
                        cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                            range.map(|ix| this.file_row(ix, finding, cx)).collect::<Vec<_>>()
                        }),
                    )
                    .track_scroll(&f.scroll)
                    .size_full()
                    .px(px(8.))
                    .pb(px(8.)),
                )
                .child(Scrollbar::vertical(&f.scroll))
                .into_any_element(),
        };
        div().size_full().bg(c(PANEL)).border_r_1().border_color(c(0x00000077)).child(
            v_flex()
                .size_full()
                .child(
                    div()
                        .key_context("Finder")
                        .p(px(10.))
                        .on_action(cx.listener(|this, _: &ChooseUp, _, cx| this.choose(-1, cx)))
                        .on_action(cx.listener(|this, _: &ChooseDown, _, cx| this.choose(1, cx)))
                        .child(Input::new(&f.finder).id("find-file").aria_label("Find a file")),
                )
                .child(body),
        )
    }

    fn file_row(&self, ix: usize, finding: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.open.as_ref().and_then(|id| self.files.get(id)) else {
            return div().into_any_element();
        };
        let Some(Ok(tree)) = &f.tree else { return div().into_any_element() };
        let node = if finding { f.found.get(ix) } else { f.rows.get(ix) };
        let Some(node) = node.map(|n| &tree.nodes[*n]) else {
            return div().into_any_element();
        };
        let path = node.path.clone();
        let current = f.current.and_then(|c| f.docs.get(c)).is_some_and(|d| d.path == node.path);
        let on = if finding { ix == f.chosen } else { current };
        let open = node.dir && f.open_dirs.contains(&node.path);
        let mark = div()
            .flex_none()
            .size(px(6.))
            .rounded_full()
            .when(node.changed, |d| d.bg(c(if node.dir { 0xeebd5a80 } else { YELLOW })));
        let row = gpui_kit::base::Button::new(SharedString::from(format!(
            "{}-{}",
            if finding { "found" } else { "node" },
            node.path
        )))
        .accessibility_label(node.path.clone())
        .aria_selected(on)
        .flex()
        .w_full()
        .h(px(ROW))
        .items_center()
        .gap(px(6.))
        .px(px(6.))
        .rounded(px(6.))
        .hover(move |s| if on { s } else { s.bg(c(0xffffff0d)) })
        .when(on, |b| b.bg(c(0x5e9eff38)))
        .text_size(px(13.5))
        // The kit's button sets a line height of 1, which cuts off descenders.
        .line_height(px(18.));
        let row = if finding {
            let dir = node.path.rsplit_once('/').map_or("", |(d, _)| d);
            row.child(div().flex_none().child(exact(&node.name)))
                .child(div().flex_1().min_w_0().truncate().text_color(c(DIM)).child(exact(dir)))
                .child(mark)
        } else {
            row.child(div().flex_none().w(px(node.depth as f32 * 14.)))
                .child(
                    div()
                        .flex_none()
                        .w(px(14.))
                        .text_color(c(DIM))
                        .when(node.dir, |d| d.child(icon(if open { icons::DOWN } else { icons::RIGHT }, 12.))),
                )
                .child(div().flex_1().min_w_0().truncate().child(exact(&node.name)))
                .child(mark)
        };
        let dir = node.dir;
        row.on_click(cx.listener(move |this, _, window, cx| {
            if dir {
                this.toggle_dir(path.clone(), cx);
            } else {
                this.open_file(path.clone(), window, cx);
            }
        }))
        .into_any_element()
    }

    fn doc_pane(&self, id: &TicketId, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.files.get(id) else { return div().into_any_element() };
        let tabs = f.docs.iter().enumerate().map(|(at, doc)| {
            let on = f.current == Some(at);
            let dirty = matches!(&doc.body, Body::Text(t) if t.dirty);
            let name = doc.path.rsplit('/').next().unwrap_or(&doc.path).to_string();
            h_flex()
                .group(SharedString::from(format!("tab-{}", doc.path)))
                .flex_none()
                .h(px(30.))
                .pl(px(10.))
                .pr(px(4.))
                .gap(px(4.))
                .rounded(px(7.))
                .when(on, |d| d.bg(c(0xffffff1a)))
                .child(
                    gpui_kit::base::Button::new(SharedString::from(format!("doc-{}", doc.path)))
                        .accessibility_label(doc.path.clone())
                        .aria_description(if dirty { "Unsaved" } else { "" })
                        .aria_selected(on)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(13.))
                        .text_color(c(if on { INK } else { SOFT }))
                        .child(exact(&name))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Some(f) = this.open.as_ref().and_then(|id| this.files.get_mut(id)) {
                                f.current = Some(at);
                                if let Some(Doc { body: Body::Text(t), .. }) = f.docs.get(at) {
                                    t.editor.update(cx, |e, cx| e.focus(window, cx));
                                }
                                cx.notify();
                            }
                        })),
                )
                .child({
                    let group = SharedString::from(format!("tab-{}", doc.path));
                    let path = doc.path.clone();
                    div()
                        .relative()
                        .size(px(22.))
                        .child(
                            icon_btn(SharedString::from(format!("close-{}", doc.path)), icons::CROSS, "Close", cx)
                                .w(px(22.))
                                .h(px(22.))
                                .when(dirty, |b| b.opacity(0.).group_hover(group.clone(), |s| s.opacity(1.)))
                                .on_click(cx.listener(move |this, _, window, cx| this.close_file(path.clone(), window, cx))),
                        )
                        .when(dirty, |d| {
                            d.child(
                                div()
                                    .id(SharedString::from(format!("unsaved-{}", doc.path)))
                                    .role(Role::Status)
                                    .test_support()
                                    .aria_label("Unsaved")
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .group_hover(group.clone(), |s| s.opacity(0.))
                                    .child(div().size(px(7.)).rounded_full().bg(c(INK))),
                            )
                        })
                })
        }).collect::<Vec<_>>();
        let marks = self.problem_marks(id, cx);
        let below = self.below_panel(id, cx);
        let note = |why: &'static str| {
            div()
                .id("doc-note")
                .role(Role::Note)
                .test_support()
                .aria_label(why)
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(c(DIM))
                .child(why)
                .into_any_element()
        };
        let body = match f.current.and_then(|c| f.docs.get(c)).map(|d| &d.body) {
            None => div().size_full().into_any_element(),
            Some(Body::Loading) => div().size_full().into_any_element(),
            Some(Body::Not(why)) => note(why),
            Some(Body::Text(t)) => v_flex()
                .size_full()
                .children(self.conflict_bar(t, cx))
                .child(
                    div().flex_1().min_h_0().child(
                        Editor::new(&t.editor)
                            .appearance(false)
                            .bordered(false)
                            .aria_label("Editor")
                            .accessibility_id("editor")
                            .size_full(),
                    ),
                )
                .children(below)
                .into_any_element(),
        };
        v_flex()
            .size_full()
            .when(!f.docs.is_empty(), |d| {
                d.child(
                    h_flex()
                        .id("docs")
                        .flex_none()
                        .gap(px(2.))
                        .px(px(8.))
                        .py(px(5.))
                        .bg(c(BAR))
                        .border_b_1()
                        .border_color(c(0x00000077))
                        .overflow_x_scroll()
                        .children(tabs)
                        .child(div().flex_1())
                        .children(marks),
                )
            })
            .child(div().flex_1().min_h_0().child(body))
            .into_any_element()
    }

    fn conflict_bar(&self, t: &Text, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let label = match (&t.conflict, &t.problem) {
            (Some(Some(_)), _) => "Changed on disk".to_string(),
            (Some(None), _) => DELETED.to_string(),
            (None, Some(problem)) => problem.clone(),
            (None, None) => return None,
        };
        Some(
            h_flex()
                .id("conflict")
                .role(Role::Status)
                .test_support()
                .aria_label(label.clone())
                .flex_none()
                .gap(px(8.))
                .px(px(14.))
                .py(px(8.))
                .bg(c(0xeebd5a1f))
                .border_b_1()
                .border_color(c(0x00000077))
                .child(icon(icons::WARN, 16.).text_color(c(YELLOW)))
                .child(div().flex_1().text_color(c(YELLOW)).child(exact(&label)))
                .when(t.conflict.is_some(), |d| {
                    d.child(
                        btn("reload", "Reload", Tone::Plain, cx)
                            .on_click(cx.listener(|this, _, window, cx| this.reload(window, cx))),
                    )
                    .child(
                        btn("keep-mine", "Keep mine", Tone::Primary, cx)
                            .on_click(cx.listener(|this, _, window, cx| this.save_file(true, window, cx))),
                    )
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(paths: &[&str]) -> Vec<git::Listed> {
        paths.iter().map(|p| git::Listed { path: p.to_string(), changed: p.contains("new") }).collect()
    }

    #[core::prelude::v1::test]
    fn the_tree_puts_folders_first_and_marks_changes_upward() {
        let tree = Tree::build(listed(&["b.txt", "a/new.rs", "a/z/old.rs", "C.md"]));
        let names = |rows: Vec<usize>| rows.into_iter().map(|n| tree.nodes[n].path.clone()).collect::<Vec<_>>();
        assert_eq!(names(tree.rows(&HashSet::new())), ["a", "b.txt", "C.md"]);
        let open = HashSet::from(["a".to_string()]);
        assert_eq!(names(tree.rows(&open)), ["a", "a/z", "a/new.rs", "b.txt", "C.md"]);
        assert!(tree.nodes[tree.rows(&open)[0]].changed);
        assert!(!tree.nodes[tree.rows(&open)[1]].changed);
    }

    #[core::prelude::v1::test]
    fn the_finder_puts_the_name_first_and_stays_quick() {
        let mut paths: Vec<String> = (0..50_000).map(|i| format!("src/module{}/part{i}/file{i}.rs", i % 300)).collect();
        paths.push("crates/app/src/app/files.rs".into());
        paths.push("crates/app/src/app/profiles.rs".into());
        paths.sort();
        let tree = Tree::build(paths.iter().map(|p| git::Listed { path: p.clone(), changed: false }).collect());
        let started = std::time::Instant::now();
        let found = tree.find("app files");
        let took = started.elapsed();
        assert_eq!(tree.path(found[0]), "crates/app/src/app/files.rs");
        assert_eq!(tree.find("FILES.rs").first().map(|n| tree.path(*n)), Some("crates/app/src/app/files.rs"));
        assert!(tree.find("zzz").is_empty());
        let started = std::time::Instant::now();
        let many = tree.find("f");
        let wide = started.elapsed();
        assert_eq!(many.len(), SHOWN);
        println!("{took:?} and {wide:?} to find among 50,000");
        assert!(took < Duration::from_millis(500) && wide < Duration::from_millis(500), "{took:?} {wide:?}");

        // Folders rank by the same rules, and only where they are asked for.
        assert!(found.iter().all(|n| !tree.is_dir(*n)));
        let started = std::time::Instant::now();
        let any = tree.find_any("app");
        let folders = started.elapsed();
        let paths: Vec<&str> = any.iter().take(3).map(|n| tree.path(*n)).collect();
        assert_eq!(paths, ["crates/app", "crates/app/src/app", "crates/app/src"]);
        assert!(tree.is_dir(any[0]));
        let started = std::time::Instant::now();
        let many = tree.find_any("f");
        let wide = started.elapsed();
        assert_eq!(many.len(), SHOWN);
        println!("{folders:?} and {wide:?} to find among 50,000 files and their folders");
        assert!(folders < Duration::from_millis(500) && wide < Duration::from_millis(500), "{folders:?} {wide:?}");
        assert_eq!(tree.children("crates/app/src").map(|c| c.len()), Some(1));
        assert!(tree.children("nowhere").is_none());
    }

    #[core::prelude::v1::test]
    fn what_cannot_be_edited_says_why() {
        let dir = std::env::temp_dir().join(format!("gw-read-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("bin"), b"a\0b").unwrap();
        fs::write(dir.join("latin"), b"caf\xe9").unwrap();
        fs::write(dir.join("big"), vec![b'a'; LARGEST as usize + 1]).unwrap();
        fs::write(dir.join("ok"), "fine").unwrap();
        let why = |rel: &str| match read(&dir, rel) {
            Read::Not(why) => why,
            Read::Text(..) => "text",
        };
        assert_eq!(
            ["bin", "latin", "big", "ok", "gone", "../x", "/etc/hosts"].map(why),
            ["Binary", "Not UTF-8", "Over 2 MB", "text", DELETED, OUTSIDE, OUTSIDE]
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
