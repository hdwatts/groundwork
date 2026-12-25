//! The shared vocabulary of the core and the interface. Plain data, no behaviour
//! beyond small derived facts. Changing a type here affects every module.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub type TicketId = String;

/// Seconds since the Unix epoch.
pub type Time = u64;

/// Everything the interface draws.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Workspace {
    pub repo: PathBuf,
    pub repo_name: String,
    pub tickets: Vec<Ticket>,
    pub usage: Usage,
    /// Set when `claude` cannot be used, for example "Signed out".
    pub problem: Option<String>,
    /// Commands this repo's setup would run. Nothing starts until the person trusts them.
    #[serde(default)]
    pub trust: Option<Vec<String>>,
    /// The setup has an `app` command, so a ticket's worktree can be opened.
    #[serde(default)]
    pub app: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ticket {
    pub id: TicketId,
    pub title: String,
    /// What the person typed, unedited.
    pub request: String,
    pub state: State,
    /// The person pressed Build. Until then the lines may hold commands an agent proposed.
    #[serde(default)]
    pub approved: bool,
    /// One short line for the card, such as "Editing round.ts".
    pub status: String,
    pub done_when: Vec<Line>,
    pub transcript: Vec<Entry>,
    pub question: Option<Question>,
    /// Choices the agent made without asking.
    pub by_claude: Vec<String>,
    /// Comments collected in Changes and not yet sent.
    pub comments: Vec<Comment>,
    pub place: Option<Place>,
    /// Claude Code session to resume.
    pub session: Option<String>,
    pub created: Time,
    pub tokens: u64,
    /// The ticket this one is a part of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<TicketId>,
    /// Tickets this one was split into, in order. A ticket with children has no worktree of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TicketId>,
    /// Separate tickets an agent proposed while shaping, until the person presses Build.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub split: Vec<Part>,
    /// The agent is in the middle of a turn. No turn outlives the app, so it is never saved.
    #[serde(skip)]
    pub thinking: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    /// Agreeing what to build. The session can read and ask, not change anything.
    Shaping,
    /// Preparing the worktree or building.
    Working,
    /// Running checks.
    Checking,
    /// Every line is proven, or the agent finished and some lines have no check.
    Ready,
    /// Stopped by the person, by an error, or after too many failed rounds.
    Stopped,
    Merged,
}

/// One ticket of a proposed split.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub request: String,
    pub done_when: Vec<Line>,
}

/// One line of Done when.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub text: String,
    pub check: Check,
    pub result: Outcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Check {
    /// A shell command run by the app in the ticket's worktree.
    Command(String),
    /// The person looks and says yes.
    Look,
    /// Counted, never ticked.
    None,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    NotRun,
    Running,
    /// `tree` is the git tree the check ran against. Any later change makes the line stale.
    Passed { at: Time, tree: String, output: String },
    Failed { at: Time, tree: String, output: String },
}

/// One entry of the transcript, already reduced to what a person wants to see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Entry {
    You(String),
    Claude(String),
    Tool {
        id: String,
        /// "Edited src/tax/round.ts", "Ran cargo test".
        title: String,
        detail: String,
        state: ToolState,
        /// Removed and added lines of an edit, shown inline.
        diff: Vec<DiffLine>,
    },
    /// From the app itself: "2 checks failed", "Merged".
    Note(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolState {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub kind: QuestionKind,
    pub text: String,
    pub options: Vec<Choice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestionKind {
    /// Asked by the agent.
    Decision,
    /// Claude Code wants permission. `text` is the exact command or path.
    Permission,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Choice {
    pub label: String,
    pub detail: String,
}

/// Where a ticket's work happens.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Place {
    pub path: PathBuf,
    pub branch: String,
    /// Commit the branch started from.
    pub base: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comment {
    pub file: String,
    pub line: u32,
    pub text: String,
}

/// The difference between a ticket's worktree and where it started. Computed on demand.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diff {
    pub files: Vec<FileDiff>,
    /// The exact version shown. Merge takes it, so what is merged is what was read.
    #[serde(default)]
    pub tree: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDiff {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    /// Why this file deserves a careful look: weakened tests, or code that runs by itself.
    pub suspicion: Option<String>,
    pub hunks: Vec<Hunk>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hunk {
    pub header: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: LineKind,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineKind {
    Same,
    Added,
    Removed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub tokens: u64,
    /// When Claude Code last reported a limit, and when it lifts.
    pub limited_until: Option<Time>,
}

/// Everything a person can do. The interface sends these and nothing else.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Command {
    New { request: String, done_when: Vec<Line>, shape: bool },
    /// Carries the lines the person saw. Pressing Build approves running their commands, and an
    /// agent may have proposed another line a moment later.
    Build(TicketId, Vec<Line>),
    /// Build a proposed split as one child ticket per part, with the parts the person saw.
    Split(TicketId, Vec<Part>),
    Say(TicketId, String),
    Answer { ticket: TicketId, question: String, choice: usize },
    SetLines(TicketId, Vec<Line>),
    /// Say yes or no to a `Check::Look` line.
    Looked { ticket: TicketId, line: usize, ok: bool },
    Check(TicketId),
    /// Run the setup's `app` command in the ticket's worktree.
    Open(TicketId),
    Stop(TicketId),
    Comment(TicketId, Comment),
    /// Send the collected comments to the agent.
    SendBack(TicketId),
    /// With the tree of the diff on screen, or nothing when merged without looking.
    Merge(TicketId, Option<String>),
    /// Allow this repo's setup commands, exactly as shown in `Workspace::trust`.
    Trust(Vec<String>),
    Discard(TicketId),
    /// The person saved a file in the ticket's folder, so nothing proven before still is.
    Saved(TicketId),
}

impl Workspace {
    /// The children of a ticket that are still here, in order.
    pub fn children<'a>(&'a self, parent: &'a Ticket) -> impl Iterator<Item = &'a Ticket> + 'a {
        parent.children.iter().filter_map(|id| self.tickets.iter().find(|t| t.id == *id))
    }

    /// How many of a parent's children are merged, of those still here.
    pub fn merged_of(&self, parent: &str) -> (usize, usize) {
        let Some(p) = self.tickets.iter().find(|t| t.id == parent) else { return (0, 0) };
        let children: Vec<&Ticket> = self.children(p).collect();
        (children.iter().filter(|c| c.state == State::Merged).count(), children.len())
    }

    /// Brings each parent in line with its children: Merged once every child left is, working
    /// until then. Returns the parents that changed.
    pub fn roll_up(&mut self) -> Vec<TicketId> {
        let mut changed = vec![];
        for i in 0..self.tickets.len() {
            if !self.tickets[i].is_parent() {
                continue;
            }
            let (merged, all) = self.merged_of(&self.tickets[i].id);
            let state = if merged == all { State::Merged } else { State::Working };
            let status = if all == 0 { "Nothing merged".to_string() } else { format!("{merged} of {all} merged") };
            let t = &mut self.tickets[i];
            if t.state == state && t.status == status {
                continue;
            }
            if state == State::Merged && t.state != State::Merged {
                t.transcript.push(Entry::Note("Merged".into()));
            }
            t.state = state;
            t.status = status;
            changed.push(t.id.clone());
        }
        changed
    }
}

impl Ticket {
    /// Split into child tickets. Its children do the work and wait for the person.
    pub fn is_parent(&self) -> bool {
        !self.children.is_empty()
    }

    pub fn needs_you(&self) -> bool {
        !self.is_parent()
            && (self.question.is_some()
                || self.state == State::Shaping && !self.thinking
                || matches!(self.state, State::Ready | State::Stopped))
    }

    /// An agent or a check is at work, and nothing waits for the person.
    pub fn busy(&self) -> bool {
        !self.is_parent()
            && self.question.is_none()
            && (matches!(self.state, State::Working | State::Checking) || self.state == State::Shaping && self.thinking)
    }

    /// Lines that passed. The engine clears results as soon as an agent works again, and Merge
    /// compares each result's tree with the worktree, so a stale pass is never merged.
    pub fn proven(&self) -> usize {
        self.done_when.iter().filter(|l| matches!(l.result, Outcome::Passed { .. })).count()
    }

    pub fn all_proven(&self) -> bool {
        !self.done_when.is_empty() && self.proven() == self.done_when.len()
    }
}
