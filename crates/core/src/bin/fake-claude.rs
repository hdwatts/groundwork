//! Stands in for `claude -p` with stream-json in and out. Costs nothing and needs no login.
//!
//! Put `fake:<name>` anywhere in a message, or set FAKE_CLAUDE_SCENARIO:
//!
//! edit        changes notes.txt in the working folder (the default)
//! bash        runs a harmless command
//! permission  as edit, but Claude Code wants permission whatever the mode
//! ask         asks through the MCP server, then edits
//! shape       asks, proposes Done when, records a choice (the default with --tools)
//! recall      says what it was told so far, also before a resume
//! agent       a subagent does the work
//! slow        works for a minute. Interrupt it, or talk to it
//! stuck       ignores everything but SIGKILL
//! crash       dies in the middle of a tool call
//! garbage     edits, between lines that are not JSON or not known
//! signed-out, limit, limit-text, api-error    fail as their names say
//!
//! Hooks from --settings run for every tool, as in the real one. Sessions are remembered in
//! FAKE_CLAUDE_HOME. SIGINT ends the turn and the program; with FAKE_CLAUDE_STAY only the turn.
//! Started as `fake-claude hook …` or `fake-claude mcp …` it is the app's helper.

use groundwork_core::bridge;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio, exit};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static COUNT: AtomicU64 = AtomicU64::new(1);
const TICK: Duration = Duration::from_millis(20);

unsafe extern "C" {
    fn signal(signal: i32, handler: usize) -> usize;
    fn _exit(code: i32) -> !;
}

extern "C" fn on_interrupt(_: i32) {
    INTERRUPTED.store(true, Ordering::Relaxed);
}

extern "C" fn on_terminate(_: i32) {
    // SAFETY: allowed in a signal handler, unlike `exit`.
    unsafe { _exit(143) }
}

enum End {
    Interrupted,
    /// Status, kind and text of an API error.
    Api(u16, &'static str, String),
}

type Turn<T> = Result<T, End>;

struct Fake {
    session: String,
    cwd: PathBuf,
    mode: String,
    model: String,
    settings: Value,
    /// Built-in tools, when limited with --tools.
    tools: Option<Vec<String>>,
    servers: Vec<Server>,
    said: Vec<String>,
    memory: PathBuf,
    input: Receiver<String>,
}

struct Server {
    name: String,
    timeout: Duration,
    tools: Vec<String>,
    stdin: ChildStdin,
    answers: Receiver<Value>,
    _child: Child,
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    exit(1)
}

fn emit(mut message: Value, session: &str) {
    message["session_id"] = session.into();
    message["uuid"] = format!("00000000-0000-4000-8000-{:012}", COUNT.fetch_add(1, Ordering::Relaxed)).into();
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{message}").and_then(|()| out.flush()).is_err() {
        exit(0);
    }
}

fn raw(bytes: &[u8]) {
    let _ = std::io::stdout().lock().write_all(bytes);
}

fn main() {
    if let Some(code) = bridge::helper(std::env::args_os().skip(1)) {
        exit(code);
    }
    // SAFETY: both handlers only do what is allowed in one.
    unsafe {
        signal(2, on_interrupt as *const () as usize);
        signal(15, on_terminate as *const () as usize);
    }
    let mut fake = start();
    loop {
        match fake.input.recv_timeout(TICK) {
            Ok(text) => fake.turn(text),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if INTERRUPTED.swap(false, Ordering::Relaxed) && std::env::var_os("FAKE_CLAUDE_STAY").is_none() {
            return;
        }
    }
}

fn start() -> Fake {
    let mut args = std::env::args().skip(1).peekable();
    let mut flags: Vec<(String, String)> = vec![];
    while let Some(flag) = args.next() {
        let value = match flag.as_str() {
            "--version" => {
                println!("2.1.336 (Claude Code)");
                exit(0)
            }
            "-p" | "--print" | "--verbose" => String::new(),
            "--input-format" | "--output-format" | "--permission-mode" | "--settings" | "--mcp-config"
            | "--append-system-prompt" | "--model" | "--session-id" | "--resume" | "--tools" => {
                args.next().unwrap_or_else(|| fail(&format!("error: option '{flag}' argument missing")))
            }
            _ => fail(&format!("error: unknown option '{flag}'")),
        };
        flags.push((flag, value));
    }
    let flag = |name: &str| flags.iter().find(|(f, _)| f == name).map(|(_, v)| v.clone());
    let config = |name: &str| match flag(name) {
        Some(text) => serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("Error: {name} is not JSON: {e}"))),
        None => Value::Null,
    };

    if flag("-p").or(flag("--print")).is_none()
        || flag("--input-format").as_deref() != Some("stream-json")
        || flag("--output-format").as_deref() != Some("stream-json")
    {
        fail("fake-claude: only -p with stream-json in and out");
    }
    if flag("--verbose").is_none() {
        fail("Error: When using --print, --output-format=stream-json requires --verbose");
    }
    let mode = flag("--permission-mode").unwrap_or_else(|| "default".into());
    if !["acceptEdits", "auto", "bypassPermissions", "manual", "default", "dontAsk", "plan"].contains(&mode.as_str()) {
        fail(&format!("error: option '--permission-mode <mode>' argument '{mode}' is invalid."));
    }

    let home = std::env::var_os("FAKE_CLAUDE_HOME")
        .map_or_else(|| std::env::temp_dir().join("fake-claude"), PathBuf::from);
    let _ = std::fs::create_dir_all(&home);
    let file = |id: &str| home.join(format!("{id}.json"));
    let (session, said) = match (flag("--session-id"), flag("--resume")) {
        (Some(_), Some(_)) => fail("Error: --session-id cannot be used with --resume unless --fork-session is given."),
        (Some(id), None) if !is_uuid(&id) => fail("Error: Invalid session ID. Must be a valid UUID."),
        (Some(id), None) if file(&id).exists() => fail(&format!("Error: Session ID {id} is already in use.")),
        (Some(id), None) => (id, vec![]),
        (None, Some(id)) => match std::fs::read(file(&id)).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
            Some(said) if is_uuid(&id) => (id, said),
            _ => fail(&format!("No conversation found with session ID: {id}")),
        },
        (None, None) => fail("fake-claude: needs --session-id or --resume"),
    };

    let (send, input) = mpsc::channel();
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { return };
            let message: Value = serde_json::from_str(&line)
                .unwrap_or_else(|e| fail(&format!("Error parsing streaming input line: {e}")));
            if message["type"] != "user" || message["message"]["role"] != "user" {
                fail("Error: Expected message role 'user'");
            }
            let content = &message["message"]["content"];
            let text = content.as_str().or(content[0]["text"].as_str()).unwrap_or_default();
            if send.send(text.to_string()).is_err() {
                return;
            }
        }
    });

    let servers = config("--mcp-config")["mcpServers"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(name, entry)| Server::start(name, entry))
        .collect();
    Fake {
        memory: file(&session),
        session,
        cwd: std::env::current_dir().unwrap_or_else(|e| fail(&e.to_string())),
        mode: if mode == "manual" { "default".into() } else { mode },
        model: flag("--model").unwrap_or_else(|| "fake-model".into()),
        settings: config("--settings"),
        tools: flag("--tools").map(|t| t.split(',').map(String::from).collect()),
        servers,
        said,
        input,
    }
}

fn is_uuid(id: &str) -> bool {
    id.split('-').map(str::len).eq([8, 4, 4, 4, 12]) && id.chars().all(|c| c == '-' || c.is_ascii_hexdigit())
}

impl Fake {
    fn turn(&mut self, text: String) {
        let named = |t: &str| {
            let rest = t.split_once("fake:")?.1;
            Some(rest.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').next()?.to_string())
        };
        let scenario = named(&text)
            .or_else(|| std::env::var("FAKE_CLAUDE_SCENARIO").ok())
            .unwrap_or_else(|| if self.tools.is_some() { "shape" } else { "edit" }.into());
        self.remember(text);
        self.system("hook_started", json!({ "hook_name": "SessionStart:startup", "hook_event": "SessionStart" }));
        self.init();

        let mut result = json!({
            "type": "result", "subtype": "success", "is_error": false, "num_turns": 1,
            "duration_ms": 1000, "duration_api_ms": 900, "total_cost_usd": 0.0,
            "stop_reason": "end_turn", "permission_denials": [], "modelUsage": {},
            "usage": { "input_tokens": 10, "output_tokens": 20,
                       "cache_creation_input_tokens": 5, "cache_read_input_tokens": 1000 },
        });
        match self.play(&scenario) {
            Ok(text) => {
                self.say(&text);
                result["result"] = text.into();
            }
            Err(End::Interrupted) => {
                result["subtype"] = "error_during_execution".into();
                result["is_error"] = true.into();
                result["terminal_reason"] = "aborted_tools".into();
                result["errors"] = json!(["Request was aborted."]);
            }
            Err(End::Api(status, kind, text)) => {
                self.emit(json!({
                    "type": "assistant", "parent_tool_use_id": null, "error": kind,
                    "message": { "role": "assistant", "model": "<synthetic>", "content": [{ "type": "text", "text": text }] },
                }));
                // As observed: the subtype stays "success".
                result["is_error"] = true.into();
                result["api_error_status"] = status.into();
                result["result"] = text.into();
            }
        }
        self.emit(result);
    }

    fn play(&mut self, scenario: &str) -> Turn<String> {
        let hour = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs()) + 3600;
        match scenario {
            "edit" => self.edit(false),
            "permission" => self.edit(true),
            "bash" => {
                self.say("I'll look around.");
                let ran = self.tool("Bash", json!({ "command": "ls && echo ok", "description": "List files" }), false)?;
                Ok(if ran.is_ok() { "The command ran." } else { "I was not allowed to run it." }.into())
            }
            "ask" => match self.question()? {
                Ok(choice) => {
                    self.edit(false)?;
                    Ok(format!("Done, with {choice}."))
                }
                Err(e) => Ok(format!("I could not ask: {e}")),
            },
            "shape" => {
                self.tool("Read", json!({ "file_path": self.path() }), false)?.ok();
                let choice = match self.question()? {
                    Ok(choice) => choice,
                    Err(e) => return Ok(format!("I could not ask: {e}")),
                };
                let lines = json!([
                    { "text": "notes.txt exists", "command": "test -f notes.txt" },
                    { "text": "It reads well" },
                ]);
                self.tool("mcp__groundwork__done_when", json!({ "lines": lines }), false)?.ok();
                let small = json!({ "text": "Kept the file name notes.txt" });
                self.tool("mcp__groundwork__chose", small, false)?.ok();
                Ok(format!("Ready to build, with {choice}."))
            }
            "recall" => Ok(format!("You said: {}", self.said.join(" | "))),
            "agent" => {
                let id = self.call_tool("Agent", &json!({ "description": "Look around", "prompt": "Look around", "subagent_type": "Explore" }));
                for block in [
                    json!({ "type": "text", "text": "SUBAGENT TEXT" }),
                    json!({ "type": "tool_use", "id": "toolu_sub", "name": "Read", "input": { "file_path": self.path() } }),
                ] {
                    self.emit(json!({ "type": "assistant", "parent_tool_use_id": id,
                        "message": { "role": "assistant", "content": [block] } }));
                }
                self.pause(100)?;
                self.emit(json!({ "type": "user", "parent_tool_use_id": id, "message": { "role": "user",
                    "content": [{ "type": "tool_result", "tool_use_id": "toolu_sub", "content": "SUBAGENT RESULT" }] } }));
                self.tool_result(&id, &Ok("Nothing unusual.".into()));
                Ok("The agent found nothing unusual.".into())
            }
            "slow" => {
                self.say("This will take a while.");
                for step in 1..=60 {
                    self.tool("Bash", json!({ "command": format!("sleep 1 # step {step}") }), false)?.ok();
                    while let Ok(text) = self.input.try_recv() {
                        self.say(&format!("You also said: {text}"));
                        self.remember(text);
                    }
                }
                Ok("Finished at last.".into())
            }
            "stuck" => {
                // SAFETY: 1 is SIG_IGN.
                unsafe {
                    signal(2, 1);
                    signal(15, 1);
                }
                self.say("Ignoring you.");
                loop {
                    thread::sleep(Duration::from_secs(1));
                }
            }
            "crash" => {
                self.say("Let me run that.");
                self.call_tool("Bash", &json!({ "command": "cargo test" }));
                self.pause(50)?;
                fail("TypeError: undefined is not a function\n    at crash (fake-claude)")
            }
            "garbage" => {
                raw(b"npm warn something\n\n{\"type\":\"assist\n[1,2]\nnull\n\xff\xfe\n");
                self.emit(json!({ "type": "from_the_future", "message": 5 }));
                self.system("also_from_the_future", json!({}));
                self.emit(json!({ "type": "assistant", "message": { "content": "not a list" } }));
                self.emit(json!({ "type": "from_the_future", "data": "x".repeat(3_000_000) }));
                self.edit(false)
            }
            "signed-out" => Err(End::Api(
                401,
                "authentication_failed",
                "Failed to authenticate: OAuth session expired and could not be refreshed".into(),
            )),
            "limit" => {
                self.emit(json!({ "type": "rate_limit_event",
                    "rate_limit_info": { "status": "rejected", "resetsAt": hour } }));
                Err(End::Api(429, "rate_limit", "You've hit your session limit · resets 3:45pm".into()))
            }
            "limit-text" => Err(End::Api(429, "rate_limit", "You've hit your weekly limit · resets Mon 12:00am".into())),
            "api-error" => {
                self.system("api_retry", json!({ "attempt": 1, "max_retries": 10, "error": "overloaded" }));
                Err(End::Api(529, "server_error", "API Error: 529 Overloaded".into()))
            }
            other => Ok(format!("fake-claude has no scenario \"{other}\"")),
        }
    }

    fn path(&self) -> String {
        self.cwd.join("notes.txt").to_string_lossy().into_owned()
    }

    fn edit(&mut self, must_ask: bool) -> Turn<String> {
        if self.tools.as_ref().is_some_and(|t| !t.iter().any(|t| t == "Edit" || t == "default")) {
            return Ok("I can only read here.".into());
        }
        self.say("I'll add a line to notes.txt.");
        let path = self.path();
        let old = std::fs::read_to_string(&path).unwrap_or_default();
        let done = match old.lines().last() {
            None => self.tool("Write", json!({ "file_path": path, "content": "line 1\n" }), must_ask)?,
            Some(last) => {
                self.tool("Read", json!({ "file_path": path }), false)?.ok();
                let new = format!("{last}\nline {}", old.lines().count() + 1);
                self.tool("Edit", json!({ "file_path": path, "old_string": last, "new_string": new }), must_ask)?
            }
        };
        Ok(match done {
            Ok(_) => "I added a line to notes.txt.".into(),
            Err(reason) => format!("I did not change anything: {reason}"),
        })
    }

    fn question(&mut self) -> Turn<Result<String, String>> {
        let input = json!({ "text": "Which rounding should invoices use?", "options": [
            { "label": "Half up", "detail": "What most people expect." },
            { "label": "Half even", "detail": "No drift over many lines." },
        ] });
        self.tool("mcp__groundwork__ask", input, false)
    }

    /// One tool call with everything around it: hooks, permission, the work, the result.
    fn tool(&mut self, name: &str, mut input: Value, must_ask: bool) -> Turn<Result<String, String>> {
        let id = self.call_tool(name, &input);
        let outcome = match self.permitted(name, &id, &mut input, must_ask)? {
            Ok(()) => self.perform(name, &input)?,
            Err(reason) => Err(reason),
        };
        self.tool_result(&id, &outcome);
        Ok(outcome)
    }

    fn permitted(&self, name: &str, id: &str, input: &mut Value, must_ask: bool) -> Turn<Result<(), String>> {
        let mut allowed = false;
        let mut ask = must_ask;
        for answer in self.hooks("PreToolUse", name, Some(id), input)? {
            let answer = match answer {
                Ok(answer) => answer["hookSpecificOutput"].clone(),
                Err(reason) => return Ok(Err(reason)),
            };
            match answer["permissionDecision"].as_str() {
                Some("deny") => {
                    return Ok(Err(answer["permissionDecisionReason"].as_str().unwrap_or("Denied by a hook").into()));
                }
                Some("ask") => ask = true,
                Some("allow") => allowed = true,
                _ => {}
            }
            if answer["updatedInput"].is_object() {
                *input = answer["updatedInput"].clone();
            }
        }
        let rules = self.settings["permissions"]["allow"].as_array().into_iter().flatten();
        let mut rules = rules.filter_map(Value::as_str);
        let by_rule = rules.any(|r| r == name || r.strip_suffix('*').is_some_and(|start| name.starts_with(start)));
        let by_mode = match self.mode.as_str() {
            "auto" | "bypassPermissions" => true,
            "acceptEdits" => ["Read", "Write", "Edit"].contains(&name),
            _ => name == "Read",
        };
        if !ask && (allowed || by_rule || by_mode) {
            return Ok(Ok(()));
        }
        if self.mode != "dontAsk" {
            for answer in self.hooks("PermissionRequest", name, None, input)?.into_iter().flatten() {
                let decision = &answer["hookSpecificOutput"]["decision"];
                match decision["behavior"].as_str() {
                    Some("allow") => {
                        if decision["updatedInput"].is_object() {
                            *input = decision["updatedInput"].clone();
                        }
                        return Ok(Ok(()));
                    }
                    Some("deny") => return Ok(Err(decision["message"].as_str().unwrap_or("Denied").into())),
                    _ => {}
                }
            }
        }
        Ok(Err(format!("Claude requested permissions to use {name}, but you haven't granted it yet.")))
    }

    /// The JSON each matching hook printed, or why it blocks.
    fn hooks(&self, event: &str, tool: &str, id: Option<&str>, input: &Value) -> Turn<Vec<Result<Value, String>>> {
        let mut payload = json!({
            "session_id": self.session, "transcript_path": self.memory, "cwd": self.cwd,
            "permission_mode": self.mode, "hook_event_name": event, "tool_name": tool, "tool_input": input,
        });
        if let Some(id) = id {
            payload["tool_use_id"] = id.into();
        }
        let mut answers = vec![];
        for group in self.settings["hooks"][event].as_array().into_iter().flatten() {
            let matcher = group["matcher"].as_str().unwrap_or("*");
            if !["", "*"].contains(&matcher) && !matcher.split(['|', ',']).any(|m| m.trim() == tool) {
                continue;
            }
            for hook in group["hooks"].as_array().into_iter().flatten() {
                let program = hook["command"].as_str().unwrap_or_default();
                let mut command = match hook["args"].as_array() {
                    Some(args) => {
                        let mut c = Command::new(program);
                        c.args(args.iter().filter_map(Value::as_str));
                        c
                    }
                    None => shell(program),
                };
                let limit = Duration::from_secs(hook["timeout"].as_u64().unwrap_or(600));
                let ran = run(command.current_dir(&self.cwd), &payload.to_string(), limit)?;
                let answer = match ran {
                    Some((Some(0), out, _)) if out.trim().is_empty() => Ok(json!({})),
                    Some((Some(0), out, _)) => serde_json::from_str(&out).map_err(|e| e.to_string()),
                    Some((Some(2), _, err)) if event == "PreToolUse" => {
                        answers.push(Err(err));
                        continue;
                    }
                    Some((_, _, err)) => Err(err),
                    None => Err("timed out".into()),
                };
                match answer {
                    Err(e) if hook["onFailure"] == "block" => {
                        answers.push(Err(format!("failed; blocking because onFailure is \"block\"\n{e}")));
                    }
                    Err(_) => {}
                    ok => answers.push(ok),
                }
            }
        }
        Ok(answers)
    }

    fn perform(&mut self, name: &str, input: &Value) -> Turn<Result<String, String>> {
        let text = |key: &str| input[key].as_str().unwrap_or_default();
        let path = text("file_path");
        let io = |e: std::io::Error| e.to_string();
        Ok(match name {
            "Read" => std::fs::read_to_string(path).map_err(io),
            "Write" => std::fs::write(path, text("content"))
                .map(|()| format!("File created successfully at: {path}"))
                .map_err(io),
            "Edit" => match std::fs::read_to_string(path) {
                Ok(all) if all.contains(text("old_string")) => {
                    // The last place: the scenario appends.
                    let at = all.rfind(text("old_string")).unwrap_or_default();
                    let end = at + text("old_string").len();
                    std::fs::write(path, format!("{}{}{}", &all[..at], text("new_string"), &all[end..]))
                        .map(|()| format!("The file {path} has been updated successfully."))
                        .map_err(io)
                }
                Ok(_) => Err("String to replace not found in file.".into()),
                Err(e) => Err(io(e)),
            },
            "Bash" => match run(shell(text("command")).current_dir(&self.cwd), "", Duration::from_secs(120))? {
                Some((Some(0), out, _)) => Ok(out),
                Some((code, out, err)) => Err(format!("Exit code {}\n{out}{err}", code.unwrap_or(-1))),
                None => Err("Command timed out".into()),
            },
            _ => {
                let (server, tool) = name.trim_start_matches("mcp__").split_once("__").unwrap_or_default();
                match self.servers.iter_mut().find(|s| s.name == server && s.tools.iter().any(|t| t == tool)) {
                    Some(server) => server.use_tool(tool, input)?,
                    None => Err(format!("No such tool available: {name}")),
                }
            }
        })
    }

    fn remember(&mut self, text: String) {
        self.said.push(text);
        let _ = std::fs::write(&self.memory, json!(self.said).to_string());
    }

    fn pause(&self, ms: u64) -> Turn<()> {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            check()?;
            thread::sleep(TICK);
        }
        Ok(())
    }

    fn emit(&self, message: Value) {
        emit(message, &self.session);
    }

    fn system(&self, subtype: &str, mut message: Value) {
        message["type"] = "system".into();
        message["subtype"] = subtype.into();
        self.emit(message);
    }

    fn init(&self) {
        let tools = self.tools.clone().unwrap_or_else(|| ["Bash", "Edit", "Read", "Write"].map(String::from).into());
        let ours = self.servers.iter().flat_map(|s| s.tools.iter().map(|t| format!("mcp__{}__{t}", s.name)));
        let servers: Vec<_> = self.servers.iter().map(|s| json!({ "name": s.name, "status": "connected" })).collect();
        self.system("init", json!({
            "cwd": self.cwd, "model": self.model, "permissionMode": self.mode,
            "tools": tools.into_iter().chain(ours).collect::<Vec<_>>(), "mcp_servers": servers,
            "apiKeySource": "none", "claude_code_version": "2.1.336", "output_style": "default",
            "slash_commands": [], "skills": [], "plugins": [],
        }));
    }

    fn assistant(&self, block: Value) {
        self.emit(json!({ "type": "assistant", "parent_tool_use_id": null,
            "message": { "role": "assistant", "model": self.model, "content": [block] } }));
    }

    fn say(&self, text: &str) {
        self.assistant(json!({ "type": "text", "text": text }));
    }

    fn call_tool(&self, name: &str, input: &Value) -> String {
        let id = format!("toolu_{}_{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        self.assistant(json!({ "type": "tool_use", "id": id, "name": name, "input": input }));
        id
    }

    fn tool_result(&self, id: &str, outcome: &Result<String, String>) {
        let (Ok(text) | Err(text)) = outcome;
        self.emit(json!({ "type": "user", "parent_tool_use_id": null, "message": { "role": "user", "content": [
            { "type": "tool_result", "tool_use_id": id, "content": text, "is_error": outcome.is_err() },
        ] } }));
    }
}

impl Server {
    /// `None` if it does not start, which the real one also survives.
    fn start(name: &str, entry: &Value) -> Option<Server> {
        let mut command = Command::new(entry["command"].as_str()?);
        command.args(entry["args"].as_array().into_iter().flatten().filter_map(Value::as_str));
        for (key, value) in entry["env"].as_object().into_iter().flatten() {
            command.env(key, value.as_str().unwrap_or_default());
        }
        let mut child = command.env("CLAUDECODE", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
        let stdin = child.stdin.take()?;
        let stdout = child.stdout.take()?;
        let (send, answers) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = serde_json::from_str(&line).map(|m| send.send(m));
            }
        });
        let timeout = Duration::from_millis(entry["timeout"].as_u64().unwrap_or(30 * 60 * 1000));
        let mut server = Server { name: name.into(), timeout, tools: vec![], stdin, answers, _child: child };
        server.request("initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": { "name": "fake-claude", "version": "2.1.336" } })).ok()?.ok()?;
        writeln!(server.stdin, "{}", json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).ok()?;
        let listed = server.request("tools/list", json!({})).ok()?.ok()?;
        let names = listed["tools"].as_array()?.iter().filter_map(|t| t["name"].as_str());
        server.tools = names.map(String::from).collect();
        Some(server)
    }

    fn request(&mut self, method: &str, params: Value) -> Turn<Result<Value, String>> {
        let id = COUNT.fetch_add(1, Ordering::Relaxed);
        let message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        if writeln!(self.stdin, "{message}").is_err() {
            return Ok(Err("MCP server is gone".into()));
        }
        let end = Instant::now() + self.timeout;
        while Instant::now() < end {
            check()?;
            match self.answers.recv_timeout(TICK) {
                Ok(answer) if answer["id"] == id => {
                    return Ok(match answer.get("result") {
                        Some(result) => Ok(result.clone()),
                        None => Err(answer["error"]["message"].to_string()),
                    });
                }
                Err(RecvTimeoutError::Disconnected) => return Ok(Err("MCP server is gone".into())),
                _ => {}
            }
        }
        Ok(Err("MCP tool call timed out".into()))
    }

    fn use_tool(&mut self, tool: &str, input: &Value) -> Turn<Result<String, String>> {
        let answer = self.request("tools/call", json!({ "name": tool, "arguments": input }))?;
        Ok(answer.and_then(|r| {
            let text = r["content"][0]["text"].as_str().unwrap_or_default().to_string();
            if r["isError"] == true { Err(text) } else { Ok(text) }
        }))
    }
}

fn check() -> Turn<()> {
    if INTERRUPTED.load(Ordering::Relaxed) { Err(End::Interrupted) } else { Ok(()) }
}

fn shell(command: &str) -> Command {
    let mut c = Command::new("/bin/sh");
    c.args(["-c", command]);
    c
}

type Ran = (Option<i32>, String, String);

/// `None` if it took too long. A failed start reads as exit code 127.
fn run(command: &mut Command, input: &str, limit: Duration) -> Turn<Option<Ran>> {
    let piped = command.env("CLAUDECODE", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match piped.spawn() {
        Ok(child) => child,
        Err(e) => return Ok(Some((Some(127), String::new(), e.to_string()))),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    let (out, err) = (collect(child.stdout.take()), collect(child.stderr.take()));
    let end = Instant::now() + limit;
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Ok(Some((status.code(), out.join().unwrap_or_default(), err.join().unwrap_or_default())));
        }
        let stop = check();
        if stop.is_err() || Instant::now() > end {
            let _ = child.kill();
            let _ = child.wait();
            return stop.map(|()| None);
        }
        thread::sleep(TICK);
    }
}

fn collect(from: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut text = Vec::new();
        let _ = from.map(|mut f| f.read_to_end(&mut text));
        String::from_utf8_lossy(&text).into_owned()
    })
}
