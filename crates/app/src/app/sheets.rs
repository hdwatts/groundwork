//! What slides over the window: New, the output of a check, the question before deleting work.

use super::icons;
use super::look::*;
use super::parts::{Tone, btn, exact, heading, icon_btn, mark, result_name, usable};
use super::*;
use gpui_kit::base::{FocusTrapElement as _, SelectableText, TestSupportExt as _};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;

/// The lines being edited, and what they were when the sheet opened.
pub struct Editor {
    before: Vec<Line>,
    rows: Vec<EditRow>,
}

#[cfg(test)]
impl Editor {
    pub fn last_text(&self) -> Entity<TextareaState> {
        self.rows[self.rows.len() - 1].text.clone()
    }
}

struct EditRow {
    text: Entity<TextareaState>,
    command: Entity<TextareaState>,
    look: bool,
    /// The line this was, and how it was written into the fields.
    was: Option<(Line, String, String)>,
}

fn command_of(check: &Check) -> &str {
    match check {
        Check::Command(command) => command,
        _ => "",
    }
}

impl Shell {
    pub fn open_sheet(&mut self, sheet: Sheet, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = Some(sheet);
        self.sheet_focus.focus(window, cx);
        cx.notify();
    }

    pub fn open_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.covered() {
            self.open_sheet(Sheet::New, window, cx);
            self.request.update(cx, |r, cx| r.focus(window, cx));
        }
    }

    /// Closes the sheet. A request that was not sent is still there next time.
    pub fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
        self.renaming = None;
        self.editor = None;
        self.request_at.clear();
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub fn add_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = cx.new(|cx| InputState::new(window, cx).placeholder("Done when"));
        let command = cx.new(|cx| InputState::new(window, cx).placeholder("Command"));
        let id = text.entity_id();
        // Typing in the last line makes room for another.
        self._events.push(cx.subscribe_in(
            &text,
            window,
            move |this, text, event: &InputEvent, window, cx| {
                let last = this.lines.last().is_some_and(|l| l.text.entity_id() == id);
                if matches!(event, InputEvent::Change) && last && !text.read(cx).value().is_empty()
                {
                    this.add_line(window, cx);
                    cx.notify();
                }
            },
        ));
        self.lines.push(NewLine { text, command });
    }

    pub fn create(&mut self, shape: bool, window: &mut Window, cx: &mut Context<Self>) {
        let request = self.request.read(cx).value().trim().to_string();
        if request.is_empty() {
            return self.request.update(cx, |r, cx| r.focus(window, cx));
        }
        let done_when = self
            .lines
            .iter()
            .filter_map(|l| {
                let text = l.text.read(cx).value().trim().to_string();
                let command = l.command.read(cx).value().trim().to_string();
                // A command alone is a check too, and says what it is.
                let text = if text.is_empty() {
                    command.clone()
                } else {
                    text
                };
                let check = if command.is_empty() {
                    Check::None
                } else {
                    Check::Command(command)
                };
                (!text.is_empty()).then_some(Line {
                    text,
                    check,
                    result: Outcome::NotRun,
                })
            })
            .collect();
        self.send(Command::New {
            request,
            done_when,
            shape,
        });
        self.request.update(cx, |r, cx| r.set_value("", window, cx));
        self.request_at.clear();
        self.lines.clear();
        self._events.truncate(1);
        self.add_line(window, cx);
        self.add_line(window, cx);
        self.close_sheet(window, cx);
    }

    pub fn sheet_layer(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (top, width, content) = match self.sheet.clone()? {
            Sheet::New => (84., 600., self.new_sheet(cx)),
            Sheet::Output { ticket, line } => (70., 720., self.output_sheet(&ticket, line, cx)?),
            Sheet::Discard(id) => (150., 420., self.discard_sheet(&id, cx)?),
            Sheet::Lines(id) => (70., 760., self.lines_sheet(&id, cx)?),
            Sheet::Unsaved(then) => (150., 460., self.unsaved_sheet(&then, cx)),
            Sheet::Rename(_) => (120., 480., self.rename_sheet(cx)?),
        };
        // A stray click must not throw away edits.
        let keep = matches!(self.sheet, Some(Sheet::Lines(_)));
        let sheet = v_flex()
            .id("sheet")
            .role(Role::Dialog)
            .occlude()
            .w(px(width))
            .max_w_full()
            .max_h_full()
            .rounded(px(16.))
            .overflow_hidden()
            .bg(c(0x2c2f36ff))
            .border_1()
            .border_color(c(0xffffff26))
            .shadow(vec![
                drop_shadow(26., 70., 0x000000cc),
                top_light(0xffffff1a),
            ])
            .child(content)
            .focus_trap("sheet", &self.sheet_focus);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .bg(c(0x00000077))
                .flex()
                .justify_center()
                .items_start()
                .pt(px(top))
                .pb(px(40.))
                .px(px(14.))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        if !keep {
                            this.close_sheet(window, cx)
                        }
                    }),
                )
                .child(
                    div()
                        .max_h_full()
                        .flex()
                        .flex_col()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(sheet),
                )
                .with_animation(
                    "sheet-in",
                    Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                    |d, t| d.opacity(t),
                )
                .into_any_element(),
        )
    }

    pub fn edit_lines(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(before), false) = (self.lines_shown(id), self.covered()) else {
            return;
        };
        let mut editor = Editor { before: before.clone(), rows: vec![] };
        for line in before {
            editor.rows.push(Self::edit_row(Some(line), window, cx));
        }
        editor.rows.push(Self::edit_row(None, window, cx));
        let first = editor.rows[0].text.clone();
        self.editor = Some(editor);
        self.open_sheet(Sheet::Lines(id.into()), window, cx);
        first.update(cx, |t, cx| t.focus(window, cx));
    }

    fn edit_row(line: Option<Line>, window: &mut Window, cx: &mut Context<Self>) -> EditRow {
        let mut field = |hint: &'static str, value: String| {
            // Tall enough for any command: it is always complete on screen.
            cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 200).placeholder(hint).default_value(value))
        };
        // Spelled out as in the inspector, so an edit cannot carry along what nobody saw.
        let (text, command) = line
            .as_ref()
            .map(|l| (exact(&l.text), exact(command_of(&l.check))))
            .unwrap_or_default();
        EditRow {
            text: field("Done when", text.clone()),
            command: field("Command", command.clone()),
            look: line.as_ref().is_some_and(|l| l.check == Check::Look),
            was: line.map(|l| (l, text, command)),
        }
    }

    pub fn save_lines(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Sheet::Lines(id)) = self.sheet.clone() else { return };
        let (Some(t), Some(editor)) = (self.ticket(&id), &self.editor) else { return };
        if !super::ticket::can_edit(t) {
            return;
        }
        let mut lines: Vec<Line> = editor
            .rows
            .iter()
            .filter_map(|row| {
                let text = row.text.read(cx).value().to_string();
                let command = row.command.read(cx).value().to_string();
                if let Some((line, was_text, was_command)) = &row.was
                    && *was_text == text
                    && *was_command == command
                    && (!command.is_empty() || (line.check == Check::Look) == row.look)
                {
                    return Some(line.clone());
                }
                let (text, command) = (text.trim(), command.trim());
                let check = match command {
                    "" if row.look => Check::Look,
                    "" => Check::None,
                    _ => Check::Command(command.into()),
                };
                let text = if text.is_empty() { command } else { text };
                (!text.is_empty()).then(|| Line { text: text.into(), check, result: Outcome::NotRun })
            })
            .collect();
        // Lines proposed meanwhile stay proposals: the person sees them before Build.
        if !t.approved {
            let known = |l: &Line| editor.before.iter().any(|b| b.text == l.text && b.check == l.check);
            lines.extend(t.done_when.iter().filter(|l| !known(l)).cloned());
        }
        self.send(Command::SetLines(id, lines));
        self.close_sheet(window, cx);
    }

    fn lines_sheet(&self, id: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let editable = super::ticket::can_edit(self.ticket(id)?);
        let editor = self.editor.as_ref()?;
        let well = || div().rounded(px(10.)).bg(c(0x0000004d)).border_1().border_color(c(0xffffff1a));
        let rows = editor.rows.iter().enumerate().map(|(i, row)| {
            let look = row.look;
            h_flex()
                .flex_none()
                .items_start()
                .gap(px(8.))
                .child(
                    well().flex_1().min_w_0().child(
                        Textarea::new(&row.text)
                            .appearance(false)
                            .bordered(false)
                            .aria_label(format!("Done when, line {}", i + 1)),
                    ),
                )
                .child(
                    well().flex_1().min_w_0().child(
                        Textarea::new(&row.command)
                            .appearance(false)
                            .bordered(false)
                            .font_family(mono(cx))
                            .text_size(px(12.5))
                            .aria_label(format!("Command, line {}", i + 1)),
                    ),
                )
                .child(
                    icon_btn(("look", i), icons::EYE, format!("Look, line {}", i + 1), cx)
                        .toggled(look)
                        .tooltip("Look")
                        .h(px(34.))
                        .when(look, |b| b.bg(c(0x5e9eff55)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(row) = this.editor.as_mut().and_then(|e| e.rows.get_mut(i)) {
                                row.look = !row.look;
                            }
                            cx.notify();
                        })),
                )
                .child(
                    icon_btn(("remove-line", i), icons::CROSS, format!("Remove line {}", i + 1), cx)
                        .tooltip("Remove")
                        .h(px(34.))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(e) = this.editor.as_mut().filter(|e| i < e.rows.len()) {
                                e.rows.remove(i);
                            }
                            cx.notify();
                        })),
                )
        });
        Some(
            v_flex()
                .min_h_0()
                .child(div().flex_none().px(px(18.)).pt(px(16.)).pb(px(10.)).child(heading("Done when")))
                .child(
                    v_flex()
                        .id("edit-rows")
                        .min_h_0()
                        .max_h(px(520.))
                        .overflow_y_scroll()
                        .px(px(18.))
                        .gap(px(8.))
                        .children(rows),
                )
                .child(
                    h_flex()
                        .flex_none()
                        .p(px(18.))
                        .gap(px(8.))
                        .child(btn("add-line", "Add line", Tone::Plain, cx).on_click(cx.listener(|this, _, window, cx| {
                            let row = Self::edit_row(None, window, cx);
                            row.text.update(cx, |t, cx| t.focus(window, cx));
                            if let Some(e) = &mut this.editor {
                                e.rows.push(row);
                            }
                            cx.notify();
                        })))
                        .child(div().flex_1())
                        .child(
                            btn("cancel-lines", "Cancel", Tone::Plain, cx)
                                .tooltip_with_action("Cancel", &Back, Some(KEYS))
                                .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
                        )
                        .child(
                            usable(btn("save-lines", "Save", Tone::Primary, cx), editable)
                                .tooltip_with_action("Save", &Submit, Some(KEYS))
                                .on_click(cx.listener(|this, _, window, cx| this.save_lines(window, cx))),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Asks before this repo's own commands run. Lies over everything, and only its buttons answer.
    pub fn trust_layer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let commands = self.ws.trust.clone()?;
        if self.trust.as_ref().is_none_or(|(shown, _)| *shown != commands) {
            self.trust = Some((commands.clone(), cx.background_executor().now()));
            self.trust_scroll.set_offset(Point::default());
            redraw_after(SETTLE, cx);
        }
        let read = self.trust.as_ref().is_some_and(|(_, at)| settled(*at, SETTLE, cx));
        let sheet = v_flex()
            .id("trust-sheet")
            .role(Role::AlertDialog)
            .aria_label(format!("Trust {}?", self.ws.repo_name))
            .occlude()
            .w(px(620.))
            .max_w_full()
            .rounded(px(16.))
            .bg(c(0x2c2f36ff))
            .border_1()
            .border_color(c(0xffffff26))
            .shadow(vec![drop_shadow(26., 70., 0x000000cc), top_light(0xffffff1a)])
            .p(px(18.))
            .gap(px(12.))
            .child(heading(format!("Trust {}?", exact(&self.ws.repo_name))))
            .child(
                div()
                    .id("trust-commands")
                    .role(Role::Group)
                    .test_support()
                    .aria_label("Commands")
                    .max_h(px(420.))
                    .overflow_y_scroll()
                    .track_scroll(&self.trust_scroll)
                    .rounded(px(10.))
                    .bg(c(0x0000004d))
                    .border_1()
                    .border_color(c(0xffffff1a))
                    .font_family(mono(cx))
                    .text_size(px(12.5))
                    .line_height(px(19.))
                    .children(commands.iter().enumerate().map(|(i, command)| {
                        div()
                            .px(px(12.))
                            .py(px(9.))
                            .when(i > 0, |d| d.border_t_1().border_color(c(LINE)))
                            .child(exact(command))
                    })),
            )
            .child(
                h_flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(btn("trust-quit", "Quit", Tone::Plain, cx).on_click(cx.listener(|this, _, window, cx| this.guard(After::Quit, window, cx))))
                    .child(
                        usable(btn("trust", "Trust", Tone::Primary, cx), read)
                            .on_click(cx.listener(|this, _, _, cx| this.trust_shown(cx))),
                    ),
            )
            .focus_trap("trust-sheet", &self.trust_focus);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .bg(c(0x000000a0))
                .flex()
                .justify_center()
                .items_start()
                .pt(px(110.))
                .px(px(14.))
                .child(sheet)
                .into_any_element(),
        )
    }

    /// Trusts exactly the commands drawn, once the last of them was on screen.
    fn trust_shown(&mut self, cx: &mut Context<Self>) {
        let Some((commands, at)) = &self.trust else { return };
        if !settled(*at, SETTLE, cx) || self.ws.trust.as_ref() != Some(commands) {
            return;
        }
        let (offset, most) = (self.trust_scroll.offset(), self.trust_scroll.max_offset().y);
        if -offset.y + px(1.) < most {
            let page = (self.trust_scroll.bounds().size.height - px(40.)).max(px(40.));
            self.trust_scroll.set_offset(point(offset.x, (offset.y - page).max(-most)));
            cx.notify();
            return;
        }
        self.send(Command::Trust(commands.clone()));
    }

    fn new_sheet(&self, cx: &mut Context<Self>) -> AnyElement {
        let well = || {
            div()
                .rounded(px(10.))
                .bg(c(0x0000004d))
                .border_1()
                .border_color(c(0xffffff1a))
        };
        let ready = !self.request.read(cx).value().trim().is_empty();
        let tool = |b: gpui_kit::component::button::Button| usable(b, ready);
        v_flex()
            .p(px(18.))
            .gap(px(10.))
            .child(
                well().py(px(3.)).child(self.with_at_menu(
                    at::Field::Request,
                    Textarea::new(&self.request)
                        .appearance(false)
                        .bordered(false)
                        .aria_label("What do you need?")
                        .text_size(px(16.))
                        .line_height(px(23.)),
                    cx,
                )),
            )
            .child(heading("Done when").pt(px(4.)))
            .children(self.lines.iter().enumerate().map(|(i, l)| {
                h_flex()
                    .gap(px(8.))
                    .child(mark(&Outcome::NotRun))
                    .child(
                        well().flex_1().min_w_0().child(
                            Input::new(&l.text)
                                .id(("done-when", i))
                                .appearance(false)
                                .bordered(false)
                                .aria_label(format!("Done when, line {}", i + 1)),
                        ),
                    )
                    .child(
                        well().w(px(220.)).flex_none().child(
                            Input::new(&l.command)
                                .id(("command", i))
                                .appearance(false)
                                .bordered(false)
                                .font_family(mono(cx))
                                .text_size(px(12.5))
                                .aria_label(format!("Command, line {}", i + 1)),
                        ),
                    )
            }))
            .child(
                h_flex()
                    .pt(px(6.))
                    .gap(px(8.))
                    .justify_end()
                    .child(
                        btn("cancel-new", "Cancel", Tone::Plain, cx)
                            .tooltip_with_action("Cancel", &Back, Some(KEYS))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.close_sheet(window, cx)),
                            ),
                    )
                    .child(
                        tool(btn("build-new", "Build", Tone::Plain, cx))
                            .tooltip_with_action("Build", &Submit, Some(KEYS))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.create(false, window, cx)),
                            ),
                    )
                    .child(
                        tool(btn("shape-new", "Shape it", Tone::Primary, cx)).on_click(
                            cx.listener(|this, _, window, cx| this.create(true, window, cx)),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn output_sheet(&self, ticket: &str, ix: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let line = self.ticket(ticket)?.done_when.get(ix)?;
        let (at, output) = match &line.result {
            Outcome::Passed { at, output, .. } | Outcome::Failed { at, output, .. } => {
                (*at, output)
            }
            _ => return None,
        };
        let command = match &line.check {
            Check::Command(command) => Some(exact(command)),
            _ => None,
        };
        Some(
            v_flex()
                .min_h_0()
                .child(
                    h_flex()
                        .flex_none()
                        .items_start()
                        .gap(px(11.))
                        .p(px(12.))
                        .pl(px(16.))
                        .child(mark(&line.result).mt(px(4.)))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(15.5))
                                        .line_height(px(28.))
                                        .font_weight(WEIGHT_STRONG)
                                        .child(exact(&line.text)),
                                )
                                .children(command.map(|command| {
                                    div()
                                        .font_family(mono(cx))
                                        .text_size(px(12.5))
                                        .line_height(px(18.))
                                        .text_color(c(SOFT))
                                        .child(command)
                                })),
                        )
                        .child(
                            div()
                                .line_height(px(28.))
                                .text_size(px(12.5))
                                .text_color(c(SOFT))
                                .child(parts::clock(at)),
                        )
                        .child(
                            icon_btn("close-output", icons::CROSS, "Close", cx).on_click(
                                cx.listener(|this, _, window, cx| this.close_sheet(window, cx)),
                            ),
                        ),
                )
                .child(
                    div()
                        .id("output")
                        .role(Role::Group)
                        .test_support()
                        .aria_label(format!("Output, {}", result_name(&line.result)))
                        .min_h(px(120.))
                        .max_h(px(480.))
                        .overflow_y_scroll()
                        .bg(c(0x00000040))
                        .border_t_1()
                        .border_color(c(0x00000066))
                        .px(px(16.))
                        .py(px(12.))
                        .font_family(mono(cx))
                        .text_size(px(12.5))
                        .line_height(px(20.))
                        .child(SelectableText::new("output-text", output.clone())),
                )
                .into_any_element(),
        )
    }

    fn discard_sheet(&self, id: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = self.ticket(id)?;
        let id = t.id.clone();
        let children: Vec<&Ticket> = self.ws.children(t).collect();
        let title = match children.len() {
            0 => format!("Discard “{}”?", t.title),
            1 => format!("Discard “{}” and its ticket?", t.title),
            n => format!("Discard “{}” and its {n} tickets?", t.title),
        };
        let places: Vec<&Place> = t.place.iter().chain(children.iter().filter_map(|c| c.place.as_ref())).collect();
        Some(
            v_flex()
                .p(px(18.))
                .gap(px(4.))
                .child(
                    div()
                        .id("discard-title")
                        .role(Role::Heading)
                        .test_support()
                        .aria_label(title.clone())
                        .text_size(px(15.5))
                        .line_height(px(21.))
                        .font_weight(FontWeight(650.))
                        .child(title),
                )
                .children(places.into_iter().map(|p| {
                    div()
                        .font_family(mono(cx))
                        .text_size(px(12.5))
                        .text_color(c(SOFT))
                        .child(format!("Deletes {}", exact(&p.branch)))
                }))
                .child(
                    h_flex()
                        .pt(px(14.))
                        .gap(px(8.))
                        .justify_end()
                        .child(
                            btn("keep", "Cancel", Tone::Plain, cx)
                                .tooltip_with_action("Cancel", &Back, Some(KEYS))
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.close_sheet(window, cx)),
                                ),
                        )
                        .child(
                            btn("discard-now", "Discard", Tone::Bad, cx).on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.close_sheet(window, cx);
                                    this.guard(After::Discard(id.clone()), window, cx);
                                },
                            )),
                        ),
                )
                .into_any_element(),
        )
    }

    fn unsaved_sheet(&self, then: &After, cx: &mut Context<Self>) -> AnyElement {
        let files = self.unsaved(then);
        let tickets: std::collections::HashSet<_> = files.iter().map(|(id, _)| id).collect();
        let several = tickets.len() > 1;
        let names: Vec<String> = files.iter().map(|(_, path)| exact(path)).collect();
        let rows = files.iter().map(|(id, path)| {
            let (dir, name) = path.rsplit_once('/').map_or(("", path.as_str()), |(d, n)| (d, n));
            h_flex()
                .gap(px(8.))
                .line_height(px(21.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(exact(name)))
                .child(div().flex_1().min_w_0().truncate().text_color(c(DIM)).child(exact(dir)))
                .when(several, |d| {
                    d.children(self.ticket(id).map(|t| div().text_color(c(SOFT)).truncate().child(t.title.clone())))
                })
        });
        v_flex()
            .id("unsaved")
            .role(Role::Group)
            .test_support()
            .aria_label(names.join(", "))
            .p(px(18.))
            .gap(px(2.))
            .text_size(px(14.))
            .children(rows)
            .child(
                h_flex()
                    .pt(px(14.))
                    .gap(px(8.))
                    .justify_end()
                    .child(
                        btn("unsaved-cancel", "Cancel", Tone::Plain, cx)
                            .tooltip_with_action("Cancel", &Back, Some(KEYS))
                            .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
                    )
                    .child(div().flex_1())
                    .child(
                        btn("unsaved-drop", "Don’t Save", Tone::Bad, cx)
                            .on_click(cx.listener(|this, _, window, cx| this.dont_save(window, cx))),
                    )
                    .child(
                        btn("unsaved-save", "Save", Tone::Primary, cx)
                            .on_click(cx.listener(|this, _, window, cx| this.save_all(window, cx))),
                    ),
            )
            .into_any_element()
    }
}
