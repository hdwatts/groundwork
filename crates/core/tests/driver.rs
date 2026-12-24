//! Runs fake-claude through `Session` and `Bridge`. The hook and the MCP server are the real
//! helpers, started by fake-claude from the settings and MCP JSON the app would pass.

use groundwork_core::bridge::{self, Bridge, Request};
use groundwork_core::model::{Check, LineKind};
use groundwork_core::session::{Event, Session, Spec, Start};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-claude");
const ID: &str = "11111111-2222-4333-8444-555555555555";
const TOKEN: &str = "secret";
const PATIENCE: Duration = Duration::from_secs(20);

/// One ticket: a folder, a bridge that records what it is asked, and sessions.
struct Desk {
    dir: PathBuf,
    asked: Arc<Mutex<Vec<Request>>>,
    bridge: Option<Bridge>,
}

impl Desk {
    fn new(handler: impl Fn(&Request) -> Value + Send + Sync + 'static) -> Desk {
        let mut desk = Desk::alone();
        let seen = desk.asked.clone();
        let handler = move |request: Request| {
            seen.lock().unwrap().push(request.clone());
            handler(&request)
        };
        desk.bridge = Some(Bridge::listen(&desk.socket(), TOKEN, Arc::new(handler)).unwrap());
        desk
    }

    /// No app: sessions run without its hooks and MCP server.
    fn alone() -> Desk {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!("gw{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(dir.join("work")).unwrap();
        Desk { dir, asked: Arc::default(), bridge: None }
    }

    /// The app has no opinion about anything.
    fn quiet() -> Desk {
        Desk::new(|_| json!({}))
    }

    fn socket(&self) -> PathBuf {
        self.dir.join("s")
    }

    fn notes(&self) -> Option<String> {
        std::fs::read_to_string(self.dir.join("work/notes.txt")).ok()
    }

    fn spec(&self, start: Start, mode: &str) -> Spec {
        let app = self.bridge.is_some();
        Spec {
            claude: FAKE.into(),
            cwd: self.dir.join("work"),
            env: vec![("FAKE_CLAUDE_HOME".into(), self.dir.join("home").to_string_lossy().into())],
            start,
            mode: mode.into(),
            read_only: false,
            model: None,
            system: "Be brief.".into(),
            settings: if app { bridge::settings(Path::new(FAKE), &self.socket(), TOKEN, "7") } else { json!({}) },
            mcp: if app { bridge::mcp(Path::new(FAKE), &self.socket(), TOKEN, "7") } else { json!({}) },
        }
    }

    fn open(&self, spec: Spec) -> Talk {
        let (send, events) = channel();
        Talk { session: Session::start(spec, send).unwrap(), events }
    }

    fn start(&self) -> Talk {
        self.open(self.spec(Start::New(ID.into()), "auto"))
    }

    fn hooks(&self) -> Vec<Value> {
        let asked = self.asked.lock().unwrap();
        asked.iter().filter_map(|r| match r {
            Request::Hook { ticket, payload } => {
                assert_eq!(ticket, "7");
                Some(payload.clone())
            }
            _ => None,
        }).collect()
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Talk {
    session: Session,
    events: Receiver<Event>,
}

impl Talk {
    fn until(&self, last: impl Fn(&Event) -> bool) -> Vec<Event> {
        let mut events = vec![];
        let end = Instant::now() + PATIENCE;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let event = self.events.recv_timeout(left).unwrap_or_else(|e| panic!("{e} after {events:#?}"));
            events.push(event);
            if last(&events[events.len() - 1]) {
                return events;
            }
        }
    }

    fn turn(&self, text: &str) -> Vec<Event> {
        self.session.say(text).unwrap();
        self.until(|e| matches!(e, Event::TurnDone { .. }))
    }

    fn exit(&self) -> (Vec<Event>, Option<i32>, String) {
        let mut events = self.until(|e| matches!(e, Event::Exited { .. }));
        match events.pop() {
            Some(Event::Exited { code, stderr }) => (events, code, stderr),
            other => panic!("{other:?}"),
        }
    }
}

fn message(events: &[Event]) -> (bool, &str) {
    match events.last() {
        Some(Event::TurnDone { ok, message, .. }) => (*ok, message),
        other => panic!("{other:?}"),
    }
}

fn titles(events: &[Event]) -> Vec<&str> {
    events.iter().filter_map(|e| if let Event::Tool { title, .. } = e { Some(title.as_str()) } else { None }).collect()
}

fn decide(event: &str, allow: bool) -> Value {
    let word = if allow { "allow" } else { "deny" };
    match event {
        "PreToolUse" => json!({"hookSpecificOutput": {"hookEventName": event, "permissionDecision": word,
            "permissionDecisionReason": "Outside the ticket"}}),
        _ => json!({"hookSpecificOutput": {"hookEventName": event, "decision": {"behavior": word, "message": "Not now"}}}),
    }
}

/// Answers one event and has no opinion about the rest.
fn deciding(event: &'static str, allow: bool) -> Desk {
    Desk::new(move |r| match r {
        Request::Hook { payload, .. } if payload["hook_event_name"] == event => decide(event, allow),
        _ => json!({}),
    })
}

fn says(answer: &'static str) -> Desk {
    Desk::new(move |r| if matches!(r, Request::Ask { .. }) { json!(answer) } else { json!({}) })
}

#[test]
fn an_edit_changes_the_file_and_reads_well() {
    let desk = Desk::alone();
    let talk = desk.start();
    let events = talk.turn("Add a line");
    assert_eq!(events[0], Event::Started { mode: "auto".into(), model: "fake-model".into(), tools: false });
    assert_eq!(events[1], Event::Text("I'll add a line to notes.txt.".into()));
    let Event::Tool { id, title, diff, .. } = &events[2] else { panic!("{events:#?}") };
    assert_eq!(title, "Wrote notes.txt");
    assert_eq!((diff[0].kind, diff[0].text.as_str()), (LineKind::Added, "line 1"));
    assert!(matches!(&events[3], Event::ToolDone { id: done, ok: true, .. } if done == id));
    let end = Event::TurnDone { ok: true, message: "I added a line to notes.txt.".into(), tokens: 35 };
    assert_eq!(events.last(), Some(&end));
    assert_eq!(desk.notes().as_deref(), Some("line 1\n"));

    let events = talk.turn("Another");
    assert_eq!(titles(&events), ["Read notes.txt", "Edited notes.txt"]);
    assert!(!events.iter().any(|e| matches!(e, Event::Started { .. })));
    assert_eq!(desk.notes().as_deref(), Some("line 1\nline 2\n"));
}

#[test]
fn the_hook_sees_every_tool_before_it_runs() {
    let desk = Desk::quiet();
    desk.start().turn("fake:edit");
    let hooks = desk.hooks();
    assert_eq!(hooks.len(), 1);
    assert_eq!(hooks[0]["hook_event_name"], "PreToolUse");
    assert_eq!(hooks[0]["tool_name"], "Write");
    assert_eq!(hooks[0]["tool_input"]["content"], "line 1\n");
}

#[test]
fn a_denied_tool_does_not_run() {
    let desk = deciding("PreToolUse", false);
    let events = desk.start().turn("Add a line");
    assert!(events.iter().any(|e| matches!(e, Event::ToolDone { ok: false, output, .. } if output == "Outside the ticket")));
    assert_eq!(desk.notes(), None);
}

#[test]
fn permission_is_the_persons_to_give() {
    for (allow, notes) in [(true, Some("line 1\n")), (false, None)] {
        let desk = deciding("PermissionRequest", allow);
        let events = desk.start().turn("fake:permission");
        assert_eq!(desk.notes().as_deref(), notes, "{events:#?}");
        assert_eq!(desk.hooks().len(), 2);
    }
    let desk = deciding("PermissionRequest", true);
    desk.open(desk.spec(Start::New(ID.into()), "manual")).turn("Add a line");
    assert!(desk.notes().is_some());
}

#[test]
fn nothing_runs_when_the_app_is_gone() {
    let desk = Desk::alone();
    let mut spec = desk.spec(Start::New(ID.into()), "bypassPermissions");
    spec.settings = bridge::settings(Path::new(FAKE), &desk.socket(), TOKEN, "7");
    let events = desk.open(spec).turn("Add a line");
    assert!(
        events.iter().any(|e| matches!(e, Event::ToolDone { ok: false, output, .. } if output.contains("not running"))),
        "{events:#?}"
    );
    assert_eq!(desk.notes(), None);
}

/// Runs the hook helper as Claude Code does.
fn hook(socket: &Path, token: &str, input: &str) -> (Option<i32>, String) {
    let args = ["hook", "--socket", &socket.to_string_lossy(), "--token", token, "--ticket", "7"];
    let mut child = Command::new(FAKE).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn the_hook_helper_prints_exactly_one_json_object() {
    let desk = deciding("PreToolUse", true);
    let input = |event: &str| json!({"hook_event_name": event, "tool_name": "Bash", "tool_input": {}}).to_string();
    let ask = |socket: &Path, token: &str, event: &str| {
        let (code, out) = hook(socket, token, &input(event));
        assert_eq!(code, Some(0));
        serde_json::from_str::<Value>(&out).unwrap()["hookSpecificOutput"].clone()
    };
    let socket = desk.socket();
    assert_eq!(ask(&socket, TOKEN, "PreToolUse")["permissionDecision"], "allow");
    assert_eq!(hook(&socket, TOKEN, &input("PermissionRequest")).1, "{}\n");
    assert_eq!(ask(&socket, "wrong!", "PreToolUse")["permissionDecision"], "deny");
    assert_eq!(desk.asked.lock().unwrap().len(), 2);
}

#[test]
fn the_hook_helper_denies_without_the_app() {
    let nowhere = Path::new("/nowhere");
    let ask = |event: &str| {
        let (code, out) = hook(nowhere, TOKEN, &json!({"hook_event_name": event}).to_string());
        assert_eq!(code, Some(0));
        serde_json::from_str::<Value>(&out).unwrap()["hookSpecificOutput"].clone()
    };
    let answer = ask("PreToolUse");
    assert_eq!((&answer["hookEventName"], &answer["permissionDecision"]), (&json!("PreToolUse"), &json!("deny")));
    assert!(answer["permissionDecisionReason"].as_str().unwrap().contains("not running"));
    let answer = ask("PermissionRequest");
    assert_eq!((&answer["hookEventName"], &answer["decision"]["behavior"]), (&json!("PermissionRequest"), &json!("deny")));
    assert!(answer["decision"]["message"].as_str().unwrap().contains("not running"));
    assert_eq!(hook(nowhere, TOKEN, "not json").0, Some(2));
}

#[test]
fn a_handler_that_fails_denies() {
    for desk in [Desk::new(|_| panic!("a bug in the app")), Desk::new(|_| json!("not an object"))] {
        let (_, out) = hook(&desk.socket(), TOKEN, r#"{"hook_event_name":"PreToolUse"}"#);
        assert!(out.contains(r#""permissionDecision":"deny""#), "{out}");
    }
}

#[test]
fn only_the_person_can_open_the_socket() {
    let desk = Desk::quiet();
    let mode = std::fs::metadata(desk.socket()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    let handler = || Arc::new(|_: Request| json!({}));
    assert!(Bridge::listen(&desk.socket(), TOKEN, handler()).is_err(), "taken over while in use");
    // Left behind by a crash.
    let old = desk.dir.join("old");
    drop(std::os::unix::net::UnixListener::bind(&old).unwrap());
    let bridge = Bridge::listen(&old, TOKEN, handler()).unwrap();
    assert!(UnixStream::connect(&old).is_ok());
    drop(bridge);
    assert!(!old.exists());
}

#[test]
fn a_question_waits_for_its_answer() {
    let desk = Desk::new(|r| match r {
        Request::Ask { text, options, .. } => {
            assert_eq!(text, "Which rounding should invoices use?");
            std::thread::sleep(Duration::from_millis(300));
            json!(options[1].label)
        }
        _ => json!({}),
    });
    let events = desk.start().turn("fake:ask");
    assert_eq!(titles(&events)[0], "Asked: Which rounding should invoices use?");
    assert_eq!(message(&events), (true, "Done, with Half even."));
    assert!(desk.notes().is_some());
}

#[test]
fn a_read_only_session_shapes_without_changing_anything() {
    let desk = says("Half up");
    let mut spec = desk.spec(Start::New(ID.into()), "bypassPermissions");
    spec.read_only = true;
    let talk = desk.open(spec);
    let events = talk.turn("Round invoices");
    assert!(matches!(&events[0], Event::Started { mode, .. } if mode == "dontAsk"));
    assert_eq!(message(&events).1, "Ready to build, with Half up.");
    {
        let asked = desk.asked.lock().unwrap();
        let lines = asked.iter().find_map(|r| if let Request::Lines { lines, .. } = r { Some(lines) } else { None }).unwrap();
        assert_eq!(lines[0].check, Check::Command("test -f notes.txt".into()));
        assert!(asked.iter().any(|r| matches!(r, Request::Chose { text, .. } if text.contains("notes.txt"))));
    }
    talk.turn("fake:edit");
    assert_eq!(desk.notes(), None);
}

/// The MCP helper with its input and output, as Claude Code runs it.
struct Mcp {
    child: std::process::Child,
    stdin: Option<std::process::ChildStdin>,
    lines: std::io::Lines<BufReader<std::process::ChildStdout>>,
}

impl Mcp {
    fn start(socket: &Path) -> Mcp {
        let entry = bridge::mcp(Path::new(FAKE), socket, TOKEN, "7")["mcpServers"]["groundwork"].clone();
        let args = entry["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap());
        let mut child = Command::new(FAKE).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        Mcp { stdin: child.stdin.take(), child, lines }
    }

    fn send(&mut self, id: Value, method: &str, params: Value) {
        let message = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin.as_mut().unwrap(), "{message}").unwrap();
    }

    fn next(&mut self) -> Value {
        serde_json::from_str(&self.lines.next().unwrap().unwrap()).unwrap()
    }

    fn close(mut self) {
        drop(self.stdin.take());
        assert_eq!(self.child.wait().unwrap().code(), Some(0));
    }
}

fn question() -> Value {
    let options = json!([{"label": "Yes", "detail": ""}, {"label": "No", "detail": ""}]);
    json!({"name": "ask", "arguments": {"text": "Go?", "options": options}})
}

#[test]
fn the_mcp_helper_speaks_the_protocol() {
    let mut mcp = Mcp::start(Path::new("/nowhere"));
    mcp.send(json!(0), "initialize", json!({"protocolVersion": "2025-06-18"}));
    assert_eq!(mcp.next()["result"]["protocolVersion"], "2025-06-18");
    mcp.send(json!(1), "initialize", json!({"protocolVersion": "2099-01-01"}));
    assert_eq!(mcp.next()["result"]["protocolVersion"], "2025-11-25");
    // A notification gets no answer, so the next line answers the list.
    writeln!(mcp.stdin.as_mut().unwrap(), r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#).unwrap();
    mcp.send(json!("list"), "tools/list", json!({}));
    let list = mcp.next();
    assert_eq!(list["id"], "list");
    let names: Vec<_> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].clone()).collect();
    assert_eq!(names, ["ask", "done_when", "chose"]);
    mcp.send(json!(2), "resources/list", json!({}));
    assert_eq!(mcp.next()["error"]["code"], -32601);
    mcp.send(json!(3), "tools/call", json!({"name": "nope"}));
    assert_eq!(mcp.next()["error"]["code"], -32602);
    writeln!(mcp.stdin.as_mut().unwrap(), "oops").unwrap();
    assert_eq!(mcp.next()["error"]["code"], -32700);
    mcp.send(json!(4), "tools/call", question());
    let answer = mcp.next();
    assert_eq!((&answer["id"], &answer["result"]["isError"]), (&json!(4), &json!(true)));
    assert!(answer["result"]["content"][0]["text"].as_str().unwrap().contains("not running"));
    mcp.close();
}

#[test]
fn ping_is_answered_while_a_question_is_open() {
    let desk = Desk::new(|_| {
        std::thread::sleep(Duration::from_millis(700));
        json!("Yes")
    });
    let mut mcp = Mcp::start(&desk.socket());
    mcp.send(json!("q"), "tools/call", question());
    mcp.send(json!(2), "ping", json!({}));
    assert_eq!(mcp.next(), json!({"jsonrpc": "2.0", "id": 2, "result": {}}));
    let answer = mcp.next();
    assert_eq!((&answer["id"], &answer["result"]["content"][0]["text"]), (&json!("q"), &json!("Yes")));
    mcp.close();
}

#[test]
fn a_session_goes_on_after_a_resume() {
    let desk = Desk::alone();
    let talk = desk.start();
    talk.turn("fake:recall one");
    talk.turn("fake:recall two");
    talk.session.stop();
    assert_eq!(talk.exit().1, Some(143));
    assert!(talk.session.say("hello?").is_err());

    let talk = desk.open(desk.spec(Start::Resume(ID.into()), "plan"));
    let events = talk.turn("fake:recall three");
    assert!(matches!(&events[0], Event::Started { mode, .. } if mode == "plan"));
    assert_eq!(message(&events).1, "You said: fake:recall one | fake:recall two | fake:recall three");
}

#[test]
fn resuming_nothing_says_why() {
    let desk = Desk::alone();
    let talk = desk.open(desk.spec(Start::Resume(ID.into()), "auto"));
    let (events, code, stderr) = talk.exit();
    assert_eq!((events.len(), code), (0, Some(1)));
    assert!(stderr.contains("No conversation found"), "{stderr}");
}

#[test]
fn an_expired_login_is_signed_out() {
    let desk = Desk::alone();
    let events = desk.start().turn("fake:signed-out");
    assert_eq!(events[1], Event::SignedOut);
    assert_eq!(events.len(), 3, "the error is not something Claude said: {events:#?}");
    assert!(!message(&events).0);
}

#[test]
fn a_usage_limit_is_reported_once() {
    let desk = Desk::alone();
    let talk = desk.start();
    let limits = |events: Vec<Event>| -> Vec<Option<u64>> {
        events.iter().filter_map(|e| if let Event::Limited { until } = e { Some(*until) } else { None }).collect()
    };
    let found = limits(talk.turn("fake:limit"));
    assert!(matches!(found[..], [Some(until)] if until > 1_700_000_000), "{found:?}");
    assert_eq!(limits(talk.turn("fake:limit-text")), [None]);
}

#[test]
fn an_api_error_ends_the_turn() {
    let desk = Desk::alone();
    let events = desk.start().turn("fake:api-error");
    assert_eq!(events.len(), 2);
    assert_eq!(message(&events), (false, "API Error: 529 Overloaded"));
}

#[test]
fn a_crash_is_an_exit_with_its_error() {
    let desk = Desk::alone();
    let talk = desk.start();
    talk.session.say("fake:crash").unwrap();
    let (events, code, stderr) = talk.exit();
    assert_eq!(code, Some(1));
    assert!(stderr.starts_with("TypeError"), "{stderr}");
    assert_eq!(titles(&events), ["Ran cargo test"]);
    assert!(!events.iter().any(|e| matches!(e, Event::TurnDone { .. })));
    let talk = desk.open(desk.spec(Start::Resume(ID.into()), "auto"));
    assert!(message(&talk.turn("Go on")).0);
}

#[test]
fn a_slow_turn_hears_you_and_can_be_interrupted() {
    let desk = Desk::alone();
    let talk = desk.start();
    talk.session.say("fake:slow").unwrap();
    talk.until(|e| matches!(e, Event::Tool { .. }));
    talk.session.say("Hurry").unwrap();
    talk.until(|e| *e == Event::Text("You also said: Hurry".into()));
    let asked = Instant::now();
    talk.session.interrupt();
    let (events, ..) = talk.exit();
    assert_eq!(message(&events), (false, "Stopped"));
    assert!(asked.elapsed() < Duration::from_secs(2));

    let talk = desk.open(desk.spec(Start::Resume(ID.into()), "auto"));
    assert_eq!(message(&talk.turn("fake:recall")).1, "You said: fake:slow | Hurry | fake:recall");
}

#[test]
fn an_interrupt_may_leave_the_program_running() {
    let desk = Desk::alone();
    let mut spec = desk.spec(Start::New(ID.into()), "auto");
    spec.env.push(("FAKE_CLAUDE_STAY".into(), "1".into()));
    let talk = desk.open(spec);
    talk.session.say("fake:slow").unwrap();
    talk.until(|e| matches!(e, Event::Tool { .. }));
    talk.session.interrupt();
    assert_eq!(message(&talk.until(|e| matches!(e, Event::TurnDone { .. }))), (false, "Stopped"));
    assert_eq!(message(&talk.turn("fake:api-error")).1, "API Error: 529 Overloaded");
}

#[test]
fn a_stuck_program_is_killed() {
    let desk = Desk::alone();
    let Talk { session, events } = desk.start();
    session.say("fake:stuck").unwrap();
    while events.recv_timeout(PATIENCE).unwrap() != Event::Text("Ignoring you.".into()) {}
    let asked = Instant::now();
    drop(session);
    assert_eq!(events.recv_timeout(PATIENCE).unwrap(), Event::Exited { code: None, stderr: String::new() });
    let took = asked.elapsed().as_secs_f32();
    assert!((2.5..6.0).contains(&took), "{took}");
}

#[test]
fn garbage_is_skipped() {
    let desk = Desk::alone();
    let events = desk.start().turn("fake:garbage");
    assert_eq!(events.len(), 6, "{events:#?}");
    assert_eq!(desk.notes().as_deref(), Some("line 1\n"));
}

#[test]
fn a_subagent_is_not_claude() {
    let desk = Desk::alone();
    let events = desk.start().turn("fake:agent");
    assert_eq!(titles(&events), ["Started an agent: Look around"]);
    assert!(!format!("{events:?}").contains("SUBAGENT"));
}
