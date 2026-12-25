//! What language servers add to the Files editor: errors with a count, hover, go to definition,
//! callers and rename. The servers themselves live in `groundwork_core::lsp`; this only asks
//! them, off the main thread, and shows the answers.

use super::files::{Body, Doc};
use super::look::*;
use super::parts::{Tone, btn, exact};
use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::input::{Diagnostic as KitDiagnostic, DiagnosticSeverity};
use gpui_kit::component::input::{
    DefinitionProvider, EditorState, HoverProvider, Input, Position as KitPosition, Rope, RopeExt as _,
};
use gpui_kit::component::{Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use groundwork_core::lsp::{self, File, Lsp, Severity};
use std::path::PathBuf;
use std::rc::Rc;

/// What shows under the editor.
pub enum Below {
    /// The errors of the file on screen.
    Problems,
    /// Who calls a name, once asked.
    Callers(Option<Result<lsp::Callers, String>>),
}

/// A rename being typed, then shown, then confirmed.
pub struct Renaming {
    pub ticket: TicketId,
    pub path: String,
    at: lsp::Position,
    text: String,
    /// What is being renamed, as it was under the caret.
    word: String,
    pub name: Entity<InputState>,
    /// What the server would change, for the name it was asked about.
    pub plan: Option<(String, Result<lsp::Rename, String>)>,
    busy: bool,
    _events: Subscription,
}

/// The LSP position of a byte offset in the editor's text.
fn to_lsp(text: &Rope, offset: usize) -> lsp::Position {
    let p = text.offset_to_position(offset);
    let start = text.position_to_offset(&KitPosition::new(p.line, 0));
    let character = (text.offset_to_offset_utf16(offset) - text.offset_to_offset_utf16(start)) as u32;
    lsp::Position { line: p.line, character }
}

/// The editor's position (columns in characters) of an LSP position.
fn to_kit(text: &Rope, at: lsp::Position) -> KitPosition {
    let line = (at.line as usize).min(text.lines_len().saturating_sub(1));
    let start = text.position_to_offset(&KitPosition::new(line as u32, 0));
    let end = start + text.line_len(line);
    let offset = text
        .offset_utf16_to_offset(text.offset_to_offset_utf16(start) + at.character as usize)
        .clamp(start, end);
    text.offset_to_position(offset)
}

fn kit_range(text: &Rope, r: lsp::Range) -> lsp_types::Range {
    let (s, e) = (to_kit(text, r.start), to_kit(text, r.end));
    lsp_types::Range { start: s, end: e }
}

/// "2 errors, 1 warning". None when there is nothing to count.
pub fn count(problems: &[lsp::Diagnostic]) -> Option<String> {
    let errors = problems.iter().filter(|d| d.severity == Severity::Error).count();
    let warnings = problems.iter().filter(|d| d.severity == Severity::Warning).count();
    let one = |n: usize, what: &str| match n {
        0 => None,
        1 => Some(format!("1 {what}")),
        n => Some(format!("{n} {what}s")),
    };
    let parts: Vec<String> = [one(errors, "error"), one(warnings, "warning")].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Answers the editor's questions from the file's server.
struct Asks {
    lsp: Arc<Lsp>,
    ticket: TicketId,
    root: PathBuf,
    path: String,
}

impl HoverProvider for Asks {
    fn hover(&self, text: &Rope, offset: usize, _: &mut Window, cx: &mut App) -> Task<anyhow::Result<Option<lsp_types::Hover>>> {
        let at = to_lsp(text, offset);
        let (lsp, ticket, root, path, body) =
            (self.lsp.clone(), self.ticket.clone(), self.root.clone(), self.path.clone(), text.to_string());
        cx.background_executor().spawn(async move {
            let file = File { ticket: &ticket, root: &root, path: &path, text: &body };
            Ok(lsp.hover(&file, at).ok().flatten().map(|value| lsp_types::Hover {
                contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
                    kind: lsp_types::MarkupKind::Markdown,
                    value,
                }),
                range: None,
            }))
        })
    }
}

impl DefinitionProvider for Asks {
    fn definitions(&self, text: &Rope, offset: usize, _: &mut Window, cx: &mut App) -> Task<anyhow::Result<Vec<lsp_types::LocationLink>>> {
        let at = to_lsp(text, offset);
        let (lsp, ticket, root, path, body) =
            (self.lsp.clone(), self.ticket.clone(), self.root.clone(), self.path.clone(), text.to_string());
        let rope = text.clone();
        cx.background_executor().spawn(async move {
            let file = File { ticket: &ticket, root: &root, path: &path, text: &body };
            let found = lsp.definition(&file, at).unwrap_or_default();
            Ok(found
                .into_iter()
                .filter_map(|l| {
                    let full = if l.inside { root.join(&l.path) } else { PathBuf::from(&l.path) };
                    // In this file the editor jumps itself, in its own columns. Elsewhere the
                    // columns are converted once the file is open.
                    let range = if l.inside && l.path == path {
                        kit_range(&rope, l.range)
                    } else {
                        lsp_types::Range {
                            start: KitPosition::new(l.range.start.line, l.range.start.character),
                            end: KitPosition::new(l.range.end.line, l.range.end.character),
                        }
                    };
                    Some(lsp_types::LocationLink {
                        origin_selection_range: None,
                        target_uri: lsp::uri_of(&full).parse().ok()?,
                        target_range: range,
                        target_selection_range: range,
                    })
                })
                .collect())
        })
    }
}

impl Shell {
    /// Gives a newly opened file's editor to its server.
    pub fn attach(&mut self, id: &TicketId, root: PathBuf, path: &str, editor: &Entity<EditorState>, cx: &mut Context<Self>) {
        if lsp::Language::of(path).is_none() {
            return;
        }
        let asks = Rc::new(Asks { lsp: self.lsp.clone(), ticket: id.clone(), root: root.clone(), path: path.to_string() });
        let me = cx.weak_entity();
        let (here, ticket) = (path.to_string(), id.clone());
        let show: gpui_kit::component::input::ShowDocumentHandler = Rc::new(move |params, window, cx| {
            let Some(full) = lsp::path_of(params.uri.as_str()) else { return true };
            let real = full.canonicalize().unwrap_or(full);
            let base = root.canonicalize().unwrap_or_else(|_| root.clone());
            let Some(rel) = real.strip_prefix(&base).ok().map(|r| r.to_string_lossy().into_owned()) else {
                // Outside the folder: nothing to open here.
                return true;
            };
            if rel == here {
                return false;
            }
            let at = params.selection.map(|r| lsp::Position { line: r.start.line, character: r.start.character });
            let (ticket, me) = (ticket.clone(), me.clone());
            // The editor that asked is still being updated, so open the file just after.
            window.defer(cx, move |window, cx| {
                me.update(cx, |this, cx| {
                    if this.open.as_ref() == Some(&ticket) {
                        this.open_at(rel, at, window, cx);
                    }
                })
                .ok();
            });
            true
        });
        editor.update(cx, |e, _| {
            let l = e.lsp_mut();
            l.hover_provider = Some(asks.clone());
            l.definition_provider = Some(asks);
            l.show_document = Some(show);
        });
        let text = editor.read(cx).value().to_string();
        self.sync_doc(id, path, text, cx);
    }

    /// Tells the file's server what the editor holds now.
    pub fn sync_doc(&self, id: &TicketId, path: &str, text: String, cx: &mut Context<Self>) {
        let Some(root) = self.files.get(id).map(|f| f.root.clone()) else { return };
        if lsp::Language::of(path).is_none() {
            return;
        }
        let (lsp, ticket, path) = (self.lsp.clone(), id.clone(), path.to_string());
        cx.background_executor()
            .spawn(async move { lsp.sync(&File { ticket: &ticket, root: &root, path: &path, text: &text }) })
            .detach();
    }

    /// Takes the errors servers reported since the last look, into the editors and the counts.
    pub fn take_diagnostics(&mut self, id: &TicketId, cx: &mut Context<Self>) {
        let generation = self.lsp.generation();
        let Some(f) = self.files.get_mut(id) else { return };
        for doc in &mut f.docs {
            let Body::Text(t) = &mut doc.body else { continue };
            let server = self.lsp.problem(id, &doc.path).map(|p| p.label());
            if t.server != server {
                t.server = server;
                cx.notify();
            }
            if t.generation == Some(generation) {
                continue;
            }
            t.generation = Some(generation);
            let found = self.lsp.diagnostics(id, &doc.path);
            if found == t.problems {
                continue;
            }
            t.editor.update(cx, |e, cx| {
                let text = e.text().clone();
                let list: Vec<KitDiagnostic> = found
                    .iter()
                    .map(|d| {
                        let r = kit_range(&text, d.range);
                        let severity = match d.severity {
                            Severity::Error => DiagnosticSeverity::Error,
                            Severity::Warning => DiagnosticSeverity::Warning,
                            Severity::Info => DiagnosticSeverity::Info,
                            Severity::Hint => DiagnosticSeverity::Hint,
                        };
                        let k = KitDiagnostic::new(r.start..r.end, d.message.clone()).with_severity(severity);
                        match &d.source {
                            Some(s) => k.with_source(s.clone()),
                            None => k,
                        }
                    })
                    .collect();
                if let Some(set) = e.diagnostics_mut() {
                    set.reset(&text);
                    set.extend(list);
                }
                cx.notify();
            });
            t.problems = found;
            cx.notify();
        }
    }

    /// Opens a file with the caret at an LSP position.
    pub fn open_at(&mut self, path: String, at: Option<lsp::Position>, window: &mut Window, cx: &mut Context<Self>) {
        self.open_file(path.clone(), window, cx);
        let Some(id) = self.open.clone() else { return };
        let Some(f) = self.files.get_mut(&id) else { return };
        let Some(doc) = f.docs.iter_mut().find(|d| d.path == path) else { return };
        match (&doc.body, at) {
            (Body::Text(t), Some(at)) => {
                let editor = t.editor.clone();
                editor.update(cx, |e, cx| {
                    let p = to_kit(e.text(), at);
                    e.set_cursor_position(p, window, cx);
                });
            }
            (Body::Loading, at) => doc.go = at,
            _ => {}
        }
    }

    /// The editor on screen, its ticket and file.
    fn current_editor(&self, cx: &App) -> Option<(TicketId, String, Entity<EditorState>, bool)> {
        let id = self.open.clone()?;
        let f = self.files.get(&id)?;
        let Doc { path, body: Body::Text(t), .. } = f.docs.get(f.current?)? else { return None };
        let _ = cx;
        Some((id, path.clone(), t.editor.clone(), t.dirty))
    }

    pub fn toggle_problems(&mut self, cx: &mut Context<Self>) {
        let Some(f) = self.open.as_ref().and_then(|id| self.files.get_mut(id)) else { return };
        f.below = match f.below {
            Some(Below::Problems) => None,
            _ => Some(Below::Problems),
        };
        cx.notify();
    }

    /// Lists who calls the name under the caret.
    pub fn show_callers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.covered() || self.tab != Tab::Files {
            return;
        }
        let Some((id, path, editor, _)) = self.current_editor(cx) else { return };
        if lsp::Language::of(&path).is_none() {
            return;
        }
        let Some(root) = self.files.get(&id).map(|f| f.root.clone()) else { return };
        let (text, at) = editor.read_with(cx, |e, _| (e.value().to_string(), to_lsp(e.text(), e.cursor())));
        if let Some(f) = self.files.get_mut(&id) {
            f.below = Some(Below::Callers(None));
        }
        let lsp = self.lsp.clone();
        let ticket = id.clone();
        cx.spawn_in(window, async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    let file = File { ticket: &ticket, root: &root, path: &path, text: &text };
                    lsp.callers(&file, at).map_err(|e| e.to_string())
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(f) = this.files.get_mut(&id)
                    && matches!(f.below, Some(Below::Callers(None)))
                {
                    f.below = Some(Below::Callers(Some(found)));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Asks for the new name of what is under the caret.
    pub fn start_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.covered() || self.tab != Tab::Files {
            return;
        }
        let Some((id, path, editor, dirty)) = self.current_editor(cx) else { return };
        if lsp::Language::of(&path).is_none() {
            return;
        }
        if dirty {
            if let Some(Doc { body: Body::Text(t), .. }) =
                self.files.get_mut(&id).and_then(|f| f.docs.iter_mut().find(|d| d.path == path))
            {
                t.problem = Some("Save before renaming".into());
            }
            cx.notify();
            return;
        }
        let (text, at, word) = editor.read_with(cx, |e, _| {
            let offset = e.cursor();
            (e.value().to_string(), to_lsp(e.text(), offset), e.text().word_at(offset))
        });
        let name = cx.new(|cx| InputState::new(window, cx).default_value(word.clone()));
        let _events = cx.subscribe_in(&name, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                if let Some(r) = &mut this.renaming {
                    r.plan = None;
                    cx.notify();
                }
            }
            InputEvent::PressEnter { .. } => this.rename_next(window, cx),
            _ => {}
        });
        self.renaming = Some(Renaming { ticket: id.clone(), path, at, text, word, name: name.clone(), plan: None, busy: false, _events });
        self.open_sheet(Sheet::Rename(id), window, cx);
        name.update(cx, |n, cx| {
            n.focus(window, cx);
            n.select_all(window, cx);
        });
    }

    /// Shows what the rename would change, or, once shown, makes it.
    pub fn rename_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = &mut self.renaming else { return };
        if r.busy {
            return;
        }
        let to = r.name.read(cx).value().trim().to_string();
        if to.is_empty() {
            return;
        }
        match &r.plan {
            Some((planned, Ok(plan))) if *planned == to => {
                let plan = plan.clone();
                r.busy = true;
                let (lsp, id) = (self.lsp.clone(), r.ticket.clone());
                cx.spawn_in(window, async move |this, cx| {
                    let ticket = id.clone();
                    let done = cx
                        .background_executor()
                        .spawn(async move { lsp.apply(&ticket, &plan).map_err(|e| e.to_string()) })
                        .await;
                    this.update_in(cx, |this, window, cx| this.renamed(&id, to, done, window, cx)).ok();
                })
                .detach();
            }
            _ => {
                r.busy = true;
                let Some(root) = self.files.get(&r.ticket).map(|f| f.root.clone()) else { return };
                let (lsp, ticket, path, text, at) = (self.lsp.clone(), r.ticket.clone(), r.path.clone(), r.text.clone(), r.at);
                let name = to.clone();
                cx.spawn_in(window, async move |this, cx| {
                    let plan = cx
                        .background_executor()
                        .spawn(async move {
                            let file = File { ticket: &ticket, root: &root, path: &path, text: &text };
                            lsp.rename(&file, at, &name).map_err(|e| e.to_string())
                        })
                        .await;
                    this.update(cx, |this, cx| {
                        let unsaved = this.renaming.as_ref().and_then(|r| {
                            let f = this.files.get(&r.ticket)?;
                            let plan = plan.as_ref().ok()?;
                            plan.files
                                .iter()
                                .find(|p| f.docs.iter().any(|d| d.path == p.path && matches!(&d.body, Body::Text(t) if t.dirty)))
                                .map(|p| p.path.clone())
                        });
                        let Some(r) = &mut this.renaming else { return };
                        r.busy = false;
                        r.plan = Some(match unsaved {
                            Some(path) => (to, Err(format!("Unsaved: {path}"))),
                            None => (to, plan),
                        });
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
        cx.notify();
    }

    /// A rename was written, or could not be.
    fn renamed(&mut self, id: &TicketId, to: String, done: Result<Vec<String>, String>, window: &mut Window, cx: &mut Context<Self>) {
        match done {
            Ok(written) => {
                if let Some(f) = self.files.get_mut(id) {
                    f.listed = None;
                    for doc in &mut f.docs {
                        if let Body::Text(t) = &mut doc.body
                            && written.contains(&doc.path)
                        {
                            t.seen = None;
                        }
                    }
                }
                // Like a save: lines proven before no longer are.
                self.send(Command::Saved(id.clone()));
                self.renaming = None;
                if self.sheet == Some(Sheet::Rename(id.clone())) {
                    self.close_sheet(window, cx);
                }
                self.refresh_files(window, cx);
            }
            Err(why) => {
                if let Some(r) = &mut self.renaming {
                    r.busy = false;
                    r.plan = Some((to, Err(why)));
                }
            }
        }
        cx.notify();
    }

    pub fn rename_sheet(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let r = self.renaming.as_ref()?;
        let title = format!("Rename “{}”", exact(&r.word));
        let to = r.name.read(cx).value().trim().to_string();
        let shown = r.plan.as_ref().filter(|(planned, _)| *planned == to).map(|p| &p.1);
        let summary = match shown {
            Some(Ok(plan)) => {
                let n = plan.changes();
                let files = plan.files.len();
                Some(format!(
                    "{n} {} in {files} {}",
                    if n == 1 { "change" } else { "changes" },
                    if files == 1 { "file" } else { "files" }
                ))
            }
            Some(Err(why)) => Some(why.clone()),
            None => None,
        };
        let failed = matches!(shown, Some(Err(_)));
        let planned = matches!(shown, Some(Ok(_)));
        let paths: Vec<String> = match shown {
            Some(Ok(plan)) => plan.files.iter().map(|f| format!("{}  {}", f.path, f.edits.len())).collect(),
            _ => vec![],
        };
        Some(
            v_flex()
                .p(px(18.))
                .gap(px(10.))
                .child(
                    div()
                        .id("rename-title")
                        .role(Role::Heading)
                        .test_support()
                        .aria_label(title.clone())
                        .text_size(px(15.5))
                        .font_weight(FontWeight(650.))
                        .child(title),
                )
                .child(Input::new(&r.name).id("rename-name").aria_label("New name"))
                .children(summary.map(|s| {
                    div()
                        .id("rename-plan")
                        .role(Role::Status)
                        .test_support()
                        .aria_label(s.clone())
                        .text_color(c(if failed { RED } else { SOFT }))
                        .child(exact(&s))
                }))
                .children(paths.into_iter().map(|p| {
                    div().font_family(mono(cx)).text_size(px(12.5)).text_color(c(SOFT)).child(exact(&p))
                }))
                .child(
                    h_flex()
                        .pt(px(6.))
                        .gap(px(8.))
                        .justify_end()
                        .child(
                            btn("rename-cancel", "Cancel", Tone::Plain, cx)
                                .tooltip_with_action("Cancel", &Back, Some(KEYS))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.renaming = None;
                                    this.close_sheet(window, cx)
                                })),
                        )
                        .child(
                            btn("rename-go", if planned { "Rename" } else { "Preview" }, Tone::Primary, cx)
                                .disabled(r.busy || to.is_empty())
                                .on_click(cx.listener(|this, _, window, cx| this.rename_next(window, cx))),
                        ),
                )
                .into_any_element(),
        )
    }

    /// The count of errors, or why there is no server, beside the open files.
    pub fn problem_marks(&self, id: &TicketId, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.files.get(id)?;
        let Doc { body: Body::Text(t), .. } = f.docs.get(f.current?)? else { return None };
        if let Some(why) = &t.server {
            return Some(
                div()
                    .id("server-problem")
                    .role(Role::Status)
                    .test_support()
                    .aria_label(why.clone())
                    .flex_none()
                    .px(px(8.))
                    .text_size(px(12.5))
                    .text_color(c(DIM))
                    .child(exact(why))
                    .into_any_element(),
            );
        }
        let label = count(&t.problems)?;
        let errors = t.problems.iter().any(|d| d.severity == Severity::Error);
        let open = matches!(f.below, Some(Below::Problems));
        Some(
            gpui_kit::base::Button::new("problems")
                .accessibility_label(label.clone())
                .aria_expanded(open)
                .flex_none()
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(24.))
                .px(px(9.))
                .rounded(px(6.))
                .text_size(px(12.5))
                .line_height(px(18.))
                .text_color(c(if errors { RED } else { YELLOW }))
                .hover(|s| s.bg(c(0xffffff12)))
                .when(open, |b| b.bg(c(0xffffff1a)))
                .child(div().size(px(7.)).rounded_full().bg(c(if errors { RED } else { YELLOW })))
                .child(label)
                .on_click(cx.listener(|this, _, _, cx| this.toggle_problems(cx)))
                .into_any_element(),
        )
    }

    /// The list under the editor: errors, or callers.
    pub fn below_panel(&self, id: &TicketId, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.files.get(id)?;
        let below = f.below.as_ref()?;
        let current = f.docs.get(f.current?)?;
        let row = |key: String, label: String, first: String, second: String, place: String, at: (String, lsp::Position), cx: &mut Context<Self>| {
            let (path, pos) = at;
            gpui_kit::base::Button::new(SharedString::from(key))
                .accessibility_label(label)
                .flex()
                .w_full()
                .items_center()
                .gap(px(10.))
                .h(px(24.))
                .px(px(10.))
                .rounded(px(6.))
                .text_size(px(13.))
                .line_height(px(18.))
                .hover(|s| s.bg(c(0xffffff0d)))
                .child(div().flex_none().text_color(c(INK)).child(exact(&first)))
                .child(div().flex_1().min_w_0().truncate().font_family(mono(cx)).text_size(px(12.5)).text_color(c(SOFT)).child(exact(&second)))
                .child(div().flex_none().text_color(c(DIM)).child(exact(&place)))
                .on_click(cx.listener(move |this, _, window, cx| this.open_at(path.clone(), Some(pos), window, cx)))
                .into_any_element()
        };
        let (title, rows): (String, Vec<AnyElement>) = match below {
            Below::Problems => {
                let Body::Text(t) = &current.body else { return None };
                let rows = t
                    .problems
                    .iter()
                    .enumerate()
                    .map(|(n, d)| {
                        let line = d.range.start.line + 1;
                        let kind = match d.severity {
                            Severity::Error => "Error",
                            Severity::Warning => "Warning",
                            Severity::Info => "Info",
                            Severity::Hint => "Hint",
                        };
                        let message = d.message.lines().next().unwrap_or("").to_string();
                        row(
                            format!("problem-{n}"),
                            format!("{kind}, line {line}: {message}"),
                            format!("{line}"),
                            message,
                            kind.to_string(),
                            (current.path.clone(), d.range.start),
                            cx,
                        )
                    })
                    .collect();
                (count(&t.problems).unwrap_or_default(), rows)
            }
            Below::Callers(None) => ("Callers".into(), vec![]),
            Below::Callers(Some(Err(why))) => (why.clone(), vec![]),
            Below::Callers(Some(Ok(found))) => {
                let n = found.items.len();
                let title = match (n, found.references) {
                    (0, _) => format!("No callers of {}", found.of),
                    (n, false) => format!("{n} {} of {}", if n == 1 { "caller" } else { "callers" }, found.of),
                    // Without a call hierarchy these are uses, and there may be callers it missed.
                    (n, true) => format!("{n} {} of {}, incomplete", if n == 1 { "use" } else { "uses" }, found.of),
                };
                let rows = found
                    .items
                    .iter()
                    .enumerate()
                    .map(|(i, caller)| {
                        let line = caller.at.range.start.line + 1;
                        let place = format!("{}:{line}", caller.at.path);
                        let name = if caller.name.is_empty() { place.clone() } else { caller.name.clone() };
                        let label = if caller.name.is_empty() {
                            format!("{place}: {}", caller.text)
                        } else {
                            format!("{name}, {place}: {}", caller.text)
                        };
                        row(format!("caller-{i}"), label, name, caller.text.clone(), place, (caller.at.path.clone(), caller.at.range.start), cx)
                    })
                    .collect();
                (title, rows)
            }
        };
        Some(
            v_flex()
                .id("below")
                .role(Role::Group)
                .test_support()
                .aria_label(title.clone())
                .flex_none()
                .max_h(px(200.))
                .bg(c(PANEL))
                .border_t_1()
                .border_color(c(0x00000077))
                .child(
                    h_flex()
                        .flex_none()
                        .px(px(12.))
                        .py(px(6.))
                        .gap(px(8.))
                        .child(
                            div()
                                .id("below-title")
                                .role(Role::Heading)
                                .test_support()
                                .aria_label(title.clone())
                                .flex_1()
                                .text_size(px(12.5))
                                .font_weight(WEIGHT_MEDIUM)
                                .text_color(c(SOFT))
                                .child(exact(&title)),
                        )
                        .child(
                            super::parts::icon_btn("below-close", super::icons::CROSS, "Close", cx)
                                .w(px(22.))
                                .h(px(22.))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(f) = this.open.as_ref().and_then(|id| this.files.get_mut(id)) {
                                        f.below = None;
                                        cx.notify();
                                    }
                                })),
                        ),
                )
                .child(div().id("below-rows").flex_1().min_h_0().overflow_y_scroll().px(px(4.)).pb(px(6.)).children(rows))
                .into_any_element(),
        )
    }
}
