//! The socket between the app and the two helpers that `claude` starts: the hook and
//! the MCP server. Also the JSON that tells `claude` to start them.
//!
//! Formats: code.claude.com/docs/en/hooks.md, mcp.md, and modelcontextprotocol.io.
//!
//! On the socket each connection carries one line each way. To the app:
//! `{"token", "ticket", "kind", ...}`. Back: `{"ok": value}` or `{"error": text}`.

use crate::model::{Check, Choice, Line, Outcome, TicketId};
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

/// How long a person may take to answer.
const WAIT_SECONDS: u64 = 86_400;
/// On macOS, with the closing zero.
const MAX_SOCKET_PATH: usize = 104;
const MAX_REQUEST: u64 = 64 * 1024 * 1024;
/// Newest first.
const MCP_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

#[derive(Clone, Debug)]
pub enum Request {
    /// The answer goes to Claude Code as it is. An empty object means "no opinion".
    Hook { ticket: TicketId, payload: Value },
    /// The answer is the chosen label, or null if the question was withdrawn.
    Ask { ticket: TicketId, text: String, options: Vec<Choice> },
    /// For this and `Chose`, a string answer is passed to Claude and anything else means "noted".
    Lines { ticket: TicketId, lines: Vec<Line> },
    Chose { ticket: TicketId, text: String },
}

type Handler = Arc<dyn Fn(Request) -> Value + Send + Sync>;

pub struct Bridge {
    socket: PathBuf,
    closing: Arc<AtomicBool>,
}

impl Bridge {
    pub fn listen(socket: &Path, token: &str, handler: Handler) -> Result<Bridge> {
        if token.is_empty() {
            bail!("the bridge needs a token");
        }
        if socket.as_os_str().len() >= MAX_SOCKET_PATH {
            bail!("the socket path is too long: {}", socket.display());
        }
        if socket.exists() {
            if UnixStream::connect(socket).is_ok() {
                bail!("another copy of the app is using {}", socket.display());
            }
            std::fs::remove_file(socket).with_context(|| format!("could not replace {}", socket.display()))?;
        }
        let listener =
            UnixListener::bind(socket).with_context(|| format!("could not listen on {}", socket.display()))?;
        std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o600))?;

        let bridge = Bridge { socket: socket.to_path_buf(), closing: Arc::default() };
        let (closing, token) = (bridge.closing.clone(), token.to_string());
        thread::spawn(move || {
            for stream in listener.incoming() {
                if closing.load(Ordering::Relaxed) {
                    return;
                }
                let Ok(stream) = stream else {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                };
                let (token, handler) = (token.clone(), handler.clone());
                // If the handler panics the connection closes, and the helper denies.
                thread::spawn(move || answer(stream, &token, &handler));
            }
        });
        Ok(bridge)
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.closing.store(true, Ordering::Relaxed);
        // Wakes the thread that is accepting.
        let _ = UnixStream::connect(&self.socket);
        let _ = std::fs::remove_file(&self.socket);
    }
}

fn answer(mut stream: UnixStream, token: &str, handler: &Handler) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let reply = match receive(&stream, token) {
        Ok(request) => json!({ "ok": handler(request) }),
        Err(e) => json!({ "error": format!("{e:#}") }),
    };
    let _ = stream.write_all(format!("{reply}\n").as_bytes());
}

fn receive(stream: &UnixStream, token: &str) -> Result<Request> {
    let mut line = Vec::new();
    BufReader::new(stream).take(MAX_REQUEST).read_until(b'\n', &mut line)?;
    let m: Value = serde_json::from_slice(&line).context("not a request")?;
    if !same(m["token"].as_str().unwrap_or_default(), token) {
        bail!("wrong token");
    }
    let ticket = text(&m, "ticket")?;
    Ok(match m["kind"].as_str() {
        Some("hook") => Request::Hook { ticket, payload: m["payload"].clone() },
        Some("ask") => {
            Request::Ask { ticket, text: text(&m, "text")?, options: serde_json::from_value(m["options"].clone())? }
        }
        Some("lines") => Request::Lines { ticket, lines: serde_json::from_value(m["lines"].clone())? },
        Some("chose") => Request::Chose { ticket, text: text(&m, "text")? },
        _ => bail!("unknown request"),
    })
}

/// Takes the same time wherever the first difference is.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| std::hint::black_box(d | (x ^ y))) == 0
}

fn text(m: &Value, key: &str) -> Result<String> {
    match m[key].as_str().map(str::trim) {
        Some(t) if !t.is_empty() => Ok(t.to_string()),
        _ => Err(anyhow!("`{key}` must be a text")),
    }
}

pub fn settings(app: &Path, socket: &Path, token: &str, ticket: &str) -> Value {
    let hook = json!([{ "hooks": [{
        "type": "command",
        "command": app.to_string_lossy(),
        "args": arguments("hook", socket, token, ticket),
        "timeout": WAIT_SECONDS,
        "onFailure": "block",
    }] }]);
    json!({
        "hooks": { "PreToolUse": hook, "PermissionRequest": hook },
        // Asking the person must not itself need permission, also in `dontAsk`.
        "permissions": { "allow": ["mcp__groundwork__*"] },
        // Off by default with `-p`, unless the person turned it on. A question has to block.
        "env": { "CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS": "0" },
    })
}

pub fn mcp(app: &Path, socket: &Path, token: &str, ticket: &str) -> Value {
    json!({ "mcpServers": { "groundwork": {
        "type": "stdio",
        "command": app.to_string_lossy(),
        "args": arguments("mcp", socket, token, ticket),
        // Milliseconds. Also raises the idle limit, which is 30 minutes for stdio servers.
        "timeout": WAIT_SECONDS * 1000,
        // Otherwise Claude has to search for the tools before it can use them.
        "alwaysLoad": true,
    } } })
}

fn arguments(helper: &str, socket: &Path, token: &str, ticket: &str) -> Value {
    json!([helper, "--socket", socket.to_string_lossy(), "--token", token, "--ticket", ticket])
}

/// Runs the helper that [`settings`] or [`mcp`] asked for and returns its exit code.
/// `None` if these are not a helper's arguments. `args` are without the program's name.
pub fn helper(args: impl IntoIterator<Item = OsString>) -> Option<i32> {
    let args: Vec<OsString> = args.into_iter().collect();
    let run = match args.first()?.to_str()? {
        "hook" => run_hook,
        "mcp" => run_mcp,
        _ => return None,
    };
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let (Some(socket), Some(token), Some(ticket)) = (value("--socket"), value("--token"), value("--ticket")) else {
        eprintln!("groundwork: missing --socket, --token or --ticket");
        return Some(2);
    };
    Some(run(Path::new(socket), &token.to_string_lossy(), &ticket.to_string_lossy()))
}

/// Asks the app. Waits as long as it takes.
fn call(socket: &Path, token: &str, ticket: &str, mut request: Value) -> Result<Value> {
    request["token"] = token.into();
    request["ticket"] = ticket.into();
    let mut stream = UnixStream::connect(socket).context("Groundwork is not running")?;
    stream.write_all(format!("{request}\n").as_bytes()).context("Groundwork is not reading")?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).context("Groundwork did not answer")?;
    let mut reply: Value = serde_json::from_str(&line).context("Groundwork did not answer")?;
    if let Some(error) = reply["error"].as_str() {
        bail!("Groundwork refused: {error}");
    }
    reply.get_mut("ok").map(Value::take).context("Groundwork did not answer")
}

pub fn run_hook(socket: &Path, token: &str, ticket: &str) -> i32 {
    let mut input = Vec::new();
    let read = std::io::stdin().read_to_end(&mut input);
    let payload = match read.map_err(anyhow::Error::from).and_then(|_| Ok(serde_json::from_slice::<Value>(&input)?)) {
        Ok(payload) => payload,
        Err(e) => {
            // Without the event's name there is no JSON to answer with. 2 blocks the tool.
            eprintln!("Groundwork could not read the hook input: {e}");
            return 2;
        }
    };
    let event = payload["hook_event_name"].as_str().unwrap_or_default().to_string();
    let reply = call(socket, token, ticket, json!({ "kind": "hook", "payload": payload })).and_then(|r| {
        if r.is_object() { Ok(r) } else { bail!("Groundwork gave no usable answer") }
    });
    let output = reply.unwrap_or_else(|e| denial(&event, &format!("{e:#}. Nothing was changed.")));
    match writeln!(std::io::stdout(), "{output}") {
        Ok(()) => 0,
        Err(_) => 2,
    }
}

fn denial(event: &str, reason: &str) -> Value {
    match event {
        "PreToolUse" => json!({ "hookSpecificOutput": {
            "hookEventName": event, "permissionDecision": "deny", "permissionDecisionReason": reason } }),
        "PermissionRequest" => json!({ "hookSpecificOutput": {
            "hookEventName": event, "decision": { "behavior": "deny", "message": reason } } }),
        _ => json!({}),
    }
}

/// Each tool call has its own thread, so `ping` is answered while a question is open.
pub fn run_mcp(socket: &Path, token: &str, ticket: &str) -> i32 {
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let send = move |message: Value| {
        let mut out = out.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = writeln!(out, "{message}").and_then(|()| out.flush());
    };
    for line in std::io::stdin().lock().split(b'\n') {
        let Ok(line) = line else { return 1 };
        if line.trim_ascii().is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_slice::<Value>(&line) else {
            send(failure(Value::Null, -32700, "not JSON"));
            continue;
        };
        // Without an id it is a notification. Without a method it is an answer, and we ask nothing.
        let (Some(id), Some(method)) = (message.get("id").cloned(), message["method"].as_str()) else { continue };
        let params = &message["params"];
        match method {
            "initialize" => send(success(id, initialize(params))),
            "ping" => send(success(id, json!({}))),
            "tools/list" => send(success(id, json!({ "tools": tools() }))),
            "tools/call" => {
                let name = params["name"].as_str().unwrap_or_default().to_string();
                if !tools().as_array().is_some_and(|all| all.iter().any(|t| t["name"] == name.as_str())) {
                    send(failure(id, -32602, &format!("unknown tool: {name}")));
                    continue;
                }
                let arguments = params["arguments"].clone();
                let (send, socket) = (send.clone(), socket.to_path_buf());
                let (token, ticket) = (token.to_string(), ticket.to_string());
                thread::spawn(move || {
                    let result = use_tool(&name, &arguments, |request| call(&socket, &token, &ticket, request));
                    let (text, failed) = match result {
                        Ok(text) => (text, false),
                        Err(e) => (format!("{e:#}"), true),
                    };
                    let content = json!([{ "type": "text", "text": text }]);
                    send(success(id, json!({ "content": content, "isError": failed })));
                });
            }
            _ => send(failure(id, -32601, &format!("unknown method: {method}"))),
        }
    }
    0
}

fn success(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn failure(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn initialize(params: &Value) -> Value {
    let asked = params["protocolVersion"].as_str().unwrap_or_default();
    let version = MCP_VERSIONS.into_iter().find(|v| *v == asked).unwrap_or(MCP_VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "groundwork", "version": env!("CARGO_PKG_VERSION") },
        "instructions": "Reaches the person you work for. Use `ask` when a choice changes what they get, \
            `chose` for a small choice you made yourself, and `done_when` to propose how the finished work is checked.",
    })
}

fn tools() -> Value {
    let text = |description: &str| json!({ "type": "string", "description": description });
    json!([
        {
            "name": "ask",
            "description": "Ask the person one question and wait for the answer. Returns the label they chose.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": text("The question, in one sentence."),
                    "options": {
                        "type": "array", "minItems": 2, "maxItems": 4,
                        "items": {
                            "type": "object",
                            "properties": {
                                "label": text("A few words. Must differ from the other labels."),
                                "detail": text("What choosing it means, in one sentence."),
                            },
                            "required": ["label", "detail"],
                        },
                    },
                },
                "required": ["text", "options"],
            },
        },
        {
            "name": "done_when",
            "description": "Propose the full list of lines that show the work is finished. Replaces an earlier list.",
            "inputSchema": {
                "type": "object",
                "properties": { "lines": {
                    "type": "array", "minItems": 1,
                    "items": {
                        "type": "object",
                        "properties": {
                            "text": text("One thing that is true when the work is finished."),
                            "command": text("Shell command, run in the project folder, that succeeds only if it is true. Leave out if there is none."),
                        },
                        "required": ["text"],
                    },
                } },
                "required": ["lines"],
            },
        },
        {
            "name": "chose",
            "description": "Record one small choice you made without asking. Does not wait.",
            "inputSchema": {
                "type": "object",
                "properties": { "text": text("What you chose, and why if it is not obvious, in one sentence.") },
                "required": ["text"],
            },
        },
    ])
}

fn use_tool(name: &str, input: &Value, call: impl Fn(Value) -> Result<Value>) -> Result<String> {
    let noted = |reply: Value| reply.as_str().unwrap_or("Noted.").to_string();
    match name {
        "ask" => {
            let options = input["options"].as_array().map(Vec::as_slice).unwrap_or_default();
            if !(2..=4).contains(&options.len()) {
                bail!("`options` must have 2 to 4 entries");
            }
            let options = options
                .iter()
                .map(|o| Ok(Choice { label: text(o, "label")?, detail: o["detail"].as_str().unwrap_or_default().into() }))
                .collect::<Result<Vec<_>>>()?;
            if (1..options.len()).any(|i| options[..i].iter().any(|o| o.label == options[i].label)) {
                bail!("the labels must differ");
            }
            let reply = call(json!({ "kind": "ask", "text": text(input, "text")?, "options": options }))?;
            reply.as_str().map(String::from).context("The question was withdrawn without an answer.")
        }
        "done_when" => {
            let lines = input["lines"].as_array().map(Vec::as_slice).unwrap_or_default();
            if lines.is_empty() {
                bail!("`lines` must have at least one entry");
            }
            let lines = lines
                .iter()
                .map(|l| {
                    let check = text(l, "command").map_or(Check::None, Check::Command);
                    Ok(Line { text: text(l, "text")?, check, result: Outcome::NotRun })
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(noted(call(json!({ "kind": "lines", "lines": lines }))?))
        }
        "chose" => Ok(noted(call(json!({ "kind": "chose", "text": text(input, "text")? }))?)),
        _ => bail!("unknown tool: {name}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_compared_whole() {
        assert!(same("abc", "abc"));
        for other in ["", "ab", "abd", "xbc", "abcd"] {
            assert!(!same("abc", other));
        }
    }

    #[test]
    fn a_connection_is_answered_only_with_the_token() {
        let ask = |line: &str| -> Value {
            let (mut ours, theirs) = UnixStream::pair().unwrap();
            ours.write_all(format!("{line}\n").as_bytes()).unwrap();
            let handler: Handler = Arc::new(|request| match request {
                Request::Hook { ticket, payload } => json!({ "ticket": ticket, "payload": payload }),
                other => panic!("{other:?}"),
            });
            answer(theirs, "secret", &handler);
            let mut reply = String::new();
            ours.read_to_string(&mut reply).unwrap();
            serde_json::from_str(&reply).unwrap()
        };
        let good = json!({"token": "secret", "ticket": "7", "kind": "hook", "payload": {"a": 1}});
        assert_eq!(ask(&good.to_string()), json!({"ok": {"ticket": "7", "payload": {"a": 1}}}));
        for (key, value) in [("token", json!("wrong!")), ("token", Value::Null), ("kind", json!("x")), ("ticket", json!(""))] {
            let mut bad = good.clone();
            bad[key] = value;
            assert!(ask(&bad.to_string())["error"].is_string(), "{key}");
        }
        assert!(ask("garbage")["error"].is_string());
    }

    #[test]
    fn bad_tool_input_never_reaches_the_app() {
        let option = |label: &str| json!({"label": label, "detail": ""});
        let five: Vec<Value> = (0..5).map(|i| option(&i.to_string())).collect();
        for (name, input) in [
            ("ask", json!({"text": "Which?", "options": [option("a")]})),
            ("ask", json!({"text": "Which?", "options": five})),
            ("ask", json!({"text": "Which?", "options": [option("a"), option("a")]})),
            ("ask", json!({"text": " ", "options": [option("a"), option("b")]})),
            ("done_when", json!({"lines": []})),
            ("done_when", json!({"lines": [{"command": "true"}]})),
            ("chose", Value::Null),
        ] {
            assert!(use_tool(name, &input, |_| panic!("called")).is_err(), "{name} {input}");
        }
    }

    #[test]
    fn a_line_without_a_command_has_no_check() {
        let input = json!({"lines": [{"text": "Builds", "command": "true"}, {"text": "Looks right"}]});
        let said = use_tool("done_when", &input, |request| {
            let lines: Vec<Line> = serde_json::from_value(request["lines"].clone()).unwrap();
            assert_eq!(lines[0].check, Check::Command("true".into()));
            assert_eq!(lines[1].check, Check::None);
            Ok(Value::Null)
        });
        assert_eq!(said.unwrap(), "Noted.");
    }

    #[test]
    fn hooks_wait_a_day_and_fail_closed() {
        let s = settings(Path::new("/My App/gw"), Path::new("/s"), "tok", "7");
        for event in ["PreToolUse", "PermissionRequest"] {
            let hook = &s["hooks"][event][0]["hooks"][0];
            assert_eq!(hook["command"], "/My App/gw");
            assert_eq!(hook["args"], json!(["hook", "--socket", "/s", "--token", "tok", "--ticket", "7"]));
            assert_eq!((&hook["timeout"], &hook["onFailure"]), (&json!(86_400), &json!("block")));
        }
        let m = mcp(Path::new("/gw"), Path::new("/s"), "tok", "7");
        assert_eq!(m["mcpServers"]["groundwork"]["timeout"], 86_400_000);
    }
}
