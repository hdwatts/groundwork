//! Owns the [`Workspace`]. Takes [`Command`]s, publishes snapshots.
//!
//! One thread owns all state, so there are no locks around tickets. Everything slow
//! (git, setup, checks) runs on its own thread and reports back as a [`Msg`].

use crate::bridge::{self, Bridge, Request};
use crate::checks;
use crate::git::{self, MergeResult};
use crate::proposal;
use crate::model::*;
use crate::session::{self, Event, Session, Spec, Start};
use crate::setup::Setup;
use crate::store::Store;
use anyhow::{Context, Result, anyhow};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What the interface needs from the engine. Tests and design work use a fake.
pub trait Backend: Send + Sync {
    /// Never blocks.
    fn send(&self, command: Command);
    /// Runs git. Call it away from the interface thread.
    fn diff(&self, ticket: &TicketId) -> Result<Diff>;
    /// The app is closing. Stops every agent and returns when tickets are saved.
    fn quit(&self) {}
}

pub struct Config {
    pub repo: PathBuf,
    /// Everything this profile owns: tickets, worktrees, socket.
    pub data: PathBuf,
    pub profile: String,
    /// The program Claude Code calls back into: `groundwork hook`.
    pub app: PathBuf,
    pub claude: Option<PathBuf>,
    pub model: Option<String>,
}

pub struct Engine {
    tx: Mutex<Sender<Msg>>,
    places: Arc<Mutex<HashMap<TicketId, Place>>>,
    thread: Mutex<Option<thread::JoinHandle<()>>>,
}

enum Msg {
    Command(Command),
    Session { ticket: TicketId, run: u64, event: Event },
    Bridge(Request, Sender<Value>),
    Progress(TicketId, String),
    Prepared(TicketId, Result<Place>),
    Checked { ticket: TicketId, run: u64, line: usize, outcome: Outcome },
    /// `tree` is the worktree after the last check.
    /// The agent finished without changing anything, so there is nothing to check.
    Unchanged { ticket: TicketId, run: u64 },
    ChecksDone { ticket: TicketId, run: u64, merge: bool, tree: Result<String> },
    ReadyToMerge { ticket: TicketId, run: u64, result: Result<git::Updated> },
    Merged(TicketId, Result<MergeResult>),
    Discarded(TicketId, Result<()>),
    /// The setup's `app` failed to start, or ended with an error.
    AppFailed(TicketId, String),
    Quit,
}

const MAX_ROUNDS: u32 = 3;
const CHECK_TIMEOUT: Duration = Duration::from_secs(30 * 60);
const MAX_OUTPUT_TO_AGENT: usize = 4_000;

impl Engine {
    /// Starts the engine. The receiver gets a snapshot now and after every change.
    pub fn start(config: Config) -> Result<(Arc<Engine>, Receiver<Arc<Workspace>>)> {
        let repo = git::root(&config.repo)?;
        std::fs::create_dir_all(&config.data)?;
        let store = Store::open(config.data.clone())?;
        let setup = Setup::load(&repo)?;
        let (tx, rx) = channel();
        let (snapshots, out) = channel();
        let places = Arc::new(Mutex::new(HashMap::new()));

        let token = random_hex(32)?;
        let socket = config.data.join("s");
        let bridge = {
            let tx = Mutex::new(tx.clone());
            Bridge::listen(
                &socket,
                &token,
                Arc::new(move |request| {
                    let (reply, answer) = channel();
                    let sent = tx.lock().is_ok_and(|tx| tx.send(Msg::Bridge(request, reply)).is_ok());
                    // The answer may take hours. It fails only when the engine is gone.
                    if sent { answer.recv().unwrap_or_else(|_| gone()) } else { gone() }
                }),
            )?
        };

        let mut tickets = store.load()?;
        for t in &mut tickets {
            t.question = None;
            // A parent's state comes from its children.
            if matches!(t.state, State::Working | State::Checking) && !t.is_parent() {
                t.state = State::Stopped;
                t.status = "Interrupted".into();
            }
            for line in &mut t.done_when {
                if line.result == Outcome::Running {
                    line.result = Outcome::NotRun;
                }
            }
        }
        tickets.sort_by_key(|t| t.created);

        let claude = config.claude.clone().or_else(session::find_claude);
        let name = repo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut worker = Worker {
            ws: Workspace {
                repo: repo.clone(),
                repo_name: name,
                tickets,
                usage: Usage::default(),
                trust: untrusted(&config.data, &config.repo, &setup),
                app: false,
                problem: claude.is_none().then(|| "Claude Code not found".to_string()),
            },
            claude,
            config,
            repo,
            store,
            setup,
            token,
            socket,
            tx: tx.clone(),
            snapshots,
            places: places.clone(),
            live: HashMap::new(),
            queue: VecDeque::new(),
            always: HashSet::new(),
            dirty: HashSet::new(),
            runs: 0,
        };
        let thread = thread::Builder::new().name("engine".into()).spawn(move || {
            let _bridge = bridge;
            worker.run(rx);
        })?;
        Ok((Arc::new(Engine { tx: Mutex::new(tx), places, thread: Mutex::new(Some(thread)) }), out))
    }

    fn shut_down(&self) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(Msg::Quit);
        }
        if let Some(t) = self.thread.lock().ok().and_then(|mut t| t.take()) {
            let _ = t.join();
        }
    }
}

impl Backend for Engine {
    fn send(&self, command: Command) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(Msg::Command(command));
        }
    }

    fn diff(&self, ticket: &TicketId) -> Result<Diff> {
        let place = self.places.lock().map_err(|_| anyhow!("engine stopped"))?.get(ticket).cloned();
        match place {
            Some(place) => git::diff(&place),
            None => Ok(Diff::default()),
        }
    }

    fn quit(&self) {
        self.shut_down();
    }
}

/// What exists only while a ticket is active.
#[derive(Default)]
struct Live {
    session: Option<Session>,
    /// The id of a session that has not reported back yet, and whether it continues an older one.
    starting: Option<(String, bool)>,
    /// Events from an older run are ignored.
    run: u64,
    waiting: VecDeque<Pending>,
    rounds: u32,
    checks: Option<Arc<AtomicBool>>,
    /// Checks and merges in progress. Results from an older one are ignored.
    job: u64,
    preparing: bool,
    /// The version to merge once its checks pass.
    approved: String,
    /// Set while git changes the person's branch, which can't be taken back halfway.
    merging: bool,
}

struct Pending {
    question: Question,
    /// Permission requests that match an "Always here" answer.
    rule: Option<String>,
    reply: Sender<Value>,
}

struct Worker {
    ws: Workspace,
    config: Config,
    claude: Option<PathBuf>,
    repo: PathBuf,
    store: Store,
    setup: Setup,
    token: String,
    socket: PathBuf,
    tx: Sender<Msg>,
    snapshots: Sender<Arc<Workspace>>,
    places: Arc<Mutex<HashMap<TicketId, Place>>>,
    live: HashMap<TicketId, Live>,
    /// Tickets waiting for a free place, oldest first.
    queue: VecDeque<TicketId>,
    always: HashSet<String>,
    dirty: HashSet<TicketId>,
    runs: u64,
}

impl Worker {
    fn run(&mut self, rx: Receiver<Msg>) {
        self.publish();
        loop {
            let first = match rx.recv_timeout(Duration::from_secs(30)) {
                Ok(m) => m,
                Err(RecvTimeoutError::Timeout) => {
                    if self.ws.usage.limited_until.is_some_and(|t| t <= now()) {
                        self.ws.usage.limited_until = None;
                        self.publish();
                    }
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            };
            // A streaming agent sends many small events. Draw once for the lot.
            let mut quit = matches!(first, Msg::Quit);
            self.handle(first);
            while !quit && let Ok(m) = rx.try_recv() {
                quit = matches!(m, Msg::Quit);
                self.handle(m);
            }
            if self.ws.trust.is_none() {
                self.start_waiting();
            }
            self.publish();
            if quit {
                break;
            }
        }
        for live in self.live.values_mut() {
            if let Some(c) = &live.checks {
                c.store(true, Ordering::Relaxed);
            }
            live.session.take();
        }
    }

    fn publish(&mut self) {
        self.roll_up();
        for id in std::mem::take(&mut self.dirty) {
            let saved = match self.ws.tickets.iter().find(|t| t.id == id) {
                Some(t) => self.store.save(t),
                None => self.store.remove(&id),
            };
            if let Err(e) = saved {
                self.ws.problem = Some(format!("Can't save: {e}"));
            }
        }
        if let Ok(mut places) = self.places.lock() {
            *places = self.ws.tickets.iter().filter_map(|t| Some((t.id.clone(), t.place.clone()?))).collect();
        }
        self.ws.usage.tokens = self.ws.tickets.iter().map(|t| t.tokens).sum();
        self.ws.app = self.setup.app.is_some();
        let _ = self.snapshots.send(Arc::new(self.ws.clone()));
    }

    fn roll_up(&mut self) {
        self.dirty.extend(self.ws.roll_up());
    }

    fn ticket(&mut self, id: &str) -> Option<&mut Ticket> {
        self.dirty.insert(id.to_string());
        self.ws.tickets.iter_mut().find(|t| t.id == id)
    }

    fn peek(&self, id: &str) -> Option<&Ticket> {
        self.ws.tickets.iter().find(|t| t.id == id)
    }

    fn live(&mut self, id: &str) -> &mut Live {
        self.live.entry(id.to_string()).or_default()
    }

    fn set(&mut self, id: &str, state: State, status: &str) {
        if let Some(t) = self.ticket(id) {
            t.state = state;
            t.status = status.to_string();
        }
    }

    fn note(&mut self, id: &str, text: impl Into<String>) {
        if let Some(t) = self.ticket(id) {
            t.transcript.push(Entry::Note(text.into()));
        }
    }

    fn fail(&mut self, id: &str, status: &str, detail: impl std::fmt::Display) {
        self.set(id, State::Stopped, status);
        self.note(id, format!("{status}: {detail}"));
    }

    /// The work is as ready as it was, so the person can merge again once the reason is gone.
    fn not_merged(&mut self, id: &str, why: &anyhow::Error) {
        self.set(id, State::Ready, "Can't merge");
        self.note(id, format!("Can't merge: {why:#}"));
    }

    fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Command(c) => self.command(c),
            Msg::Session { ticket, run, event } => {
                if self.live.get(&ticket).is_some_and(|l| l.run == run) {
                    self.event(&ticket, event);
                }
            }
            Msg::Bridge(request, reply) => self.request(request, reply),
            Msg::Progress(id, status) => {
                if let Some(t) = self.ticket(&id)
                    && t.state == State::Working
                {
                    t.status = status;
                }
            }
            Msg::Prepared(id, result) => self.prepared(&id, result),
            Msg::Checked { ticket, run, line, outcome } => {
                if self.live.get(&ticket).is_some_and(|l| l.job == run)
                    && let Some(l) = self.ticket(&ticket).and_then(|t| t.done_when.get_mut(line))
                {
                    l.result = outcome;
                }
            }
            Msg::Unchanged { ticket, run } => {
                if self.live.get(&ticket).is_some_and(|l| l.job == run) {
                    self.live(&ticket).checks = None;
                    self.end_session(&ticket);
                    if let Some(t) = self.ticket(&ticket) {
                        t.done_when.iter_mut().filter(|l| l.result == Outcome::Running).for_each(|l| l.result = Outcome::NotRun);
                    }
                    self.set(&ticket, State::Stopped, "No changes");
                }
            }
            Msg::ChecksDone { ticket, run, merge, tree } => {
                if self.live.get(&ticket).is_some_and(|l| l.job == run) {
                    self.checks_done(&ticket, merge, tree);
                }
            }
            Msg::ReadyToMerge { ticket, run, result } => {
                if self.live.get(&ticket).is_some_and(|l| l.job == run) {
                    self.ready_to_merge(&ticket, result);
                } else if let (Ok(updated), Some(place)) = (&result, self.ticket(&ticket).and_then(|t| t.place.as_mut())) {
                    // The merge was called off, but the worktree holds the update now, so its base moved.
                    place.base = updated.base.clone();
                }
            }
            Msg::Merged(id, result) => self.merged(&id, result),
            Msg::Discarded(id, result) => {
                if let Err(e) = result {
                    self.fail(&id, "Can't discard", e);
                } else {
                    self.ws.tickets.retain(|t| t.id != id);
                    self.live.remove(&id);
                    self.dirty.insert(id);
                }
            }
            Msg::AppFailed(id, why) => self.note(&id, format!("Can't open: {why}")),
            Msg::Quit => {}
        }
    }

    // ---- what the person does ----

    fn command(&mut self, command: Command) {
        let about = match &command {
            Command::New { .. } | Command::Trust(_) => None,
            Command::Build(id, _) | Command::Split(id, _) | Command::Say(id, _) | Command::SetLines(id, _) | Command::Comment(id, _) => Some(id),
            Command::Check(id) | Command::Open(id) | Command::Stop(id) | Command::SendBack(id) | Command::Merge(id, _) | Command::Discard(id) => Some(id),
            Command::Answer { ticket, .. } | Command::Looked { ticket, .. } => Some(ticket),
            // The file is written whatever happens here, so its results must go even now.
            Command::Saved(id) => return self.saved(id),
        };
        if about.is_some_and(|id| !self.command_allowed(id)) {
            return;
        }
        // A parent has no agent or folder of its own. Its children do the work.
        if about.is_some_and(|id| self.peek(id).is_some_and(Ticket::is_parent))
            && !matches!(command, Command::Stop(_) | Command::Discard(_))
        {
            return;
        }
        // Until the person trusts the repo, nothing starts. What exists can still be stopped or removed.
        if self.ws.trust.is_some() && !matches!(command, Command::Trust(_) | Command::Stop(_) | Command::Discard(_)) {
            return;
        }
        match command {
            Command::Trust(seen) => self.trust(seen),
            Command::New { request, done_when, shape } => self.new_ticket(request, done_when, shape),
            Command::Build(id, seen) => {
                self.set_lines(&id, seen);
                if let Some(t) = self.ticket(&id) {
                    t.approved = true;
                    t.split.clear();
                }
                self.build(&id);
            }
            Command::Split(id, seen) => self.split(&id, seen),
            Command::Say(id, text) => self.say(&id, &text, true),
            Command::Answer { ticket, question, choice } => self.answer(&ticket, &question, choice),
            Command::SetLines(id, lines) => self.set_lines(&id, lines),
            Command::Looked { ticket, line, ok } => self.looked(&ticket, line, ok),
            Command::Check(id) => {
                if self.peek(&id).is_some_and(|t| t.place.is_some()) && !self.busy(&id) {
                    self.live(&id).rounds = 0;
                    self.check(&id, false);
                }
            }
            Command::Open(id) => self.open(&id),
            Command::Stop(id) => self.stop(&id),
            Command::Comment(id, comment) => {
                if let Some(t) = self.ticket(&id) {
                    t.comments.push(comment);
                }
            }
            Command::SendBack(id) => self.send_back(&id),
            Command::Merge(id, seen) => self.merge(&id, seen),
            Command::Discard(id) => self.discard(&id),
            Command::Saved(id) => self.saved(&id),
        }
    }

    /// The person changed the folder by hand. As in `say`, nothing that was proven still is.
    /// Checks and a merge that has not reached the person's branch stop, and the ticket settles.
    fn saved(&mut self, id: &str) {
        let Some(t) = self.peek(id) else { return };
        // Git is changing the person's branch with the version that was checked. That can't stop halfway.
        if self.live.get(id).is_some_and(|l| l.merging) || t.state == State::Merged {
            return;
        }
        // Updating from the branch says "Merging"; the checks of a merge hold the version approved.
        let merging = t.state == State::Checking
            && (t.status == "Merging" || self.live.get(id).is_some_and(|l| !l.approved.is_empty()));
        self.cancel_checks(id);
        self.live(id).approved.clear();
        if let Some(t) = self.ticket(id) {
            t.done_when.iter_mut().for_each(|l| l.result = Outcome::NotRun);
        }
        if merging {
            self.note(id, "Not merged. A file was saved");
        }
        self.settle(id);
    }

    /// Starts the setup's `app` in the ticket's worktree. It runs on its own until it ends,
    /// and only an error comes back.
    fn open(&mut self, id: &str) {
        let (Some(app), Some(place)) = (&self.setup.app, self.peek(id).and_then(|t| t.place.clone())) else {
            return;
        };
        let command = crate::setup::fill(app, &self.repo, &place.path, id);
        let env = self.setup.env(&self.repo, &place.path, id);
        let (tx, id) = (self.tx.clone(), id.to_string());
        thread::spawn(move || {
            let why = match checks::launch(&command, &place.path, &env) {
                Ok(ran) if ran.ok => return,
                Ok(ran) => {
                    let output = ran.output.trim();
                    let output = &output[output.floor_char_boundary(output.len().saturating_sub(MAX_OUTPUT_TO_AGENT))..];
                    if output.is_empty() { format!("{command} failed") } else { format!("{command} failed\n{output}") }
                }
                Err(e) => format!("{e:#}"),
            };
            let _ = tx.send(Msg::AppFailed(id, why));
        });
    }

    fn command_allowed(&self, id: &str) -> bool {
        let merging = |id: &str| self.live.get(id).is_some_and(|l| l.merging);
        !merging(id) && !self.peek(id).is_some_and(|t| t.children.iter().any(|c| merging(c)))
    }

    /// Replaces the lines. A result survives only if its line is unchanged.
    fn set_lines(&mut self, id: &str, lines: Vec<Line>) {
        // Running checks report by position, so they can't outlive the list they started from.
        let checking = self.live.get(id).is_some_and(|l| l.checks.is_some());
        self.cancel_checks(id);
        if let Some(t) = self.ticket(id) {
            let old = std::mem::take(&mut t.done_when);
            t.done_when = lines
                .into_iter()
                .map(|l| {
                    let same = old.iter().find(|o| o.text == l.text && o.check == l.check);
                    Line { result: same.map_or(Outcome::NotRun, |o| o.result.clone()), ..l }
                })
                .collect();
        }
        if checking {
            self.check(id, false);
        }
    }

    fn new_ticket(&mut self, request: String, done_when: Vec<Line>, shape: bool) {
        // Without shaping, every line came from the person or the trusted setup.
        let Some(id) = self.add_ticket(request, done_when, !shape, None) else { return };
        if shape {
            let message = self.peek(&id).map(|t| shaping_message(&t.request)).unwrap_or_default();
            self.start_session(&id, true, &message);
        } else {
            self.build(&id);
        }
    }

    /// Builds each part the person saw as its own ticket, with its own folder, agent and merge.
    fn split(&mut self, id: &str, parts: Vec<Part>) {
        if !self.peek(id).is_some_and(|t| t.state == State::Shaping && t.parent.is_none()) || self.busy(id) {
            return;
        }
        let parts: Vec<Part> = parts.into_iter().filter(|p| !p.request.trim().is_empty()).collect();
        if parts.is_empty() {
            return;
        }
        self.drop_questions(id);
        self.end_session(id);
        let children: Vec<TicketId> =
            parts.into_iter().filter_map(|p| self.add_ticket(p.request, p.done_when, true, Some(id.to_string()))).collect();
        let n = children.len();
        if let Some(t) = self.ticket(id) {
            t.approved = true;
            t.split.clear();
            t.done_when.clear();
            t.session = None;
            t.children = children.clone();
            t.transcript.push(Entry::Note(format!("Split into {n} tickets")));
        }
        self.live.remove(id);
        for child in &children {
            self.build(child);
        }
    }

    fn add_ticket(&mut self, request: String, mut done_when: Vec<Line>, approved: bool, parent: Option<TicketId>) -> Option<TicketId> {
        let request = request.trim().to_string();
        if request.is_empty() {
            return None;
        }
        done_when.retain(|l| !l.text.trim().is_empty());
        // Only the engine sets a result, wherever a line comes from.
        done_when.iter_mut().for_each(|l| l.result = Outcome::NotRun);
        for command in &self.setup.checks {
            let check = Check::Command(command.clone());
            if !done_when.iter().any(|l| l.check == check) {
                done_when.push(Line { text: command.clone(), check, result: Outcome::NotRun });
            }
        }
        let title = title(&request);
        let id = unique(&slug(&title), |id| self.ws.tickets.iter().any(|t| t.id == id));
        self.ws.tickets.push(Ticket {
            id: id.clone(),
            title,
            request: request.clone(),
            state: State::Shaping,
            approved,
            status: "Starting".into(),
            done_when,
            transcript: vec![Entry::You(request.clone())],
            question: None,
            by_claude: vec![],
            comments: vec![],
            place: None,
            session: None,
            created: now(),
            tokens: 0,
            parent,
            children: vec![],
            split: vec![],
            thinking: false,
        });
        self.dirty.insert(id.clone());
        Some(id)
    }

    /// Starts building, or waits for a free place.
    fn build(&mut self, id: &str) {
        if self.busy(id) || self.queue.iter().any(|q| q == id) {
            return;
        }
        // The builder starts fresh from the agreed ticket, not from the exploring session.
        self.end_session(id);
        if let Some(t) = self.ticket(id)
            && t.state == State::Shaping
        {
            t.session = None;
        }
        self.set(id, State::Working, "Waiting for a place");
        self.queue.push_back(id.to_string());
    }

    fn start_waiting(&mut self) {
        // The repo may have changed since the last ticket, by a pull for example.
        if !self.queue.is_empty() {
            self.ws.trust = untrusted(&self.config.data, &self.repo, &self.setup);
            if self.ws.trust.is_some() {
                return;
            }
        }
        while let Some(id) = self.queue.front().cloned() {
            let running = self
                .ws
                .tickets
                .iter()
                .filter(|t| matches!(t.state, State::Working | State::Checking) && !t.is_parent() && !self.queue.contains(&t.id))
                .count();
            if running >= self.setup.at_once.max(1) {
                return;
            }
            self.queue.pop_front();
            self.prepare(&id);
        }
    }

    fn prepare(&mut self, id: &str) {
        if let Some(place) = self.peek(id).and_then(|t| t.place.clone()) {
            self.prepared(id, Ok(place));
            return;
        }
        self.set(id, State::Working, "Preparing a copy");
        self.live(id).preparing = true;
        let (tx, repo, setup, id) = (self.tx.clone(), self.repo.clone(), self.setup.clone(), id.to_string());
        let path = self.config.data.join("worktrees").join(&id);
        let branch = format!("gw/{}/{id}", self.config.profile);
        thread::spawn(move || {
            let result = (|| {
                let place = git::add_worktree(&repo, &path, &branch)?;
                let progress = |s: &str| {
                    let _ = tx.send(Msg::Progress(id.clone(), s.to_string()));
                };
                if let Err(e) = setup.prepare(&repo, &path, &id, &progress) {
                    // A half-prepared copy would confuse the next attempt.
                    let _ = git::remove_worktree(&repo, &place, true);
                    return Err(e);
                }
                Ok(place)
            })();
            let _ = tx.send(Msg::Prepared(id, result));
        });
    }

    fn prepared(&mut self, id: &str, result: Result<Place>) {
        self.live(id).preparing = false;
        match result {
            Err(e) => self.fail(id, "Setup failed", format!("{e:#}")),
            Ok(place) => {
                let Some(t) = self.ticket(id) else {
                    // Discarded while preparing.
                    let _ = git::remove_worktree(&self.repo, &place, true);
                    return;
                };
                t.place = Some(place);
                if t.state != State::Working {
                    return;
                }
                let message = self.build_message(id);
                self.start_session(id, false, &message);
            }
        }
    }

    /// Whether everything Claude Code would pick up in `dir` is what the person trusted.
    fn vetted(&self, dir: &Path, base: Option<&str>) -> anyhow::Result<()> {
        let known = trusted(&self.config.data);
        let here = claude_runs(dir)?;
        let mut wrong: Vec<&str> = here.iter().filter(|r| !known.contains(r)).map(|r| claude_file(r).unwrap_or(r)).collect();
        // Settings and hooks can also forbid things, so a copy without them is not the same.
        let here: Vec<&str> = here.iter().filter_map(|r| claude_file(r)).collect();
        for file in known.iter().filter_map(|r| claude_file(r)).filter(|f| !here.contains(f)) {
            // Files outside git, such as settings.local.json, never were in a ticket's copy.
            if git::has_file(&self.repo, base.unwrap_or("HEAD"), file)? {
                wrong.push(file);
            }
        }
        if wrong.is_empty() { Ok(()) } else { Err(anyhow!(wrong.join(", "))) }
    }

    fn not_trusted(&mut self, id: &str, why: &anyhow::Error) {
        self.end_session(id);
        self.ws.trust = untrusted(&self.config.data, &self.repo, &self.setup);
        self.fail(id, "Not trusted", format!("{why:#}"));
    }

    fn start_session(&mut self, id: &str, read_only: bool, message: &str) {
        let Some(claude) = self.claude.clone() else {
            self.fail(id, "Claude Code not found", "Install it, then try again");
            return;
        };
        let Some(t) = self.peek(id) else { return };
        let cwd = match (&t.place, read_only) {
            (Some(p), _) => p.path.clone(),
            (None, true) => self.repo.clone(),
            (None, false) => return self.fail(id, "No working copy", "Discard this ticket and start again"),
        };
        // The last moment before Claude Code reads them, and in the folder it reads them from.
        let base = t.place.as_ref().map(|p| p.base.clone());
        if let Err(e) = self.vetted(&cwd, base.as_deref()) {
            return self.not_trusted(id, &e);
        }
        let Some(t) = self.peek(id) else { return };
        let (start, session_id) = match &t.session {
            Some(s) => (Start::Resume(s.clone()), s.clone()),
            None => match uuid() {
                Ok(u) => (Start::New(u.clone()), u),
                Err(e) => return self.fail(id, "Can't start", e),
            },
        };
        let resuming = matches!(start, Start::Resume(_));
        // A new session knows nothing, so it gets the whole ticket and not only the last message.
        let whole = (!resuming && !read_only).then(|| self.build_message(id));
        let message = whole.as_deref().unwrap_or(message);
        let env = if read_only { vec![] } else { self.setup.env(&self.repo, &cwd, id) };
        self.runs += 1;
        let run = self.runs;
        let (events, from_session) = channel();
        let spec = Spec {
            claude,
            cwd,
            env,
            start,
            mode: if read_only { "dontAsk".into() } else { session::person_mode() },
            read_only,
            model: self.config.model.clone(),
            system: SYSTEM.into(),
            settings: bridge::settings(&self.config.app, &self.socket, &self.token, id),
        };
        match Session::start(spec, events) {
            Err(e) => self.fail(id, "Can't start Claude Code", format!("{e:#}")),
            Ok(session) => {
                if let Err(e) = session.say(message) {
                    return self.fail(id, "Can't reach Claude Code", format!("{e:#}"));
                }
                let live = self.live(id);
                live.session = Some(session);
                live.run = run;
                live.starting = Some((session_id, resuming));
                if let Some(t) = self.ticket(id) {
                    t.state = if read_only { State::Shaping } else { State::Working };
                    t.status = "Starting".into();
                    t.thinking = true;
                }
                let (tx, ticket) = (self.tx.clone(), id.to_string());
                thread::spawn(move || {
                    for event in from_session {
                        if tx.send(Msg::Session { ticket: ticket.clone(), run, event }).is_err() {
                            break;
                        }
                    }
                });
            }
        }
    }

    /// Sends a message, starting the session again if it has ended.
    fn say(&mut self, id: &str, text: &str, from_person: bool) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let Some(t) = self.ticket(id) else { return };
        if t.state == State::Merged {
            return;
        }
        // While a question is open the agent waits for it and reads nothing else.
        if from_person && self.answer_in_words(id, text) {
            return;
        }
        let Some(t) = self.ticket(id) else { return };
        if from_person {
            t.transcript.push(Entry::You(text.to_string()));
        }
        let shaping = !t.approved;
        if from_person {
            self.live(id).rounds = 0;
        }
        self.cancel_checks(id);
        if !shaping && let Some(t) = self.ticket(id) {
            // The agent is about to change things, so nothing that was proven still is.
            t.done_when.iter_mut().for_each(|l| l.result = Outcome::NotRun);
        }
        // Claude Code reads its settings again while it runs.
        if self.live.get(id).is_some_and(|l| l.session.is_some()) {
            let place = self.peek(id).and_then(|t| t.place.clone());
            let cwd = place.as_ref().map_or(&self.repo, |p| &p.path);
            if let Err(e) = self.vetted(cwd, place.as_ref().map(|p| p.base.as_str())) {
                return self.not_trusted(id, &e);
            }
        }
        let sent = self.live.get(id).and_then(|l| l.session.as_ref()).is_some_and(|s| s.say(text).is_ok());
        if sent {
            self.set(id, if shaping { State::Shaping } else { State::Working }, "Thinking");
            if let Some(t) = self.ticket(id) {
                t.thinking = true;
            }
        } else if self.peek(id).is_some_and(|t| t.place.is_none()) && !shaping {
            // Never got as far as a working copy. The message is in the transcript, which the build includes.
            self.build(id);
        } else {
            self.start_session(id, shaping, text);
        }
    }

    /// What the person typed is the answer to the question on screen. For a permission it is a no
    /// with the reason, never a yes. False if nothing was asked.
    fn answer_in_words(&mut self, id: &str, text: &str) -> bool {
        let live = self.live(id);
        let Some(p) = live.waiting.pop_front() else { return false };
        live.rounds = 0;
        let _ = p.reply.send(match p.question.kind {
            QuestionKind::Decision => json!(text),
            QuestionKind::Permission => denied(&format!("The person did not allow this. They said: {text}")),
        });
        if let Some(t) = self.ticket(id) {
            t.transcript.push(Entry::You(match p.question.kind {
                QuestionKind::Decision => format!("{}\n{text}", p.question.text),
                QuestionKind::Permission => format!("{NO}: {}\n{text}", p.question.text),
            }));
        }
        self.show_next_question(id);
        true
    }

    fn answer(&mut self, id: &str, question: &str, choice: usize) {
        let live = self.live(id);
        let Some(at) = live.waiting.iter().position(|p| p.question.id == question) else { return };
        if live.waiting[at].question.options.get(choice).is_none() {
            return;
        }
        let Some(p) = live.waiting.remove(at) else { return };
        let label = p.question.options[choice].label.clone();
        let reply = match p.question.kind {
            QuestionKind::Decision => json!(label),
            QuestionKind::Permission => {
                if label == ALWAYS
                    && let Some(rule) = p.rule
                {
                    self.always.insert(rule);
                }
                permission(label != NO)
            }
        };
        let _ = p.reply.send(reply);
        if let Some(t) = self.ticket(id) {
            t.transcript.push(Entry::You(match p.question.kind {
                QuestionKind::Decision => format!("{} {label}", p.question.text),
                QuestionKind::Permission => format!("{label}: {}", p.question.text),
            }));
        }
        self.show_next_question(id);
    }

    fn show_next_question(&mut self, id: &str) {
        let next = self.live(id).waiting.front().map(|p| p.question.clone());
        if let Some(t) = self.ticket(id) {
            if next.is_none() && t.question.is_some() {
                t.status = "Thinking".into();
            }
            if let Some(q) = &next {
                t.status = if q.kind == QuestionKind::Permission { "Allow?" } else { "A question" }.into();
            }
            t.question = next;
        }
    }

    fn looked(&mut self, id: &str, line: usize, ok: bool) {
        let Some(place) = self.peek(id).and_then(|t| t.place.clone()) else { return };
        let tree = match git::tree(&place.path) {
            Ok(tree) => tree,
            Err(e) => return self.note(id, format!("Can't record that: {e:#}")),
        };
        let Some(t) = self.ticket(id) else { return };
        let Some(l) = t.done_when.get_mut(line).filter(|l| l.check == Check::Look) else { return };
        l.result = if ok {
            Outcome::Passed { at: now(), tree, output: "You said yes".into() }
        } else {
            Outcome::Failed { at: now(), tree, output: "You said no".into() }
        };
        self.settle(id);
    }

    fn stop(&mut self, id: &str) {
        if let Some(children) = self.peek(id).filter(|t| t.is_parent()).map(|t| t.children.clone()) {
            return children.iter().for_each(|c| self.stop(c));
        }
        self.queue.retain(|q| q != id);
        self.cancel_checks(id);
        self.drop_questions(id);
        self.end_session(id);
        if self.peek(id).is_some_and(|t| !matches!(t.state, State::Merged | State::Ready)) {
            self.set(id, State::Stopped, "Stopped");
        }
    }

    fn send_back(&mut self, id: &str) {
        let Some(t) = self.ticket(id) else { return };
        let comments = std::mem::take(&mut t.comments);
        if comments.is_empty() {
            return;
        }
        let list: Vec<String> = comments.iter().map(|c| format!("- {}:{}: {}", c.file, c.line, c.text)).collect();
        self.say(id, &format!("Comments on your changes:\n{}", list.join("\n")), true);
    }

    // ---- what the agent does ----

    fn event(&mut self, id: &str, event: Event) {
        match event {
            Event::Started { .. } => {
                if let Some((session, _)) = self.live(id).starting.take()
                    && let Some(t) = self.ticket(id)
                {
                    t.session = Some(session);
                }
                self.ws.problem = None;
                self.set_status(id, "Thinking");
            }
            Event::Text(text) => {
                if let Some(t) = self.ticket(id) {
                    let found = proposal::read(&text);
                    t.by_claude.extend(found.chose);
                    // The agent may propose lines while shaping. Once building has started they are
                    // agreed, and an agent that could rewrite them could always finish.
                    let agreed = t.state != State::Shaping;
                    let proposed = !found.lines.is_empty() || !found.split.is_empty();
                    let text = if agreed && proposed { text } else { found.rest };
                    // The newest split replaces the one before.
                    if !agreed && !found.split.is_empty() {
                        t.split = found.split;
                    }
                    for new in found.lines.into_iter().filter(|_| !agreed) {
                        if !t.done_when.iter().any(|l| l.text == new.text) {
                            t.done_when.push(new);
                        }
                    }
                    if !text.is_empty() {
                        t.transcript.push(Entry::Claude(text));
                    }
                    t.status = "Thinking".into();
                }
            }
            Event::Tool { id: tool, title, detail, diff } => {
                if let Some(t) = self.ticket(id) {
                    t.status = title.clone();
                    t.transcript.push(Entry::Tool { id: tool, title, detail, state: ToolState::Running, diff });
                }
            }
            Event::ToolDone { id: tool, ok, output } => {
                if let Some(t) = self.ticket(id) {
                    let found = t.transcript.iter_mut().rev().find_map(|e| match e {
                        Entry::Tool { id, state, detail, .. } if *id == tool => Some((state, detail)),
                        _ => None,
                    });
                    if let Some((state, detail)) = found {
                        *state = if ok { ToolState::Done } else { ToolState::Failed };
                        if !output.is_empty() {
                            *detail = output;
                        }
                    }
                }
            }
            Event::TurnDone { ok, message, tokens } => {
                if let Some(t) = self.ticket(id) {
                    t.tokens += tokens;
                    t.thinking = false;
                }
                self.drop_questions(id);
                let shaping = self.peek(id).is_some_and(|t| t.state == State::Shaping);
                if !ok {
                    self.end_session(id);
                    self.fail(id, "Stopped", message);
                } else if shaping {
                    self.set_status(id, "Ready to build");
                } else {
                    self.check(id, false);
                }
            }
            Event::Limited { until } => {
                self.ws.usage.limited_until = until.or(Some(now() + 3600));
                self.drop_questions(id);
                self.end_session(id);
                self.set(id, State::Stopped, "Limit reached");
            }
            Event::SignedOut => {
                self.ws.problem = Some("Signed out".into());
                self.end_session(id);
                self.set(id, State::Stopped, "Signed out");
            }
            Event::Exited { code, stderr } => {
                self.drop_questions(id);
                self.live(id).session = None;
                if let Some((_, true)) = self.live(id).starting.take() {
                    // Claude Code no longer has that session. The ticket holds everything that matters.
                    if let Some(t) = self.ticket(id) {
                        t.session = None;
                        let shaping = t.state == State::Shaping;
                        let message = if shaping { shaping_message(&t.request) } else { String::new() };
                        self.start_session(id, shaping, &message);
                    }
                    return;
                }
                let thinking = self.ticket(id).is_some_and(|t| std::mem::take(&mut t.thinking));
                if self.peek(id).is_some_and(|t| t.state == State::Working || t.state == State::Shaping && thinking) {
                    let why = if stderr.trim().is_empty() { format!("exit code {code:?}") } else { tail(&stderr, 600) };
                    self.fail(id, "Claude Code stopped", why);
                }
            }
        }
    }

    /// The whole ticket for an agent that starts building it, with the larger request it is part of.
    fn build_message(&self, id: &str) -> String {
        let Some(t) = self.peek(id) else { return String::new() };
        let mut m = build_message(t);
        if let Some(parent) = t.parent.as_deref().and_then(|p| self.peek(p)) {
            m += "\n\nThis ticket is one part of a larger request. The other parts are separate tickets, built and merged on their own, so do only this part.\nThe whole request:\n";
            m += &build_message(parent);
        }
        m
    }

    fn set_status(&mut self, id: &str, status: &str) {
        if let Some(t) = self.ticket(id) {
            t.status = status.into();
        }
    }

    fn request(&mut self, request: Request, reply: Sender<Value>) {
        let Request { ticket, payload } = request;
        match payload["hook_event_name"].as_str() {
            Some("PreToolUse") if payload["tool_name"] == "AskUserQuestion" => self.ask(&ticket, &payload["tool_input"], reply),
            Some("PreToolUse") => {
                let _ = reply.send(self.fence(&ticket, &payload).map_or(json!({}), |reason| refusal(&reason)));
            }
            Some("PermissionRequest") => self.ask_permission(ticket, &payload, reply),
            _ => {
                let _ = reply.send(json!({}));
            }
        }
    }

    /// Claude Code's own question tool. The hook lets it run with the person's answers filled in.
    fn ask(&mut self, id: &str, input: &Value, reply: Sender<Value>) {
        let questions = input["questions"].as_array().cloned().unwrap_or_default();
        let known = self.peek(id).is_some();
        let mut waiting = vec![];
        for q in &questions {
            let text = q["question"].as_str().unwrap_or_default().to_string();
            let options: Vec<Choice> = q["options"].as_array().into_iter().flatten().filter_map(|o| {
                Some(Choice { label: o["label"].as_str()?.into(), detail: o["description"].as_str().unwrap_or_default().into() })
            }).collect();
            if !known || text.is_empty() || options.is_empty() {
                let _ = reply.send(refusal("Each question needs a text and options."));
                return;
            }
            let (tx, answer) = channel();
            let question = Question { id: format!("q{}", self.next()), kind: QuestionKind::Decision, text: text.clone(), options };
            waiting.push((text, answer, Pending { question, rule: None, reply: tx }));
        }
        let mut answers = vec![];
        for (text, answer, pending) in waiting {
            answers.push((text, answer));
            self.wait(id, pending);
        }
        let mut input = input.clone();
        thread::spawn(move || {
            let mut all = serde_json::Map::new();
            for (text, answer) in answers {
                match answer.recv() {
                    Ok(Value::String(label)) => all.insert(text, label.into()),
                    _ => {
                        let _ = reply.send(refusal("The question was withdrawn without an answer."));
                        return;
                    }
                };
            }
            input["answers"] = all.into();
            let _ = reply.send(json!({ "hookSpecificOutput": {
                "hookEventName": "PreToolUse", "permissionDecision": "allow", "updatedInput": input } }));
        });
    }

    /// Keeps an agent's own editing tools out of other people's work. A shell command can still
    /// do anything the person can; this is not a security boundary.
    fn fence(&self, id: &str, payload: &Value) -> Option<String> {
        let input = &payload["tool_input"];
        if let Some(command) = input["command"].as_str()
            && pushes(command)
        {
            return Some("Groundwork merges and pushes when the person says so. Leave your work in this folder.".into());
        }
        if !matches!(payload["tool_name"].as_str(), Some("Edit" | "Write" | "MultiEdit" | "NotebookEdit")) {
            return None;
        }
        let path = input["file_path"].as_str().or(input["notebook_path"].as_str())?;
        let place = self.peek(id)?.place.as_ref();
        let base = place.map(|p| p.path.as_path()).unwrap_or(&self.repo);
        let target = resolve(&base.join(path));
        if let Some(inside) = place.and_then(|p| target.strip_prefix(resolve(&p.path)).ok()) {
            // The Mac's file system ignores case.
            let inside = inside.to_string_lossy().to_lowercase();
            return is_claude_file(&inside).then(|| format!("{path} changes what Claude Code runs. Only the person edits it."));
        }
        let forbidden = [&self.repo, &self.config.data];
        forbidden
            .iter()
            .any(|f| target.starts_with(resolve(f)))
            .then(|| format!("{path} is outside this ticket's folder. Work in {}.", base.display()))
    }

    fn ask_permission(&mut self, id: TicketId, payload: &Value, reply: Sender<Value>) {
        let tool = payload["tool_name"].as_str().unwrap_or("a tool").to_string();
        let input = &payload["tool_input"];
        let main = ["command", "file_path", "url", "query"].iter().find(|k| input[**k].is_string());
        let what = main.and_then(|k| input[*k].as_str()).map_or_else(|| input.to_string(), str::to_string);
        // Everything else the call would do is shown too, and "always" means exactly this call.
        let mut rest = input.clone();
        if let Some(rest) = rest.as_object_mut() {
            // Free text about a shell command. For any other tool it may be part of what happens.
            if tool == "Bash" {
                rest.remove("description");
            }
        }
        let rule = format!("{id}\u{0}{tool}\u{0}{rest}");
        if let (Some(rest), Some(main)) = (rest.as_object_mut(), main) {
            rest.remove(*main);
        }
        let more = match rest.as_object() {
            Some(o) if main.is_some() && !o.is_empty() => format!("\n{rest}"),
            _ => String::new(),
        };
        if self.always.contains(&rule) {
            let _ = reply.send(permission(true));
            return;
        }
        if self.peek(&id).is_none() {
            let _ = reply.send(permission(false));
            return;
        }
        let question = Question {
            id: format!("q{}", self.next()),
            kind: QuestionKind::Permission,
            text: if tool == "Bash" { format!("{what}{more}") } else { format!("{tool} {what}{more}") },
            options: [(ONCE, ""), (ALWAYS, "Exactly this, in this ticket, until Groundwork quits"), (NO, "")]
                .map(|(l, d)| Choice { label: l.into(), detail: d.into() })
                .into(),
        };
        self.wait(&id, Pending { question, rule: Some(rule), reply });
    }

    fn wait(&mut self, id: &str, pending: Pending) {
        self.live(id).waiting.push_back(pending);
        self.show_next_question(id);
    }

    fn next(&mut self) -> u64 {
        self.runs += 1;
        self.runs
    }

    fn drop_questions(&mut self, id: &str) {
        let Some(live) = self.live.get_mut(id) else { return };
        for p in live.waiting.drain(..) {
            let _ = p.reply.send(match p.question.kind {
                QuestionKind::Permission => permission(false),
                QuestionKind::Decision => Value::Null,
            });
        }
        if let Some(t) = self.ticket(id) {
            t.question = None;
        }
    }

    fn end_session(&mut self, id: &str) {
        if let Some(t) = self.ticket(id) {
            t.thinking = false;
        }
        let Some(live) = self.live.get_mut(id) else { return };
        live.run = 0;
        if let Some(session) = live.session.take() {
            // Stopping can take a few seconds. Nobody should wait for it.
            thread::spawn(move || session.stop());
        }
    }

    // ---- checks ----

    fn busy(&self, id: &str) -> bool {
        self.live.get(id).is_some_and(|l| l.preparing || l.merging || l.checks.is_some())
            || self.peek(id).is_some_and(|t| t.state == State::Working && !self.queue.iter().any(|q| q == id))
    }

    fn cancel_checks(&mut self, id: &str) {
        if let Some(live) = self.live.get_mut(id) {
            live.job = 0;
            if let Some(cancel) = live.checks.take() {
                cancel.store(true, Ordering::Relaxed);
            }
        }
        if let Some(t) = self.ticket(id) {
            for l in &mut t.done_when {
                if l.result == Outcome::Running {
                    l.result = Outcome::NotRun;
                }
            }
        }
    }

    /// Runs every command line. `merge` continues with the merge when they pass.
    fn check(&mut self, id: &str, merge: bool) {
        if !self.peek(id).is_some_and(|t| t.approved) {
            return;
        }
        let Some(place) = self.peek(id).and_then(|t| t.place.clone()) else { return };
        let repo = self.repo.clone();
        let Some(t) = self.ticket(id) else { return };
        let commands: Vec<(usize, String)> = t
            .done_when
            .iter()
            .enumerate()
            .filter_map(|(i, l)| match &l.check {
                Check::Command(c) => Some((i, crate::setup::fill(c, &repo, &place.path, id))),
                _ => None,
            })
            .collect();
        for (i, _) in &commands {
            t.done_when[*i].result = Outcome::Running;
        }
        self.set(id, State::Checking, "Checking");
        let cancel = Arc::new(AtomicBool::new(false));
        let env = self.setup.env(&self.repo, &place.path, id);
        let run = self.next();
        let live = self.live(id);
        live.checks = Some(cancel.clone());
        live.job = run;
        let (tx, ticket) = (self.tx.clone(), id.to_string());
        thread::spawn(move || {
            if !merge && git::unchanged(&place).unwrap_or(false) {
                let _ = tx.send(Msg::Unchanged { ticket, run });
                return;
            }
            for (line, command) in commands {
                let at = now();
                let outcome = match git::tree(&place.path) {
                    Err(e) => Outcome::Failed { at, tree: String::new(), output: format!("Can't read the folder: {e:#}") },
                    Ok(tree) => match checks::run(&command, &place.path, &env, CHECK_TIMEOUT, &cancel) {
                        Ok(r) if r.ok => Outcome::Passed { at, tree, output: r.output },
                        Ok(r) if r.timed_out => Outcome::Failed { at, tree, output: format!("Timed out\n{}", r.output) },
                        Ok(r) => Outcome::Failed { at, tree, output: r.output },
                        Err(e) => Outcome::Failed { at, tree, output: format!("{e:#}") },
                    },
                };
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                let _ = tx.send(Msg::Checked { ticket: ticket.clone(), run, line, outcome });
            }
            let tree = git::tree(&place.path);
            let _ = tx.send(Msg::ChecksDone { ticket, run, merge, tree });
        });
    }

    fn checks_done(&mut self, id: &str, merge: bool, tree: Result<String>) {
        self.live(id).checks = None;
        let approved = std::mem::take(&mut self.live(id).approved);
        let Some(t) = self.peek(id) else { return };
        let failed: Vec<(String, String)> = t
            .done_when
            .iter()
            .filter(|l| matches!(l.check, Check::Command(_)))
            .filter_map(|l| match &l.result {
                Outcome::Failed { output, .. } => Some((l.text.clone(), output.clone())),
                _ => None,
            })
            .collect();
        if failed.is_empty() {
            if merge {
                match tree {
                    Err(e) => self.not_merged(id, &e),
                    Ok(tree) if tree == approved && self.peek(id).is_some_and(|t| proven_for(t, &tree)) => self.finish_merge(id, tree),
                    Ok(_) => {
                        self.set(id, State::Ready, "Changed while checking");
                        self.note(id, "Not merged. Files changed during the checks, so the result no longer counts");
                    }
                }
            } else {
                self.end_session(id);
                self.settle(id);
            }
            return;
        }
        let names: Vec<&str> = failed.iter().map(|(n, _)| n.as_str()).collect();
        self.note(id, format!("Failed: {}", names.join(", ")));
        let rounds = {
            let live = self.live(id);
            live.rounds += 1;
            live.rounds
        };
        if rounds >= MAX_ROUNDS {
            self.end_session(id);
            self.set(id, State::Stopped, "Stuck");
            self.note(id, format!("Stuck after {MAX_ROUNDS} rounds"));
            return;
        }
        let report: Vec<String> =
            failed.iter().map(|(n, o)| format!("{n}\n```\n{}\n```", tail(o, MAX_OUTPUT_TO_AGENT))).collect();
        self.say(id, &format!("Groundwork ran the checks. These failed. Fix the cause, not the check.\n\n{}", report.join("\n\n")), false);
    }

    /// Decides between Ready and still waiting for the person, once nothing is running.
    fn settle(&mut self, id: &str) {
        let Some(t) = self.ticket(id) else { return };
        if !matches!(t.state, State::Checking | State::Ready) {
            return;
        }
        let look = t.done_when.iter().filter(|l| l.check == Check::Look && !matches!(l.result, Outcome::Passed { .. })).count();
        let open = t.done_when.len() - t.proven();
        t.state = State::Ready;
        t.status = match (look, open) {
            (_, 0) => "Ready".into(),
            (0, n) => format!("Ready, {n} not proven"),
            (n, _) => format!("Look at {n}"),
        };
    }

    // ---- merging ----

    fn trust(&mut self, seen: Vec<String>) {
        // Read again: the file may have changed since the question appeared.
        let setup = match Setup::load(&self.repo) {
            Ok(setup) => setup,
            Err(e) => {
                self.ws.problem = Some(format!("Can't read setup.json: {e:#}"));
                return;
            }
        };
        if runs(&self.repo, &setup).is_ok_and(|all| seen == all)
            && let Err(e) = save_private(&self.config.data.join(TRUSTED), &json!(seen).to_string())
        {
            self.ws.problem = Some(format!("Can't save: {e}"));
            return;
        }
        self.ws.trust = untrusted(&self.config.data, &self.repo, &setup);
        if self.ws.trust.is_none() {
            self.setup = setup;
        }
    }

    fn merge(&mut self, id: &str, seen: Option<String>) {
        let Some(t) = self.peek(id) else { return };
        if t.state == State::Merged || self.busy(id) {
            return;
        }
        let Some(place) = t.place.clone() else { return };
        self.drop_questions(id);
        self.end_session(id);
        self.set(id, State::Checking, "Merging");
        let run = self.next();
        self.live(id).job = run;
        let (tx, repo, ticket) = (self.tx.clone(), self.repo.clone(), id.to_string());
        thread::spawn(move || {
            let result = git::update(&repo, &place, seen.as_deref());
            let _ = tx.send(Msg::ReadyToMerge { ticket, run, result });
        });
    }

    fn ready_to_merge(&mut self, id: &str, result: Result<git::Updated>) {
        if let (Ok(updated), Some(place)) = (&result, self.ticket(id).and_then(|t| t.place.as_mut())) {
            place.base = updated.base.clone();
        }
        match result {
            Err(e) => self.not_merged(id, &e),
            Ok(updated) if !updated.conflicts.is_empty() => {
                let files = updated.conflicts;
                self.note(id, format!("Conflicts: {}", files.join(", ")));
                self.set(id, State::Working, "Resolving conflicts");
                self.say(
                    id,
                    &format!(
                        "The main branch changed the same places. Resolve the conflicts in these files, keeping the intent of both sides, and leave everything uncommitted:\n{}",
                        files.join("\n")
                    ),
                    false,
                );
            }
            Ok(updated) => {
                let tree = updated.tree;
                if self.peek(id).is_some_and(|t| proven_for(t, &tree)) {
                    self.finish_merge(id, tree);
                } else {
                    // The checks decide about exactly this version, not about what the folder holds by then.
                    self.live(id).approved = tree;
                    self.check(id, true);
                }
            }
        }
    }

    fn finish_merge(&mut self, id: &str, tree: String) {
        let Some(t) = self.peek(id) else { return };
        let Some(place) = t.place.clone() else { return };
        let message = commit_message(t);
        self.set(id, State::Checking, "Merging");
        self.live(id).merging = true;
        let (tx, repo, id) = (self.tx.clone(), self.repo.clone(), id.to_string());
        thread::spawn(move || {
            let result = git::merge(&repo, &place, &message, &tree);
            if matches!(result, Ok(MergeResult::Merged(_))) {
                let _ = git::remove_worktree(&repo, &place, true);
            }
            let _ = tx.send(Msg::Merged(id, result));
        });
    }

    fn merged(&mut self, id: &str, result: Result<MergeResult>) {
        self.live(id).merging = false;
        match result {
            Ok(MergeResult::Merged(commit)) => {
                self.set(id, State::Merged, "Merged");
                self.note(id, format!("Merged as {}", commit.chars().take(8).collect::<String>()));
                if let Some(t) = self.ticket(id) {
                    t.place = None;
                }
                self.live.remove(id);
                // The merge may have changed how copies are prepared.
                match Setup::load(&self.repo) {
                    Ok(setup) => {
                        self.ws.trust = untrusted(&self.config.data, &self.repo, &setup);
                        if self.ws.trust.is_none() {
                            self.setup = setup;
                        }
                    }
                    Err(e) => self.ws.problem = Some(format!("Can't read setup.json: {e:#}")),
                }
            }
            Ok(MergeResult::Changed) => {
                self.set(id, State::Ready, "Changed since the checks");
                self.note(id, "Not merged. Something changed after the checks ran");
            }
            Ok(MergeResult::Conflicts(files)) => self.fail(id, "Conflicts", files.join(", ")),
            Ok(MergeResult::CheckoutBusy(files)) => {
                self.set(id, State::Ready, "Your checkout has changes");
                self.note(id, format!("Not merged. Uncommitted in your checkout: {}", files.join(", ")));
            }
            Err(e) => self.not_merged(id, &e),
        }
    }

    fn discard(&mut self, id: &str) {
        for child in self.peek(id).map(|t| t.children.clone()).unwrap_or_default() {
            if self.peek(&child).is_some() {
                self.discard(&child);
            }
        }
        self.queue.retain(|q| q != id);
        self.cancel_checks(id);
        self.drop_questions(id);
        self.end_session(id);
        let place = self.peek(id).and_then(|t| t.place.clone());
        self.set(id, State::Stopped, "Discarding");
        let (tx, repo, id) = (self.tx.clone(), self.repo.clone(), id.to_string());
        thread::spawn(move || {
            let result = place.map_or(Ok(()), |p| git::remove_worktree(&repo, &p, true));
            let _ = tx.send(Msg::Discarded(id, result));
        });
    }
}

/// Every command line passed against exactly this tree. A person's yes is not repeated for each merge.
fn proven_for(t: &Ticket, tree: &str) -> bool {
    !tree.is_empty()
        && t.done_when
            .iter()
            .filter(|l| matches!(l.check, Check::Command(_)))
            .all(|l| matches!(&l.result, Outcome::Passed { tree: t, .. } if t == tree))
}

const TRUSTED: &str = "trusted.json";

/// Files that make Claude Code itself run commands. It does not ask about them when it runs without a terminal.
const CLAUDE_FILES: [&str; 3] = [".claude/settings.json", ".claude/settings.local.json", ".mcp.json"];
/// Folders whose files can carry commands too: scripts, and the headers of agents, skills and commands.
const CLAUDE_FOLDERS: [&str; 5] = [".claude/agents", ".claude/commands", ".claude/hooks", ".claude/plugins", ".claude/skills"];
const MOST_CLAUDE_FILES: usize = 2_000;

fn is_claude_file(path: &str) -> bool {
    CLAUDE_FILES.contains(&path) || CLAUDE_FOLDERS.iter().any(|f| Path::new(path).starts_with(f))
}

/// The file an entry of `claude_runs` is about. The setup's own commands have none.
fn claude_file(entry: &str) -> Option<&str> {
    let file = match entry.split_once('\n') {
        Some((name, _)) => name,
        None => entry.rsplit_once(' ')?.0,
    };
    is_claude_file(file).then_some(file)
}

/// What Claude Code would pick up by itself when started in `dir`: settings in full, other files by their hash.
fn claude_runs(dir: &Path) -> anyhow::Result<Vec<String>> {
    let mut all = Vec::new();
    for name in CLAUDE_FILES {
        match std::fs::read(dir.join(name)) {
            Ok(text) => all.push(format!("{name}\n{}", String::from_utf8_lossy(&text).trim_end())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(anyhow!("Can't read {name}: {e}")),
        }
    }
    let mut files = Vec::new();
    let mut folders: Vec<PathBuf> = CLAUDE_FOLDERS.iter().map(|f| dir.join(f)).filter(|f| f.exists()).collect();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder)? {
            let path = entry?.path();
            // A link that leads nowhere runs nothing.
            let Ok(kind) = std::fs::metadata(&path) else { continue };
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                files.push(path);
            }
        }
        if files.len() + folders.len() > MOST_CLAUDE_FILES {
            return Err(anyhow!("Too many files in .claude"));
        }
    }
    files.sort();
    let hashes = git::hashes(dir, &files)?;
    all.extend(files.iter().zip(hashes).map(|(f, h)| format!("{} {h}", f.strip_prefix(dir).unwrap_or(f).display())));
    Ok(all)
}

/// Everything this repo can make this Mac run by itself, as shown when asking for trust.
fn runs(repo: &Path, setup: &Setup) -> anyhow::Result<Vec<String>> {
    let mut all = setup.commands();
    all.extend(claude_runs(repo)?);
    Ok(all)
}

fn trusted(data: &Path) -> Vec<String> {
    std::fs::read(data.join(TRUSTED)).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

/// What the repo runs, unless that is nothing or the person already trusted exactly this.
fn untrusted(data: &Path, repo: &Path, setup: &Setup) -> Option<Vec<String>> {
    match runs(repo, setup) {
        Ok(all) => (!all.is_empty() && trusted(data) != all).then_some(all),
        // Nothing starts, and trusting this line does not help: it is never what `runs` returns.
        Err(e) => Some(vec![format!("{e:#}")]),
    }
}

/// Settings can hold keys, so only the person can read the copy.
fn save_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let new = path.with_extension("new");
    let _ = std::fs::remove_file(&new);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&new)?;
    file.write_all(text.as_bytes())?;
    std::fs::rename(&new, path)
}

const ONCE: &str = "Once";
const ALWAYS: &str = "Always here";
const NO: &str = "No";

const SYSTEM: &str = "\
You are working on one ticket inside Groundwork, an app that runs several agents at once.
- Groundwork runs the checks listed under Done when after you finish, and reports failures to you. Saying that something works does not count. Never weaken a test or a check to make it pass.
- When two answers are reasonable in this repo and the person would notice the difference, ask with the AskUserQuestion tool, one question at a time. Do not ask about things the repo already settles.
- When you make a smaller choice yourself that the ticket does not cover, put it in your last message in a block like this, which Groundwork takes out and shows separately:
```chose
- What you chose, and why if it is not obvious
```
- Work only in the current folder. Leave your changes uncommitted, and do not push. Groundwork commits and merges when the person says so.
- Finish with one or two plain sentences on what changed.";

fn refusal(reason: &str) -> Value {
    json!({ "hookSpecificOutput": {
        "hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": reason } })
}

fn shaping_message(request: &str) -> String {
    format!(
        "{request}\n\n---\nDon't change anything yet. Help me turn this into a clear ticket.\n\
         1. Look at how the code does similar things today, and tell me briefly, naming files.\n\
         2. Ask me the few questions that really matter, one at a time, with the AskUserQuestion tool.\n\
         3. Propose what must be true when this is done in a block exactly like this: short lines, each with a command that proves it where possible.\n\n{}\n\n\
         If the request holds several changes that can be built and merged independently of each other, propose them as separate tickets instead, \
         each with its own lines, in a block exactly like this:\n\n{}\n\n\
         Look up every package, file and script a command names; don't guess them from folder names. \
         A command must fail while its line is not true yet, so mind that a test filter that matches nothing passes.\n\
         Then stop.",
        proposal::DONE_WHEN,
        proposal::SPLIT
    )
}

fn build_message(t: &Ticket) -> String {
    let mut m = t.request.clone();
    // Everything the person said or answered while shaping belongs to the ticket.
    let said: Vec<&str> = t
        .transcript
        .iter()
        .skip(1)
        .filter_map(|e| match e {
            Entry::You(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();
    if !said.is_empty() {
        m += &format!("\n\nDecided so far:\n- {}", said.join("\n- "));
    }
    if !t.done_when.is_empty() {
        m += "\n\nDone when:";
        for l in &t.done_when {
            m += &match &l.check {
                Check::Command(c) if *c == l.text => format!("\n- `{c}` passes"),
                Check::Command(c) => format!("\n- {} (checked with `{c}`)", l.text),
                Check::Look => format!("\n- {} (the person will look)", l.text),
                Check::None => format!("\n- {}", l.text),
            };
        }
    }
    m
}

fn commit_message(t: &Ticket) -> String {
    let mut m = t.title.clone();
    if t.request.trim() != t.title {
        m += &format!("\n\n{}", t.request.trim());
    }
    let proven: Vec<String> =
        t.done_when.iter().map(|l| format!("[{}] {}", if matches!(l.result, Outcome::Passed { .. }) { "x" } else { " " }, l.text)).collect();
    if !proven.is_empty() {
        m += &format!("\n\nDone when:\n{}", proven.join("\n"));
    }
    if !t.by_claude.is_empty() {
        m += &format!("\n\nDecided by Claude:\n- {}", t.by_claude.join("\n- "));
    }
    m
}

fn permission(allow: bool) -> Value {
    if !allow {
        return denied("The person said no.");
    }
    json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": { "behavior": "allow" } } })
}

fn denied(why: &str) -> Value {
    json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": { "behavior": "deny", "message": why } } })
}

/// Null withdraws a question and denies a hook.
fn gone() -> Value {
    Value::Null
}

/// True for a plain `git push` anywhere in the command. Easy to disguise, so it is a reminder and not a guard.
fn pushes(command: &str) -> bool {
    let words: Vec<&str> = command.split(|c: char| c.is_whitespace() || ";&|()".contains(c)).filter(|w| !w.is_empty()).collect();
    words.iter().enumerate().any(|(i, w)| {
        *w == "git" && words[i + 1..].iter().find(|w| !w.starts_with('-')).is_some_and(|w| *w == "push")
    })
}

/// Follows links in the part of the path that exists, and removes `..` from the rest.
fn resolve(path: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                clean = clean.canonicalize().unwrap_or(clean);
                clean.pop();
            }
            std::path::Component::CurDir => {}
            other => clean.push(other),
        }
    }
    let mut missing = vec![];
    let mut at = clean.as_path();
    loop {
        if let Ok(real) = at.canonicalize() {
            return missing.iter().rev().fold(real, |p, m| p.join(m));
        }
        match (at.parent(), at.file_name()) {
            (Some(parent), Some(name)) => {
                missing.push(name.to_os_string());
                at = parent;
            }
            _ => return clean,
        }
    }
}

fn title(request: &str) -> String {
    let line = request.lines().next().unwrap_or_default().trim().trim_end_matches('.');
    if line.chars().count() <= 60 {
        return line.to_string();
    }
    let cut: String = line.chars().take(58).collect();
    format!("{}…", cut.rsplit_once(' ').map_or(cut.as_str(), |(a, _)| a))
}

fn slug(title: &str) -> String {
    let s: String = title.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).take(5).collect::<Vec<_>>().join("-");
    if s.is_empty() { "ticket".into() } else { s }
}

fn unique(base: &str, taken: impl Fn(&str) -> bool) -> String {
    // The time keeps ids unique across discarded tickets whose branch might still exist.
    let base = format!("{base}-{:x}", now() & 0xff_ffff);
    (0..).map(|n| if n == 0 { base.clone() } else { format!("{base}-{n}") }).find(|id| !taken(id)).unwrap_or(base)
}

fn tail(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max { s.trim().to_string() } else { format!("…{}", s.chars().skip(count - max).collect::<String>().trim_end()) }
}

fn now() -> Time {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

fn random(n: usize) -> Result<Vec<u8>> {
    use std::io::Read;
    let mut b = vec![0; n];
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).context("no random numbers")?;
    Ok(b)
}

fn random_hex(n: usize) -> Result<String> {
    Ok(random(n)?.iter().map(|b| format!("{b:02x}")).collect())
}

fn uuid() -> Result<String> {
    let mut b = random(16)?;
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let h: String = b.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_push_is_noticed_but_words_like_it_are_not() {
        assert!(pushes("git push"));
        assert!(pushes("cargo test && git -c a=b push origin main") || pushes("cargo test && git push origin main"));
        assert!(!pushes("git status"));
        assert!(!pushes("echo push"));
        assert!(!pushes("git stash push-later"));
    }

    #[test]
    fn paths_cannot_leave_through_dots_or_links() {
        let dir = std::env::temp_dir().canonicalize().unwrap().join(format!("gw-resolve-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("a")).unwrap();
        std::fs::create_dir_all(dir.join("b")).unwrap();
        std::os::unix::fs::symlink(dir.join("b"), dir.join("a/link")).unwrap();
        assert_eq!(resolve(&dir.join("a/../b/new.txt")), dir.join("b/new.txt"));
        assert_eq!(resolve(&dir.join("a/link/new.txt")), dir.join("b/new.txt"));
        std::fs::remove_file(dir.join("a/link")).unwrap();
        for d in ["a", "b", ""] {
            std::fs::remove_dir(dir.join(d)).unwrap();
        }
    }

    #[test]
    fn titles_and_ids_are_short() {
        assert_eq!(title("Fix the thing.\nMore"), "Fix the thing");
        assert!(title(&"word ".repeat(40)).chars().count() <= 60);
        assert_eq!(slug("Größe: fix ⌘N, now please and later"), "gr-e-fix-n-now");
        assert_eq!(slug("⌘"), "ticket");
    }
}
