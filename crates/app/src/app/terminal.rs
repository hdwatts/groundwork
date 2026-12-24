//! A shell in the ticket's own folder.
//!
//! `alacritty_terminal` owns the pty, the parser and the grid, and reads on its own
//! thread. The interface only locks the grid to draw it, at most once per frame.

use super::look::*;
use super::parts::{Tone, btn};
use super::*;
use alacritty_terminal::event::{Event as TermEvent, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point as Cell, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::color::Colors;
use alacritty_terminal::term::{Config, Osc52, Term, TermMode};
use alacritty_terminal::tty;
use alacritty_terminal::vte::ansi::{ClearMode, Color, CursorShape, Handler, NamedColor, Rgb};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use std::borrow::Cow;
use std::cell::Cell as Shared;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

actions!(terminal, [CopySelection, PasteText, ClearScreen]);

pub const CONTEXT: &str = "Terminal";

pub fn bind(cx: &mut App) {
    let here = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("cmd-c", CopySelection, here),
        KeyBinding::new("cmd-v", PasteText, here),
        KeyBinding::new("cmd-k", ClearScreen, here),
        // The window moves focus with these; in a terminal they belong to the shell.
        KeyBinding::new("tab", NoAction, here),
        KeyBinding::new("shift-tab", NoAction, here),
    ]);
}

const FONT_SIZE: f32 = 13.;
const LINE_HEIGHT: f32 = 18.;
const HISTORY: usize = 10_000;
const FRAME: Duration = Duration::from_millis(16);

/// The program a terminal runs: the person's login shell, unless a test says otherwise.
#[derive(Clone)]
pub struct Program {
    pub path: String,
    pub args: Vec<String>,
}

impl Default for Program {
    fn default() -> Self {
        let path = std::env::var("SHELL")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/bin/zsh".into());
        Program {
            path,
            args: vec!["-l".into()],
        }
    }
}

/// What this tab holds for one ticket, kept while another tab or ticket is open.
pub struct Terminal {
    focus: FocusHandle,
    dir: PathBuf,
    env: Vec<(String, String)>,
    run: Run,
    /// Where the grid was drawn and how big a cell is, for the mouse.
    area: Rc<Shared<(Bounds<Pixels>, Size<Pixels>)>>,
    selecting: bool,
    scrolled: Pixels,
}

enum Run {
    Live(Live),
    Failed(String),
}

struct Live {
    core: Arc<Core>,
    #[cfg(test)]
    session: Arc<Session>,
    /// The reading thread. Joining it ends the session and only then reaps the shell.
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
    _wake: Task<()>,
}

struct Core {
    term: Arc<FairMutex<Term<Listener>>>,
    tx: EventLoopSender,
    size: Arc<Mutex<WindowSize>>,
    ended: Arc<Ended>,
}

#[derive(Default)]
struct Ended {
    done: AtomicBool,
    code: Mutex<Option<i32>>,
}

/// Hears the terminal on its reading thread. Never waits for the interface.
#[derive(Clone)]
struct Listener {
    dirty: Arc<AtomicBool>,
    tx: Arc<OnceLock<EventLoopSender>>,
    size: Arc<Mutex<WindowSize>>,
    ended: Arc<Ended>,
}

impl Listener {
    fn reply(&self, text: String) {
        if let Some(tx) = self.tx.get() {
            let _ = tx.send(Msg::Input(Cow::Owned(text.into_bytes())));
        }
    }
}

impl EventListener for Listener {
    fn send_event(&self, event: TermEvent) {
        match event {
            TermEvent::Wakeup => {}
            TermEvent::PtyWrite(text) => return self.reply(text),
            TermEvent::ColorRequest(index, format) => {
                return self.reply(format(palette(index)));
            }
            TermEvent::TextAreaSizeRequest(format) => {
                let size = *self.size.lock().unwrap_or_else(|e| e.into_inner());
                return self.reply(format(size));
            }
            TermEvent::ChildExit(code) => {
                *self.ended.code.lock().unwrap_or_else(|e| e.into_inner()) = Some(code);
            }
            TermEvent::Exit => self.ended.done.store(true, Ordering::SeqCst),
            // Programs may not write the clipboard or read it (OSC 52), nor change the title.
            _ => return,
        }
        // The interface looks once a frame; it is never woken from this thread.
        self.dirty.store(true, Ordering::Release);
    }
}

struct Dims {
    cols: usize,
    rows: usize,
}

impl Dimensions for Dims {
    fn total_lines(&self) -> usize {
        self.rows
    }
    fn screen_lines(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.cols
    }
}

impl Live {
    fn start(
        program: &Program,
        dir: &Path,
        env: &[(String, String)],
        cx: &mut Context<Shell>,
    ) -> std::io::Result<Live> {
        let size = WindowSize {
            num_lines: 24,
            num_cols: 80,
            cell_width: 8,
            cell_height: LINE_HEIGHT as u16,
        };
        let mut vars: std::collections::HashMap<String, String> = env.iter().cloned().collect();
        if std::env::var_os("LANG").is_none() {
            vars.entry("LANG".into()).or_insert_with(|| "en_US.UTF-8".into());
        }
        vars.insert("PWD".into(), dir.display().to_string());
        vars.insert("TERM".into(), "xterm-256color".into());
        vars.insert("COLORTERM".into(), "truecolor".into());
        vars.insert("TERM_PROGRAM".into(), "Groundwork".into());
        let options = tty::Options {
            shell: Some(tty::Shell::new(program.path.clone(), program.args.clone())),
            working_directory: Some(dir.to_path_buf()),
            drain_on_exit: true,
            env: vars,
        };
        let pty = Owned::new(tty::new(&options, size, 0)?)?;
        #[cfg(test)]
        let session = pty.session.clone();

        let dirty = Arc::new(AtomicBool::new(true));
        let tx = Arc::new(OnceLock::new());
        let shared_size = Arc::new(Mutex::new(size));
        let ended = Arc::new(Ended::default());
        let listener = Listener {
            dirty: dirty.clone(),
            tx: tx.clone(),
            size: shared_size.clone(),
            ended: ended.clone(),
        };
        let config = Config {
            scrolling_history: HISTORY,
            osc52: Osc52::Disabled,
            ..Config::default()
        };
        let dims = Dims { cols: 80, rows: 24 };
        let term = Arc::new(FairMutex::new(Term::new(config, &dims, listener.clone())));
        let event_loop = EventLoop::new(term.clone(), listener, pty, true, false)?;
        let sender = event_loop.channel();
        let _ = tx.set(event_loop.channel());
        // The thread ends with the shell, or on Shutdown. It never reaps the shell: see `Owned`.
        let handle = event_loop.spawn();
        let thread = std::thread::spawn(move || drop(handle.join()));

        // Draws at most once a frame, however fast the program writes.
        let wake = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FRAME).await;
                if dirty.swap(false, Ordering::AcqRel) && this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        });
        Ok(Live {
            core: Arc::new(Core {
                term,
                tx: sender,
                size: shared_size,
                ended,
            }),
            #[cfg(test)]
            session,
            thread: Mutex::new(Some(thread)),
            _wake: wake,
        })
    }

    fn write(&self, bytes: Vec<u8>) {
        let _ = self.core.tx.send(Msg::Input(Cow::Owned(bytes)));
    }

    /// Ends the shell and everything it started. With `wait`, returns once they are gone.
    /// The signals themselves are sent by [`Session::close`], when the reading thread lets go.
    fn end(&self, wait: bool) {
        let _ = self.core.tx.send(Msg::Shutdown);
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
        if wait && let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.end(false);
    }
}

impl Core {
    fn resize(&self, cols: u16, rows: u16, cell: Size<Pixels>) {
        let size = WindowSize {
            num_lines: rows,
            num_cols: cols,
            cell_width: f32::from(cell.width) as u16,
            cell_height: f32::from(cell.height) as u16,
        };
        {
            let mut now = self.size.lock().unwrap_or_else(|e| e.into_inner());
            if now.num_cols == cols && now.num_lines == rows {
                return;
            }
            *now = size;
        }
        self.term.lock().resize(Dims {
            cols: cols as usize,
            rows: rows as usize,
        });
        let _ = self.tx.send(Msg::Resize(size));
    }
}

/// The only thing that signals a terminal's processes, and the one place that knows
/// whether their session id still means them.
///
/// The shell's pid is the session's id. It stays ours while the shell is unreaped: even
/// ended, its zombie holds the number. The shell is reaped only after [`Session::close`],
/// which ends the rest of the session and then gives the number up for good.
struct Session {
    sid: i32,
    ours: Mutex<bool>,
    /// Signals sent, for tests.
    sent: std::sync::atomic::AtomicUsize,
}

impl Session {
    fn new(sid: i32) -> Session {
        Session {
            sid,
            ours: Mutex::new(sid > 1),
            sent: Default::default(),
        }
    }

    /// The shell has ended and waits to be reaped, with its exit code if it had one.
    fn shell_ended(&self) -> Option<Option<i32>> {
        let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
        let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
        let done = unsafe { libc::waitid(libc::P_PID, self.sid as libc::id_t, &mut info, flags) } == 0
            && unsafe { info.si_pid() } == self.sid;
        const CLD_EXITED: i32 = 1;
        done.then(|| (info.si_code == CLD_EXITED).then(|| unsafe { info.si_status() }))
    }

    /// The live processes of the session. The shell's zombie is not among them.
    fn members(&self) -> Vec<i32> {
        let me = std::process::id() as i32;
        all_pids()
            .into_iter()
            .filter(|&p| p > 1 && p != me && unsafe { libc::getsid(p) } == self.sid)
            .collect()
    }

    fn signal(&self, signals: &[i32]) {
        for pid in self.members() {
            for &signal in signals {
                unsafe { libc::kill(pid, signal) };
                self.sent.fetch_add(1, Ordering::SeqCst);
            }
        }
    }

    /// Ends everything left in the session, waiting up to `grace` for it to go by itself,
    /// and gives the number up. Later calls do nothing.
    fn close(&self, grace: Duration) {
        let mut ours = self.ours.lock().unwrap_or_else(|e| e.into_inner());
        if !*ours {
            return;
        }
        self.signal(&[libc::SIGHUP, libc::SIGCONT]);
        let until = Instant::now() + grace;
        while Instant::now() < until && !self.members().is_empty() {
            std::thread::sleep(Duration::from_millis(10));
        }
        self.signal(&[libc::SIGKILL]);
        *ours = false;
    }
}

/// The pty, with the shell kept unreaped until its session is closed.
///
/// alacritty's own `Pty` reaps the shell when it hears SIGCHLD, and signals the pid again
/// when dropped. Here SIGCHLD only tells us to look without reaping; the shell is reaped
/// by `Pty`'s drop, after [`Session::close`], so no signal can reach a reused number.
struct Owned {
    pty: tty::Pty,
    session: Arc<Session>,
    signals: std::os::unix::net::UnixStream,
    signal_id: signal_hook::SigId,
}

/// The keys alacritty's event loop gives the pty and the child's events.
const PTY_KEY: usize = 0;
const CHILD_KEY: usize = 1;

impl Owned {
    fn new(pty: tty::Pty) -> std::io::Result<Owned> {
        let session = Arc::new(Session::new(pty.child().id() as i32));
        let (sender, signals) = std::os::unix::net::UnixStream::pair()?;
        let signal_id = signal_hook::low_level::pipe::register(signal_hook::consts::SIGCHLD, sender)?;
        signals.set_nonblocking(true)?;
        Ok(Owned { pty, session, signals, signal_id })
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        signal_hook::low_level::unregister(self.signal_id);
        self.session.close(Duration::from_millis(500));
        // `Pty` drops next: it hangs up the shell, still unreaped and ours, and reaps it.
    }
}

impl tty::EventedReadWrite for Owned {
    type Reader = std::fs::File;
    type Writer = std::fs::File;

    unsafe fn register(
        &mut self,
        poll: &Arc<polling::Poller>,
        mut interest: polling::Event,
        mode: polling::PollMode,
    ) -> std::io::Result<()> {
        interest.key = PTY_KEY;
        unsafe {
            poll.add_with_mode(self.pty.file(), interest, mode)?;
            poll.add_with_mode(&self.signals, polling::Event::readable(CHILD_KEY), polling::PollMode::Level)
        }
    }

    fn reregister(
        &mut self,
        poll: &Arc<polling::Poller>,
        mut interest: polling::Event,
        mode: polling::PollMode,
    ) -> std::io::Result<()> {
        interest.key = PTY_KEY;
        poll.modify_with_mode(self.pty.file(), interest, mode)?;
        poll.modify_with_mode(&self.signals, polling::Event::readable(CHILD_KEY), polling::PollMode::Level)
    }

    fn deregister(&mut self, poll: &Arc<polling::Poller>) -> std::io::Result<()> {
        poll.delete(self.pty.file())?;
        poll.delete(&self.signals)
    }

    fn reader(&mut self) -> &mut std::fs::File {
        self.pty.reader()
    }

    fn writer(&mut self) -> &mut std::fs::File {
        self.pty.writer()
    }
}

impl tty::EventedPty for Owned {
    fn next_child_event(&mut self) -> Option<tty::ChildEvent> {
        use std::io::Read;
        let mut buf = [0u8; 64];
        while matches!(self.signals.read(&mut buf), Ok(n) if n > 0) {}
        let code = self.session.shell_ended()?;
        // Right away, while the zombie still holds the number.
        self.session.close(Duration::ZERO);
        Some(tty::ChildEvent::Exited(code))
    }
}

impl alacritty_terminal::event::OnResize for Owned {
    fn on_resize(&mut self, size: WindowSize) {
        self.pty.on_resize(size);
    }
}

#[cfg(target_os = "macos")]
fn all_pids() -> Vec<i32> {
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if count <= 0 {
        return vec![];
    }
    let mut pids = vec![0i32; count as usize + 64];
    let bytes = (pids.len() * std::mem::size_of::<i32>()) as libc::c_int;
    let count = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
    pids.truncate(count.max(0) as usize);
    pids
}

#[cfg(not(target_os = "macos"))]
fn all_pids() -> Vec<i32> {
    std::fs::read_dir("/proc")
        .map(|dir| {
            dir.filter_map(|e| e.ok()?.file_name().to_str()?.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

impl Terminal {
    fn new(dir: PathBuf, env: Vec<(String, String)>, cx: &mut Context<Shell>) -> Terminal {
        Terminal {
            focus: cx.focus_handle(),
            dir,
            env,
            run: Run::Failed(String::new()),
            area: Rc::new(Shared::new((Bounds::default(), size(px(8.), px(LINE_HEIGHT))))),
            selecting: false,
            scrolled: px(0.),
        }
    }

    fn start(&mut self, program: &Program, cx: &mut Context<Shell>) {
        // The one before goes first, with everything it started.
        self.run = Run::Failed(String::new());
        self.run = match Live::start(program, &self.dir, &self.env, cx) {
            Ok(live) => Run::Live(live),
            Err(e) => Run::Failed(e.to_string()),
        };
    }

    fn live(&self) -> Option<&Live> {
        match &self.run {
            Run::Live(live) => Some(live),
            Run::Failed(_) => None,
        }
    }

    /// The shell has ended: its exit code, if it had one.
    fn ended(&self) -> Option<Option<i32>> {
        match &self.run {
            Run::Live(live) => live
                .core
                .ended
                .done
                .load(Ordering::SeqCst)
                .then(|| *live.core.ended.code.lock().unwrap_or_else(|e| e.into_inner())),
            Run::Failed(_) => Some(None),
        }
    }

    pub fn end_now(&mut self) {
        if let Some(live) = self.live() {
            live.end(true);
        }
    }

    fn input(&self, bytes: Vec<u8>) {
        if let Some(live) = self.live() {
            {
                let mut term = live.core.term.lock();
                if term.grid().display_offset() != 0 {
                    term.scroll_display(Scroll::Bottom);
                }
            }
            live.write(bytes);
        }
    }

    fn selection(&self) -> Option<String> {
        let text = self.live()?.core.term.lock().selection_to_string()?;
        (!text.trim().is_empty()).then_some(text)
    }

    fn clear_selection(&self) {
        if let Some(live) = self.live() {
            live.core.term.lock().selection = None;
        }
    }

    fn paste(&self, text: &str) {
        let Some(live) = self.live() else { return };
        let bracketed = live.core.term.lock().mode().contains(TermMode::BRACKETED_PASTE);
        self.input(pasted(text, bracketed).into_bytes());
    }

    /// Clears the screen and the history, keeping the line the cursor is on at the top.
    fn clear(&self) {
        let Some(live) = self.live() else { return };
        let mut term = live.core.term.lock();
        term.selection = None;
        term.scroll_display(Scroll::Bottom);
        if !term.mode().contains(TermMode::ALT_SCREEN) {
            let cursor = term.grid().cursor.point;
            let line = cursor.line.0.max(0) as usize;
            if line > 0 {
                term.scroll_up(line);
            }
            if term.screen_lines() > 1 {
                term.goto(1, 0);
                term.clear_screen(ClearMode::Below);
            }
            term.goto(0, cursor.column.0);
        }
        term.clear_screen(ClearMode::Saved);
    }

    /// The cell under a point of the window, and which half of it.
    fn cell_at(&self, position: Point<Pixels>) -> Option<(Cell, Side)> {
        let live = self.live()?;
        let (bounds, cell) = self.area.get();
        let term = live.core.term.lock();
        let x = f32::from(position.x - bounds.origin.x) / f32::from(cell.width);
        let y = f32::from(position.y - bounds.origin.y) / f32::from(cell.height);
        let cols = term.columns();
        let rows = term.screen_lines();
        let col = (x.max(0.) as usize).min(cols.saturating_sub(1));
        let row = (y.max(0.) as usize).min(rows.saturating_sub(1));
        let side = if x - x.floor() < 0.5 { Side::Left } else { Side::Right };
        let offset = term.grid().display_offset() as i32;
        Some((Cell::new(Line(row as i32 - offset), Column(col)), side))
    }

    /// The text on screen, one line per row, for tests.
    #[cfg(test)]
    pub fn text(&self) -> String {
        let Some(live) = self.live() else { return String::new() };
        let term = live.core.term.lock();
        let mut rows = vec![String::new(); term.screen_lines()];
        let content = term.renderable_content();
        let offset = content.display_offset as i32;
        for item in content.display_iter {
            let row = (item.point.line.0 + offset) as usize;
            if !item.cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
                && let Some(r) = rows.get_mut(row)
            {
                r.push(item.cell.c);
            }
        }
        rows.iter().map(|r| r.trim_end()).collect::<Vec<_>>().join("\n")
    }

    /// Columns and rows the shell was told.
    #[cfg(test)]
    pub fn size(&self) -> (u16, u16) {
        self.live().map_or((0, 0), |l| {
            let s = l.core.size.lock().unwrap();
            (s.num_cols, s.num_lines)
        })
    }

    #[cfg(test)]
    pub fn pid(&self) -> i32 {
        self.live().map_or(0, |l| l.session.sid)
    }

    /// Signals sent to the session so far, and whether it is still ours.
    #[cfg(test)]
    pub fn signals(&self) -> Arc<dyn Fn() -> (usize, bool) + Send + Sync> {
        let session = self.live().unwrap().session.clone();
        Arc::new(move || {
            let ours = *session.ours.lock().unwrap();
            (session.sent.load(Ordering::SeqCst), ours)
        })
    }

    #[cfg(test)]
    pub fn exited(&self) -> Option<Option<i32>> {
        self.ended()
    }

    /// Selects the first place on screen that shows `text`.
    #[cfg(test)]
    pub fn select(&self, text: &str) {
        let screen = self.text();
        let live = self.live().unwrap();
        let (row, line) = screen
            .lines()
            .enumerate()
            .find(|(_, l)| l.contains(text))
            .expect("text on screen");
        let col = line[..line.find(text).unwrap()].chars().count();
        let end = col + text.chars().count() - 1;
        let mut term = live.core.term.lock();
        let mut s = Selection::new(SelectionType::Simple, Cell::new(Line(row as i32), Column(col)), Side::Left);
        s.update(Cell::new(Line(row as i32), Column(end)), Side::Right);
        term.selection = Some(s);
    }
}

/// What a paste sends. Copied text can hide control characters: an escape or ctrl-C would end
/// the bracket early, and the rest would run as if typed. Only line breaks and tabs stay.
fn pasted(text: &str, bracketed: bool) -> String {
    let plain: String = text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t')).collect();
    if bracketed {
        format!("\x1b[200~{plain}\x1b[201~")
    } else {
        plain.replace("\r\n", "\r").replace('\n', "\r")
    }
}

/// The folder a ticket's terminal runs in, if it has one.
fn folder(t: &Ticket) -> Option<PathBuf> {
    if t.state == State::Merged {
        return None;
    }
    t.place.as_ref().map(|p| p.path.clone()).filter(|p| p.is_dir())
}

impl Shell {
    /// Starts the open ticket's shell the first time it is needed. False without a folder.
    fn ensure_terminal(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(t) = self.current() else { return false };
        let Some(dir) = folder(t) else { return false };
        let id = t.id.clone();
        if self.terminals.contains_key(&id) {
            return true;
        }
        let repo = self.ws.repo.clone();
        let env = groundwork_core::setup::Setup::load(&repo)
            .map(|s| s.env(&repo, &dir, &id))
            .unwrap_or_default();
        let mut terminal = Terminal::new(dir, env, cx);
        terminal.start(&self.program, cx);
        self.terminals.insert(id, terminal);
        true
    }

    /// Opening the tab puts the keys in the terminal.
    pub(super) fn focus_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ensure_terminal(cx)
            && let Some(t) = self.open.as_ref().and_then(|id| self.terminals.get(id))
        {
            t.focus.focus(window, cx);
        }
    }

    /// Ends the shells of tickets that are gone or merged.
    pub(super) fn end_terminals(&mut self) {
        let ws = self.ws.clone();
        self.terminals.retain(|id, _| {
            ws.tickets
                .iter()
                .any(|t| t.id == *id && t.state != State::Merged)
        });
    }

    pub(super) fn end_all_terminals(&mut self) {
        for t in self.terminals.values_mut() {
            t.end_now();
        }
        self.terminals.clear();
    }

    fn send_to_agent(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = self.terminals.get(id).and_then(|t| t.selection()) else {
            return;
        };
        if let Some(t) = self.terminals.get(id) {
            t.clear_selection();
        }
        let quote = text
            .trim_end_matches('\n')
            .lines()
            .map(|l| format!("> {}", l.trim_end()))
            .collect::<Vec<_>>()
            .join("\n");
        let draft = self.draft(id, window, cx);
        let before = draft.read(cx).value().trim_end().to_string();
        let value = if before.is_empty() {
            format!("{quote}\n\n")
        } else {
            format!("{before}\n\n{quote}\n\n")
        };
        self.show_tab(Tab::Agent, window, cx);
        draft.update(cx, |d, cx| {
            d.set_value(value, window, cx);
            d.focus(window, cx);
        });
    }

    pub(super) fn terminal_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.ensure_terminal(cx) {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(c(DIM))
                .child("No terminal yet")
                .into_any_element();
        }
        let Some(id) = self.open.clone() else {
            return div().into_any_element();
        };
        let Some(term) = self.terminals.get(&id) else {
            return div().into_any_element();
        };
        let metrics = Metrics::new(window, cx);
        let focused = term.focus.is_focused(window);
        let ended = term.ended();
        let selected = !term.selecting && term.selection().is_some();
        let failed = match &term.run {
            Run::Failed(e) if !e.is_empty() => Some(e.clone()),
            _ => None,
        };
        let grid = grid(term.live().map(|l| l.core.clone()), term.area.clone(), metrics, focused);
        let on = |id: &TicketId, f: fn(&mut Terminal, &mut Window, &mut Context<Shell>)| {
            let id = id.clone();
            move |this: &mut Shell, window: &mut Window, cx: &mut Context<Shell>| {
                if let Some(t) = this.terminals.get_mut(&id) {
                    f(t, window, cx);
                    cx.notify();
                }
            }
        };
        let copy = on(&id, |t, _, cx| {
            if let Some(text) = t.selection() {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }
        });
        let paste = on(&id, |t, _, cx| {
            if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                t.paste(&text);
            }
        });
        let clear = on(&id, |t, _, _| t.clear());
        let key_id = id.clone();
        let down_id = id.clone();
        let move_id = id.clone();
        let up_id = id.clone();
        let wheel_id = id.clone();
        div()
            .id("terminal")
            .role(Role::Terminal)
            .test_support()
            .aria_label("Terminal")
            .key_context(CONTEXT)
            .track_focus(&term.focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(c(FLOOR))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(move |this, _: &CopySelection, w, cx| copy(this, w, cx)))
            .on_action(cx.listener(move |this, _: &PasteText, w, cx| paste(this, w, cx)))
            .on_action(cx.listener(move |this, _: &ClearScreen, w, cx| clear(this, w, cx)))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let Some(t) = this.terminals.get(&key_id) else { return };
                let Some(live) = t.live() else { return };
                let mode = *live.core.term.lock().mode();
                if let Some(bytes) = keys::bytes(&event.keystroke, mode) {
                    t.input(bytes);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    let Some(t) = this.terminals.get_mut(&down_id) else { return };
                    t.focus.focus(window, cx);
                    let Some((point, side)) = t.cell_at(event.position) else { return };
                    let kind = match event.click_count {
                        2 => SelectionType::Semantic,
                        n if n >= 3 => SelectionType::Lines,
                        _ => SelectionType::Simple,
                    };
                    if let Some(live) = t.live() {
                        live.core.term.lock().selection = Some(Selection::new(kind, point, side));
                    }
                    t.selecting = true;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                let Some(t) = this.terminals.get(&move_id) else { return };
                if !t.selecting || event.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                if let Some((point, side)) = t.cell_at(event.position)
                    && let Some(live) = t.live()
                    && let Some(s) = live.core.term.lock().selection.as_mut()
                {
                    s.update(point, side);
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseUpEvent, _, cx| {
                    if let Some(t) = this.terminals.get_mut(&up_id) {
                        t.selecting = false;
                        cx.notify();
                    }
                }),
            )
            .on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
                let Some(t) = this.terminals.get_mut(&wheel_id) else { return };
                let line = px(LINE_HEIGHT);
                t.scrolled += event.delta.pixel_delta(line).y;
                let lines = (t.scrolled / line) as i32;
                if lines == 0 {
                    return;
                }
                t.scrolled -= line * lines as f32;
                let Some(live) = t.live() else { return };
                let mode = *live.core.term.lock().mode();
                if mode.contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL)
                    && !mode.intersects(TermMode::MOUSE_MODE)
                {
                    let key = if lines > 0 { "A" } else { "B" };
                    let prefix = if mode.contains(TermMode::APP_CURSOR) { "\x1bO" } else { "\x1b[" };
                    live.write(format!("{prefix}{key}").repeat(lines.unsigned_abs() as usize).into_bytes());
                } else {
                    live.core.term.lock().scroll_display(Scroll::Delta(lines));
                }
                cx.notify();
            }))
            .child(div().flex_1().min_h_0().px(px(12.)).pt(px(8.)).child(grid))
            .when(selected, |d| {
                let id = id.clone();
                d.child(
                    div().absolute().top(px(10.)).right(px(14.)).child(
                        btn("send-to-agent", "Send to agent", Tone::Plain, cx)
                            // The grid below would start a new selection.
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(
                            move |this, _, window, cx| this.send_to_agent(&id, window, cx),
                        )),
                    ),
                )
            })
            .when_some(ended, |d, code| {
                let label = match (code, failed) {
                    (_, Some(e)) => e,
                    (Some(code), _) => format!("Exited {code}"),
                    (None, _) => "Exited".to_string(),
                };
                let id = id.clone();
                d.child(
                    h_flex()
                        .flex_none()
                        .h(px(48.))
                        .px(px(14.))
                        .gap(px(12.))
                        .border_t_1()
                        .border_color(c(LINE))
                        .bg(c(BAR))
                        .text_color(c(SOFT))
                        .child(
                            div()
                                .id("terminal-exit")
                                .test_support()
                                .aria_label(label.clone())
                                .flex_1()
                                .child(label),
                        )
                        .child(btn("restart-terminal", "Restart", Tone::Plain, cx).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(
                            cx.listener(move |this, _, window, cx| {
                                let program = this.program.clone();
                                if let Some(t) = this.terminals.get_mut(&id) {
                                    t.start(&program, cx);
                                    t.focus.focus(window, cx);
                                }
                                cx.notify();
                            }),
                        )),
                )
            })
            .into_any_element()
    }
}

#[derive(Clone, Copy)]
struct Metrics {
    font_size: Pixels,
    cell: Size<Pixels>,
}

impl Metrics {
    fn new(window: &mut Window, cx: &App) -> Metrics {
        let font_size = px(FONT_SIZE);
        let id = window.text_system().resolve_font(&font(mono(cx)));
        let width = window
            .text_system()
            .advance(id, font_size, 'm')
            .map(|s| s.width)
            .ok()
            .filter(|w| *w > px(0.))
            .unwrap_or(px(FONT_SIZE * 0.6));
        Metrics {
            font_size,
            cell: size(width, px(LINE_HEIGHT)),
        }
    }
}

/// The grid, drawn straight from the terminal. Sizes the shell to the space it gets.
fn grid(
    core: Option<Arc<Core>>,
    area: Rc<Shared<(Bounds<Pixels>, Size<Pixels>)>>,
    metrics: Metrics,
    focused: bool,
) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            area.set((bounds, metrics.cell));
            if let Some(core) = &core {
                let cols = (f32::from(bounds.size.width) / f32::from(metrics.cell.width)).floor() as u16;
                let rows = (f32::from(bounds.size.height) / f32::from(metrics.cell.height)).floor() as u16;
                core.resize(cols.max(2), rows.max(1), metrics.cell);
            }
            core
        },
        move |bounds, core, window, cx| {
            if let Some(core) = core {
                paint(&core, bounds, metrics, focused, window, cx);
            }
        },
    )
    .size_full()
}

#[derive(Clone, PartialEq)]
struct Style {
    fg: Hsla,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
}

struct Piece {
    col: usize,
    text: String,
    style: Style,
    wide: bool,
}

fn paint(core: &Core, bounds: Bounds<Pixels>, m: Metrics, focused: bool, window: &mut Window, cx: &mut App) {
    let family = mono(cx);
    let term = core.term.lock();
    let content = term.renderable_content();
    let offset = content.display_offset as i32;
    let colors = content.colors;
    let selection = content.selection;
    let cursor = content.cursor;
    let cursor_row = cursor.point.line.0 + offset;
    let block = focused && cursor.shape == CursorShape::Block;
    let default_bg = rgb_of(Color::Named(NamedColor::Background), colors);
    let at = |row: usize, col: usize| {
        point(
            bounds.origin.x + m.cell.width * col as f32,
            bounds.origin.y + m.cell.height * row as f32,
        )
    };

    let rows = term.screen_lines();
    let mut runs: Vec<Vec<Piece>> = (0..rows).map(|_| Vec::new()).collect();
    // Backgrounds are joined along a row: (row, from, to, colour).
    let mut fills: Vec<(usize, usize, usize, Hsla)> = Vec::new();
    for item in content.display_iter {
        let row = item.point.line.0 + offset;
        if row < 0 || row as usize >= rows {
            continue;
        }
        let row = row as usize;
        let col = item.point.column.0;
        let flags = item.cell.flags;
        if flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
            continue;
        }
        let width = if flags.contains(Flags::WIDE_CHAR) { 2 } else { 1 };
        let mut fg = rgb_of(item.cell.fg, colors);
        let mut bg = rgb_of(item.cell.bg, colors);
        if flags.contains(Flags::BOLD) && let Color::Named(n) = item.cell.fg && (n as usize) < 8 {
            fg = rgb_of(Color::Indexed(n as u8 + 8), colors);
        }
        if flags.contains(Flags::INVERSE) {
            std::mem::swap(&mut fg, &mut bg);
        }
        let mut fg = hsla_of(fg);
        if flags.contains(Flags::DIM) {
            fg.a *= 0.66;
        }
        let mut bg = (bg != default_bg || flags.contains(Flags::INVERSE)).then(|| hsla_of(bg));
        let cell_point = Cell::new(item.point.line, item.point.column);
        if selection.is_some_and(|s| s.contains(cell_point)) {
            bg = Some(c(0x5e9eff66));
        }
        if block && row as i32 == cursor_row && col == cursor.point.column.0 {
            bg = Some(c(INK));
            fg = hsla_of(default_bg);
        }
        if flags.contains(Flags::HIDDEN) {
            fg = bg.unwrap_or(hsla_of(default_bg));
        }
        if let Some(bg) = bg {
            match fills.last_mut() {
                Some((r, _, to, colour)) if *r == row && *to == col && *colour == bg => *to = col + width,
                _ => fills.push((row, col, col + width, bg)),
            }
        }
        let style = Style {
            fg,
            bold: flags.contains(Flags::BOLD),
            italic: flags.contains(Flags::ITALIC),
            underline: flags.intersects(Flags::ALL_UNDERLINES),
            strike: flags.contains(Flags::STRIKEOUT),
        };
        let ch = if item.cell.c == '\t' { ' ' } else { item.cell.c };
        let mut text = String::from(ch);
        if let Some(zw) = item.cell.zerowidth() {
            text.extend(zw);
        }
        let line = &mut runs[row];
        match line.last_mut() {
            Some(last)
                if width == 1
                    && !last.wide
                    && last.style == style
                    && last.col + last.text.chars().filter(|c| !is_zero_width(*c)).count() == col =>
            {
                last.text.push_str(&text);
            }
            _ => line.push(Piece {
                col,
                text,
                style,
                wide: width == 2,
            }),
        }
    }

    for (row, from, to, colour) in fills {
        let origin = at(row, from);
        window.paint_quad(fill(
            Bounds::new(origin, size(m.cell.width * (to - from) as f32, m.cell.height)),
            colour,
        ));
    }
    for (row, line) in runs.into_iter().enumerate() {
        for run in line {
            if !run.style.underline && !run.style.strike && run.text.trim().is_empty() {
                continue;
            }
            let mut f = font(family.clone());
            if run.style.bold {
                f.weight = FontWeight::BOLD;
            }
            if run.style.italic {
                f.style = FontStyle::Italic;
            }
            let line_style = |on: bool| {
                on.then(|| UnderlineStyle {
                    thickness: px(1.),
                    color: Some(run.style.fg),
                    wavy: false,
                })
            };
            let text_run = TextRun {
                len: run.text.len(),
                font: f,
                color: run.style.fg,
                background_color: None,
                underline: line_style(run.style.underline),
                strikethrough: run.style.strike.then(|| StrikethroughStyle {
                    thickness: px(1.),
                    color: Some(run.style.fg),
                }),
            };
            let force = (!run.wide).then_some(m.cell.width);
            let shaped = window
                .text_system()
                .shape_line(run.text.into(), m.font_size, &[text_run], force);
            let _ = shaped.paint(at(row, run.col), m.cell.height, TextAlign::Left, None, window, cx);
        }
    }

    if cursor_row >= 0 && (cursor_row as usize) < rows && cursor.shape != CursorShape::Hidden && !block {
        let origin = at(cursor_row as usize, cursor.point.column.0);
        let colour = c(INK);
        let cell = Bounds::new(origin, m.cell);
        let quad = match (focused, cursor.shape) {
            (true, CursorShape::Beam) => fill(Bounds::new(origin, size(px(2.), m.cell.height)), colour),
            (true, CursorShape::Underline) => fill(
                Bounds::new(point(origin.x, origin.y + m.cell.height - px(2.)), size(m.cell.width, px(2.))),
                colour,
            ),
            _ => outline(cell, colour, BorderStyle::Solid),
        };
        window.paint_quad(quad);
    }
}

fn is_zero_width(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{0300}'..='\u{036f}' | '\u{fe00}'..='\u{fe0f}')
}

fn hsla_of(rgb: Rgb) -> Hsla {
    c(((rgb.r as u32) << 24) | ((rgb.g as u32) << 16) | ((rgb.b as u32) << 8) | 0xff)
}

fn rgb_of(color: Color, colors: &Colors) -> Rgb {
    match color {
        Color::Spec(rgb) => rgb,
        Color::Indexed(i) => colors[i as usize].unwrap_or_else(|| palette(i as usize)),
        Color::Named(n) => colors[n].unwrap_or_else(|| palette(n as usize)),
    }
}

const fn hex(v: u32) -> Rgb {
    Rgb {
        r: (v >> 16) as u8,
        g: (v >> 8) as u8,
        b: v as u8,
    }
}

const ANSI: [Rgb; 16] = [
    hex(0x2b2e35),
    hex(0xf2756b),
    hex(0x62c974),
    hex(0xeebd5a),
    hex(0x5e9eff),
    hex(0xc58af9),
    hex(0x4fc1d6),
    hex(0xc4c8d1),
    hex(0x5c616c),
    hex(0xff938a),
    hex(0x86dc95),
    hex(0xf6d27f),
    hex(0x8cb9ff),
    hex(0xd9adff),
    hex(0x7ad8e8),
    hex(0xf0f1f4),
];

/// The colour behind an index: 16 named, the 6×6×6 cube, the grey ramp, then the defaults.
fn palette(index: usize) -> Rgb {
    let foreground = hex(0xdfe1e6);
    let background = hex(FLOOR >> 8);
    match index {
        0..16 => ANSI[index],
        16..232 => {
            let i = index - 16;
            let level = |v: usize| if v == 0 { 0 } else { (55 + v * 40) as u8 };
            Rgb {
                r: level(i / 36),
                g: level((i / 6) % 6),
                b: level(i % 6),
            }
        }
        232..256 => {
            let v = (8 + (index - 232) * 10) as u8;
            Rgb { r: v, g: v, b: v }
        }
        256 => foreground,
        257 => background,
        258 => hex(INK >> 8),
        // Dim colours.
        259..267 => {
            let base = ANSI[index - 259];
            Rgb {
                r: (base.r as u16 * 2 / 3) as u8,
                g: (base.g as u16 * 2 / 3) as u8,
                b: (base.b as u16 * 2 / 3) as u8,
            }
        }
        267 => hex(0xffffff),
        _ => hex(0x9aa0ad),
    }
}

/// What a key sends to the program, as an xterm does.
mod keys {
    use alacritty_terminal::term::TermMode;
    use gpui_kit::Keystroke;

    pub fn bytes(k: &Keystroke, mode: TermMode) -> Option<Vec<u8>> {
        let m = &k.modifiers;
        // Command shortcuts stay the app's.
        if m.platform {
            return None;
        }
        let code = 1 + m.shift as u8 + 2 * m.alt as u8 + 4 * m.control as u8;
        let app = mode.contains(TermMode::APP_CURSOR);
        let letter = |l: char| -> Vec<u8> {
            if code > 1 {
                format!("\x1b[1;{code}{l}")
            } else if app {
                format!("\x1bO{l}")
            } else {
                format!("\x1b[{l}")
            }
            .into_bytes()
        };
        let function = |l: char| -> Vec<u8> {
            if code > 1 { format!("\x1b[1;{code}{l}") } else { format!("\x1bO{l}") }.into_bytes()
        };
        let tilde = |n: u8| -> Vec<u8> {
            if code > 1 { format!("\x1b[{n};{code}~") } else { format!("\x1b[{n}~") }.into_bytes()
        };
        let meta = |mut b: Vec<u8>| {
            if m.alt {
                b.insert(0, 0x1b);
            }
            b
        };
        let bytes = match k.key.as_str() {
            "enter" => meta(b"\r".to_vec()),
            "tab" if m.shift => b"\x1b[Z".to_vec(),
            "tab" => meta(b"\t".to_vec()),
            "escape" => b"\x1b".to_vec(),
            "backspace" if m.control => meta(vec![0x08]),
            "backspace" => meta(vec![0x7f]),
            "space" if m.control => meta(vec![0]),
            "space" => meta(b" ".to_vec()),
            "up" => letter('A'),
            "down" => letter('B'),
            "right" => letter('C'),
            "left" => letter('D'),
            "home" => letter('H'),
            "end" => letter('F'),
            "insert" => tilde(2),
            "delete" => tilde(3),
            "pageup" => tilde(5),
            "pagedown" => tilde(6),
            "f1" => function('P'),
            "f2" => function('Q'),
            "f3" => function('R'),
            "f4" => function('S'),
            "f5" => tilde(15),
            "f6" => tilde(17),
            "f7" => tilde(18),
            "f8" => tilde(19),
            "f9" => tilde(20),
            "f10" => tilde(21),
            "f11" => tilde(23),
            "f12" => tilde(24),
            key => {
                let mut chars = key.chars();
                let single = chars.next().filter(|_| chars.next().is_none());
                if m.control {
                    return single.and_then(control).map(|b| meta(vec![b]));
                }
                if m.alt {
                    // Option works as Meta, so readline's alt-b and alt-f work.
                    let c = single?;
                    let c = if m.shift { c.to_ascii_uppercase() } else { c };
                    return Some(meta(c.to_string().into_bytes()));
                }
                let text = match &k.key_char {
                    Some(t) if !t.is_empty() => t.clone(),
                    _ => {
                        let c = single?;
                        if m.shift { c.to_uppercase().to_string() } else { c.to_string() }
                    }
                };
                text.into_bytes()
            }
        };
        Some(bytes)
    }

    fn control(c: char) -> Option<u8> {
        Some(match c.to_ascii_lowercase() {
            c @ 'a'..='z' => c as u8 - b'a' + 1,
            '@' | '2' | ' ' => 0,
            '[' | '3' => 0x1b,
            '\\' | '4' => 0x1c,
            ']' | '5' => 0x1d,
            '^' | '6' => 0x1e,
            '_' | '-' | '7' | '/' => 0x1f,
            '8' | '?' => 0x7f,
            _ => return None,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn press(key: &'static str) -> Vec<u8> {
            let mut k = Keystroke::parse(key).unwrap();
            if k.key.chars().count() == 1 && !k.modifiers.control && !k.modifiers.alt {
                k.key_char = Some(k.key.clone());
            }
            bytes(&k, TermMode::default()).unwrap()
        }

        #[test]
        fn keys_send_what_an_xterm_sends() {
            assert_eq!(press("escape"), b"\x1b");
            assert_eq!(press("ctrl-c"), [3]);
            assert_eq!(press("alt-b"), b"\x1bb");
            assert_eq!(press("up"), b"\x1b[A");
            assert_eq!(press("shift-tab"), b"\x1b[Z");
            assert_eq!(press("ctrl-left"), b"\x1b[1;5D");
            assert_eq!(press("1"), b"1");
            assert!(bytes(&Keystroke::parse("cmd-k").unwrap(), TermMode::default()).is_none());
        }
    }
}

#[cfg(test)]
mod paste_tests {
    use super::pasted;

    #[core::prelude::v1::test]
    fn a_paste_cannot_leave_its_bracket() {
        let sly = "echo a\n\tb\x1b[201~\x03\u{9b}201~\x04rm x\n";
        assert_eq!(pasted(sly, true), "\x1b[200~echo a\n\tb[201~201~rm x\n\x1b[201~");
        assert_eq!(pasted("a\r\nb\n\x03", false), "a\rb\r");
    }
}
