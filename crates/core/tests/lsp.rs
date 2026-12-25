//! Language servers for the ticket on screen, against the stand-in server.

use groundwork_core::lsp::{self, Config, File, Language, Lsp, Places, Position, Problem, find};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-lsp");
const PATIENCE: Duration = Duration::from_secs(10);

unsafe extern "C" {
    safe fn kill(pid: i32, signal: i32) -> i32;
}

fn temp() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("gw-lsp-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
}

/// Links the stand-in into a folder under a server's name.
fn server_at(dir: &Path, program: &str) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let p = dir.join(program);
    symlink(FAKE, &p).unwrap();
    p
}

fn runnable(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn until<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(start.elapsed() < PATIENCE, "waited for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A ticket's folder with Rust and TypeScript servers, and nothing on PATH.
struct Desk {
    dir: PathBuf,
    pids: PathBuf,
    lsp: Arc<Lsp>,
}

const LIB: &str = "pub fn deliver(event: u32) -> u32 { event }\npub fn retry() -> u32 { deliver(1) }\n";
const MAIN: &str = "fn main() {\n    let _ = deliver(2);\n}\n";

impl Desk {
    fn new(idle: Duration, env: &[(&str, &str)]) -> Desk {
        let dir = temp();
        let root = dir.join("ticket-a");
        put(&root, &[("src/lib.rs", LIB), ("src/main.rs", MAIN), ("web/app.tsx", "export function App() { return null }\n")]);
        server_at(&root.join("bin"), "rust-analyzer");
        server_at(&root.join("node_modules/.bin"), "typescript-language-server");
        let pids = dir.join("pids");
        std::fs::create_dir_all(&pids).unwrap();
        let mut vars = vec![("FAKE_LSP_PIDS".to_string(), pids.to_string_lossy().into_owned())];
        vars.extend(env.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        let lsp = Lsp::start(Config {
            places: Places { path: Some(dir.join("empty").into_os_string()), rustup: None },
            idle,
            env: vars,
            serve: None,
        });
        lsp.trust(true);
        Desk { dir, pids, lsp }
    }

    fn root(&self) -> PathBuf {
        self.dir.join("ticket-a")
    }

    fn open(&self, ticket: &str, path: &str) {
        let root = self.dir.join(format!("ticket-{ticket}"));
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        self.lsp.sync(&File { ticket, root: &root, path, text: &text });
    }

    /// The pids of a server started so far, oldest first.
    fn pids(&self, program: &str) -> Vec<i32> {
        let mut out: Vec<(std::time::SystemTime, i32)> = std::fs::read_dir(&self.pids)
            .unwrap()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let pid = name.strip_prefix(&format!("{program}-"))?.parse().ok()?;
                Some((e.metadata().ok()?.modified().ok()?, pid))
            })
            .collect();
        out.sort();
        out.into_iter().map(|p| p.1).collect()
    }

    fn pid(&self, program: &str) -> i32 {
        until(program, || self.pids(program).last().copied())
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        self.lsp.stop_all();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn alive(pid: i32) -> bool {
    kill(pid, 0) == 0
}

fn file<'a>(root: &'a Path, path: &'a str, text: &'a str) -> File<'a> {
    File { ticket: "a", root, path, text }
}

fn at(line: u32, character: u32) -> Position {
    Position { line, character }
}

// ---- routes ----

#[test]
fn routes_each_file_to_its_languages_server() {
    for (path, language) in [
        ("src/main.rs", Some(Language::Rust)),
        ("web/app.ts", Some(Language::TypeScript)),
        ("web/App.tsx", Some(Language::TypeScript)),
        ("web/index.js", Some(Language::TypeScript)),
        ("web/Button.jsx", Some(Language::TypeScript)),
        ("app/models/invoice.rb", Some(Language::Ruby)),
        ("Gemfile", Some(Language::Ruby)),
        ("web/site.css", Some(Language::Css)),
        ("web/theme.scss", Some(Language::Css)),
        ("README.md", None),
        ("Makefile", None),
    ] {
        assert_eq!(Language::of(path), language, "{path}");
    }
    let programs: Vec<&str> = Language::ALL.iter().map(|l| l.program()).collect();
    assert_eq!(programs, ["rust-analyzer", "typescript-language-server", "ruby-lsp", "vscode-css-language-server"]);

    let desk = Desk::new(lsp::IDLE, &[]);
    put(&desk.root(), &[("web/theme.scss", "a { }\n"), ("src/bad.rs", "ERROR\n"), ("web/bad.tsx", "ERROR\n")]);
    desk.open("a", "src/bad.rs");
    desk.open("a", "web/bad.tsx");
    desk.open("a", "web/theme.scss");
    desk.open("a", "README.md");
    let rust = until("rust errors", || desk.lsp.diagnostics("a", "src/bad.rs").pop());
    let ts = until("typescript errors", || desk.lsp.diagnostics("a", "web/bad.tsx").pop());
    assert!(rust.message.starts_with("rust-analyzer:"), "{}", rust.message);
    assert!(ts.message.starts_with("typescript-language-server:"), "{}", ts.message);
    assert_eq!(desk.lsp.running(), (Some("a".to_string()), vec![Language::Rust, Language::TypeScript]));
    assert_eq!(desk.lsp.problem("a", "web/theme.scss"), Some(Problem::Missing("vscode-css-language-server")));
    assert_eq!(desk.lsp.problem("a", "README.md"), None);
    assert_eq!(desk.pids("rust-analyzer").len(), 1);
    assert_eq!(desk.pids("typescript-language-server").len(), 1);
}

// ---- finds ----

#[test]
fn finds_servers_in_the_folder_first_then_on_path() {
    let dir = temp();
    let root = dir.join("repo");
    let path_dir = dir.join("path");
    let rustup = dir.join("rustup");
    let places = Places { path: Some(path_dir.clone().into_os_string()), rustup: Some(rustup.clone()) };
    let program = |l: Language| find(l, &root, &places).map(|s| s.program);
    std::fs::create_dir_all(&root).unwrap();
    for l in Language::ALL {
        assert_eq!(program(l), None, "{l:?}");
    }

    // PATH.
    for l in Language::ALL {
        runnable(&path_dir.join(l.program()));
        assert_eq!(program(l), Some(path_dir.join(l.program())));
    }
    // A file that cannot run is not a server.
    std::fs::write(root.join("rust-analyzer"), "").unwrap();

    // The rustup toolchain the folder names, before PATH.
    put(&root, &[("rust-toolchain.toml", "[toolchain]\nchannel = \"1.101.0\"\ncomponents = [\"rust-analyzer\"]\n")]);
    let other = rustup.join("toolchains/stable-aarch64-apple-darwin/bin/rust-analyzer");
    runnable(&other);
    assert_eq!(program(Language::Rust), Some(path_dir.join("rust-analyzer")));
    let pinned = rustup.join("toolchains/1.101.0-aarch64-apple-darwin/bin/rust-analyzer");
    runnable(&pinned);
    assert_eq!(program(Language::Rust), Some(pinned.clone()));
    // Without a toolchain file, rustup's default.
    std::fs::remove_file(root.join("rust-toolchain.toml")).unwrap();
    put(&rustup, &[("settings.toml", "default_toolchain = \"stable-aarch64-apple-darwin\"\n")]);
    assert_eq!(program(Language::Rust), Some(other));
    put(&root, &[("rust-toolchain", "1.101.0\n")]);
    assert_eq!(program(Language::Rust), Some(pinned));

    // The folder's own bin/, before all of those.
    for l in Language::ALL {
        runnable(&root.join("bin").join(l.program()));
        assert_eq!(program(l), Some(root.join("bin").join(l.program())), "{l:?}");
    }
    // And node_modules/.bin before bin/ for the servers that come from npm.
    for l in [Language::TypeScript, Language::Css] {
        runnable(&root.join("node_modules/.bin").join(l.program()));
        assert_eq!(program(l), Some(root.join("node_modules/.bin").join(l.program())));
    }
    let ts = find(Language::TypeScript, &root, &places).unwrap();
    assert_eq!(ts.args, ["--stdio"]);
    assert!(find(Language::Rust, &root, &places).unwrap().args.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- typescript ----

#[test]
fn typescript_server_runs_the_repos_own_typescript() {
    let dir = temp();
    let places = Places { path: None, rustup: None };
    runnable(&dir.join("node_modules/.bin/typescript-language-server"));
    let spec = find(Language::TypeScript, &dir, &places).unwrap();
    assert_eq!(spec.options, serde_json::json!({}));
    put(&dir, &[("node_modules/typescript/lib/tsserver.js", "")]);
    let spec = find(Language::TypeScript, &dir, &places).unwrap();
    let tsserver = dir.join("node_modules/typescript/lib/tsserver.js");
    assert_eq!(spec.options["tsserver"]["path"].as_str(), Some(tsserver.to_str().unwrap()));
    let _ = std::fs::remove_dir_all(&dir);

    // And the server is told so when it starts.
    let desk = Desk::new(lsp::IDLE, &[]);
    put(&desk.root(), &[("node_modules/typescript/lib/tsserver.js", "")]);
    desk.open("a", "web/app.tsx");
    let pid = desk.pid("typescript-language-server");
    let init = desk.pids.join(format!("typescript-language-server-{pid}.init.json"));
    let init: serde_json::Value = until("initialize", || serde_json::from_str(&std::fs::read_to_string(&init).ok()?).ok());
    let want = desk.root().join("node_modules/typescript/lib/tsserver.js");
    assert_eq!(init["initializationOptions"]["tsserver"]["path"].as_str(), Some(want.to_str().unwrap()));
    assert_eq!(init["rootUri"].as_str(), Some(lsp::uri_of(&desk.root()).as_str()));
}

// ---- errors ----

#[test]
fn errors_are_passed_on_per_file() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    let before = desk.lsp.generation();
    let broken = "fn main() {}\n// 😀 ERROR here\nlet WARN = 1;\n";
    desk.lsp.sync(&file(&root, "src/main.rs", broken));
    desk.lsp.sync(&file(&root, "src/lib.rs", LIB));
    let found = until("errors", || Some(desk.lsp.diagnostics("a", "src/main.rs")).filter(|d| d.len() == 2));
    assert_eq!(found[0].severity, lsp::Severity::Error);
    // Columns count UTF-16: the emoji is two.
    assert_eq!(found[0].range.start, at(1, 6));
    assert_eq!(found[0].range.end, at(1, 11));
    assert_eq!(found[1].severity, lsp::Severity::Warning);
    assert!(desk.lsp.generation() > before);
    assert!(desk.lsp.diagnostics("a", "src/lib.rs").is_empty());
    // Another ticket sees none of them.
    assert!(desk.lsp.diagnostics("b", "src/main.rs").is_empty());

    // Fixed as it is typed, saved or not.
    desk.lsp.sync(&file(&root, "src/main.rs", "fn main() {}\n"));
    until("fixed", || desk.lsp.diagnostics("a", "src/main.rs").is_empty().then_some(()));
    assert_eq!(desk.pids("rust-analyzer").len(), 1);
}

#[test]
fn errors_of_a_missing_or_broken_server_name_it() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    desk.lsp.sync(&file(&root, "app/invoice.rb", "ERROR\n"));
    assert_eq!(desk.lsp.problem("a", "app/invoice.rb").map(|p| p.label()).as_deref(), Some("No ruby-lsp"));
    let asked = desk.lsp.hover(&file(&root, "app/invoice.rb", "x\n"), at(0, 0));
    assert_eq!(asked.unwrap_err().to_string(), "No ruby-lsp");
    assert!(desk.lsp.diagnostics("a", "app/invoice.rb").is_empty());

    let broken = Desk::new(lsp::IDLE, &[("FAKE_LSP_BROKEN", "1")]);
    let root = broken.root();
    broken.lsp.sync(&file(&root, "src/main.rs", MAIN));
    let problem = until("stopped", || broken.lsp.problem("a", "src/main.rs"));
    assert_eq!(problem.label(), "rust-analyzer stopped: rust-analyzer: could not load the toolchain");
    assert!(broken.lsp.running().1.is_empty());
}

// ---- definition ----

#[test]
fn definition_and_hover_come_from_the_server() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    let main = file(&root, "src/main.rs", MAIN);
    let hover = desk.lsp.hover(&main, at(1, 13)).unwrap().unwrap();
    assert!(hover.contains("fn deliver"), "{hover}");
    assert_eq!(desk.lsp.hover(&main, at(1, 0)).unwrap(), None);

    let found = desk.lsp.definition(&main, at(1, 13)).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "src/lib.rs");
    assert!(found[0].inside);
    assert_eq!(found[0].range.start, at(0, 7));

    // What is typed counts, not what is saved, and columns are UTF-16.
    let typed = "fn main() {\n    /* 😀 */ deliver(3);\n}\n";
    let edited = file(&root, "src/main.rs", typed);
    assert!(desk.lsp.hover(&edited, at(1, 14)).unwrap().unwrap().contains("fn deliver"));
    assert_eq!(desk.lsp.definition(&edited, at(1, 14)).unwrap()[0].path, "src/lib.rs");

    // TypeScript too.
    let tsx = "import { App } from './app'\nexport function Page() { return App() }\n";
    let page = file(&root, "web/page.tsx", tsx);
    let found = desk.lsp.definition(&page, at(1, 33)).unwrap();
    assert_eq!(found[0].path, "web/app.tsx");
    assert!(desk.lsp.hover(&page, at(1, 33)).unwrap().unwrap().contains("typescript-language-server"));
}

// ---- callers ----

#[test]
fn callers_of_a_name_are_listed() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    let lib = file(&root, "src/lib.rs", LIB);
    let callers = desk.lsp.callers(&lib, at(0, 9)).unwrap();
    assert_eq!(callers.of, "deliver");
    assert!(!callers.references);
    let found: Vec<(&str, &str, u32, &str)> =
        callers.items.iter().map(|c| (c.name.as_str(), c.at.path.as_str(), c.at.range.start.line, c.text.as_str())).collect();
    assert_eq!(
        found,
        [
            ("retry", "src/lib.rs", 1, "pub fn retry() -> u32 { deliver(1) }"),
            ("main", "src/main.rs", 1, "let _ = deliver(2);"),
        ]
    );
}

#[test]
fn callers_without_a_call_hierarchy_are_references_and_say_so() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    server_at(&root.join("bin"), "ruby-lsp");
    let rb = "def charge\nend\n\ndef retry\n  charge\n  charge()\nend\n";
    put(&root, &[("app/pay.rb", rb)]);
    let callers = desk.lsp.callers(&file(&root, "app/pay.rb", rb), at(0, 5)).unwrap();
    assert!(callers.references);
    assert_eq!(callers.of, "charge");
    let lines: Vec<u32> = callers.items.iter().map(|c| c.at.range.start.line).collect();
    assert_eq!(lines, [4, 5]);
}

// ---- rename ----

#[test]
fn rename_stays_inside_the_folder_and_writes_nothing_before_it_is_confirmed() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    let lib = file(&root, "src/lib.rs", LIB);
    let plan = desk.lsp.rename(&lib, at(0, 9), "send").unwrap();
    assert_eq!(plan.changes(), 3);
    let paths: Vec<&str> = plan.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["src/lib.rs", "src/main.rs"]);
    // Planned, not written.
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), LIB);
    assert_eq!(std::fs::read_to_string(root.join("src/main.rs")).unwrap(), MAIN);

    let written = desk.lsp.apply("a", &plan).unwrap();
    assert_eq!(written, ["src/lib.rs", "src/main.rs"]);
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), LIB.replace("deliver", "send"));
    assert_eq!(std::fs::read_to_string(root.join("src/main.rs")).unwrap(), MAIN.replace("deliver", "send"));
    // The server now has the new text.
    let now = LIB.replace("deliver", "send");
    let callers = desk.lsp.callers(&file(&root, "src/lib.rs", &now), at(0, 8)).unwrap();
    assert_eq!(callers.items.len(), 2);
}

#[test]
fn rename_that_reaches_outside_the_folder_is_refused() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    let text = "pub fn escape() {}\n";
    put(&root, &[("src/esc.rs", text)]);
    std::fs::write(desk.dir.join("outside.rs"), "keep\n").unwrap();
    let err = desk.lsp.rename(&file(&root, "src/esc.rs", text), at(0, 8), "out").unwrap_err();
    assert!(err.to_string().starts_with("Outside the folder"), "{err}");
    assert_eq!(std::fs::read_to_string(root.join("src/esc.rs")).unwrap(), text);
    assert_eq!(std::fs::read_to_string(desk.dir.join("outside.rs")).unwrap(), "keep\n");

    // A plan that names a file outside, however it was made, is not written either.
    let lib = file(&root, "src/lib.rs", LIB);
    let mut plan = desk.lsp.rename(&lib, at(0, 9), "send").unwrap();
    plan.files[1].path = "../outside.rs".into();
    plan.files[1].before = "keep\n".into();
    assert!(desk.lsp.apply("a", &plan).unwrap_err().to_string().starts_with("Outside the folder"));
    assert_eq!(std::fs::read_to_string(desk.dir.join("outside.rs")).unwrap(), "keep\n");
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), LIB);
}

#[test]
fn rename_of_a_file_changed_since_writes_none_of_it() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    let plan = desk.lsp.rename(&file(&root, "src/lib.rs", LIB), at(0, 9), "send").unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() { deliver(9); }\n").unwrap();
    let err = desk.lsp.apply("a", &plan).unwrap_err();
    assert_eq!(err.to_string(), "Changed since: src/main.rs");
    assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), LIB);
    assert!(desk.lsp.rename(&file(&root, "src/lib.rs", LIB), at(0, 9), " ").is_err());
}

// ---- stops ----

#[test]
fn stops_every_server_when_another_ticket_opens() {
    let desk = Desk::new(lsp::IDLE, &[]);
    put(&desk.dir.join("ticket-b"), &[("src/main.rs", MAIN)]);
    server_at(&desk.dir.join("ticket-b/bin"), "rust-analyzer");
    desk.open("a", "src/main.rs");
    desk.open("a", "web/app.tsx");
    let rust = desk.pid("rust-analyzer");
    let ts = desk.pid("typescript-language-server");
    assert!(alive(rust) && alive(ts));

    desk.open("b", "src/main.rs");
    until("a's servers to stop", || (!alive(rust) && !alive(ts)).then_some(()));
    let b = until("b's server", || desk.pids("rust-analyzer").into_iter().find(|p| *p != rust));
    assert!(alive(b));
    assert_eq!(desk.lsp.running(), (Some("b".to_string()), vec![Language::Rust]));
    // Errors of a stopped ticket are gone with it.
    assert!(desk.lsp.diagnostics("a", "src/main.rs").is_empty());

    // Showing a ticket without opening a file is enough.
    desk.lsp.only(Some("b"));
    assert!(alive(b));
    desk.lsp.only(Some("c"));
    until("b's server to stop", || (!alive(b)).then_some(()));
    assert_eq!(desk.lsp.running(), (None, vec![]));
}

#[test]
fn stops_every_server_after_idle_minutes() {
    let desk = Desk::new(Duration::from_millis(600), &[]);
    desk.open("a", "src/main.rs");
    desk.open("a", "web/app.tsx");
    let rust = desk.pid("rust-analyzer");
    let ts = desk.pid("typescript-language-server");
    // Being used keeps them.
    for _ in 0..5 {
        std::thread::sleep(Duration::from_millis(200));
        desk.open("a", "src/main.rs");
    }
    assert!(alive(rust) && alive(ts));
    until("idle servers to stop", || (!alive(rust) && !alive(ts)).then_some(()));
    assert!(desk.lsp.running().1.is_empty());

    // And come back when wanted.
    desk.open("a", "src/main.rs");
    let again = until("a new server", || desk.pids("rust-analyzer").into_iter().find(|p| *p != rust));
    assert!(alive(again));
}

// ---- trust ----

#[test]
fn untrusted_repo_finds_no_server_and_starts_nothing() {
    let desk = Desk::new(lsp::IDLE, &[]);
    let root = desk.root();
    desk.lsp.trust(false);
    desk.open("a", "src/main.rs");
    desk.open("a", "web/app.tsx");
    assert_eq!(desk.lsp.problem("a", "src/main.rs"), Some(Problem::Untrusted));
    assert_eq!(desk.lsp.problem("a", "src/main.rs").unwrap().label(), "Not trusted");
    assert_eq!(desk.lsp.hover(&file(&root, "src/main.rs", MAIN), at(1, 13)).unwrap_err().to_string(), "Not trusted");
    std::thread::sleep(Duration::from_millis(300));
    assert!(desk.pids("rust-analyzer").is_empty() && desk.pids("typescript-language-server").is_empty());
    assert!(desk.lsp.running().1.is_empty());

    // Trusted, they start; no longer trusted, they stop.
    desk.lsp.trust(true);
    desk.open("a", "src/main.rs");
    let pid = desk.pid("rust-analyzer");
    desk.lsp.trust(false);
    until("the server to stop", || (!alive(pid)).then_some(()));
}
