//! One ticket: transcript, message field, Done when.

use super::icons::{self, icon};
use super::look::*;
use super::parts::{
    self, Tone, blank_btn, btn, busy, exact, heading, icon_btn, mark, number, result_name, usable,
};
use super::shell::message_field;
use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;

/// The lines of Done when as they were last drawn. Build sends these and no others:
/// pressing it is the person's approval to run their commands.
pub struct Shown {
    ticket: TicketId,
    lines: Vec<Line>,
    /// A proposed split, which Build sends instead of the lines.
    split: Vec<Part>,
    since: Instant,
    /// The lines changed while the person was looking.
    changed: bool,
}

/// Proven lines fold away beneath the rest.
pub fn proven(l: &Line) -> bool {
    matches!(l.result, Outcome::Passed { .. })
}

pub fn can_build(t: &Ticket) -> bool {
    matches!(t.state, State::Shaping | State::Stopped)
}

/// Running checks read the lines, so they stay as they are until then.
pub fn can_edit(t: &Ticket) -> bool {
    !matches!(t.state, State::Checking | State::Merged)
}

pub fn same_split(a: &[Part], b: &[Part]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.request == b.request && same_lines(&a.done_when, &b.done_when))
}

pub fn same_lines(a: &[Line], b: &[Line]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.text == b.text && a.check == b.check)
}

/// A guess for entries that were never drawn, so the scrollbar is about right.
const ROW: f32 = 34.;

impl Log {
    fn new(t: &Ticket) -> Log {
        let log = Log {
            list: ListState::new(0, ListAlignment::Top, px(600.)).with_uniform_item_height(px(ROW)),
            width: px(0.),
            entries: t.transcript.len(),
            question: asked(t),
        };
        log.list.reset_with_uniform_height(log.rows(), px(ROW));
        log.list.set_follow_mode(FollowMode::Tail);
        log
    }

    /// Tells the list what changed, so it keeps its place and its measurements.
    pub fn follow(&mut self, before: Option<&Ticket>, t: &Ticket) {
        let rows = self.rows();
        let kept = self.entries.min(t.transcript.len());
        if let Some(before) = before {
            for ix in 0..kept {
                if before.transcript.get(ix) != t.transcript.get(ix) {
                    self.list.remeasure_items(ix..ix + 1);
                }
            }
        }
        let question = asked(t);
        if self.entries == t.transcript.len() && self.question == question {
            return;
        }
        self.entries = t.transcript.len();
        self.question = question;
        self.list.splice(kept..rows, self.rows() - kept);
    }
}

impl Shell {
    pub fn agent(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ws = self.ws.clone();
        let Some(t) = self
            .open
            .as_ref()
            .and_then(|id| ws.tickets.iter().find(|t| t.id == *id))
        else {
            return div().into_any_element();
        };
        let log = self.logs.entry(t.id.clone()).or_insert_with(|| Log::new(t));
        parts::keep_heights(&log.list, &mut log.width, ROW, window, cx);
        let list_state = log.list.clone();
        h_resizable("agent")
            .child(
                resizable_panel().child(
                    v_flex()
                        .size_full()
                        .child(
                            div()
                                .id("transcript")
                                .role(Role::Log)
                                .test_support()
                                .aria_label("Transcript")
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .child(
                                    list(list_state.clone(), cx.processor(Self::log_row))
                                        .size_full()
                                        .pt(px(20.))
                                        .pb(px(10.)),
                                )
                                .child(Scrollbar::vertical(&list_state)),
                        )
                        // A parent has no agent to talk to. Its children do the work.
                        .when(!t.is_parent(), |d| d.child(self.composer(t, window, cx))),
                ),
            )
            .child(
                resizable_panel()
                    .size(px(280.))
                    .size_range(px(220.)..px(460.))
                    .fixed()
                    .child(self.inspector(t, cx)),
            )
            .into_any_element()
    }

    fn log_row(&mut self, ix: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let ws = self.ws.clone();
        let Some(t) = self
            .open
            .as_ref()
            .and_then(|id| ws.tickets.iter().find(|t| t.id == *id))
        else {
            return div().into_any_element();
        };
        match t.transcript.get(ix) {
            Some(e) => parts::entry(&t.id, ix, e, &self.expanded, cx),
            None => div()
                .px(px(24.))
                .pt(px(4.))
                .pb(px(18.))
                .children(self.question(t, cx).map(|q| {
                    q.max_w(px(620.))
                        .rounded(px(14.))
                        .bg(c(BAR))
                        .border(px(1.5))
                        .border_color(c(PINK))
                        .shadow(vec![drop_shadow(12., 30., 0x00000066)])
                }))
                .into_any_element(),
        }
    }

    /// Opens or compacts a block in transcript row `ix`. `hidden` is how much it
    /// grows or shrinks by, and `at` where its toggle was pressed.
    pub fn toggle_code(
        &mut self,
        key: SharedString,
        ix: usize,
        hidden: Pixels,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let compacting = self.expanded.remove(&key);
        if !compacting {
            self.expanded.insert(key);
        }
        if let Some(log) = self.open.as_ref().and_then(|id| self.logs.get(id)) {
            // A toggle pressed far down a long block would end up above the screen,
            // so the list follows it up instead.
            if compacting && at.y - hidden < log.list.viewport_bounds().top() {
                log.list.scroll_by(-hidden);
            }
            log.list.remeasure_items(ix..ix + 1);
        }
        cx.notify();
    }

    /// The open question with its answers. The text is always complete.
    pub fn question(&self, t: &Ticket, cx: &mut Context<Self>) -> Option<Div> {
        let q = t.question.as_ref()?;
        let text = exact(&q.text);
        let head = match q.kind {
            QuestionKind::Decision => div()
                .text_size(px(15.5))
                .line_height(px(20.))
                .font_weight(WEIGHT_STRONG)
                .child(text),
            QuestionKind::Permission => v_flex()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(15.5))
                        .font_weight(WEIGHT_STRONG)
                        .child("Permission"),
                )
                .child(
                    div()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(9.))
                        .bg(c(0x0000004d))
                        .font_family(mono(cx))
                        .text_size(px(12.5))
                        .line_height(px(19.))
                        .child(text),
                ),
        };
        let place = if self.open.is_some() {
            "answer"
        } else {
            "card-answer"
        };
        Some(v_flex().gap(px(8.)).p(px(14.)).child(head).children(
            q.options.iter().enumerate().map(|(i, o)| {
                let (id, question) = (t.id.clone(), q.id.clone());
                gpui_kit::base::Button::new(SharedString::from(format!("{place}-{id}-{}", i + 1)))
                    .accessibility_label(o.label.clone())
                    .aria_description(o.detail.clone())
                    .flex()
                    .w_full()
                    .items_center()
                    .gap(px(11.))
                    .px(px(11.))
                    .py(px(8.))
                    .rounded(px(10.))
                    .bg(c(0xffffff12))
                    .border_1()
                    .border_color(c(0xffffff14))
                    .hover(|s| s.bg(c(0x5e9eff30)).border_color(c(BLUE)))
                    .child(number(i + 1))
                    .child(v_flex().flex_1().min_w_0().child(exact(&o.label)).when(
                        !o.detail.is_empty(),
                        |d| {
                            d.child(
                                div()
                                    .text_size(px(12.5))
                                    .line_height(px(17.))
                                    .text_color(c(SOFT))
                                    .child(exact(&o.detail)),
                            )
                        },
                    ))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        // Answers the question that was drawn, not one that replaced it.
                        if this
                            .ticket(&id)
                            .and_then(|t| t.question.as_ref())
                            .is_some_and(|q| q.id == question)
                        {
                            this.answer(&id, i, window, cx);
                        }
                    }))
            }),
        ))
    }

    fn composer(
        &mut self,
        t: &Ticket,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let draft = self.draft(&t.id, window, cx);
        let id = t.id.clone();
        h_flex()
            .flex_none()
            .items_end()
            .gap(px(6.))
            .mx(px(16.))
            .mb(px(16.))
            .p(px(6.))
            .pl(px(8.))
            .rounded(px(15.))
            .bg(c(0x2a2d34ff))
            .border_1()
            .border_color(c(0xffffff1f))
            .shadow(vec![drop_shadow(6., 18., 0x00000055)])
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.with_at_menu(at::Field::Draft(t.id.clone()), message_field(&draft, &t.title), cx)),
            )
            .when(busy(t), |d| {
                d.child(
                    icon_btn("stop", icons::STOP, "Stop", cx)
                        .h(px(32.))
                        .tooltip_with_action("Stop", &Stop, Some(KEYS))
                        .on_click(sends(Command::Stop(t.id.clone()), cx)),
                )
            })
            .child(
                blank_btn("send", Tone::Primary, cx)
                    .accessibility_label("Send")
                    .px(px(7.))
                    .child(icon(icons::UP, 18.))
                    .tooltip_with_action("Send", &Submit, Some(KEYS))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.say(&id, window, cx);
                    })),
            )
    }

    /// Remembers what the inspector is about to draw.
    fn remember_lines(&mut self, t: &Ticket, cx: &mut Context<Self>) {
        let same_ticket = self.shown.as_ref().is_some_and(|s| s.ticket == t.id);
        match &mut self.shown {
            // Results may move on, what would run may not.
            Some(s) if same_ticket && same_lines(&s.lines, &t.done_when) && same_split(&s.split, &t.split) => {
                s.lines = t.done_when.clone()
            }
            _ => {
                let now = cx.background_executor().now();
                self.shown = Some(Shown {
                    ticket: t.id.clone(),
                    lines: t.done_when.clone(),
                    split: t.split.clone(),
                    since: now,
                    changed: same_ticket,
                });
                if same_ticket && can_build(t) {
                    self.inspector.set_offset(Point::default());
                    redraw_after(SETTLE, cx);
                }
            }
        }
    }

    fn lines_read(&self, cx: &App) -> bool {
        self.shown.as_ref().is_some_and(|s| settled(s.since, SETTLE, cx))
    }

    /// The lines on screen, to edit.
    pub fn lines_shown(&self, id: &str) -> Option<Vec<Line>> {
        self.shown.as_ref().filter(|s| s.ticket == id).map(|s| s.lines.clone())
    }

    /// Builds with exactly the lines on screen.
    pub fn build(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        let visible = self.tab == Tab::Agent
            && !self.covered()
            && self.open.as_ref() == Some(&shown.ticket);
        if !visible || !self.lines_read(cx) || !self.current().is_some_and(can_build) {
            return;
        }
        // Folded lines are opened first, and need another press.
        if shown.lines.iter().any(proven) && !self.proven_open.contains(&shown.ticket) {
            self.proven_open.insert(shown.ticket.clone());
            cx.notify();
            return;
        }
        // Lines below the fold are brought into view first, and need another press.
        let below = self.inspector.bounds_for_item(LINES).map_or(px(0.), |b| {
            b.bottom() + self.inspector.offset().y - self.inspector.bounds().bottom()
        });
        if below > px(1.) {
            let offset = self.inspector.offset();
            let page = (self.inspector.bounds().size.height - px(60.)).max(px(60.));
            self.inspector
                .set_offset(point(offset.x, offset.y - (below + px(60.)).min(page)));
            cx.notify();
            return;
        }
        if shown.split.is_empty() {
            self.send(Command::Build(shown.ticket.clone(), shown.lines.clone()));
        } else {
            self.send(Command::Split(shown.ticket.clone(), shown.split.clone()));
        }
    }

    fn inspector(&mut self, t: &Ticket, cx: &mut Context<Self>) -> impl IntoElement {
        self.remember_lines(t, cx);
        let ws = self.ws.clone();
        let tickets = if t.is_parent() {
            Some(self.children_list(&ws, t, cx))
        } else if !t.split.is_empty() && can_build(t) {
            Some(self.split_list(t, cx))
        } else {
            None
        };
        if let Some(tickets) = tickets {
            return div()
                .relative()
                .size_full()
                .bg(c(PANEL))
                .border_l_1()
                .border_color(c(0x00000077))
                .child(
                    v_flex()
                        .id("inspector")
                        .role(Role::Group)
                        .test_support()
                        .aria_label("Tickets")
                        .size_full()
                        .p(px(16.))
                        .overflow_y_scroll()
                        .track_scroll(&self.inspector)
                        .child(tickets.0)
                        .child(tickets.1)
                        .child(self.ticket_buttons(t, cx)),
                )
                .child(Scrollbar::vertical(&self.inspector))
                .into_any_element();
        }
        div()
            .relative()
            .size_full()
            .bg(c(PANEL))
            .border_l_1()
            .border_color(c(0x00000077))
            .child(
                v_flex()
                    .id("inspector")
                    .role(Role::Group)
                    .test_support()
                    .aria_label("Done when")
                    .size_full()
                    .p(px(16.))
                    .overflow_y_scroll()
                    .track_scroll(&self.inspector)
                    .child(
                        h_flex()
                            .flex_none()
                            .justify_between()
                            .pb(px(4.))
                            .items_center()
                            .gap(px(8.))
                            .child(heading("Done when").flex_1())
                            .when(!t.done_when.is_empty(), |d| {
                                d.child(
                                    div().text_size(px(12.5)).text_color(c(SOFT)).child(format!(
                                        "{} of {}",
                                        t.proven(),
                                        t.done_when.len()
                                    )),
                                )
                            })
                            .when(can_edit(t), |d| {
                                let id = t.id.clone();
                                d.child(
                                    btn("edit-lines", "Edit", Tone::Plain, cx)
                                        .h(px(24.))
                                        .px(px(10.))
                                        .rounded(px(7.))
                                        .on_click(cx.listener(move |this, _, window, cx| this.edit_lines(&id, window, cx))),
                                )
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_none()
                            .children(
                                t.done_when
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, l)| !proven(l))
                                    .map(|(i, l)| self.line(t, i, l, cx)),
                            )
                            .children(self.proven_lines(t, cx))
                            .when(t.done_when.is_empty() && t.state == State::Shaping, |d| {
                                d.pt(px(4.)).gap(px(8.)).children([(); 2].map(|_| {
                                    div()
                                        .h(px(38.))
                                        .rounded(px(9.))
                                        .border(px(1.5))
                                        .border_dashed()
                                        .border_color(c(0xffffff24))
                                }))
                            }),
                    )
                    .child(self.ticket_buttons(t, cx))
                    .when(!t.by_claude.is_empty(), |d| {
                        d.child(
                            v_flex()
                                .flex_none()
                                .pt(px(20.))
                                .gap(px(6.))
                                .child(heading("By Claude"))
                                .children(
                                    t.by_claude
                                        .iter()
                                        .map(|b| div().text_color(c(0xcfd2daff)).child(b.clone())),
                                ),
                        )
                    }),
            )
            .child(Scrollbar::vertical(&self.inspector))
            .into_any_element()
    }

    /// A parent's children, each opening its own ticket.
    fn children_list(&self, ws: &Workspace, t: &Ticket, cx: &mut Context<Self>) -> (Div, Div) {
        let list = v_flex().flex_none().children(ws.children(t).map(|child| {
                let pink = parts::asks(child);
                gpui_kit::base::Button::new(SharedString::from(format!("child-{}", child.id)))
                    .accessibility_label(child.title.clone())
                    .aria_description(child.status.clone())
                    .flex()
                    .w_full()
                    .items_center()
                    .gap(px(10.))
                    .py(px(8.))
                    .border_b_1()
                    .border_color(c(LINE))
                    .hover(|s| s.text_color(c(YOU)))
                    .child(parts::ring("child", child, cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().font_weight(WEIGHT_MEDIUM).line_height(px(19.)).child(child.title.clone()))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .line_height(px(17.))
                                    .text_color(c(if pink { PINK } else { SOFT }))
                                    .child(child.status.clone()),
                            ),
                    )
                    .on_click(opens(&child.id, cx))
        }));
        (tickets_heading(t.status.clone()), list)
    }

    /// The tickets an agent proposed. Every request and command is shown in full, because Build approves them.
    fn split_list(&self, t: &Ticket, cx: &mut Context<Self>) -> (Div, Div) {
        let list = v_flex().flex_none().children(t.split.iter().enumerate().map(|(i, part)| {
                v_flex()
                    .id(SharedString::from(format!("part-{i}")))
                    .role(Role::Group)
                    .test_support()
                    .aria_label(part.request.clone())
                    .py(px(10.))
                    .gap(px(6.))
                    .border_b_1()
                    .border_color(c(LINE))
                    .child(
                        h_flex()
                            .items_start()
                            .gap(px(10.))
                            .child(number(i + 1))
                            .child(div().flex_1().min_w_0().font_weight(WEIGHT_MEDIUM).line_height(px(19.)).child(exact(&part.request))),
                    )
                    .children(part.done_when.iter().map(|l| {
                        let (name, under) = line_text(l);
                        h_flex()
                            .items_start()
                            .gap(px(10.))
                            .pl(px(30.))
                            .child(mark(&Outcome::NotRun).size(px(16.)).mt(px(2.)))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().text_size(px(13.)).line_height(px(19.)).child(name))
                                    .children(under.map(|u| {
                                        let d = div().text_size(px(12.)).line_height(px(17.)).text_color(c(SOFT));
                                        if matches!(l.check, Check::Command(_)) { d.font_family(mono(cx)) } else { d }.child(u)
                                    })),
                            )
                    }))
        }));
        (tickets_heading(t.split.len().to_string()), list)
    }

    fn line(&self, t: &Ticket, i: usize, l: &Line, cx: &mut Context<Self>) -> AnyElement {
        let id = t.id.clone();
        let output = matches!(&l.result, Outcome::Passed { .. } | Outcome::Failed { .. })
            && l.check != Check::Look;
        let (name, under) = line_text(l);
        let under = under.map(|text| match &l.check {
            // Complete, because pressing Build approves it.
            Check::Command(_) => div()
                .font_family(mono(cx))
                .text_size(px(12.))
                .line_height(px(17.))
                .child(text),
            _ => div().text_size(px(12.5)).line_height(px(17.)).child(text),
        });
        let named_by_command = under.is_none();
        let row = gpui_kit::base::Button::new(SharedString::from(format!("line-{i}")))
            .accessibility_label(l.text.clone())
            .aria_description(result_name(&l.result))
            .disabled(!output)
            .flex()
            .w_full()
            .items_start()
            .gap(px(10.))
            .py(px(9.))
            .when(output, |b| {
                b.group("line")
                    .hover(|s| s.text_color(c(YOU)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_sheet(
                            Sheet::Output {
                                ticket: id.clone(),
                                line: i,
                            },
                            window,
                            cx,
                        )
                    }))
            })
            .child(mark(&l.result))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .font_weight(WEIGHT_MEDIUM)
                            .line_height(px(19.))
                            // A name that is the command reads as one.
                            .when(named_by_command, |d| d.font_family(mono(cx)).text_size(px(12.5)))
                            .child(name),
                    )
                    .when_some(under, |d, under| d.child(under.text_color(c(SOFT)))),
            )
            .when(output, |b| {
                b.child(icon(icons::EYE, 16.).mt(px(2.)).text_color(c(DIM)))
            });
        let look = l.check == Check::Look && t.state == State::Ready;
        let answer = |name: &'static str, ok: bool, cx: &mut Context<Self>| {
            btn(
                SharedString::from(format!("look-{i}-{name}")),
                name,
                Tone::Plain,
                cx,
            )
            .h(px(26.))
            .px(px(12.))
            .rounded(px(7.))
            .accessibility_label(format!("{name}, {}", l.text))
            .on_click(sends(
                Command::Looked {
                    ticket: t.id.clone(),
                    line: i,
                    ok,
                },
                cx,
            ))
        };
        v_flex()
            .border_b_1()
            .border_color(c(LINE))
            .child(row)
            .when(look, |d| {
                d.child(
                    h_flex()
                        .pl(px(30.))
                        .pb(px(10.))
                        .gap(px(6.))
                        .child(answer("Yes", true, cx))
                        .child(answer("No", false, cx)),
                )
            })
            .into_any_element()
    }

    /// Proven lines, folded under one header until opened. Each keeps its place in `done_when`.
    fn proven_lines(&self, t: &Ticket, cx: &mut Context<Self>) -> Option<AnyElement> {
        let count = t.done_when.iter().filter(|l| proven(l)).count();
        if count == 0 {
            return None;
        }
        let open = self.proven_open.contains(&t.id);
        let id = t.id.clone();
        let header = gpui_kit::base::Button::new("proven")
            .accessibility_label(format!("Proven, {count}"))
            .aria_expanded(open)
            .flex()
            .w_full()
            .items_center()
            .gap(px(10.))
            .py(px(9.))
            .border_b_1()
            .border_color(c(LINE))
            .text_color(c(SOFT))
            .hover(|s| s.text_color(c(YOU)))
            .child(icon(if open { icons::DOWN } else { icons::RIGHT }, 18.))
            .child(div().flex_1().font_weight(WEIGHT_MEDIUM).line_height(px(19.)).child("Proven"))
            .child(div().text_size(px(12.5)).child(count.to_string()))
            .on_click(cx.listener(move |this, _, _, cx| this.fold_proven(&id, cx)));
        Some(
            v_flex()
                .child(header)
                .when(open, |d| {
                    d.children(
                        t.done_when
                            .iter()
                            .enumerate()
                            .filter(|(_, l)| proven(l))
                            .map(|(i, l)| self.line(t, i, l, cx)),
                    )
                })
                .into_any_element(),
        )
    }

    fn fold_proven(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.proven_open.remove(id) {
            self.proven_open.insert(id.to_string());
        }
        cx.notify();
    }

    fn ticket_buttons(&self, t: &Ticket, cx: &mut Context<Self>) -> impl IntoElement {
        let mut all = v_flex().flex_none().pt(px(14.)).gap(px(8.));
        if t.is_parent() {
            let id = t.id.clone();
            return all.child(btn("discard", "Discard", Tone::Bad, cx).on_click(cx.listener(
                move |this, _, window, cx| this.open_sheet(Sheet::Discard(id.clone()), window, cx),
            )));
        }
        if can_build(t) {
            let resume = t.state == State::Stopped && t.approved;
            let ready = t.question.is_none() && (resume || !t.done_when.is_empty() || !t.split.is_empty());
            let wait = self.shown.as_ref().is_some_and(|s| s.changed) && !self.lines_read(cx);
            all = all.child(
                usable(
                    btn(
                        "build",
                        if resume { "Resume" } else { "Build" },
                        if ready { Tone::Primary } else { Tone::Plain },
                        cx,
                    ),
                    !wait,
                )
                .tooltip_with_action(if resume { "Resume" } else { "Build" }, &Submit, Some(KEYS))
                .on_click(cx.listener(|this, _, _, cx| this.build(cx))),
            );
        }
        if busy(t) {
            all = all.child(
                btn("stop-ticket", "Stop", Tone::Plain, cx)
                    .tooltip_with_action("Stop", &Stop, Some(KEYS))
                    .on_click(sends(Command::Stop(t.id.clone()), cx)),
            );
        }
        if parts::finished(t) {
            all = all.child(
                merge_button("merge", t, cx).on_click(merges(&t.id, None, cx)),
            );
        }
        if t.approved
            && matches!(t.state, State::Ready | State::Stopped)
            && t.done_when
                .iter()
                .any(|l| matches!(l.check, Check::Command(_)))
        {
            all = all.child(
                btn("check", "Check", Tone::Plain, cx)
                    .on_click(sends(Command::Check(t.id.clone()), cx)),
            );
        }
        if self.ws.app && t.place.is_some() {
            all = all.child(
                btn("open", "Open", Tone::Plain, cx)
                    .on_click(sends(Command::Open(t.id.clone()), cx)),
            );
        }
        if t.state != State::Merged {
            let id = t.id.clone();
            all = all.child(
                btn("discard", "Discard", Tone::Bad, cx).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.open_sheet(Sheet::Discard(id.clone()), window, cx)
                    },
                )),
            );
        }
        all
    }
}

/// What a line of Done when draws: its name, and under it what checks it, unless the
/// name is the command itself.
pub fn line_text(l: &Line) -> (String, Option<String>) {
    let under = match &l.check {
        Check::Command(command) if *command == l.text => None,
        Check::Command(command) => Some(exact(command)),
        Check::Look => Some("Look".into()),
        Check::None => Some("No check".into()),
    };
    (exact(&l.text), under)
}

fn tickets_heading(count: String) -> Div {
    h_flex()
        .flex_none()
        .pb(px(4.))
        .justify_between()
        .gap(px(8.))
        .child(heading("Tickets").flex_1())
        .child(div().text_size(px(12.5)).text_color(c(SOFT)).child(count))
}

/// Where the lines, or the tickets, are among the inspector's children.
const LINES: usize = 1;

pub fn merge_button(
    id: impl Into<ElementId>,
    t: &Ticket,
    cx: &App,
) -> gpui_kit::component::button::Button {
    btn(
        id,
        if t.all_proven() {
            "Merge"
        } else {
            "Merge anyway"
        },
        Tone::Primary,
        cx,
    )
}
