//! The socket between the app and the hook that `claude` starts. Also the JSON that tells
//! `claude` to start it.
//!
//! Format: code.claude.com/docs/en/hooks.md.
//!
//! On the socket each connection carries one line each way. To the app:
//! `{"token", "ticket", "kind", ...}`. Back: `{"ok": value}` or `{"error": text}`.

use crate::model::TicketId;
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// How long a person may take to answer.
const WAIT_SECONDS: u64 = 86_400;
/// On macOS, with the closing zero.
const MAX_SOCKET_PATH: usize = 104;
const MAX_REQUEST: u64 = 64 * 1024 * 1024;

/// A hook's input. The answer goes to Claude Code as it is. An empty object means "no opinion".
#[derive(Clone, Debug)]
pub struct Request {
    pub ticket: TicketId,
    pub payload: Value,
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
    if m["kind"] != "hook" {
        bail!("unknown request");
    }
    Ok(Request { ticket: text(&m, "ticket")?, payload: m["payload"].clone() })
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
    })
}

fn arguments(helper: &str, socket: &Path, token: &str, ticket: &str) -> Value {
    json!([helper, "--socket", socket.to_string_lossy(), "--token", token, "--ticket", ticket])
}

/// Runs the helper that [`settings`] asked for and returns its exit code.
/// `None` if these are not a helper's arguments. `args` are without the program's name.
pub fn helper(args: impl IntoIterator<Item = OsString>) -> Option<i32> {
    let args: Vec<OsString> = args.into_iter().collect();
    let run = match args.first()?.to_str()? {
        "hook" => run_hook,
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
            let handler: Handler = Arc::new(|r| json!({ "ticket": r.ticket, "payload": r.payload }));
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
    fn hooks_wait_a_day_and_fail_closed() {
        let s = settings(Path::new("/My App/gw"), Path::new("/s"), "tok", "7");
        for event in ["PreToolUse", "PermissionRequest"] {
            let hook = &s["hooks"][event][0]["hooks"][0];
            assert_eq!(hook["command"], "/My App/gw");
            assert_eq!(hook["args"], json!(["hook", "--socket", "/s", "--token", "tok", "--ticket", "7"]));
            assert_eq!((&hook["timeout"], &hook["onFailure"]), (&json!(86_400), &json!("block")));
        }
    }
}
