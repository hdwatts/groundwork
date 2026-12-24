//! What slides over the window: New, the output of a check, the question before deleting work.

use super::icons;
use super::look::*;
use super::parts::{Tone, btn, exact, heading, icon_btn, mark, result_name, usable};
use super::*;
use gpui_kit::base::{FocusTrapElement as _, SelectableText, TestSupportExt as _};
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;

impl Shell {
    pub fn open_sheet(&mut self, sheet: Sheet, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = Some(sheet);
        self.sheet_focus.focus(window, cx);
        cx.notify();
    }

    pub fn open_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.is_none() {
            self.open_sheet(Sheet::New, window, cx);
            self.request.update(cx, |r, cx| r.focus(window, cx));
        }
    }

    /// Closes the sheet. A request that was not sent is still there next time.
    pub fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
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
        };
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
                    cx.listener(|this, _, window, cx| this.close_sheet(window, cx)),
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
                well().py(px(3.)).child(
                    Textarea::new(&self.request)
                        .appearance(false)
                        .bordered(false)
                        .aria_label("What do you need?")
                        .text_size(px(16.))
                        .line_height(px(23.)),
                ),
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
        Some(
            v_flex()
                .p(px(18.))
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(15.5))
                        .line_height(px(21.))
                        .font_weight(FontWeight(650.))
                        .child(format!("Discard “{}”?", t.title)),
                )
                .children(t.place.as_ref().map(|p| {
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
                                    this.send(Command::Discard(id.clone()));
                                },
                            )),
                        ),
                )
                .into_any_element(),
        )
    }
}
