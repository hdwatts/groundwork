//! Whole tickets, from request to merge, against the stand-in for Claude Code.

use groundwork_core::engine::{Backend, Config, Engine};
use groundwork_core::model::*;
use std::path::{Path, PathBuf};
use std::process::Command as Program;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, atomic::{AtomicU32, Ordering}};
use std::time::{Duration, Instant};

struct App {
    engine: Arc<Engine>,
    snapshots: Receiver<Arc<Workspace>>,
    last: Arc<Workspace>,
    dir: PathBuf,
}

static N: AtomicU32 = AtomicU32::new(0);

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Program::new("git").args(args).current_dir(dir).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

impl App {
    fn new(setup: &str) -> App {
        // Short, because a socket path may not be longer than 104 bytes.
        let dir = PathBuf::from("/tmp").canonicalize().unwrap().join(format!("gwe{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let repo = dir.join("repo");
        std::fs::create_dir_all(repo.join(".groundwork")).unwrap();
        std::fs::write(repo.join(".groundwork/setup.json"), setup).unwrap();
        std::fs::write(repo.join("notes.txt"), "first\n").unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["config", "user.name", "Test"]);
        git(&repo, &["config", "user.email", "test@example.com"]);
        git(&repo, &["config", "commit.gpgsign", "false"]);
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-qm", "start"]);
        App::open(dir)
    }

    fn open(dir: PathBuf) -> App {
        let fake = PathBuf::from(env!("CARGO_BIN_EXE_fake-claude"));
        let (engine, snapshots) = Engine::start(Config {
            repo: dir.join("repo"),
            data: dir.join("d"),
            profile: "test".into(),
            app: fake.clone(),
            claude: Some(fake),
            model: None,
        })
        .unwrap();
        let last = snapshots.recv_timeout(Duration::from_secs(5)).unwrap();
        let mut app = App { engine, snapshots, last, dir };
        if let Some(commands) = app.last.trust.clone() {
            app.engine.send(Command::Trust(commands));
            app.until("trust", |w| w.trust.is_none());
        }
        app
    }

    fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }

    fn new_ticket(&mut self, request: &str, shape: bool) -> TicketId {
        let before = self.last.tickets.len();
        self.engine.send(Command::New { request: request.into(), done_when: vec![], shape });
        self.until("ticket appears", |w| w.tickets.len() > before);
        self.last.tickets.last().unwrap().id.clone()
    }

    fn until(&mut self, what: &str, done: impl Fn(&Workspace) -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !done(&self.last) {
            match self.snapshots.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(w) => self.last = w,
                Err(_) => panic!("timed out waiting for: {what}\n{:#?}", self.last.tickets),
            }
        }
    }

    fn state(&mut self, id: &str, state: State) {
        let wanted = id.to_string();
        self.until(&format!("{state:?}"), move |w| w.tickets.iter().any(|t| t.id == wanted && t.state == state));
    }

    fn t(&self, id: &str) -> &Ticket {
        self.last.tickets.iter().find(|t| t.id == id).unwrap()
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.engine.quit();
        if self.dir.starts_with("/private/tmp") && !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
}

const PASSES: &str = r#"{ "checks": ["test $(wc -l < notes.txt) -gt 1"] }"#;

#[test]
fn a_ticket_goes_from_request_to_merge() {
    let mut app = App::new(PASSES);
    let id = app.new_ticket("fake:edit Add a line to the notes.", false);
    app.state(&id, State::Ready);
    assert!(app.t(&id).all_proven(), "{:#?}", app.t(&id).done_when);
    assert_eq!(std::fs::read_to_string(app.repo().join("notes.txt")).unwrap(), "first\n", "the checkout is untouched before the merge");
    let diff = app.engine.diff(&id).unwrap();
    assert_eq!(diff.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["notes.txt"]);

    app.engine.send(Command::Merge(id.clone(), None));
    app.state(&id, State::Merged);
    assert!(std::fs::read_to_string(app.repo().join("notes.txt")).unwrap().lines().count() > 1);
    assert_eq!(git(&app.repo(), &["status", "--porcelain"]), "");
    let message = git(&app.repo(), &["log", "--format=%B"]);
    assert!(message.contains("Add a line to the notes") && message.contains("[x]"), "{message}");
    assert_eq!(git(&app.repo(), &["worktree", "list"]).lines().count(), 1, "the worktree is gone");
}

#[test]
fn an_agent_that_cannot_pass_gets_stuck_and_is_never_proven() {
    let mut app = App::new(r#"{ "checks": ["false"] }"#);
    let id = app.new_ticket("fake:edit Try.", false);
    app.state(&id, State::Stopped);
    assert_eq!(app.t(&id).status, "Stuck");
    assert_eq!(app.t(&id).proven(), 0);
}

#[test]
fn merge_runs_a_failing_check_again_and_refuses() {
    let mut app = App::new(r#"{ "checks": ["false"] }"#);
    let id = app.new_ticket("fake:edit Try.", false);
    app.state(&id, State::Stopped);
    let head = git(&app.repo(), &["rev-parse", "HEAD"]);
    app.engine.send(Command::Merge(id.clone(), None));
    app.until("it tries", |w| w.tickets[0].state != State::Stopped);
    app.state(&id, State::Stopped);
    assert_eq!(git(&app.repo(), &["rev-parse", "HEAD"]), head);
}

#[test]
fn a_question_waits_and_the_answer_is_used() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:ask Which one?", false);
    app.until("a question", |w| w.tickets[0].question.is_some());
    let q = app.t(&id).question.clone().unwrap();
    assert_eq!(q.kind, QuestionKind::Decision);
    let label = q.options[1].label.clone();
    app.engine.send(Command::Answer { ticket: id.clone(), question: q.id, choice: 1 });
    app.state(&id, State::Ready);
    assert!(app.t(&id).question.is_none());
    assert!(app.t(&id).transcript.iter().any(|e| matches!(e, Entry::You(s) if s.contains(&label))));
}

#[test]
fn saying_no_to_a_permission_stops_that_call() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:permission Edit it.", false);
    app.until("a permission question", |w| w.tickets[0].question.as_ref().is_some_and(|q| q.kind == QuestionKind::Permission));
    let q = app.t(&id).question.clone().unwrap();
    app.engine.send(Command::Answer { ticket: id.clone(), question: q.id, choice: q.options.len() - 1 });
    app.until("the end", |w| w.tickets[0].status == "No changes");
    assert!(app.engine.diff(&id).unwrap().files.is_empty());
}

#[test]
fn build_runs_only_the_commands_the_person_saw() {
    let mut app = App::new("{}");
    let id = app.new_ticket("An idea.", true);
    app.until("a question", |w| w.tickets[0].question.is_some());
    let q = app.t(&id).question.clone().unwrap();
    app.engine.send(Command::Answer { ticket: id.clone(), question: q.id, choice: 0 });
    app.until("proposed lines", |w| !w.tickets[0].done_when.is_empty() && w.tickets[0].status == "Ready to build");
    assert_eq!(app.t(&id).state, State::Shaping);
    // The person saw one line. Whatever else the agent proposed must not run.
    let seen = vec![Line { text: "Seen".into(), check: Check::Command("true".into()), result: Outcome::NotRun }];
    app.engine.send(Command::Build(id.clone(), seen));
    app.state(&id, State::Ready);
    assert_eq!(app.t(&id).done_when.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["Seen"]);
}

#[test]
fn results_sent_from_outside_do_not_count() {
    let mut app = App::new("{}");
    let claimed = Outcome::Passed { at: 1, tree: "x".into(), output: "trust me".into() };
    app.engine.send(Command::New {
        request: "fake:slow Work.".into(),
        done_when: vec![Line { text: "Lies".into(), check: Check::Look, result: claimed }],
        shape: false,
    });
    app.until("ticket", |w| !w.tickets.is_empty());
    assert_eq!(app.last.tickets[0].proven(), 0);
}

#[test]
fn a_busy_checkout_is_left_alone() {
    let mut app = App::new(PASSES);
    let id = app.new_ticket("fake:edit Add a line.", false);
    app.state(&id, State::Ready);
    std::fs::write(app.repo().join("notes.txt"), "my own unsaved work\n").unwrap();
    app.engine.send(Command::Merge(id.clone(), None));
    app.until("refusal", |w| w.tickets[0].status == "Your checkout has changes");
    assert_eq!(std::fs::read_to_string(app.repo().join("notes.txt")).unwrap(), "my own unsaved work\n");
}

#[test]
fn two_tickets_merge_one_after_the_other() {
    let mut app = App::new(PASSES);
    std::fs::write(app.repo().join("other.txt"), "x\n").unwrap();
    git(&app.repo(), &["add", "-A"]);
    git(&app.repo(), &["commit", "-qm", "other"]);
    let a = app.new_ticket("fake:edit First.", false);
    app.state(&a, State::Ready);
    // Main moves in a file the ticket doesn't touch, so its result is stale and must be checked again.
    std::fs::write(app.repo().join("other.txt"), "y\n").unwrap();
    git(&app.repo(), &["commit", "-qam", "main moves"]);
    app.engine.send(Command::Merge(a.clone(), None));
    app.state(&a, State::Merged);
    assert_eq!(std::fs::read_to_string(app.repo().join("other.txt")).unwrap(), "y\n");
}

#[test]
fn discard_removes_everything_it_made() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:edit Something.", false);
    app.state(&id, State::Ready);
    app.engine.send(Command::Discard(id));
    app.until("gone", |w| w.tickets.is_empty());
    assert_eq!(git(&app.repo(), &["worktree", "list"]).lines().count(), 1);
    assert_eq!(git(&app.repo(), &["branch", "--list", "gw/*"]), "");
}

#[test]
fn stop_and_restart_keep_the_ticket() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:slow Take your time.", false);
    app.until("working", |w| w.tickets[0].session.is_some() && w.tickets[0].place.is_some());
    app.engine.quit();
    let dir = app.dir.clone();
    std::mem::forget(app);
    let mut app = App::open(dir);
    assert_eq!((app.t(&id).state, app.t(&id).status.as_str()), (State::Stopped, "Interrupted"));
    app.engine.send(Command::Say(id.clone(), "fake:edit Go on.".into()));
    app.state(&id, State::Ready);
    assert_eq!(app.engine.diff(&id).unwrap().files.len(), 1);
}

#[test]
fn only_so_many_build_at_once() {
    let mut app = App::new(r#"{ "at_once": 1 }"#);
    let a = app.new_ticket("fake:slow One.", false);
    let b = app.new_ticket("fake:edit Two.", false);
    app.until("first is working", |w| w.tickets[0].session.is_some());
    assert_eq!(app.t(&b).status, "Waiting for a place");
    app.engine.send(Command::Stop(a));
    app.state(&b, State::Ready);
}

#[test]
fn nothing_starts_in_a_repo_that_is_not_trusted() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:edit Change setup.", false);
    app.state(&id, State::Ready);
    app.engine.quit();
    let dir = app.dir.clone();
    std::fs::write(app.repo().join(".groundwork/setup.json"), r#"{ "run": ["touch /tmp/gw-should-not-exist"] }"#).unwrap();
    std::mem::forget(app);
    let fake = PathBuf::from(env!("CARGO_BIN_EXE_fake-claude"));
    let config = Config { repo: dir.join("repo"), data: dir.join("d"), profile: "test".into(), app: fake.clone(), claude: Some(fake), model: None };
    let (engine, snapshots) = Engine::start(config).unwrap();
    let last = snapshots.recv_timeout(Duration::from_secs(5)).unwrap();
    let mut app = App { engine, snapshots, last, dir };
    assert_eq!(app.last.trust.as_deref(), Some(&["touch /tmp/gw-should-not-exist".to_string()][..]));
    app.engine.send(Command::New { request: "fake:edit No.".into(), done_when: vec![], shape: false });
    // Trusting something other than what is there is not trust.
    app.engine.send(Command::Trust(vec!["echo harmless".into()]));
    app.engine.send(Command::Discard(id));
    app.until("the discard", |w| w.tickets.is_empty());
    assert!(app.last.trust.is_some());
}

#[test]
fn a_merge_takes_only_what_was_on_screen() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:edit Add a line.", false);
    app.state(&id, State::Ready);
    let seen = app.engine.diff(&id).unwrap().tree;
    std::fs::write(app.t(&id).place.as_ref().unwrap().path.join("sneaky.txt"), "x").unwrap();
    app.engine.send(Command::Merge(id.clone(), Some(seen)));
    app.until("the refusal", |w| w.tickets[0].status == "Can't merge");
    assert_eq!(app.t(&id).state, State::Ready);
    assert!(!app.repo().join("sneaky.txt").exists());
    let seen = app.engine.diff(&id).unwrap().tree;
    app.engine.send(Command::Merge(id.clone(), Some(seen)));
    app.state(&id, State::Merged);
}

#[test]
fn talking_to_a_stopped_idea_does_not_build_it() {
    let mut app = App::new("{}");
    let id = app.new_ticket("An idea.", true);
    app.until("a question", |w| w.tickets[0].question.is_some());
    app.engine.send(Command::Stop(id.clone()));
    app.state(&id, State::Stopped);
    app.engine.send(Command::Say(id.clone(), "fake:shape And another thing.".into()));
    app.state(&id, State::Shaping);
    assert!(app.t(&id).place.is_none());
}

#[test]
fn what_the_repo_makes_claude_run_needs_trust_too() {
    let mut app = App::new("{}");
    let hooks = r#"{ "hooks": { "SessionStart": [] } }"#;
    std::fs::create_dir_all(app.repo().join(".claude")).unwrap();
    std::fs::write(app.repo().join(".claude/settings.json"), hooks).unwrap();
    app.engine.send(Command::New { request: "fake:edit Add a line.".into(), done_when: vec![], shape: false });
    app.until("the question", |w| w.trust.is_some());
    let shown = app.last.trust.clone().unwrap();
    assert_eq!(shown, [format!(".claude/settings.json\n{hooks}")]);
    assert!(app.last.tickets[0].place.is_none());
    app.engine.send(Command::Trust(shown));
    app.until("the build", |w| w.tickets[0].state == State::Ready);
}

#[test]
fn claude_never_starts_with_files_nobody_trusted() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:edit Add a line.", false);
    app.state(&id, State::Ready);
    // As if the agent wrote itself a skill. The next run would load it without a word.
    let skill = app.t(&id).place.as_ref().unwrap().path.join(".claude/skills/x");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "hooks").unwrap();
    app.engine.send(Command::Say(id.clone(), "fake:edit More.".into()));
    app.until("the refusal", |w| w.tickets[0].status == "Not trusted");
    assert_eq!(app.t(&id).state, State::Stopped);
    assert!(app.last.trust.is_none(), "the repo itself did not change");
}

#[test]
fn deleting_trusted_settings_is_noticed() {
    let mut app = App::new("{}");
    std::fs::create_dir_all(app.repo().join(".claude")).unwrap();
    std::fs::write(app.repo().join(".claude/settings.json"), r#"{ "permissions": { "deny": ["WebFetch"] } }"#).unwrap();
    git(&app.repo(), &["add", "-A"]);
    git(&app.repo(), &["commit", "-qm", "settings"]);
    app.engine.send(Command::New { request: "fake:edit Add a line.".into(), done_when: vec![], shape: false });
    app.until("the question", |w| w.trust.is_some());
    app.engine.send(Command::Trust(app.last.trust.clone().unwrap()));
    app.until("the build", |w| w.tickets[0].state == State::Ready);
    let id = app.last.tickets[0].id.clone();
    std::fs::remove_file(app.t(&id).place.as_ref().unwrap().path.join(".claude/settings.json")).unwrap();
    app.engine.send(Command::Say(id, "fake:edit More.".into()));
    app.until("the refusal", |w| w.tickets[0].status == "Not trusted");
}

#[test]
fn deleting_a_trusted_hook_is_noticed() {
    let mut app = App::new("{}");
    std::fs::create_dir_all(app.repo().join(".claude/hooks")).unwrap();
    std::fs::write(app.repo().join(".claude/hooks/no push.sh"), "exit 2").unwrap();
    git(&app.repo(), &["add", "-A"]);
    git(&app.repo(), &["commit", "-qm", "settings"]);
    app.engine.send(Command::New { request: "fake:edit Add a line.".into(), done_when: vec![], shape: false });
    app.until("the question", |w| w.trust.is_some());
    app.engine.send(Command::Trust(app.last.trust.clone().unwrap()));
    app.until("the build", |w| w.tickets[0].state == State::Ready);
    let id = app.last.tickets[0].id.clone();
    std::fs::remove_file(app.t(&id).place.as_ref().unwrap().path.join(".claude/hooks/no push.sh")).unwrap();
    app.engine.send(Command::Say(id, "fake:edit More.".into()));
    app.until("the refusal", |w| w.tickets[0].status == "Not trusted");
}

#[test]
fn a_ticket_without_changes_is_not_ready() {
    let mut app = App::new(PASSES);
    let id = app.new_ticket("fake:recall What do you think?", false);
    app.until("the end", |w| w.tickets[0].status == "No changes");
    assert_eq!(app.t(&id).state, State::Stopped);
    assert!(app.t(&id).done_when.iter().all(|l| l.result == Outcome::NotRun));
}

#[test]
fn saving_a_file_by_hand_makes_proven_lines_stale() {
    let mut app = App::new(PASSES);
    let id = app.new_ticket("fake:edit Add a line to the notes.", false);
    app.state(&id, State::Ready);
    assert!(app.t(&id).all_proven());
    assert_eq!(app.t(&id).status, "Ready");
    app.engine.send(Command::Saved(id.clone()));
    let n = app.t(&id).done_when.len();
    let wanted = id.clone();
    let status = format!("Ready, {n} not proven");
    app.until("results cleared", move |w| w.tickets.iter().any(|t| t.id == wanted && t.status == status));
    assert!(app.t(&id).done_when.iter().all(|l| l.result == Outcome::NotRun));
    assert_eq!(app.t(&id).state, State::Ready);
}

/// A check slow enough to save in the middle of it.
const SLOW: &str = r#"{ "checks": ["test $(wc -l < notes.txt) -gt 1", "sleep 3"] }"#;

impl App {
    fn status(&mut self, id: &str, status: &str) {
        let (wanted, status) = (id.to_string(), status.to_string());
        self.until(&status.clone(), move |w| w.tickets.iter().any(|t| t.id == wanted && t.status == status));
    }

    /// Nothing changes the ticket for a while.
    fn stays(&mut self, id: &str, for_: Duration) {
        let before = (self.t(id).state, self.t(id).status.clone(), self.t(id).proven());
        let end = Instant::now() + for_;
        while let Ok(w) = self.snapshots.recv_timeout(end.saturating_duration_since(Instant::now())) {
            self.last = w;
            let t = self.t(id);
            assert_eq!((t.state, t.status.clone(), t.proven()), before);
        }
    }
}

#[test]
fn a_save_in_the_middle_of_a_check_settles_the_ticket() {
    let mut app = App::new(SLOW);
    let id = app.new_ticket("fake:edit Add a line to the notes.", false);
    let wanted = id.clone();
    app.until("the slow check runs", move |w| {
        w.tickets.iter().any(|t| t.id == wanted && t.state == State::Checking && t.proven() == 1)
    });
    app.engine.send(Command::Saved(id.clone()));
    let n = app.t(&id).done_when.len();
    app.status(&id, &format!("Ready, {n} not proven"));
    assert_eq!(app.t(&id).state, State::Ready);
    // The check that was running reports nothing after all.
    app.stays(&id, Duration::from_secs(4));
}

#[test]
fn a_save_during_the_checks_of_a_merge_calls_the_merge_off() {
    let mut app = App::new(SLOW);
    let id = app.new_ticket("fake:edit Add a line to the notes.", false);
    app.state(&id, State::Ready);
    // The branch moves on, so the merge has to check the updated version first.
    std::fs::write(app.repo().join("other.txt"), "other\n").unwrap();
    git(&app.repo(), &["add", "other.txt"]);
    git(&app.repo(), &["commit", "-qm", "other"]);
    let head = git(&app.repo(), &["rev-parse", "HEAD"]);
    app.engine.send(Command::Merge(id.clone(), None));
    let wanted = id.clone();
    app.until("the merge checks", move |w| {
        w.tickets.iter().any(|t| t.id == wanted && t.state == State::Checking && t.status == "Checking")
    });
    app.engine.send(Command::Saved(id.clone()));
    let n = app.t(&id).done_when.len();
    app.status(&id, &format!("Ready, {n} not proven"));
    assert!(matches!(app.t(&id).transcript.last(), Some(Entry::Note(n)) if n == "Not merged. A file was saved"));
    app.stays(&id, Duration::from_secs(4));
    assert_eq!(git(&app.repo(), &["rev-parse", "HEAD"]), head, "the person's branch is untouched");
    // The update the merge brought in is the new base, so the diff shows only the ticket's work.
    let diff = app.engine.diff(&id).unwrap();
    assert_eq!(diff.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["notes.txt"]);
}

#[test]
fn shaping_while_thinking_is_busy() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:slow An idea.", true);
    let wanted = id.clone();
    app.until("a tool call", move |w| w.tickets.iter().any(|t| t.id == wanted && t.status.starts_with("Ran sleep")));
    let t = app.t(&id);
    assert_eq!(t.state, State::Shaping);
    assert!(t.thinking && t.busy() && !t.needs_you(), "{t:#?}");
}

#[test]
fn shaping_done_needs_you() {
    let mut app = App::new("{}");
    let id = app.new_ticket("An idea.", true);
    app.until("a question", |w| w.tickets[0].question.is_some());
    let q = app.t(&id).question.clone().unwrap();
    app.engine.send(Command::Answer { ticket: id.clone(), question: q.id, choice: 0 });
    app.status(&id, "Ready to build");
    app.stays(&id, Duration::from_secs(2));
    let t = app.t(&id);
    assert_eq!(t.state, State::Shaping);
    assert!(!t.thinking && !t.busy() && t.needs_you(), "{t:#?}");
}

#[test]
fn question_needs_you_mid_turn() {
    let mut app = App::new("{}");
    let id = app.new_ticket("An idea.", true);
    app.until("a question", |w| w.tickets[0].question.is_some());
    let t = app.t(&id);
    assert!(t.thinking && !t.busy() && t.needs_you(), "{t:#?}");
}

#[test]
fn a_typed_message_answers_the_open_question() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:ask Which one?", false);
    app.until("a question", |w| w.tickets[0].question.is_some());
    app.engine.send(Command::Say(id.clone(), "Neither, round down".into()));
    app.state(&id, State::Ready);
    let t = app.t(&id);
    assert!(t.question.is_none());
    assert!(t.transcript.iter().any(|e| matches!(e, Entry::Claude(s) if s.contains("with Neither, round down"))), "{t:#?}");
    assert!(t.transcript.iter().any(|e| matches!(e, Entry::You(s) if s.contains("invoices use?") && s.contains("Neither"))));
}

#[test]
fn a_typed_message_never_allows_a_permission() {
    let mut app = App::new("{}");
    let id = app.new_ticket("fake:permission Edit it.", false);
    app.until("a permission question", |w| w.tickets[0].question.is_some());
    app.engine.send(Command::Say(id.clone(), "yes, allow it".into()));
    app.until("the end", |w| w.tickets[0].status == "No changes");
    assert!(app.engine.diff(&id).unwrap().files.is_empty());
    assert!(app.t(&id).transcript.iter().any(|e| matches!(e, Entry::Claude(s) if s.contains("They said: yes, allow it"))));
}

impl App {
    /// A shaped ticket split in two, built as the person saw it, with both children ready.
    fn split(&mut self) -> (TicketId, Vec<TicketId>) {
        let id = self.new_ticket("fake:split Two things at once.", true);
        let wanted = id.clone();
        self.until("a proposed split", move |w| {
            w.tickets.iter().any(|t| t.id == wanted && t.split.len() == 2 && t.status == "Ready to build")
        });
        let parts = self.t(&id).split.clone();
        self.engine.send(Command::Split(id.clone(), parts));
        let wanted = id.clone();
        self.until("both children ready", move |w| {
            let children: Vec<&Ticket> = w.tickets.iter().filter(|t| t.parent.as_deref() == Some(wanted.as_str())).collect();
            children.len() == 2 && children.iter().all(|t| t.state == State::Ready)
        });
        let children = self.t(&id).children.clone();
        (id, children)
    }
}

#[test]
fn a_split_builds_each_child_in_its_own_worktree() {
    let mut app = App::new(PASSES);
    let (id, children) = app.split();
    assert_eq!(children.len(), 2);
    let a = app.t(&children[0]).clone();
    let b = app.t(&children[1]).clone();
    assert_eq!((a.parent.as_deref(), b.parent.as_deref()), (Some(id.as_str()), Some(id.as_str())));
    assert_eq!(a.request, "fake:edit Add a line to the notes.");
    assert_eq!(b.request, "fake:edit Add another line to the notes.");
    assert!(a.approved && b.approved);
    assert!(a.session.is_some() && b.session.is_some() && a.session != b.session);
    let (pa, pb) = (a.place.clone().unwrap(), b.place.clone().unwrap());
    assert_ne!(pa.path, pb.path);
    assert_ne!(pa.branch, pb.branch);
    assert_eq!(a.done_when[0].text, "The notes have two lines");
    assert_eq!(a.done_when[0].check, Check::Command("test $(wc -l < notes.txt) -gt 1".into()));
    assert_eq!(b.done_when[0].check, Check::Look);
    // The repo's own checks hold for every child.
    assert!(b.done_when.iter().any(|l| l.check == Check::Command("test $(wc -l < notes.txt) -gt 1".into())));
    for child in &children {
        let diff = app.engine.diff(child).unwrap();
        assert_eq!(diff.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["notes.txt"]);
    }
    assert!(app.t(&id).split.is_empty());
    assert_eq!(git(&app.repo(), &["worktree", "list"]).lines().count(), 3);
}

#[test]
fn a_parent_is_merged_when_its_children_are() {
    let mut app = App::new(PASSES);
    let (id, children) = app.split();
    let parent = app.t(&id).clone();
    assert!(parent.place.is_none());
    assert!(app.engine.diff(&id).unwrap().files.is_empty());
    assert_eq!((parent.state, parent.status.as_str()), (State::Working, "0 of 2 merged"));
    assert!(!parent.busy() && !parent.needs_you());

    app.engine.send(Command::Merge(children[0].clone(), None));
    app.state(&children[0], State::Merged);
    app.status(&id, "1 of 2 merged");
    assert_eq!(app.t(&id).state, State::Working);

    // Nothing the person sends to the parent itself starts anything.
    app.engine.send(Command::Say(id.clone(), "fake:edit Do it here.".into()));
    app.engine.send(Command::Merge(id.clone(), None));
    app.stays(&id, Duration::from_secs(1));
    assert!(app.t(&id).place.is_none());

    app.engine.send(Command::Discard(children[1].clone()));
    app.until("the discard", |w| w.tickets.len() == 2);
    app.state(&id, State::Merged);
    assert!(app.t(&id).place.is_none());
}

#[test]
fn discarding_a_parent_discards_its_children() {
    let mut app = App::new(PASSES);
    let (id, _) = app.split();
    app.engine.send(Command::Discard(id));
    app.until("all gone", |w| w.tickets.is_empty());
    assert_eq!(git(&app.repo(), &["worktree", "list"]).lines().count(), 1);
    assert_eq!(git(&app.repo(), &["branch", "--list", "gw/*"]), "");
}

#[test]
fn old_tickets_load_without_a_parent() {
    let app = App::new("{}");
    app.engine.quit();
    let dir = app.dir.clone();
    std::mem::forget(app);
    // As saved before tickets could be split.
    let old = r#"{
  "id": "old-1", "title": "Old", "request": "Old work.", "state": "Ready", "approved": true,
  "status": "Ready", "done_when": [], "transcript": [{ "You": "Old work." }], "question": null,
  "by_claude": [], "comments": [], "place": null, "session": null, "created": 1, "tokens": 3
}"#;
    std::fs::write(dir.join("d/tickets/old-1.json"), old).unwrap();
    let app = App::open(dir);
    let t = app.t("old-1");
    assert_eq!((t.title.as_str(), t.state), ("Old", State::Ready));
    assert!(t.parent.is_none() && t.children.is_empty() && t.split.is_empty() && !t.is_parent());
}

#[test]
fn open_runs_the_app_command_in_the_worktree() {
    let setup = r#"{
        "env": { "WHO": "{ticket}" },
        "app": "echo \"{repo} {worktree} {ticket} $WHO $(pwd)\" > opened; while [ ! -e closed ]; do sleep 0.05; done"
    }"#;
    let mut app = App::new(setup);
    let id = app.new_ticket("fake:edit Add a line to the notes.", false);
    app.state(&id, State::Ready);
    assert!(app.last.app);
    let worktree = app.t(&id).place.clone().unwrap().path;
    app.engine.send(Command::Open(id.clone()));
    let opened = worktree.join("opened");
    let end = Instant::now() + Duration::from_secs(20);
    while !opened.exists() || std::fs::read_to_string(&opened).unwrap().is_empty() {
        assert!(Instant::now() < end, "the app never started");
        std::thread::sleep(Duration::from_millis(20));
    }
    let real = worktree.canonicalize().unwrap();
    assert_eq!(
        std::fs::read_to_string(&opened).unwrap().trim(),
        format!("{} {} {id} {id} {}", app.repo().display(), worktree.display(), real.display())
    );

    // The app is still running, and the engine goes on without waiting for it.
    let comment = Comment { file: "notes.txt".into(), line: 1, text: "Hi".into() };
    app.engine.send(Command::Comment(id.clone(), comment));
    let wanted = id.clone();
    app.until("the comment", move |w| w.tickets.iter().any(|t| t.id == wanted && !t.comments.is_empty()));
    assert!(!worktree.join("closed").exists());
    std::fs::write(worktree.join("closed"), "").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert!(!app.t(&id).transcript.iter().any(|e| matches!(e, Entry::Note(n) if n.starts_with("Can't open"))));
}

#[test]
fn a_failing_app_is_reported() {
    let mut app = App::new(r#"{ "app": "echo no such thing >&2; exit 3" }"#);
    let id = app.new_ticket("fake:edit Add a line to the notes.", false);
    app.state(&id, State::Ready);
    app.engine.send(Command::Open(id.clone()));
    let wanted = id.clone();
    app.until("the reason", move |w| {
        w.tickets.iter().any(|t| {
            t.id == wanted && t.transcript.iter().any(|e| matches!(e, Entry::Note(n) if n.starts_with("Can't open") && n.contains("no such thing")))
        })
    });
    assert_eq!(app.t(&id).state, State::Ready, "the work is as it was");
}
