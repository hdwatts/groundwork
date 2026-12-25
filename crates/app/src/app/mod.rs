//! The window. Draws a [`Workspace`], sends [`Command`]s, holds only interface state:
//! what is open, what is being typed, where a list is scrolled.

mod at;
mod changes;
mod code;
mod files;
mod icons;
mod look;
mod overview;
mod parts;
mod servers;
mod sheets;
mod shell;
mod terminal;
#[cfg(test)]
mod tests;
mod ticket;

use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::resizable::ResizableState;
use gpui_kit::*;
use groundwork_core::engine::Backend;
use groundwork_core::model::*;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use async_channel::Receiver;

actions!(
    groundwork,
    [
        NewTicket,
        NextTicket,
        OpenNext,
        ShowAgent,
        ShowChanges,
        ShowFiles,
        ShowTerminal,
        SaveFile,
        FindFile,
        ShowCallers,
        RenameSymbol,
        ChooseUp,
        ChooseDown,
        Stop,
        Back,
        Submit,
        Quit,
        CloseWindow,
        Minimize,
        Hide,
        HideOthers,
        ShowAll
    ]
);

/// Picks an answer of the open question, counted from zero.
#[derive(Clone, PartialEq, Debug, Action)]
#[action(namespace = groundwork, no_json)]
pub struct Answer(pub usize);

const KEYS: &str = "Groundwork";

/// Opens the window and runs until it is closed. Snapshots replace each other: only the newest is drawn.
pub fn run(backend: Arc<dyn Backend>, snapshots: Receiver<Arc<Workspace>>) {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            init(cx);
            cx.activate(true);
            let closing = backend.clone();
            cx.on_app_quit(move |_| {
                let closing = closing.clone();
                async move { closing.quit() }
            })
            .detach();
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1360.), px(860.)),
                    cx,
                ))),
                window_background: WindowBackgroundAppearance::Blurred,
                window_min_size: Some(size(px(860.), px(560.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Groundwork".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(19.), px(19.))),
                }),
                ..gpui_kit::component::TitleBar::window_options()
            };
            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| Shell::new(backend, snapshots, window, cx))
            })
            .detach_and_log_err(cx);
        });
}

fn init(cx: &mut App) {
    gpui_kit::init(cx);
    look::install(cx);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());

    let anywhere = Some(KEYS);
    // The kit's fields use the same keys for editing, so bind above them too.
    let field = Some("Groundwork > Input");
    let no_field = Some("Groundwork && !Input && !Terminal");
    // In a terminal every key but a command shortcut belongs to the shell.
    let no_terminal = Some("Groundwork && !Terminal");
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-w", CloseWindow, anywhere),
        KeyBinding::new("cmd-m", Minimize, anywhere),
        KeyBinding::new("cmd-n", NewTicket, anywhere),
        KeyBinding::new("cmd-j", NextTicket, anywhere),
        KeyBinding::new("cmd-1", ShowAgent, anywhere),
        KeyBinding::new("cmd-2", ShowChanges, anywhere),
        KeyBinding::new("cmd-3", ShowFiles, anywhere),
        KeyBinding::new("cmd-4", ShowTerminal, anywhere),
        KeyBinding::new("cmd-s", SaveFile, anywhere),
        KeyBinding::new("cmd-s", SaveFile, field),
        KeyBinding::new("cmd-p", FindFile, anywhere),
        KeyBinding::new("cmd-p", FindFile, field),
        // As in Xcode.
        KeyBinding::new("ctrl-shift-cmd-h", ShowCallers, anywhere),
        KeyBinding::new("ctrl-shift-cmd-h", ShowCallers, field),
        KeyBinding::new("ctrl-cmd-e", RenameSymbol, anywhere),
        KeyBinding::new("ctrl-cmd-e", RenameSymbol, field),
        KeyBinding::new("ctrl-cmd-j", gpui_kit::component::input::GoToDefinition, Some("Input && mode == editor")),
        KeyBinding::new("ctrl-cmd-i", gpui_kit::component::input::ShowHover, Some("Input && mode == editor")),
        KeyBinding::new("up", ChooseUp, Some("Finder > Input")),
        KeyBinding::new("down", ChooseDown, Some("Finder > Input")),
        KeyBinding::new("cmd-.", Stop, anywhere),
        KeyBinding::new("cmd-.", Stop, field),
        KeyBinding::new("cmd-enter", Submit, anywhere),
        KeyBinding::new("cmd-enter", Submit, field),
        KeyBinding::new("escape", Back, no_terminal),
        KeyBinding::new("enter", OpenNext, no_field),
        KeyBinding::new("1", Answer(0), no_field),
        KeyBinding::new("2", Answer(1), no_field),
        KeyBinding::new("3", Answer(2), no_field),
        KeyBinding::new("4", Answer(3), no_field),
    ]);
    terminal::bind(cx);
    at::bind(cx);
    menus(cx);
}

fn menus(cx: &mut App) {
    use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo, GoToDefinition, ShowHover};
    let menu = |name: &'static str, items: Vec<MenuItem>| Menu::new(name).items(items);
    cx.set_menus(vec![
        menu(
            "Groundwork",
            vec![
                MenuItem::action("Hide Groundwork", Hide),
                MenuItem::action("Hide Others", HideOthers),
                MenuItem::action("Show All", ShowAll),
                MenuItem::separator(),
                MenuItem::action("Quit Groundwork", Quit),
            ],
        ),
        menu(
            "File",
            vec![
                MenuItem::action("New", NewTicket),
                MenuItem::action("Save", SaveFile),
                MenuItem::action("Find File", FindFile),
                MenuItem::separator(),
                MenuItem::action("Close Window", CloseWindow),
            ],
        ),
        menu(
            "Edit",
            vec![
                MenuItem::os_action("Undo", Undo, OsAction::Undo),
                MenuItem::os_action("Redo", Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action("Cut", Cut, OsAction::Cut),
                MenuItem::os_action("Copy", Copy, OsAction::Copy),
                MenuItem::os_action("Paste", Paste, OsAction::Paste),
                MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
            ],
        ),
        menu(
            "Code",
            vec![
                MenuItem::action("Go to Definition", GoToDefinition),
                MenuItem::action("Show Info", ShowHover),
                MenuItem::action("Callers", ShowCallers),
                MenuItem::action("Rename…", RenameSymbol),
            ],
        ),
        menu(
            "Ticket",
            vec![
                MenuItem::action("Next That Needs You", NextTicket),
                MenuItem::separator(),
                MenuItem::action("Agent", ShowAgent),
                MenuItem::action("Changes", ShowChanges),
                MenuItem::action("Files", ShowFiles),
                MenuItem::action("Terminal", ShowTerminal),
                MenuItem::separator(),
                MenuItem::action("Stop", Stop),
            ],
        ),
        menu("Window", vec![MenuItem::action("Minimize", Minimize)]),
    ]);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tab {
    Agent,
    Changes,
    Files,
    Terminal,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Sheet {
    New,
    /// What a check printed.
    Output {
        ticket: TicketId,
        line: usize,
    },
    Discard(TicketId),
    /// The lines of Done when, as fields.
    Lines(TicketId),
    /// Unsaved files that what was asked would lose.
    Unsaved(After),
    /// A new name for what is under the caret, and what it would change.
    Rename(TicketId),
}

/// What waits for the answer about unsaved files.
#[derive(Clone, PartialEq, Debug)]
pub enum After {
    Merge(TicketId, Option<String>),
    Discard(TicketId),
    /// Close one open file.
    Close(TicketId, String),
    CloseWindow,
    Quit,
}

struct Draft {
    text: Entity<TextareaState>,
    at: at::At,
    _events: Subscription,
}

/// Where a ticket's transcript is scrolled, and what it was last drawn from.
struct Log {
    list: ListState,
    width: Pixels,
    entries: usize,
    question: Option<(String, String)>,
}

impl Log {
    fn rows(&self) -> usize {
        self.entries + self.question.is_some() as usize
    }
}

struct NewLine {
    text: Entity<InputState>,
    command: Entity<InputState>,
}

/// How long something must have been on screen before a press accepts it, so what
/// arrives under a moving finger is not approved.
const SETTLE: Duration = Duration::from_millis(700);
/// The same for answering with a number key.
const ANSWER: Duration = Duration::from_millis(500);

/// What sending a message does now. While a question is open it is the answer.
fn hint(t: &Ticket) -> &'static str {
    match t.question.as_ref().map(|q| q.kind) {
        Some(QuestionKind::Decision) => "Or type an answer",
        Some(QuestionKind::Permission) => "No, because…",
        None => "Message",
    }
}

fn settled(since: Instant, wait: Duration, cx: &App) -> bool {
    cx.background_executor().now().saturating_duration_since(since) >= wait
}

fn redraw_after(wait: Duration, cx: &mut Context<Shell>) {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(wait).await;
        this.update(cx, |_, cx| cx.notify()).ok();
    })
    .detach();
}

/// A question as a person reads it: another text under the same id is another question.
fn asked(t: &Ticket) -> Option<(String, String)> {
    t.question.as_ref().map(|q| (q.id.clone(), q.text.clone()))
}

pub struct Shell {
    backend: Arc<dyn Backend>,
    ws: Arc<Workspace>,
    focus: FocusHandle,
    open: Option<TicketId>,
    tab: Tab,
    sheet: Option<Sheet>,
    sheet_focus: FocusHandle,
    panels: Entity<ResizableState>,
    cards: ScrollHandle,
    drafts: HashMap<TicketId, Draft>,
    /// What `@` lists, per folder.
    at_lists: HashMap<std::path::PathBuf, at::Listing>,
    logs: HashMap<TicketId, Log>,
    /// Compacted code the person opened, until the app quits.
    expanded: HashSet<SharedString>,
    /// Parents whose children are hidden, in the sidebar and on All cards alike.
    folded: HashSet<TicketId>,
    /// Tickets whose proven lines the person opened.
    proven_open: HashSet<TicketId>,
    changes: HashMap<TicketId, changes::Changes>,
    files: HashMap<TicketId, files::Files>,
    /// Language servers, for the ticket on screen only.
    pub lsp: Arc<groundwork_core::lsp::Lsp>,
    renaming: Option<servers::Renaming>,
    terminals: HashMap<TicketId, terminal::Terminal>,
    /// What a terminal runs.
    program: terminal::Program,
    /// Compares the open files with the disk while Files is on screen.
    files_poll: Option<Task<()>>,
    /// How often the app was told to quit.
    #[cfg(test)]
    quits: usize,
    shown: Option<ticket::Shown>,
    /// When each open question was first seen.
    asked: HashMap<TicketId, ((String, String), Instant)>,
    /// When the screen last changed to another ticket.
    opened: Option<Instant>,
    /// The setup commands as last drawn, and since when.
    trust: Option<(Vec<String>, Instant)>,
    trust_scroll: ScrollHandle,
    trust_focus: FocusHandle,
    editor: Option<sheets::Editor>,
    inspector: ScrollHandle,
    request: Entity<TextareaState>,
    /// The `@` menu of the request.
    request_at: at::At,
    /// The window's size when it was last drawn, for placing menus.
    viewport: Size<Pixels>,
    lines: Vec<NewLine>,
    comment: Entity<InputState>,
    _tasks: Vec<Task<()>>,
    _request_events: Subscription,
    _events: Vec<Subscription>,
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A click that sends a command.
fn sends(command: Command, cx: &Context<Shell>) -> OnClick {
    Box::new(cx.listener(move |this, _, _, _| this.send(command.clone())))
}

/// A click that merges, once nothing unsaved is in the way.
fn merges(id: &str, seen: Option<String>, cx: &Context<Shell>) -> OnClick {
    let id = id.to_string();
    Box::new(cx.listener(move |this, _, window, cx| {
        this.guard(After::Merge(id.clone(), seen.clone()), window, cx)
    }))
}

/// A click that opens a ticket.
fn opens(id: &str, cx: &Context<Shell>) -> OnClick {
    let id = id.to_string();
    Box::new(cx.listener(move |this, _, window, cx| this.show(Some(id.clone()), window, cx)))
}

impl Focusable for Shell {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Shell {
    pub fn new(
        backend: Arc<dyn Backend>,
        snapshots: Receiver<Arc<Workspace>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let request = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 10)
                .placeholder("What do you need?")
        });
        let on_request = cx.subscribe_in(&request, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.at_changed(&at::Field::Request, cx);
            }
        });
        let comment = cx.new(|cx| InputState::new(window, cx).placeholder("Comment"));
        let on_comment = cx.subscribe_in(
            &comment,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(
                    event,
                    InputEvent::PressEnter {
                        secondary: false,
                        ..
                    }
                ) {
                    this.add_comment(window, cx);
                }
            },
        );
        let listen = cx.spawn_in(window, async move |this, cx| {
            while let Ok(mut ws) = snapshots.recv().await {
                while let Ok(newer) = snapshots.try_recv() {
                    ws = newer;
                }
                if this
                    .update_in(cx, |this, window, cx| this.receive(ws, window, cx))
                    .is_err()
                {
                    return;
                }
            }
        });
        // No shell outlives the app.
        let on_quit = cx.on_app_quit(|this: &mut Shell, _| {
            this.end_all_terminals();
            async {}
        });
        // The window's close button asks about unsaved files too.
        let me = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            me.update(cx, |this, cx| this.may_close(window, cx)).unwrap_or(true)
        });
        let mut this = Shell {
            backend,
            ws: Arc::default(),
            focus,
            open: None,
            tab: Tab::Agent,
            sheet: None,
            sheet_focus: cx.focus_handle(),
            panels: cx.new(|_| ResizableState::default()),
            cards: ScrollHandle::new(),
            drafts: HashMap::new(),
            at_lists: HashMap::new(),
            logs: HashMap::new(),
            expanded: HashSet::new(),
            folded: HashSet::new(),
            proven_open: HashSet::new(),
            changes: HashMap::new(),
            files: HashMap::new(),
            lsp: groundwork_core::lsp::Lsp::start(groundwork_core::lsp::Config::default()),
            renaming: None,
            terminals: HashMap::new(),
            program: terminal::Program::default(),
            files_poll: None,
            #[cfg(test)]
            quits: 0,
            shown: None,
            asked: HashMap::new(),
            opened: None,
            trust: None,
            trust_scroll: ScrollHandle::new(),
            trust_focus: cx.focus_handle(),
            editor: None,
            inspector: ScrollHandle::new(),
            request,
            request_at: at::At::default(),
            viewport: window.viewport_size(),
            lines: vec![],
            comment,
            _tasks: vec![listen],
            _request_events: on_request,
            _events: vec![on_comment, on_quit],
        };
        this.add_line(window, cx);
        this.add_line(window, cx);
        this
    }

    fn receive(&mut self, ws: Arc<Workspace>, window: &mut Window, cx: &mut Context<Self>) {
        let before = std::mem::replace(&mut self.ws, ws);
        let ws = self.ws.clone();
        // A language server runs code of the repo, so only once the person trusts it.
        self.lsp.trust(ws.trust.is_none());
        for (id, log) in &mut self.logs {
            if let Some(t) = ws.tickets.iter().find(|t| t.id == *id) {
                log.follow(before.tickets.iter().find(|t| t.id == *id), t);
            }
        }
        let now = cx.background_executor().now();
        let known = std::mem::take(&mut self.asked);
        self.asked = ws
            .tickets
            .iter()
            .filter_map(|t| {
                let question = asked(t)?;
                let since = known.get(&t.id).filter(|(q, _)| *q == question).map_or(now, |k| k.1);
                Some((t.id.clone(), (question, since)))
            })
            .collect();
        if ws.trust.is_none() {
            if self.trust.take().is_some() {
                let back = if self.sheet.is_some() { &self.sheet_focus } else { &self.focus };
                back.focus(window, cx);
            }
        } else if before.trust.is_none() {
            // What is typed now must not reach a field behind the sheet.
            self.trust_focus.focus(window, cx);
        }
        let gone = |id: &TicketId| !ws.tickets.iter().any(|t| t.id == *id);
        self.logs.retain(|id, _| !gone(id));
        self.drafts.retain(|id, _| !gone(id));
        self.changes.retain(|id, _| !gone(id));
        self.files.retain(|id, _| !gone(id));
        for t in &ws.tickets {
            let changed = before.tickets.iter().find(|b| b.id == t.id).is_none_or(|b| hint(b) != hint(t));
            if changed && let Some(d) = self.drafts.get(&t.id) {
                d.text.update(cx, |s, cx| s.set_placeholder(hint(t), window, cx));
            }
        }
        self.end_terminals();
        if self.open.as_ref().is_some_and(gone) {
            self.show(None, window, cx);
        }
        if let Some(
            Sheet::Output { ticket, .. }
            | Sheet::Discard(ticket)
            | Sheet::Lines(ticket)
            | Sheet::Rename(ticket)
            | Sheet::Unsaved(After::Merge(ticket, _) | After::Discard(ticket) | After::Close(ticket, _)),
        ) = &self.sheet
            && gone(ticket)
        {
            self.close_sheet(window, cx);
        }
        self.refresh_changes(cx);
        cx.notify();
    }

    /// Something lies over the screen and takes the keys.
    fn covered(&self) -> bool {
        self.sheet.is_some() || self.ws.trust.is_some()
    }

    fn send(&self, command: Command) {
        self.backend.send(command);
    }

    fn ticket(&self, id: &str) -> Option<&Ticket> {
        self.ws.tickets.iter().find(|t| t.id == id)
    }

    fn current(&self) -> Option<&Ticket> {
        self.open.as_ref().and_then(|id| self.ticket(id))
    }

    /// The tickets that wait for the person: questions first, then finished work.
    fn waiting(&self) -> Vec<&Ticket> {
        let all = || self.ws.tickets.iter();
        all()
            .filter(|t| parts::asks(t))
            .chain(all().filter(|t| parts::finished(t)))
            .collect()
    }

    fn show(&mut self, id: Option<TicketId>, window: &mut Window, cx: &mut Context<Self>) {
        if self.open != id {
            self.tab = Tab::Agent;
            self.opened = Some(cx.background_executor().now());
            self.inspector.set_offset(Point::default());
        }
        self.open = id;
        // Servers run for the ticket on screen only.
        self.lsp.only(self.open.as_deref());
        self.focus.focus(window, cx);
        self.refresh_changes(cx);
        cx.notify();
    }

    /// Hides or shows the children of a parent.
    fn fold(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.folded.remove(id) {
            self.folded.insert(id.to_string());
        }
        cx.notify();
    }

    fn show_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_some() && !self.covered() {
            self.tab = tab;
            self.focus.focus(window, cx);
            if tab == Tab::Terminal {
                self.focus_terminal(window, cx);
            }
            self.refresh_changes(cx);
            self.refresh_files(window, cx);
            cx.notify();
        }
    }

    /// The ticket after the open one that waits, starting over at the end.
    fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let waiting = self.waiting();
        let at = waiting
            .iter()
            .position(|t| Some(&t.id) == self.open.as_ref());
        let next = waiting
            .get(at.map_or(0, |n| (n + 1) % waiting.len()))
            .map(|t| t.id.clone());
        if next.is_some() {
            self.show(next, window, cx);
        }
    }

    /// What is being typed for a ticket. The card and the open ticket share it.
    fn draft(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        if let Some(d) = self.drafts.get(id) {
            return d.text.clone();
        }
        let hint = self.ticket(id).map_or("Message", hint);
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .submit_on_enter(true)
                .placeholder(hint)
        });
        let ticket = id.to_string();
        let _events = cx.subscribe_in(
            &text,
            window,
            move |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => this.at_changed(&at::Field::Draft(ticket.clone()), cx),
                // While the menu is open, Enter picks from it.
                InputEvent::PressEnter {
                    secondary: false,
                    shift: false,
                } if this.at_open(&at::Field::Draft(ticket.clone())) => {
                    this.at_pick(&at::Field::Draft(ticket.clone()), window, cx)
                }
                InputEvent::PressEnter {
                    secondary: false,
                    shift: false,
                } => {
                    this.say(&ticket, window, cx);
                }
                _ => {}
            },
        );
        self.drafts.insert(
            id.into(),
            Draft {
                text: text.clone(),
                at: at::At::default(),
                _events,
            },
        );
        text
    }

    /// Sends the draft. False if there is nothing to send.
    fn say(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(draft) = self.drafts.get(id) else {
            return false;
        };
        let text = draft.text.read(cx).value().trim().to_string();
        if text.is_empty() {
            return false;
        }
        draft.text.update(cx, |d, cx| d.set_value("", window, cx));
        if let Some(d) = self.drafts.get_mut(id) {
            d.at.clear();
        }
        if let Some(log) = self.logs.get(id) {
            log.list.set_follow_mode(FollowMode::Tail);
        }
        self.send(Command::Say(id.into(), text));
        true
    }

    fn answer(&mut self, id: &str, choice: usize, window: &mut Window, cx: &mut Context<Self>) {
        // A key or click meant for something else must not answer a question that just appeared.
        let seen = self.asked.get(id).is_some_and(|(_, at)| settled(*at, ANSWER, cx))
            && self.opened.is_none_or(|at| settled(at, ANSWER, cx));
        if seen
            && let Some(q) = self.ticket(id).and_then(|t| t.question.as_ref())
            && choice < q.options.len()
        {
            self.send(Command::Answer {
                ticket: id.into(),
                question: q.id.clone(),
                choice,
            });
            self.focus.focus(window, cx);
        }
    }

    fn on_answer(&mut self, answer: &Answer, window: &mut Window, cx: &mut Context<Self>) {
        // Only where the question is on screen.
        if self.covered() || (self.open.is_some() && self.tab != Tab::Agent) {
            return;
        }
        let id = match &self.open {
            Some(id) => Some(id.clone()),
            // On the overview a number is only clear when one question is open.
            None => {
                let mut asking = self.ws.tickets.iter().filter(|t| t.question.is_some());
                asking
                    .next()
                    .filter(|_| asking.next().is_none())
                    // A permission is given only where its ticket is open.
                    .filter(|t| t.question.as_ref().is_some_and(|q| q.kind != QuestionKind::Permission))
                    .map(|t| t.id.clone())
            }
        };
        if let Some(id) = id {
            self.answer(&id, answer.0, window, cx);
        }
    }

    fn on_submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        if self.ws.trust.is_some() {
            return;
        }
        match &self.sheet {
            Some(Sheet::New) => return self.create(false, window, cx),
            Some(Sheet::Lines(_)) => return self.save_lines(window, cx),
            Some(_) => return,
            None => {}
        }
        if self.comment.focus_handle(cx).is_focused(window) {
            return self.add_comment(window, cx);
        }
        let typing = self
            .drafts
            .iter()
            .find(|(_, d)| d.text.focus_handle(cx).is_focused(window))
            .map(|(id, _)| id.clone());
        let Some(id) = typing.or_else(|| self.open.clone()) else {
            return;
        };
        if !self.say(&id, window, cx) {
            self.build(cx);
        }
    }

    fn on_back(&mut self, _: &Back, window: &mut Window, cx: &mut Context<Self>) {
        if self.ws.trust.is_some() {
            return;
        }
        if self.sheet.is_some() {
            self.close_sheet(window, cx);
        } else if self.stop_commenting(cx) || !self.focus.is_focused(window) {
            // Escape leaves a field before it leaves the screen.
            self.focus.focus(window, cx);
        } else if self.tab != Tab::Agent {
            self.show_tab(Tab::Agent, window, cx);
        } else {
            self.show(None, window, cx);
        }
        cx.notify();
    }

    fn on_stop(&mut self, _: &Stop, _: &mut Window, _: &mut Context<Self>) {
        if !self.covered()
            && let Some(t) = self.current()
            && parts::busy(t)
        {
            self.send(Command::Stop(t.id.clone()));
        }
    }
}
