//! Language servers for the ticket on screen: errors, hover, definition, callers and rename.
//!
//! Plain LSP over a server's stdin and stdout, one server per language, started in the ticket's
//! own folder the first time a file of that language is shown. Only one ticket has servers at a
//! time, because one rust-analyzer alone can take 2 GB: showing another ticket, or a few idle
//! minutes, stops them all. Positions are LSP's: lines from 0, columns in UTF-16 units.
//!
//! A server is found in the folder first (`node_modules/.bin`, `bin/`, the rustup toolchain the
//! folder asks for), then on PATH. A missing one is reported by name, never silently skipped.

pub mod fake;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

/// How long a ticket's servers run with nothing asked of them.
pub const IDLE: Duration = Duration::from_secs(5 * 60);
/// How long a question to a server may take. rust-analyzer answers slowly while it indexes.
const ASK: Duration = Duration::from_secs(20);
/// How long a server may take to start answering at all.
const INITIALIZE: Duration = Duration::from_secs(120);

unsafe extern "C" {
    safe fn kill(pid: i32, signal: i32) -> i32;
}
const SIGKILL: i32 = 9;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---- Languages and their servers ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language {
    Rust,
    TypeScript,
    Ruby,
    Css,
}

impl Language {
    pub const ALL: [Language; 4] = [Language::Rust, Language::TypeScript, Language::Ruby, Language::Css];

    /// The language whose server reads this file, by its name.
    pub fn of(path: &str) -> Option<Language> {
        let name = path.rsplit('/').next().unwrap_or(path);
        if matches!(name, "Gemfile" | "Rakefile") {
            return Some(Language::Ruby);
        }
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match ext.as_str() {
            "rs" => Language::Rust,
            "ts" | "tsx" | "js" | "jsx" | "mts" | "cts" | "mjs" | "cjs" => Language::TypeScript,
            "rb" | "rake" | "gemspec" | "ru" => Language::Ruby,
            "css" | "scss" | "less" => Language::Css,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Language::Rust => "Rust",
            Language::TypeScript => "TypeScript",
            Language::Ruby => "Ruby",
            Language::Css => "CSS",
        }
    }

    /// The server's program.
    pub fn program(self) -> &'static str {
        match self {
            Language::Rust => "rust-analyzer",
            Language::TypeScript => "typescript-language-server",
            Language::Ruby => "ruby-lsp",
            Language::Css => "vscode-css-language-server",
        }
    }

    fn args(self) -> Vec<String> {
        match self {
            Language::TypeScript | Language::Css => vec!["--stdio".into()],
            Language::Rust | Language::Ruby => vec![],
        }
    }

    /// Where in a folder the server may be, before PATH.
    fn local(self) -> &'static [&'static str] {
        match self {
            Language::TypeScript | Language::Css => &["node_modules/.bin", "bin"],
            Language::Rust | Language::Ruby => &["bin"],
        }
    }
}

/// LSP's name for the language of a file.
fn language_id(path: &str) -> &'static str {
    let ext = path.rsplit_once('.').map_or("", |(_, e)| e).to_ascii_lowercase();
    match ext.as_str() {
        "rs" => "rust",
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "typescriptreact",
        "js" | "mjs" | "cjs" => "javascript",
        "jsx" => "javascriptreact",
        "css" => "css",
        "scss" => "scss",
        "less" => "less",
        _ => "ruby",
    }
}

/// How to start a server.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub language: Language,
    pub program: PathBuf,
    pub args: Vec<String>,
    /// LSP's `initializationOptions`.
    pub options: Value,
}

/// Where servers are looked for outside the folder.
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// PATH.
    pub path: Option<OsString>,
    /// RUSTUP_HOME, for the toolchain a folder asks for.
    pub rustup: Option<PathBuf>,
}

impl Places {
    pub fn from_env() -> Places {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        Places {
            path: std::env::var_os("PATH"),
            rustup: std::env::var_os("RUSTUP_HOME").map(PathBuf::from).or_else(|| home.map(|h| h.join(".rustup"))),
        }
    }
}

fn runnable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// The toolchain a folder asks for, from `rust-toolchain.toml` or `rust-toolchain`, else
/// rustup's default.
fn channel(root: &Path, rustup: &Path) -> Option<String> {
    let value = |text: &str, key: &str| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim() == key).then(|| v.trim().trim_matches('"').to_string())
        })
    };
    if let Ok(text) = fs::read_to_string(root.join("rust-toolchain.toml")) {
        return value(&text, "channel");
    }
    if let Ok(text) = fs::read_to_string(root.join("rust-toolchain")) {
        let first = text.lines().next().unwrap_or("").trim();
        return if first.starts_with('[') || first.is_empty() { value(&text, "channel") } else { Some(first.to_string()) };
    }
    value(&fs::read_to_string(rustup.join("settings.toml")).ok()?, "default_toolchain")
}

fn in_toolchain(root: &Path, rustup: &Path) -> Option<PathBuf> {
    let channel = channel(root, rustup)?;
    let dir = rustup.join("toolchains");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| *n == channel || n.starts_with(&format!("{channel}-")))
        .collect();
    names.sort();
    names.into_iter().map(|n| dir.join(n).join("bin/rust-analyzer")).find(|p| runnable(p))
}

/// The server for a language in this folder, or None when there is none to run.
pub fn find(language: Language, root: &Path, places: &Places) -> Option<Spec> {
    let program = language.program();
    let local = language.local().iter().map(|d| root.join(d).join(program)).find(|p| runnable(p));
    let toolchain = || match (language, &places.rustup) {
        (Language::Rust, Some(rustup)) => in_toolchain(root, rustup),
        _ => None,
    };
    let on_path = || {
        std::env::split_paths(places.path.as_deref()?)
            .filter(|d| d.is_absolute())
            .map(|d| d.join(program))
            .find(|p| runnable(p))
    };
    let program = local.or_else(toolchain).or_else(on_path)?;
    let mut options = json!({});
    if language == Language::TypeScript {
        // The repo's own compiler, not whichever one the server brought.
        let tsserver = root.join("node_modules/typescript/lib/tsserver.js");
        if tsserver.is_file() {
            options = json!({ "tsserver": { "path": tsserver } });
        }
    }
    Some(Spec { language, program, args: language.args(), options })
}

// ---- What servers say ----

/// A place in a file. `character` counts UTF-16 units, as LSP does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Info,
    Hint,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub range: Range,
    pub severity: Severity,
    pub message: String,
    pub source: Option<String>,
}

/// A place a server pointed to. `path` is relative to the folder when `inside`, else absolute.
#[derive(Clone, Debug, PartialEq)]
pub struct Location {
    pub path: String,
    pub inside: bool,
    pub range: Range,
}

/// A place that uses a name.
#[derive(Clone, Debug, PartialEq)]
pub struct Caller {
    /// The function the use is in. Empty when the server only listed references.
    pub name: String,
    pub at: Location,
    /// The line of the use, trimmed.
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Callers {
    pub of: String,
    pub items: Vec<Caller>,
    /// The server has no call hierarchy, so these are all references: incomplete as callers.
    pub references: bool,
}

/// What a server wants changed for a rename. Nothing is written until [`Lsp::apply`].
#[derive(Clone, Debug, PartialEq)]
pub struct Rename {
    pub root: PathBuf,
    pub to: String,
    pub files: Vec<FileEdit>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileEdit {
    /// Relative to the folder.
    pub path: String,
    pub edits: Vec<TextEdit>,
    /// The text the edits were made against, and the text after them.
    pub before: String,
    pub after: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextEdit {
    pub range: Range,
    pub text: String,
}

impl Rename {
    pub fn changes(&self) -> usize {
        self.files.iter().map(|f| f.edits.len()).sum()
    }
}

/// Why a language has no server here.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// The repo is not trusted yet. A server runs code of the repo: its own program from the
    /// folder, or rust-analyzer running build scripts and proc macros.
    Untrusted,
    /// Not found in the folder or on PATH. Holds the program's name.
    Missing(&'static str),
    /// It started and ended, with the end of what it wrote.
    Stopped(&'static str, String),
}

impl Problem {
    /// For the interface: a label.
    pub fn label(&self) -> String {
        match self {
            Problem::Untrusted => "Not trusted".to_string(),
            Problem::Missing(program) => format!("No {program}"),
            Problem::Stopped(program, why) if why.is_empty() => format!("{program} stopped"),
            Problem::Stopped(program, why) => format!("{program} stopped: {why}"),
        }
    }
}

// ---- Columns ----

/// The UTF-16 column of a column counted in characters.
pub fn utf16_of(line: &str, chars: usize) -> u32 {
    line.chars().take(chars).map(|c| c.len_utf16() as u32).sum()
}

/// The column in characters of a UTF-16 column. Past the end is the end.
pub fn chars_of(line: &str, utf16: u32) -> usize {
    let mut units = 0;
    for (n, c) in line.chars().enumerate() {
        if units >= utf16 {
            return n;
        }
        units += c.len_utf16() as u32;
    }
    line.chars().count()
}

/// The byte offset of a position in a text. Past the end of a line is its end.
pub fn offset_of(text: &str, at: Position) -> usize {
    let mut start = 0;
    for _ in 0..at.line {
        match text[start..].find('\n') {
            Some(n) => start += n + 1,
            None => return text.len(),
        }
    }
    let line = text[start..].split('\n').next().unwrap_or("");
    let line = line.strip_suffix('\r').unwrap_or(line);
    let mut units = 0;
    for (i, c) in line.char_indices() {
        if units >= at.character {
            return start + i;
        }
        units += c.len_utf16() as u32;
    }
    start + line.len()
}

/// The text with the edits made. Edits may come in any order but may not overlap.
pub fn edited(text: &str, edits: &[TextEdit]) -> Result<String> {
    let mut spans: Vec<(usize, usize, &str)> = edits
        .iter()
        .map(|e| (offset_of(text, e.range.start), offset_of(text, e.range.end), e.text.as_str()))
        .collect();
    spans.sort_by_key(|s| (s.0, s.1));
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (start, end, new) in spans {
        if start < at || end < start {
            bail!("Edits overlap");
        }
        out.push_str(&text[at..start]);
        out.push_str(new);
        at = end;
    }
    out.push_str(&text[at..]);
    Ok(out)
}

// ---- URIs ----

pub fn uri_of(path: &Path) -> String {
    let mut out = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn path_of(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let b = rest.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Some(n) = rest.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(n);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    Some(PathBuf::from(String::from_utf8(out).ok()?))
}

/// A path relative to the folder, if it is inside it, links followed.
fn relative(root: &Path, path: &Path) -> Option<String> {
    let real = path.canonicalize().ok();
    let inside = |p: &Path| p.strip_prefix(root).ok().map(|r| r.to_string_lossy().into_owned());
    match real {
        Some(real) => inside(&real),
        // Gone, or not written yet: judge by its folder.
        None => {
            let dir = path.parent()?.canonicalize().ok()?;
            let rel = inside(&dir)?;
            let name = path.file_name()?.to_string_lossy();
            Some(if rel.is_empty() { name.into_owned() } else { format!("{rel}/{name}") })
        }
    }
    .filter(|r| !r.is_empty())
}

// ---- The manager ----

/// Stands in for starting a program: given a language and a folder, the two ends of a server.
pub type Serve = Arc<dyn Fn(Language, &Path) -> Option<(Box<dyn Read + Send>, Box<dyn Write + Send>)> + Send + Sync>;

#[derive(Clone)]
pub struct Config {
    pub places: Places,
    pub idle: Duration,
    /// Added to each server's environment.
    pub env: Vec<(String, String)>,
    /// For tests: servers that run in this process instead of programs.
    pub serve: Option<Serve>,
}

impl Default for Config {
    fn default() -> Config {
        Config { places: Places::from_env(), idle: IDLE, env: vec![], serve: None }
    }
}

/// One file of a ticket, as the interface has it now.
#[derive(Clone, Copy, Debug)]
pub struct File<'a> {
    pub ticket: &'a str,
    /// The ticket's folder.
    pub root: &'a Path,
    /// Relative to the folder.
    pub path: &'a str,
    pub text: &'a str,
}

pub struct Lsp {
    config: Config,
    inner: Mutex<Inner>,
    /// Goes up whenever any server's errors change.
    generation: Arc<AtomicU64>,
    /// The person trusts the repo. Until then no server starts.
    trusted: AtomicBool,
}

#[derive(Default)]
struct Inner {
    /// The ticket that has servers, and its folder as the servers know it.
    ticket: Option<(String, PathBuf)>,
    servers: BTreeMap<Language, Slot>,
    used: Option<Instant>,
}

enum Slot {
    Up(Arc<Server>),
    Missing,
}

impl Lsp {
    pub fn start(config: Config) -> Arc<Lsp> {
        let lsp = Arc::new(Lsp { config, inner: Mutex::new(Inner::default()), generation: Arc::new(AtomicU64::new(0)), trusted: AtomicBool::new(false) });
        let weak = Arc::downgrade(&lsp);
        let every = (lsp.config.idle / 4).clamp(Duration::from_millis(20), Duration::from_secs(5));
        thread::spawn(move || watch(weak, every));
        lsp
    }

    /// Whether the person trusts the repo. Not trusting it stops every server.
    pub fn trust(&self, trusted: bool) {
        let mut inner = lock(&self.inner);
        self.trusted.store(trusted, Ordering::Relaxed);
        if !trusted {
            stop_all(&mut inner);
        }
    }

    /// Stops every server unless it belongs to this ticket.
    pub fn only(&self, ticket: Option<&str>) {
        let mut inner = lock(&self.inner);
        if inner.ticket.as_ref().is_some_and(|(t, _)| Some(t.as_str()) != ticket) {
            stop_all(&mut inner);
            inner.ticket = None;
        }
    }

    pub fn stop_all(&self) {
        stop_all(&mut lock(&self.inner));
    }

    /// The ticket that has servers now, and the languages running for it.
    pub fn running(&self) -> (Option<String>, Vec<Language>) {
        let inner = lock(&self.inner);
        let up = inner
            .servers
            .iter()
            .filter(|(_, s)| matches!(s, Slot::Up(s) if s.problem().is_none()))
            .map(|(l, _)| *l)
            .collect();
        (inner.ticket.as_ref().map(|t| t.0.clone()), up)
    }

    /// The server for a file, started if need be. None when the file's language has none.
    fn server(&self, file: &File) -> Option<Arc<Server>> {
        let language = Language::of(file.path)?;
        let mut inner = lock(&self.inner);
        if !self.trusted.load(Ordering::Relaxed) {
            return None;
        }
        if inner.ticket.as_ref().is_none_or(|(t, _)| t != file.ticket) {
            stop_all(&mut inner);
            let root = file.root.canonicalize().unwrap_or_else(|_| file.root.to_path_buf());
            inner.ticket = Some((file.ticket.to_string(), root));
        }
        inner.used = Some(Instant::now());
        let root = inner.ticket.as_ref()?.1.clone();
        if let Some(Slot::Up(s)) = inner.servers.get(&language)
            && s.problem().is_some()
            && s.started.elapsed() > Duration::from_secs(10)
        {
            // Ended a while ago: try once more, in case it was fixed.
            inner.servers.remove(&language);
        }
        let slot = inner.servers.entry(language).or_insert_with(|| match self.launch(language, &root) {
            Some(s) => Slot::Up(s),
            None => Slot::Missing,
        });
        match slot {
            Slot::Up(s) => Some(s.clone()),
            Slot::Missing => None,
        }
    }

    fn launch(&self, language: Language, root: &Path) -> Option<Arc<Server>> {
        if let Some(serve) = &self.config.serve {
            let (reader, writer) = serve(language, root)?;
            return Some(Server::start(language, root, json!({}), reader, writer, None, self.generation.clone()));
        }
        let spec = find(language, root, &self.config.places)?;
        let mut child = match Command::new(&spec.program)
            .args(&spec.args)
            .current_dir(root)
            .envs(self.config.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                let server = Server::dead(language, root, e.to_string(), self.generation.clone());
                return Some(server);
            }
        };
        let (Some(stdin), Some(stdout), stderr) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
            let _ = child.kill();
            return None;
        };
        let server = Server::start(language, root, spec.options, Box::new(stdout), Box::new(stdin), Some(child), self.generation.clone());
        if let Some(mut stderr) = stderr {
            let kept = server.stderr.clone();
            let open = server.stderr_open.clone();
            thread::spawn(move || {
                let mut chunk = [0; 4096];
                while let Ok(n) = stderr.read(&mut chunk) {
                    if n == 0 {
                        break;
                    }
                    let mut k = lock(&kept);
                    k.extend_from_slice(&chunk[..n]);
                    if k.len() > 16_384 {
                        let extra = k.len() - 8_192;
                        k.drain(..extra);
                    }
                }
                open.store(false, Ordering::Relaxed);
            });
        }
        Some(server)
    }

    /// Tells the file's server what the file holds now. Starts the server if need be.
    pub fn sync(&self, file: &File) {
        if let Some(s) = self.server(file) {
            s.sync(file.path, file.text);
        }
    }

    /// The file is no longer open.
    pub fn close(&self, ticket: &str, path: &str) {
        let inner = lock(&self.inner);
        if inner.ticket.as_ref().is_none_or(|(t, _)| t != ticket) {
            return;
        }
        if let Some(Slot::Up(s)) = Language::of(path).and_then(|l| inner.servers.get(&l)) {
            s.close(path);
        }
    }

    /// Goes up whenever errors change, so the interface knows to look again.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// The errors a server reported for a file, worst first.
    pub fn diagnostics(&self, ticket: &str, path: &str) -> Vec<Diagnostic> {
        let inner = lock(&self.inner);
        if inner.ticket.as_ref().is_none_or(|(t, _)| t != ticket) {
            return vec![];
        }
        let Some(Slot::Up(s)) = Language::of(path).and_then(|l| inner.servers.get(&l)) else { return vec![] };
        let mut out = lock(&s.diagnostics).get(path).cloned().unwrap_or_default();
        out.sort_by(|a, b| a.severity.cmp(&b.severity).then(a.range.cmp(&b.range)));
        out
    }

    /// Why a file has no server, if it has none. Asks for nothing: a file not synced yet has none.
    pub fn problem(&self, ticket: &str, path: &str) -> Option<Problem> {
        let language = Language::of(path)?;
        if !self.trusted.load(Ordering::Relaxed) {
            return Some(Problem::Untrusted);
        }
        let inner = lock(&self.inner);
        if inner.ticket.as_ref().is_none_or(|(t, _)| t != ticket) {
            return None;
        }
        match inner.servers.get(&language)? {
            Slot::Missing => Some(Problem::Missing(language.program())),
            Slot::Up(s) => s.problem().map(|why| Problem::Stopped(language.program(), why)),
        }
    }

    fn ready(&self, file: &File) -> Result<Arc<Server>> {
        if !self.trusted.load(Ordering::Relaxed) {
            bail!("{}", Problem::Untrusted.label());
        }
        let language = Language::of(file.path).ok_or_else(|| anyhow!("No language server for {}", file.path))?;
        let s = self.server(file).ok_or_else(|| anyhow!("{}", Problem::Missing(language.program()).label()))?;
        s.sync(file.path, file.text);
        Ok(s)
    }

    pub fn hover(&self, file: &File, at: Position) -> Result<Option<String>> {
        let s = self.ready(file)?;
        let r = s.ask("textDocument/hover", s.at(file.path, at), ASK)?;
        Ok(hover_text(&r).filter(|t| !t.trim().is_empty()))
    }

    pub fn definition(&self, file: &File, at: Position) -> Result<Vec<Location>> {
        let s = self.ready(file)?;
        let r = s.ask("textDocument/definition", s.at(file.path, at), ASK)?;
        Ok(locations(&r, &s.root))
    }

    /// Who calls the name at this place. Without a call hierarchy, every reference.
    pub fn callers(&self, file: &File, at: Position) -> Result<Callers> {
        let s = self.ready(file)?;
        let word = word_at(file.text, at);
        let caps = s.capabilities()?;
        let mut texts: HashMap<String, Option<String>> = HashMap::new();
        let mut line_of = |l: &Location| -> String {
            let text = texts.entry(l.path.clone()).or_insert_with(|| {
                let p = if l.inside { s.root.join(&l.path) } else { PathBuf::from(&l.path) };
                s.text(&l.path).or_else(|| fs::read_to_string(p).ok())
            });
            text.as_deref()
                .and_then(|t| t.lines().nth(l.range.start.line as usize))
                .unwrap_or("")
                .trim()
                .to_string()
        };
        if truthy(&caps["callHierarchyProvider"]) {
            let items = s.ask("textDocument/prepareCallHierarchy", s.at(file.path, at), ASK)?;
            let Some(item) = items.as_array().and_then(|a| a.first()).cloned() else {
                return Ok(Callers { of: word, items: vec![], references: false });
            };
            let of = item["name"].as_str().map(str::to_string).unwrap_or(word);
            let calls = s.ask("callHierarchy/incomingCalls", json!({ "item": item }), ASK)?;
            let mut out = vec![];
            for call in calls.as_array().into_iter().flatten() {
                let from = &call["from"];
                let name = from["name"].as_str().unwrap_or("").to_string();
                let uri = from["uri"].as_str().unwrap_or("");
                let ranges: Vec<Range> = call["fromRanges"].as_array().into_iter().flatten().filter_map(range).collect();
                let ranges = if ranges.is_empty() { range(&from["selectionRange"]).into_iter().collect() } else { ranges };
                for r in ranges {
                    let Some(at) = location(uri, r, &s.root) else { continue };
                    let text = line_of(&at);
                    out.push(Caller { name: name.clone(), at, text });
                }
            }
            out.sort_by(|a, b| (&a.at.path, a.at.range).cmp(&(&b.at.path, b.at.range)));
            return Ok(Callers { of, items: out, references: false });
        }
        let mut params = s.at(file.path, at);
        params["context"] = json!({ "includeDeclaration": false });
        let r = s.ask("textDocument/references", params, ASK)?;
        let mut items: Vec<Caller> = locations(&r, &s.root)
            .into_iter()
            .map(|at| {
                let text = line_of(&at);
                Caller { name: String::new(), at, text }
            })
            .collect();
        items.sort_by(|a, b| (&a.at.path, a.at.range).cmp(&(&b.at.path, b.at.range)));
        Ok(Callers { of: word, items, references: true })
    }

    /// What renaming the name at this place would change. Writes nothing. Refuses edits outside
    /// the folder, and renames of files.
    pub fn rename(&self, file: &File, at: Position, to: &str) -> Result<Rename> {
        let to = to.trim();
        if to.is_empty() {
            bail!("No name");
        }
        let s = self.ready(file)?;
        let mut params = s.at(file.path, at);
        params["newName"] = json!(to);
        let r = s.ask("textDocument/rename", params, ASK)?;
        let mut by_file: BTreeMap<String, Vec<TextEdit>> = BTreeMap::new();
        let mut add = |uri: &str, edits: &Value| -> Result<()> {
            let path = path_of(uri).ok_or_else(|| anyhow!("Not a file: {uri}"))?;
            let rel = relative(&s.root, &path).ok_or_else(|| anyhow!("Outside the folder: {}", path.display()))?;
            let list = by_file.entry(rel).or_default();
            for e in edits.as_array().into_iter().flatten() {
                let range = range(&e["range"]).ok_or_else(|| anyhow!("An edit without a range"))?;
                list.push(TextEdit { range, text: e["newText"].as_str().unwrap_or("").to_string() });
            }
            Ok(())
        };
        if let Some(changes) = r["documentChanges"].as_array() {
            for change in changes {
                if change.get("kind").is_some() {
                    bail!("Would rename or delete files");
                }
                add(change["textDocument"]["uri"].as_str().unwrap_or(""), &change["edits"])?;
            }
        } else if let Some(changes) = r["changes"].as_object() {
            for (uri, edits) in changes {
                add(uri, edits)?;
            }
        }
        let mut files = vec![];
        for (path, edits) in by_file {
            if edits.is_empty() {
                continue;
            }
            let before = match s.text(&path) {
                Some(t) => t,
                None => fs::read_to_string(s.root.join(&path)).with_context(|| format!("Could not read {path}"))?,
            };
            let after = edited(&before, &edits)?;
            files.push(FileEdit { path, edits, before, after });
        }
        if files.is_empty() {
            bail!("Nothing to rename");
        }
        Ok(Rename { root: s.root.clone(), to: to.to_string(), files })
    }

    /// Writes a rename. Refuses all of it if any file changed since it was planned. Returns the
    /// files written.
    pub fn apply(&self, ticket: &str, plan: &Rename) -> Result<Vec<String>> {
        for f in &plan.files {
            let real = plan.root.join(&f.path);
            if relative(&plan.root, &real).as_deref() != Some(f.path.as_str()) {
                bail!("Outside the folder: {}", f.path);
            }
            let now = fs::read_to_string(&real).with_context(|| format!("Could not read {}", f.path))?;
            if now != f.before {
                bail!("Changed since: {}", f.path);
            }
        }
        let mut written = vec![];
        for f in &plan.files {
            write(&plan.root.join(&f.path), &f.after).with_context(|| format!("Could not write {}", f.path))?;
            written.push(f.path.clone());
        }
        let inner = lock(&self.inner);
        if inner.ticket.as_ref().is_some_and(|(t, _)| t == ticket) {
            for f in &plan.files {
                if let Some(Slot::Up(s)) = Language::of(&f.path).and_then(|l| inner.servers.get(&l))
                    && s.text(&f.path).is_some()
                {
                    s.sync(&f.path, &f.after);
                }
            }
        }
        Ok(written)
    }
}

impl Drop for Lsp {
    fn drop(&mut self) {
        stop_all(&mut lock(&self.inner));
    }
}

fn stop_all(inner: &mut Inner) {
    for (_, slot) in std::mem::take(&mut inner.servers) {
        if let Slot::Up(s) = slot {
            thread::spawn(move || s.stop());
        }
    }
}

/// Stops the servers once nothing was asked of them for a while.
fn watch(lsp: Weak<Lsp>, every: Duration) {
    loop {
        thread::sleep(every);
        let Some(lsp) = lsp.upgrade() else { return };
        let mut inner = lock(&lsp.inner);
        if !inner.servers.is_empty() && inner.used.is_none_or(|u| u.elapsed() >= lsp.config.idle) {
            stop_all(&mut inner);
        }
    }
}

/// Writes a temporary file next to the real one, with its permissions, then renames it over.
fn write(path: &Path, text: &str) -> std::io::Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
    let name = path.file_name().ok_or(std::io::ErrorKind::InvalidInput)?.to_string_lossy();
    let temp = dir.join(format!(".{name}.groundwork-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let permissions = fs::metadata(path).ok().map(|m| m.permissions());
    let done = (|| {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
        f.write_all(text.as_bytes())?;
        if let Some(p) = permissions {
            f.set_permissions(p)?;
        }
        f.sync_all()?;
        fs::rename(&temp, path)
    })();
    if done.is_err() {
        let _ = fs::remove_file(&temp);
    }
    done
}

// ---- One server ----

type Reply = std::result::Result<Value, String>;

struct Server {
    language: Language,
    root: PathBuf,
    started: Instant,
    out: Mutex<Option<Sender<Value>>>,
    pending: Mutex<HashMap<i64, Sender<Reply>>>,
    next: AtomicI64,
    /// The capabilities from `initialize`, once it answered.
    caps: Mutex<Option<Value>>,
    answered: Condvar,
    /// Open files: version and text, as the server has them.
    docs: Mutex<HashMap<String, (i64, String)>>,
    diagnostics: Mutex<HashMap<String, Vec<Diagnostic>>>,
    /// Set when the server ended, with why.
    ended: Mutex<Option<String>>,
    child: Mutex<Option<Child>>,
    stderr: Arc<Mutex<Vec<u8>>>,
    /// Something still reads the server's stderr.
    stderr_open: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
}

impl Server {
    fn new(language: Language, root: &Path, generation: Arc<AtomicU64>) -> Server {
        Server {
            language,
            root: root.to_path_buf(),
            started: Instant::now(),
            out: Mutex::new(None),
            pending: Mutex::new(HashMap::new()),
            next: AtomicI64::new(1),
            caps: Mutex::new(None),
            answered: Condvar::new(),
            docs: Mutex::new(HashMap::new()),
            diagnostics: Mutex::new(HashMap::new()),
            ended: Mutex::new(None),
            child: Mutex::new(None),
            stderr: Arc::new(Mutex::new(vec![])),
            stderr_open: Arc::new(AtomicBool::new(false)),
            generation,
        }
    }

    fn dead(language: Language, root: &Path, why: String, generation: Arc<AtomicU64>) -> Arc<Server> {
        let s = Server::new(language, root, generation);
        *lock(&s.ended) = Some(why);
        Arc::new(s)
    }

    fn start(
        language: Language,
        root: &Path,
        options: Value,
        reader: Box<dyn Read + Send>,
        mut writer: Box<dyn Write + Send>,
        child: Option<Child>,
        generation: Arc<AtomicU64>,
    ) -> Arc<Server> {
        let server = Arc::new(Server::new(language, root, generation));
        server.stderr_open.store(child.is_some(), Ordering::Relaxed);
        *lock(&server.child) = child;
        let (out, queue) = mpsc::channel::<Value>();
        *lock(&server.out) = Some(out);
        let (initialized, wait) = mpsc::channel::<()>();

        let pid = std::process::id();
        let root_uri = uri_of(root);
        let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let initialize = json!({
            "jsonrpc": "2.0", "id": 0, "method": "initialize",
            "params": {
                "processId": pid,
                "clientInfo": { "name": "Groundwork" },
                "rootUri": root_uri,
                "rootPath": root,
                "workspaceFolders": [{ "uri": root_uri, "name": name }],
                "initializationOptions": options,
                "capabilities": {
                    "general": { "positionEncodings": ["utf-16"] },
                    "window": { "workDoneProgress": true },
                    "workspace": { "workspaceFolders": true, "configuration": true, "workspaceEdit": { "documentChanges": true } },
                    "textDocument": {
                        "synchronization": { "didSave": false, "dynamicRegistration": false },
                        "publishDiagnostics": { "relatedInformation": false },
                        "hover": { "contentFormat": ["markdown", "plaintext"] },
                        "definition": { "linkSupport": true },
                        "references": {},
                        "rename": { "prepareSupport": false },
                        "callHierarchy": {}
                    }
                }
            }
        });

        // Writes in order. Nothing but `initialize` goes out before it is answered.
        thread::spawn(move || {
            if send(&mut writer, &initialize).is_err() {
                return;
            }
            if wait.recv_timeout(INITIALIZE).is_err() {
                return;
            }
            if send(&mut writer, &json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} })).is_err() {
                return;
            }
            for message in queue {
                if send(&mut writer, &message).is_err() {
                    return;
                }
            }
        });

        let reading = server.clone();
        thread::spawn(move || {
            let mut reader = BufReader::new(reader);
            let mut initialized = Some(initialized);
            while let Some(message) = receive(&mut reader) {
                reading.handle(message, &mut initialized);
            }
            reading.end();
        });
        server
    }

    fn handle(&self, m: Value, initialized: &mut Option<Sender<()>>) {
        let method = m["method"].as_str();
        match (method, m.get("id")) {
            (None, Some(id)) => {
                let reply = match m.get("error") {
                    Some(e) => Err(e["message"].as_str().unwrap_or("Error").to_string()),
                    None => Ok(m.get("result").cloned().unwrap_or(Value::Null)),
                };
                if id.as_i64() == Some(0) {
                    *lock(&self.caps) = Some(reply.ok().map(|r| r["capabilities"].clone()).unwrap_or(json!({})));
                    self.answered.notify_all();
                    if let Some(done) = initialized.take() {
                        let _ = done.send(());
                    }
                } else if let Some(tx) = id.as_i64().and_then(|id| lock(&self.pending).remove(&id)) {
                    let _ = tx.send(reply);
                }
            }
            (Some(method), Some(id)) => {
                let result = match method {
                    "workspace/configuration" => {
                        let n = m["params"]["items"].as_array().map_or(0, |a| a.len());
                        json!(vec![Value::Null; n])
                    }
                    "workspace/applyEdit" => json!({ "applied": false }),
                    "workspace/workspaceFolders" => {
                        json!([{ "uri": uri_of(&self.root), "name": "" }])
                    }
                    "window/workDoneProgress/create" | "client/registerCapability" | "client/unregisterCapability"
                    | "window/showMessageRequest" | "window/showDocument" => Value::Null,
                    _ => {
                        self.post(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "Not handled" } }));
                        return;
                    }
                };
                self.post(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
            }
            (Some("textDocument/publishDiagnostics"), None) => {
                let p = &m["params"];
                let Some(path) = p["uri"].as_str().and_then(path_of) else { return };
                let Some(rel) = relative(&self.root, &path) else { return };
                let list: Vec<Diagnostic> = p["diagnostics"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|d| {
                        Some(Diagnostic {
                            range: range(&d["range"])?,
                            severity: match d["severity"].as_i64() {
                                Some(1) | None => Severity::Error,
                                Some(2) => Severity::Warning,
                                Some(3) => Severity::Info,
                                _ => Severity::Hint,
                            },
                            message: d["message"].as_str().unwrap_or("").to_string(),
                            source: d["source"].as_str().map(str::to_string),
                        })
                    })
                    .collect();
                let mut all = lock(&self.diagnostics);
                if list.is_empty() {
                    all.remove(&rel);
                } else {
                    all.insert(rel, list);
                }
                self.generation.fetch_add(1, Ordering::Relaxed);
            }
            _ => {}
        }
    }

    /// The server's output ended.
    fn end(&self) {
        // What it wrote last on stderr says why. It may still be on its way.
        for _ in 0..50 {
            if !self.stderr_open.load(Ordering::Relaxed) {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let why = {
            let err = lock(&self.stderr);
            let text = String::from_utf8_lossy(&err);
            text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().chars().take(200).collect::<String>()
        };
        lock(&self.ended).get_or_insert(why);
        lock(&self.pending).clear();
        *lock(&self.out) = None;
        self.answered.notify_all();
        lock(&self.diagnostics).clear();
        self.generation.fetch_add(1, Ordering::Relaxed);
    }

    fn problem(&self) -> Option<String> {
        lock(&self.ended).clone()
    }

    fn post(&self, message: Value) {
        if let Some(out) = lock(&self.out).as_ref() {
            let _ = out.send(message);
        }
    }

    fn notify(&self, method: &str, params: Value) {
        self.post(json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    fn capabilities(&self) -> Result<Value> {
        let mut caps = lock(&self.caps);
        let until = Instant::now() + ASK;
        while caps.is_none() {
            if let Some(why) = self.problem() {
                bail!("{}", Problem::Stopped(self.language.program(), why).label());
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                bail!("{} is still starting", self.language.program());
            }
            caps = self.answered.wait_timeout(caps, left).unwrap_or_else(PoisonError::into_inner).0;
        }
        Ok(caps.clone().unwrap_or_default())
    }

    fn ask(&self, method: &str, params: Value, timeout: Duration) -> Result<Value> {
        if let Some(why) = self.problem() {
            bail!("{}", Problem::Stopped(self.language.program(), why).label());
        }
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx): (Sender<Reply>, Receiver<Reply>) = mpsc::channel();
        lock(&self.pending).insert(id, tx);
        self.post(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        match rx.recv_timeout(timeout) {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(e)) => Err(anyhow!("{e}")),
            Err(RecvTimeoutError::Timeout) => {
                lock(&self.pending).remove(&id);
                self.notify("$/cancelRequest", json!({ "id": id }));
                Err(anyhow!("{} did not answer", self.language.program()))
            }
            Err(RecvTimeoutError::Disconnected) => {
                Err(anyhow!("{}", Problem::Stopped(self.language.program(), self.problem().unwrap_or_default()).label()))
            }
        }
    }

    fn at(&self, path: &str, at: Position) -> Value {
        json!({
            "textDocument": { "uri": uri_of(&self.root.join(path)) },
            "position": { "line": at.line, "character": at.character }
        })
    }

    fn text(&self, path: &str) -> Option<String> {
        lock(&self.docs).get(path).map(|d| d.1.clone())
    }

    fn sync(&self, path: &str, text: &str) {
        let uri = uri_of(&self.root.join(path));
        let mut docs = lock(&self.docs);
        match docs.get_mut(path) {
            None => {
                docs.insert(path.to_string(), (1, text.to_string()));
                self.notify(
                    "textDocument/didOpen",
                    json!({ "textDocument": { "uri": uri, "languageId": language_id(path), "version": 1, "text": text } }),
                );
            }
            Some((version, held)) if held != text => {
                *version += 1;
                *held = text.to_string();
                self.notify(
                    "textDocument/didChange",
                    json!({ "textDocument": { "uri": uri, "version": *version }, "contentChanges": [{ "text": text }] }),
                );
            }
            Some(_) => {}
        }
    }

    fn close(&self, path: &str) {
        if lock(&self.docs).remove(path).is_some() {
            self.notify("textDocument/didClose", json!({ "textDocument": { "uri": uri_of(&self.root.join(path)) } }));
            if lock(&self.diagnostics).remove(path).is_some() {
                self.generation.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Asks the server to end, then makes sure it and whatever it started have.
    fn stop(&self) {
        if self.problem().is_none() && lock(&self.caps).is_some() {
            let _ = self.ask("shutdown", Value::Null, Duration::from_secs(1));
            self.notify("exit", Value::Null);
        }
        thread::sleep(Duration::from_millis(50));
        *lock(&self.out) = None;
        let Some(mut child) = lock(&self.child).take() else { return };
        let until = Instant::now() + Duration::from_secs(2);
        while Instant::now() < until {
            if let Ok(Some(_)) = child.try_wait() {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        // Its group: rust-analyzer starts helpers of its own.
        kill(-(child.id() as i32), SIGKILL);
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn send(w: &mut dyn Write, message: &Value) -> std::io::Result<()> {
    let body = serde_json::to_vec(message)?;
    write!(w, "Content-Length: {}\r\n\r\n", body.len())?;
    w.write_all(&body)?;
    w.flush()
}

/// One message, or None at the end. A message that is not JSON is skipped.
pub fn receive(r: &mut dyn BufRead) -> Option<Value> {
    loop {
        let mut length = None;
        loop {
            let mut line = String::new();
            if r.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let line = line.trim();
            if line.is_empty() {
                if length.is_some() {
                    break;
                }
                continue;
            }
            if let Some((k, v)) = line.split_once(':')
                && k.trim().eq_ignore_ascii_case("content-length")
            {
                length = v.trim().parse::<usize>().ok();
            }
        }
        let mut body = vec![0; length?];
        r.read_exact(&mut body).ok()?;
        if let Ok(v) = serde_json::from_slice(&body) {
            return Some(v);
        }
    }
}

/// Writes one message with its header. For servers in tests.
pub fn write_message(w: &mut dyn Write, message: &Value) -> std::io::Result<()> {
    send(w, message)
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Null | Value::Bool(false))
}

fn position(v: &Value) -> Option<Position> {
    Some(Position { line: v["line"].as_u64()? as u32, character: v["character"].as_u64()? as u32 })
}

fn range(v: &Value) -> Option<Range> {
    Some(Range { start: position(&v["start"])?, end: position(&v["end"])? })
}

fn location(uri: &str, range: Range, root: &Path) -> Option<Location> {
    let path = path_of(uri)?;
    Some(match relative(root, &path) {
        Some(rel) => Location { path: rel, inside: true, range },
        None => Location { path: path.to_string_lossy().into_owned(), inside: false, range },
    })
}

/// A Location, a list of them, or a list of LocationLinks.
fn locations(v: &Value, root: &Path) -> Vec<Location> {
    let list = match v {
        Value::Array(a) => a.clone(),
        Value::Null => vec![],
        one => vec![one.clone()],
    };
    list.iter()
        .filter_map(|l| {
            let (uri, r) = match l.get("targetUri") {
                Some(uri) => (uri.as_str()?, range(&l["targetSelectionRange"]).or_else(|| range(&l["targetRange"]))?),
                None => (l["uri"].as_str()?, range(&l["range"])?),
            };
            location(uri, r, root)
        })
        .collect()
}

/// Markdown from any of the shapes a hover may take.
fn hover_text(v: &Value) -> Option<String> {
    fn one(c: &Value) -> Option<String> {
        match c {
            Value::String(s) => Some(s.clone()),
            Value::Object(o) => {
                let value = o.get("value")?.as_str()?;
                match o.get("language").and_then(Value::as_str) {
                    Some(lang) => Some(format!("```{lang}\n{value}\n```")),
                    None => Some(value.to_string()),
                }
            }
            _ => None,
        }
    }
    let contents = v.get("contents")?;
    match contents {
        Value::Array(a) => {
            let parts: Vec<String> = a.iter().filter_map(one).collect();
            (!parts.is_empty()).then(|| parts.join("\n\n"))
        }
        c => one(c),
    }
}

/// The word at a position, for naming what was asked about.
fn word_at(text: &str, at: Position) -> String {
    let offset = offset_of(text, at);
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$' || c == '?' || c == '!';
    let start = text[..offset].char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map_or(offset, |(i, _)| i);
    let end = text[offset..].char_indices().find(|(_, c)| !is_word(*c)).map_or(text.len(), |(i, _)| offset + i);
    text[start..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_count_utf16() {
        let line = "a😀b";
        assert_eq!(utf16_of(line, 2), 3);
        assert_eq!(chars_of(line, 3), 2);
        assert_eq!(chars_of(line, 99), 3);
        let text = "x\na😀b\n";
        assert_eq!(offset_of(text, Position { line: 1, character: 3 }), 2 + 5);
        assert_eq!(offset_of(text, Position { line: 9, character: 0 }), text.len());
    }

    #[test]
    fn edits_apply_in_any_order_and_refuse_overlaps() {
        let p = |line, character| Position { line, character };
        let e = |a, b, t: &str| TextEdit { range: Range { start: a, end: b }, text: t.into() };
        let text = "fn go() {}\ngo();\n";
        let out = edited(text, &[e(p(1, 0), p(1, 2), "run"), e(p(0, 3), p(0, 5), "run")]).unwrap();
        assert_eq!(out, "fn run() {}\nrun();\n");
        assert!(edited(text, &[e(p(0, 0), p(0, 4), ""), e(p(0, 2), p(0, 5), "")]).is_err());
    }

    #[test]
    fn uris_round_trip() {
        let p = Path::new("/tmp/a b/é#.rs");
        let uri = uri_of(p);
        assert_eq!(uri, "file:///tmp/a%20b/%C3%A9%23.rs");
        assert_eq!(path_of(&uri).as_deref(), Some(p));
    }

    #[test]
    fn hover_takes_every_shape() {
        assert_eq!(hover_text(&json!({ "contents": { "kind": "markdown", "value": "**x**" } })).as_deref(), Some("**x**"));
        assert_eq!(hover_text(&json!({ "contents": "plain" })).as_deref(), Some("plain"));
        assert_eq!(
            hover_text(&json!({ "contents": [{ "language": "rust", "value": "fn x()" }, "doc"] })).as_deref(),
            Some("```rust\nfn x()\n```\n\ndoc")
        );
    }
}
