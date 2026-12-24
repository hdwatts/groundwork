//! Runs the person's own `claude` and turns its stream into [`Event`]s.
//!
//! Formats: code.claude.com/docs/en/headless.md and agent-sdk/typescript.md.
//!
//! A turn ends with exactly one `TurnDone`, or with `Exited` if the program died first.
//! `SignedOut` and `Limited` say why, and come before that `TurnDone`.

use crate::model::{DiffLine, LineKind, Time};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// Time between asking the program to stop and killing it.
const GRACE: Duration = Duration::from_secs(3);
/// Longer lines are dropped, so a runaway stream cannot fill the memory.
const MAX_LINE: u64 = 64 * 1024 * 1024;
const MAX_OUTPUT: usize = 4_000;
const MAX_DIFF_LINES: usize = 200;
const MAX_STDERR: usize = 8_000;

pub enum Start {
    New(String),
    Resume(String),
}

pub struct Spec {
    pub claude: PathBuf,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub start: Start,
    pub mode: String,
    pub read_only: bool,
    pub model: Option<String>,
    pub system: String,
    pub settings: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Started { mode: String, model: String },
    Text(String),
    Tool { id: String, title: String, detail: String, diff: Vec<DiffLine> },
    ToolDone { id: String, ok: bool, output: String },
    /// `tokens` are this turn's, without what was read from the cache.
    TurnDone { ok: bool, message: String, tokens: u64 },
    Limited { until: Option<Time> },
    SignedOut,
    Exited { code: Option<i32>, stderr: String },
}

pub struct Session {
    input: Sender<String>,
    process: Arc<Process>,
    wake: Sender<Wake>,
}

struct Process {
    child: Mutex<Child>,
    stop_by: Mutex<Option<Instant>>,
    interrupted: AtomicBool,
}

enum Wake {
    /// One of the two output pipes closed.
    Closed,
    Stop,
}

const SIGINT: i32 = 2;
const SIGKILL: i32 = 9;
const SIGTERM: i32 = 15;

unsafe extern "C" {
    safe fn kill(pid: i32, signal: i32) -> i32;
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Process {
    /// Holding the lock keeps the process unreaped, so its id cannot belong to another one.
    fn signal(&self, signal: i32, group: bool) {
        let mut child = lock(&self.child);
        if let Ok(None) = child.try_wait() {
            let pid = child.id() as i32;
            kill(if group { -pid } else { pid }, signal);
        }
    }
}

impl Session {
    pub fn start(spec: Spec, events: Sender<Event>) -> Result<Session> {
        let mut child = command(&spec)
            .spawn()
            .with_context(|| format!("could not start {} in {}", spec.claude.display(), spec.cwd.display()))?;
        let (Some(mut stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            bail!("claude started without pipes")
        };
        let process = Arc::new(Process {
            child: Mutex::new(child),
            stop_by: Mutex::new(None),
            interrupted: AtomicBool::new(false),
        });
        let (wake, woken) = mpsc::channel();

        // A thread of its own, so `say` never waits for a program that is not reading.
        let (input, messages) = mpsc::channel::<String>();
        thread::spawn(move || {
            for message in messages {
                if stdin.write_all(message.as_bytes()).and_then(|()| stdin.flush()).is_err() {
                    break;
                }
            }
        });

        let (reader, out, closed) = (process.clone(), events.clone(), wake.clone());
        let mut stream = Stream::new(&spec.cwd);
        let answers = input.clone();
        thread::spawn(move || {
            each_line(BufReader::new(stdout), |line| {
                for event in stream.line(line, &reader.interrupted) {
                    let _ = out.send(event);
                }
                for refusal in stream.refusals.drain(..) {
                    let _ = answers.send(refusal);
                }
            });
            let _ = closed.send(Wake::Closed);
        });

        let errors = Arc::new(Mutex::new(Vec::new()));
        let (kept, closed) = (errors.clone(), wake.clone());
        thread::spawn(move || {
            keep_tail(stderr, &kept);
            let _ = closed.send(Wake::Closed);
        });

        // Held by the thread so that the channel never disconnects.
        let (waiter, held) = (process.clone(), wake.clone());
        thread::spawn(move || {
            let _held = held;
            let mut open = 2;
            let mut poll = Duration::from_millis(500);
            let code = loop {
                if let Ok(woke) = woken.recv_timeout(poll) {
                    open -= matches!(woke, Wake::Closed) as i32;
                    poll = Duration::from_millis(50);
                }
                match lock(&waiter.child).try_wait() {
                    Ok(None) => {}
                    Ok(Some(status)) => break status.code(),
                    Err(_) => break None,
                }
                if lock(&waiter.stop_by).is_some_and(|by| Instant::now() >= by) {
                    waiter.signal(SIGKILL, true);
                }
            };
            // Something it started may still hold the pipes, so don't wait for long.
            let end = Instant::now() + Duration::from_secs(1);
            while open > 0 && Instant::now() < end {
                let left = end.saturating_duration_since(Instant::now());
                open -= matches!(woken.recv_timeout(left), Ok(Wake::Closed)) as i32;
            }
            let stderr = String::from_utf8_lossy(&lock(&errors)).trim().to_string();
            let _ = events.send(Event::Exited { code, stderr });
        });

        Ok(Session { input, process, wake })
    }

    /// During a turn, Claude reads the message after the tool calls that are running.
    pub fn say(&self, text: &str) -> Result<()> {
        if !matches!(lock(&self.process.child).try_wait(), Ok(None)) {
            bail!("claude is not running");
        }
        let message = json!({
            "type": "user",
            "message": { "role": "user", "content": text },
            "parent_tool_use_id": null,
        });
        self.input.send(format!("{message}\n")).ok().context("claude is not reading")
    }

    pub fn interrupt(&self) {
        self.process.interrupted.store(true, Ordering::Relaxed);
        self.process.signal(SIGINT, false);
    }

    pub fn stop(&self) {
        lock(&self.process.stop_by).get_or_insert(Instant::now() + GRACE);
        self.process.signal(SIGTERM, false);
        let _ = self.wake.send(Wake::Stop);
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

fn command(spec: &Spec) -> Command {
    let mut c = Command::new(&spec.claude);
    c.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"]);
    // Without a host that can answer, Claude Code leaves out its question tool. Our hook answers.
    c.args(["--permission-prompt-tool", "stdio"]);
    if spec.read_only {
        c.args(["--tools", "Read,Grep,Glob,AskUserQuestion", "--permission-mode", "dontAsk"]);
    } else {
        c.args(["--permission-mode", &spec.mode]);
    }
    c.arg("--settings").arg(spec.settings.to_string());
    if !spec.system.is_empty() {
        c.args(["--append-system-prompt", &spec.system]);
    }
    if let Some(model) = &spec.model {
        c.args(["--model", model]);
    }
    match &spec.start {
        Start::New(id) => c.args(["--session-id", id]),
        Start::Resume(id) => c.args(["--resume", id]),
    };
    // Set when the app itself was started by Claude Code. The session is not part of that one.
    for name in ["CLAUDECODE", "CLAUDE_CODE_CHILD_SESSION", "CLAUDE_CODE_SESSION_ID", "CLAUDE_CODE_ENTRYPOINT"] {
        c.env_remove(name);
    }
    c.envs(spec.env.iter().map(|(k, v)| (k, v)));
    c.current_dir(&spec.cwd).process_group(0);
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    c
}

fn each_line(mut from: impl BufRead, mut f: impl FnMut(&[u8])) {
    let mut line = Vec::new();
    let mut too_long = false;
    loop {
        line.clear();
        match from.by_ref().take(MAX_LINE).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let ended = line.ends_with(b"\n");
        let cut = !ended && line.len() as u64 == MAX_LINE;
        if !too_long && !cut {
            f(&line);
        }
        too_long = cut || (too_long && !ended);
    }
}

fn keep_tail(mut from: impl Read, into: &Mutex<Vec<u8>>) {
    let mut part = [0; 4096];
    while let Ok(n @ 1..) = from.read(&mut part) {
        let mut kept = lock(into);
        kept.extend_from_slice(&part[..n]);
        let extra = kept.len().saturating_sub(MAX_STDERR);
        kept.drain(..extra);
    }
}

/// The person answers through the hooks. A request that still gets here had no answer, and
/// Claude Code would wait for one forever.
fn refuse(m: &Value) -> String {
    let response = if m["request"]["subtype"] == "can_use_tool" {
        json!({ "subtype": "success", "request_id": m["request_id"],
            "response": { "behavior": "deny", "message": "Groundwork got no answer from the person." } })
    } else {
        json!({ "subtype": "error", "request_id": m["request_id"], "error": "not supported" })
    };
    format!("{}\n", json!({ "type": "control_response", "response": response }))
}

/// Reads the stream line by line.
struct Stream {
    /// The folder as given and with links resolved: Claude reports the second.
    roots: Vec<PathBuf>,
    started: Option<(String, String)>,
    /// Kind and text of the last API error, which arrives as a message from Claude.
    error: Option<(String, String)>,
    limited: bool,
    /// Answers for requests that the hooks should have settled.
    refusals: Vec<String>,
}

impl Stream {
    fn new(cwd: &Path) -> Stream {
        let mut roots = vec![cwd.to_path_buf()];
        roots.extend(cwd.canonicalize());
        Stream { roots, started: None, error: None, limited: false, refusals: vec![] }
    }

    fn line(&mut self, line: &[u8], interrupted: &AtomicBool) -> Vec<Event> {
        let Ok(m) = serde_json::from_slice::<Value>(line) else { return vec![] };
        // Set on everything a subagent does. Its own tool call already stands for it.
        if m["parent_tool_use_id"].is_string() {
            return vec![];
        }
        match str(&m["type"]) {
            "system" if m["subtype"] == "init" => self.init(&m),
            "assistant" => self.assistant(&m),
            "user" => tool_results(&m),
            "control_request" => {
                self.refusals.push(refuse(&m));
                vec![]
            }
            "rate_limit_event" => self.rate_limit(&m["rate_limit_info"]),
            "result" => self.result(&m, interrupted),
            _ => vec![],
        }
    }

    /// Sent again at the start of every turn.
    fn init(&mut self, m: &Value) -> Vec<Event> {
        let now = (string(&m["permissionMode"]), string(&m["model"]));
        if self.started.as_ref() == Some(&now) {
            return vec![];
        }
        self.started = Some(now.clone());
        vec![Event::Started { mode: now.0, model: now.1 }]
    }

    fn assistant(&mut self, m: &Value) -> Vec<Event> {
        let blocks = m["message"]["content"].as_array().map(Vec::as_slice).unwrap_or_default();
        if let Some(kind) = m["error"].as_str() {
            let text: Vec<&str> = blocks.iter().filter_map(|b| b["text"].as_str()).collect();
            self.error = Some((kind.to_string(), text.join("\n")));
            return vec![];
        }
        let mut events = vec![];
        for block in blocks {
            match str(&block["type"]) {
                "text" if !str(&block["text"]).trim().is_empty() => {
                    events.push(Event::Text(string(&block["text"])));
                }
                "tool_use" => {
                    let (title, detail) = self.describe(str(&block["name"]), &block["input"]);
                    let diff = edit(str(&block["name"]), &block["input"]);
                    events.push(Event::Tool { id: string(&block["id"]), title, detail, diff });
                }
                _ => {}
            }
        }
        events
    }

    fn rate_limit(&mut self, info: &Value) -> Vec<Event> {
        if info["status"] != "rejected" || self.limited {
            return vec![];
        }
        self.limited = true;
        // The docs name no unit. Anything this large is milliseconds.
        let until = info["resetsAt"].as_f64().map(|t| if t > 1e11 { t / 1000.0 } else { t } as Time);
        vec![Event::Limited { until }]
    }

    fn result(&mut self, m: &Value, interrupted: &AtomicBool) -> Vec<Event> {
        // Several finished background tasks answered in one turn give one empty result each.
        if m["origin"]["kind"] == "task-notification" && m["num_turns"] == 0 {
            return vec![];
        }
        let interrupted = interrupted.swap(false, Ordering::Relaxed);
        let error = self.error.take();
        let limited = std::mem::take(&mut self.limited);
        let tokens = ["input_tokens", "output_tokens", "cache_creation_input_tokens"]
            .iter()
            .filter_map(|k| m["usage"][k].as_u64())
            .sum();
        // A failed login or request has `subtype: "success"`; only `is_error` tells.
        let ok = m["is_error"] != true && m["subtype"] == "success";
        if ok {
            return vec![Event::TurnDone { ok, message: string(&m["result"]), tokens }];
        }

        let (kind, said) = error.unwrap_or_default();
        let listed: Vec<&str> =
            m["errors"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let mut message = [str(&m["result"]).to_string(), listed.join("\n"), said]
            .into_iter()
            .find(|t| !t.trim().is_empty())
            .unwrap_or_else(|| str(&m["subtype"]).replace('_', " "));
        let mut events = vec![];
        if interrupted {
            message = "Stopped".into();
        } else if kind == "authentication_failed" || m["api_error_status"] == 401 || signed_out(&message) {
            events.push(Event::SignedOut);
        } else if !limited && is_limit(&message) {
            events.push(Event::Limited { until: limit_end(&message) });
        }
        events.push(Event::TurnDone { ok, message: shorten(&message, MAX_OUTPUT), tokens });
        events
    }

    fn describe(&self, tool: &str, input: &Value) -> (String, String) {
        let path = |key: &str| self.relative(str(&input[key]));
        let text = |key: &str| str(&input[key]);
        let place = if text("path").is_empty() { String::new() } else { format!(" in {}", path("path")) };
        let (title, detail) = match tool {
            "Edit" => (format!("Edited {}", path("file_path")), String::new()),
            "Write" => (format!("Wrote {}", path("file_path")), String::new()),
            "NotebookEdit" => (format!("Edited {}", path("notebook_path")), String::new()),
            "Read" => (format!("Read {}", path("file_path")), String::new()),
            "Bash" | "PowerShell" | "Monitor" => {
                (format!("Ran {}", first_line(text("command"))), string(&input["command"]))
            }
            "Grep" => (format!("Searched for {}{place}", first_line(text("pattern"))), string(&input["glob"])),
            "Glob" => (format!("Looked for {}{place}", first_line(text("pattern"))), String::new()),
            "WebFetch" => (format!("Fetched {}", first_line(text("url"))), string(&input["prompt"])),
            "WebSearch" => (format!("Searched the web for {}", first_line(text("query"))), String::new()),
            "Agent" | "Task" => {
                (format!("Started an agent: {}", first_line(text("description"))), string(&input["prompt"]))
            }
            "Skill" => (format!("Used skill {}", first_line(text("skill"))), string(&input["args"])),
            "TodoWrite" | "TaskCreate" | "TaskUpdate" => ("Updated its task list".into(), String::new()),
            "ToolSearch" => ("Looked up tools".into(), string(&input["query"])),
            "AskUserQuestion" => (format!("Asked: {}", first_line(str(&input["questions"][0]["question"]))), String::new()),
            _ => {
                let name = match tool.strip_prefix("mcp__").and_then(|t| t.split_once("__")) {
                    Some((server, tool)) => format!("{tool} from {server}"),
                    None => tool.to_string(),
                };
                let empty = input.as_object().is_none_or(|o| o.is_empty());
                (format!("Used {name}"), if empty { String::new() } else { input.to_string() })
            }
        };
        (title, shorten(&detail, MAX_OUTPUT))
    }

    fn relative(&self, path: &str) -> String {
        let inside = self.roots.iter().find_map(|root| Path::new(path).strip_prefix(root).ok());
        match inside {
            Some(p) if p.as_os_str().is_empty() => ".".into(),
            Some(p) => p.to_string_lossy().into_owned(),
            None => path.to_string(),
        }
    }
}

fn str(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn string(v: &Value) -> String {
    str(v).to_string()
}

fn tool_results(m: &Value) -> Vec<Event> {
    let blocks = m["message"]["content"].as_array().into_iter().flatten();
    blocks
        .filter(|b| b["type"] == "tool_result")
        .map(|b| {
            let output = match &b["content"] {
                Value::Array(parts) => parts
                    .iter()
                    .map(|p| p["text"].as_str().map_or_else(|| format!("[{}]", str(&p["type"])), String::from))
                    .collect::<Vec<_>>()
                    .join("\n"),
                other => string(other),
            };
            Event::ToolDone {
                id: string(&b["tool_use_id"]),
                ok: b["is_error"] != true,
                output: shorten(&output, MAX_OUTPUT),
            }
        })
        .collect()
}

/// The tool input has no line numbers, so an edit's lines have none either.
fn edit(tool: &str, input: &Value) -> Vec<DiffLine> {
    let line = |kind, text: &str| DiffLine { kind, old: None, new: None, text: shorten(text, 500) };
    let mut diff: Vec<DiffLine> = match tool {
        "Write" => str(&input["content"])
            .lines()
            .zip(1..)
            .map(|(text, n)| DiffLine { new: Some(n), ..line(LineKind::Added, text) })
            .collect(),
        "Edit" => {
            let old: Vec<&str> = str(&input["old_string"]).lines().collect();
            let new: Vec<&str> = str(&input["new_string"]).lines().collect();
            let before = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
            let (old_rest, new_rest) = (&old[before..], &new[before..]);
            let after = old_rest.iter().rev().zip(new_rest.iter().rev()).take_while(|(a, b)| a == b).count();
            let removed = &old_rest[..old_rest.len() - after];
            let added = &new_rest[..new_rest.len() - after];
            let parts = [
                (LineKind::Same, &old[..before]),
                (LineKind::Removed, removed),
                (LineKind::Added, added),
                (LineKind::Same, &old_rest[old_rest.len() - after..]),
            ];
            parts.iter().flat_map(|(kind, lines)| lines.iter().map(|t| line(*kind, t))).collect()
        }
        _ => vec![],
    };
    if diff.len() > MAX_DIFF_LINES {
        let more = diff.len() - MAX_DIFF_LINES;
        diff.truncate(MAX_DIFF_LINES);
        diff.push(line(LineKind::Same, &format!("… {more} more lines")));
    }
    diff
}

fn first_line(text: &str) -> String {
    let mut lines = text.trim().lines();
    let first = lines.next().unwrap_or_default();
    let mut short: String = first.chars().take(100).collect();
    if short.len() < first.len() || lines.next().is_some() {
        short.push('…');
    }
    short
}

/// Keeps the start and the end.
fn shorten(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    let head: String = text.chars().take(max / 2).collect();
    let tail: String = text.chars().skip(count - max / 2).collect();
    format!("{head}\n… {} characters left out …\n{tail}", count - max / 2 * 2)
}

/// Texts from code.claude.com/docs/en/errors.md. Only asked about a turn that failed.
fn signed_out(message: &str) -> bool {
    let m = message.to_lowercase();
    ["failed to authenticate", "not logged in", "login expired", "please run /login", "oauth token revoked"]
        .iter()
        .any(|t| m.contains(t))
}

fn is_limit(message: &str) -> bool {
    let m = message.to_lowercase();
    // "Server is temporarily limiting requests (not your usage limit)" is not one.
    !m.contains("not your usage limit")
        && (m.contains("usage limit reached")
            || m.contains("spend limit reached")
            || (m.contains("you've hit your") && m.contains("limit")))
}

/// Older versions wrote "Claude AI usage limit reached|1766570400".
fn limit_end(message: &str) -> Option<Time> {
    message.rsplit_once('|')?.1.trim().parse().ok()
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

pub fn find_claude() -> Option<PathBuf> {
    let known = home().map(|h| h.join(".local/bin/claude")).into_iter();
    let known = known.chain(["/opt/homebrew/bin/claude".into(), "/usr/local/bin/claude".into()]);
    let path = std::env::var_os("PATH").unwrap_or_default();
    known.chain(std::env::split_paths(&path).map(|dir| dir.join("claude"))).find(|p| {
        p.is_absolute() && p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

/// The mode the person's terminal would start in.
pub fn person_mode() -> String {
    let folder = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).or_else(|| Some(home()?.join(".claude")));
    folder.map_or_else(|| ASKS.into(), |f| mode_in(&f.join("settings.json")))
}

const ASKS: &str = "manual";

/// Without a setting a terminal starts in `auto`. A file that can't be read may hold a stricter
/// choice, so then Claude Code asks about everything.
fn mode_in(settings: &Path) -> String {
    let text = match std::fs::read(settings) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return "auto".into(),
        Err(_) => return ASKS.into(),
    };
    match serde_json::from_slice::<Value>(&text) {
        Err(_) => ASKS.into(),
        Ok(v) => match &v["permissions"]["defaultMode"] {
            Value::Null => "auto".into(),
            Value::String(mode) if !mode.is_empty() => mode.clone(),
            _ => ASKS.into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(stream: &mut Stream, message: Value) -> Vec<Event> {
        stream.line(message.to_string().as_bytes(), &AtomicBool::new(false))
    }

    fn stream() -> Stream {
        Stream::new(Path::new("/work"))
    }

    fn tool(name: &str, input: Value) -> (String, String, Vec<DiffLine>) {
        let message = json!({"type": "assistant", "parent_tool_use_id": null, "message": {"content": [
            {"type": "tool_use", "id": "t", "name": name, "input": input}]}});
        match read(&mut stream(), message).remove(0) {
            Event::Tool { title, detail, diff, .. } => (title, detail, diff),
            other => panic!("{other:?}"),
        }
    }

    fn failed(result: &str) -> Vec<Event> {
        read(&mut stream(), json!({"type": "result", "subtype": "success", "is_error": true, "result": result}))
    }

    #[test]
    fn titles_are_readable_and_relative() {
        assert_eq!(tool("Read", json!({"file_path": "/work/src/a.rs"})).0, "Read src/a.rs");
        assert_eq!(tool("Read", json!({"file_path": "/other/a.rs"})).0, "Read /other/a.rs");
        assert_eq!(tool("Read", json!({"file_path": "/workshop/a.rs"})).0, "Read /workshop/a.rs");
        let (title, detail, _) = tool("Bash", json!({"command": "cargo test\necho done"}));
        assert_eq!((title.as_str(), detail.as_str()), ("Ran cargo test…", "cargo test\necho done"));
        assert_eq!(tool("Grep", json!({"pattern": "x", "path": "/work/src"})).0, "Searched for x in src");
        assert_eq!(tool("mcp__linear__get_issue", json!({})).0, "Used get_issue from linear");
        assert_eq!(tool("Brand New", Value::Null).0, "Used Brand New");
    }

    #[test]
    fn an_edit_shows_only_what_changed() {
        let input = json!({"file_path": "/work/a", "old_string": "a\nb\nc", "new_string": "a\nB\nB2\nc"});
        let diff = tool("Edit", input).2;
        let lines: Vec<_> = diff.iter().map(|l| (l.kind, l.text.as_str())).collect();
        use LineKind::*;
        assert_eq!(lines, [(Same, "a"), (Removed, "b"), (Added, "B"), (Added, "B2"), (Same, "c")]);
        // Repeated lines must not be counted from both ends.
        let input = json!({"file_path": "/work/a", "old_string": "x\nx", "new_string": "x\nx\nx"});
        assert_eq!(tool("Edit", input).2.len(), 3);
    }

    #[test]
    fn a_long_write_is_cut() {
        let content = "line\n".repeat(1000);
        let diff = tool("Write", json!({"file_path": "/work/a", "content": content})).2;
        assert_eq!(diff.len(), MAX_DIFF_LINES + 1);
        assert_eq!(diff[0].new, Some(1));
    }

    #[test]
    fn long_text_is_cut_between_characters() {
        let short = shorten(&"é".repeat(10_000), 100);
        assert!(short.starts_with('é') && short.ends_with('é') && short.contains("9900 characters"));
    }

    #[test]
    fn failures_are_told_apart() {
        let first = |text| failed(text).remove(0);
        for text in ["Failed to authenticate: OAuth session expired", "Not logged in · Please run /login"] {
            assert_eq!(first(text), Event::SignedOut);
        }
        assert_eq!(first("You've hit your session limit · resets 3:45pm"), Event::Limited { until: None });
        assert_eq!(first("Claude AI usage limit reached|1766570400"), Event::Limited { until: Some(1766570400) });
        for text in [
            "API Error: Server is temporarily limiting requests (not your usage limit)",
            "API Error: 529 Overloaded",
        ] {
            assert_eq!(first(text), Event::TurnDone { ok: false, message: text.into(), tokens: 0 });
        }
    }

    #[test]
    fn only_a_rejection_is_a_limit() {
        let mut s = stream();
        let info = |status, at: u64| json!({"type": "rate_limit_event", "rate_limit_info": {"status": status, "resetsAt": at}});
        assert_eq!(read(&mut s, info("allowed_warning", 5)), []);
        assert_eq!(read(&mut s, info("rejected", 1766570400000)), [Event::Limited { until: Some(1766570400) }]);
        assert_eq!(read(&mut s, info("rejected", 1766570400)), []);
    }

    #[test]
    fn odd_messages_are_harmless() {
        let mut s = stream();
        for line in ["", "hello", "[]", "null", "{}", r#"{"type":5}"#, r#"{"type":"assistant"}"#, r#"{"type":"new"}"#] {
            assert_eq!(s.line(line.as_bytes(), &AtomicBool::new(false)), [], "{line}");
        }
        assert_eq!(s.line(&[0xff, 0xfe, b'\n'], &AtomicBool::new(false)), []);
        let sub = json!({"type": "assistant", "parent_tool_use_id": "t", "message": {"content": [{"type": "text", "text": "x"}]}});
        assert_eq!(read(&mut s, sub), []);
    }

    #[test]
    fn mode_comes_from_settings() {
        let file = std::env::temp_dir().join(format!("gw-mode-{}.json", std::process::id()));
        std::fs::write(&file, r#"{"permissions": {"defaultMode": "plan"}}"#).unwrap();
        assert_eq!(mode_in(&file), "plan");
        std::fs::write(&file, "{ broken").unwrap();
        assert_eq!(mode_in(&file), ASKS, "an unreadable setting is not the freest one");
        std::fs::remove_file(&file).unwrap();
        assert_eq!(mode_in(&file), "auto");
    }

    #[test]
    fn a_request_nobody_answered_is_refused() {
        let mut s = stream();
        assert!(read(&mut s, json!({"type": "control_request", "request_id": "r", "request": {"subtype": "can_use_tool"}})).is_empty());
        let answer: Value = serde_json::from_str(&s.refusals[0]).unwrap();
        assert_eq!(answer["response"]["request_id"], "r");
        assert_eq!(answer["response"]["response"]["behavior"], "deny");
    }
}
