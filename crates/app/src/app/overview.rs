//! Every agent as a card.

use super::code;
use super::icons;
use super::look::*;
use super::parts::{
    Group, Tone, asks, btn, busy, children_asking, exact, family_ring, finished, group, icon_btn,
    mark, ring, tail, top_level,
};
use super::shell::{SIDEBAR, fold_button, message_field, need};
use super::ticket::merge_button;
use super::*;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;

const CARD_WIDTH: f32 = 310.;
const GAP: f32 = 16.;
const EDGE: f32 = 18.;

fn order(t: &Ticket) -> u8 {
    match t.state {
        _ if asks(t) => 0,
        State::Ready => 1,
        State::Merged => 3,
        _ => 2,
    }
}

/// A parent sorts with its most urgent child.
fn rank(ws: &Workspace, t: &Ticket) -> u8 {
    if !t.is_parent() {
        return order(t);
    }
    match group(ws, t) {
        Some(Group::NeedsYou) => 0,
        Some(Group::Ready) => 1,
        Some(Group::Merged) => 3,
        _ => 2,
    }
}

fn grid(columns: u16, cards: Vec<AnyElement>) -> AnyElement {
    div()
        .grid()
        .grid_cols(columns)
        .gap(px(GAP))
        .children(cards)
        .into_any_element()
}

/// The message field at the bottom of a card.
/// The well a card's message field sits in.
fn message_box(field: impl IntoElement) -> Div {
    div()
        .flex_none()
        .mx(px(10.))
        .mb(px(10.))
        .rounded(px(10.))
        .bg(c(0xffffff12))
        .border_1()
        .border_color(c(0xffffff14))
        .child(field)
}

impl Shell {
    pub fn overview(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ws = self.ws.clone();
        let mut tickets: Vec<&Ticket> = ws.tickets.iter().filter(|t| top_level(&ws, t)).collect();
        tickets.sort_by_key(|t| rank(&ws, t));
        let side = self
            .panels
            .read(cx)
            .sizes()
            .first()
            .copied()
            .unwrap_or(px(SIDEBAR));
        let room = f32::from(window.viewport_size().width - side) - 2. * EDGE + GAP;
        let columns = (room / (CARD_WIDTH + GAP)).floor().max(1.) as u16;
        // Cards on their own share a grid until a parent's group comes between them.
        let mut sections: Vec<AnyElement> = vec![];
        let mut loose: Vec<AnyElement> = vec![];
        for t in tickets {
            if t.is_parent() {
                if !loose.is_empty() {
                    sections.push(grid(columns, std::mem::take(&mut loose)));
                }
                sections.push(self.family(&ws, t, columns, window, cx));
            } else {
                loose.push(self.card(t, window, cx));
            }
        }
        if !loose.is_empty() {
            sections.push(grid(columns, loose));
        }
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("cards")
                    .test_support()
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.cards)
                    .child(
                        v_flex()
                            .gap(px(GAP))
                            .p(px(EDGE))
                            .pb(px(92.))
                            .children(sections),
                    ),
            )
            .child(Scrollbar::vertical(&self.cards))
            .children(self.next_bar(cx))
    }

    /// A parent as a header across the width, with its children's cards beneath unless folded.
    fn family(
        &mut self,
        ws: &Workspace,
        t: &Ticket,
        columns: u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = !self.folded.contains(&t.id);
        let asking = children_asking(ws, t);
        let header = h_flex()
            .id(SharedString::from(format!("family-head-{}", t.id)))
            .test_support()
            .flex_none()
            .w_full()
            .gap(px(10.))
            .pl(px(13.))
            .pr(px(8.))
            .py(px(8.))
            .rounded(px(13.))
            .bg(down(0xffffff12, 0xffffff08))
            .border_1()
            .border_color(c(0xffffff17))
            .shadow(vec![drop_shadow(6., 18., 0x00000044)])
            .child(family_ring("card", ws, t, cx))
            .child(
                gpui_kit::base::Button::new(SharedString::from(format!("open-{}", t.id)))
                    .accessibility_label(format!("Open {}", t.title))
                    .flex()
                    .justify_start()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .line_height(px(20.))
                            .text_size(px(14.5))
                            .font_weight(WEIGHT_STRONG)
                            .child(t.title.clone()),
                    )
                    .on_click(opens(&t.id, cx)),
            )
            .when(asking > 0, |d| {
                d.child(
                    div()
                        .flex_none()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(PINK))
                        .child(need(asking)),
                )
            })
            .child(
                div()
                    .id(SharedString::from(format!("progress-{}", t.id)))
                    .role(Role::Status)
                    .test_support()
                    .aria_label(t.status.clone())
                    .flex_none()
                    .text_size(px(12.5))
                    .text_color(c(SOFT))
                    .child(t.status.clone()),
            )
            .child(fold_button(
                SharedString::from(format!("card-fold-{}", t.id)),
                t,
                open,
                cx,
            ));
        let cards: Vec<AnyElement> = if open {
            ws.children(t).map(|c| self.card(c, window, cx)).collect()
        } else {
            vec![]
        };
        v_flex()
            .id(SharedString::from(format!("family-{}", t.id)))
            .role(Role::Group)
            .test_support()
            .aria_label(t.title.clone())
            .gap(px(12.))
            .child(header)
            .when(!cards.is_empty(), |d| d.child(grid(columns, cards)))
            .into_any_element()
    }

    fn card(&mut self, t: &Ticket, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pink = asks(t);
        let header = h_flex()
            .flex_none()
            .gap(px(10.))
            .px(px(13.))
            .py(px(10.))
            .rounded_t(px(13.))
            .bg(down(0xffffff12, 0xffffff08))
            .border_b_1()
            .border_color(c(0x00000066))
            .child(ring("card", t, cx))
            .child(
                gpui_kit::base::Button::new(SharedString::from(format!("open-{}", t.id)))
                    .accessibility_label(format!("Open {}", t.title))
                    .flex()
                    .justify_start()
                    .flex_1()
                    .min_w_0()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .line_height(px(20.))
                                    .text_size(px(14.5))
                                    .font_weight(WEIGHT_STRONG)
                                    .child(t.title.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .line_height(px(17.))
                                    .text_color(c(if pink { PINK } else { SOFT }))
                                    .child(t.status.clone()),
                            ),
                    )
                    .on_click(opens(&t.id, cx)),
            )
            .when(busy(t), |d| {
                d.child(
                    icon_btn(
                        SharedString::from(format!("stop-{}", t.id)),
                        icons::STOP,
                        format!("Stop {}", t.title),
                        cx,
                    )
                    .on_click(sends(Command::Stop(t.id.clone()), cx)),
                )
            });
        let body = match self.question(t, cx) {
            Some(q) => {
                let draft = self.draft(&t.id, window, cx);
                v_flex()
                    .flex_1()
                    .child(q.flex_1())
                    .child(message_box(self.with_at_menu(
                        at::Field::Draft(t.id.clone()),
                        message_field(&draft, &t.title),
                        cx,
                    )))
                    .into_any_element()
            }
            None if matches!(t.state, State::Ready | State::Merged) => self.result(t, cx),
            None => {
                let draft = self.draft(&t.id, window, cx);
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id(SharedString::from(format!("tail-{}", t.id)))
                            .flex_1()
                            .min_h_0()
                            .child(tail(t, cx))
                            .on_click(opens(&t.id, cx)),
                    )
                    .child(message_box(self.with_at_menu(at::Field::Draft(t.id.clone()), message_field(&draft, &t.title), cx)))
                    .into_any_element()
            }
        };
        v_flex()
            .id(SharedString::from(format!("card-{}", t.id)))
            .role(Role::Group)
            .test_support()
            .aria_label(t.title.clone())
            .relative()
            .min_h(px(250.))
            .rounded(px(14.))
            .bg(c(CARD))
            .border(px(if pink { 1.5 } else { 1. }))
            .border_color(c(if pink { PINK } else { 0xffffff17 }))
            .shadow(vec![if pink {
                drop_shadow(12., 34., 0xff5c9b26)
            } else {
                drop_shadow(10., 24., 0x00000055)
            }])
            .hover(move |s| {
                let s = s.top(px(-2.)).shadow(vec![if pink {
                    drop_shadow(14., 38., 0xff5c9b40)
                } else {
                    drop_shadow(18., 36., 0x00000077)
                }]);
                if pink {
                    s
                } else {
                    s.border_color(c(0xffffff2b))
                }
            })
            .child(header)
            .child(body)
            .into_any_element()
    }

    /// What came out: the last thing Claude said, the lines, Merge.
    fn result(&self, t: &Ticket, cx: &mut Context<Self>) -> AnyElement {
        let said = t.transcript.iter().rev().find_map(|e| match e {
            Entry::Claude(text) => text.lines().find(|l| !l.trim().is_empty()),
            _ => None,
        });
        let hidden = t.done_when.len().saturating_sub(4);
        v_flex()
            .flex_1()
            .child(
                v_flex()
                    .id(SharedString::from(format!("result-{}", t.id)))
                    .flex_1()
                    .px(px(14.))
                    .py(px(12.))
                    .gap(px(8.))
                    .children(said.map(|text| {
                        let (plain, marks) = code::inline(text);
                        div()
                            .line_height(px(21.))
                            .line_clamp(3)
                            .child(StyledText::new(plain).with_highlights(marks))
                    }))
                    .children(t.done_when.iter().take(4).map(|l| {
                        h_flex()
                            .gap(px(9.))
                            .child(mark(&l.result).size(px(16.)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.))
                                    .text_color(c(SOFT))
                                    .child(exact(&l.text)),
                            )
                    }))
                    .when(hidden > 0, |d| {
                        d.child(
                            div()
                                .pl(px(25.))
                                .text_size(px(12.5))
                                .text_color(c(DIM))
                                .child(format!("{hidden} more")),
                        )
                    })
                    .on_click(opens(&t.id, cx)),
            )
            .when(finished(t), |d| {
                let changes = t.id.clone();
                d.child(
                    h_flex()
                        .flex_none()
                        .justify_end()
                        .gap(px(8.))
                        .px(px(12.))
                        .pb(px(12.))
                        .child(
                            btn(
                                SharedString::from(format!("changes-{changes}")),
                                "Changes",
                                Tone::Plain,
                                cx,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.show(Some(changes.clone()), window, cx);
                                    this.show_tab(Tab::Changes, window, cx);
                                },
                            )),
                        )
                        .child(
                            merge_button(SharedString::from(format!("merge-{}", t.id)), t, cx)
                                .on_click(merges(&t.id, None, cx)),
                        ),
                )
            })
            .into_any_element()
    }

    fn next_bar(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let asking: Vec<_> = self.ws.tickets.iter().filter(|t| asks(t)).collect();
        let first = asking.first()?;
        Some(
            h_flex()
                .absolute()
                .bottom(px(20.))
                .left_0()
                .right_0()
                .justify_center()
                .child(
                    h_flex()
                        .occlude()
                        .gap(px(14.))
                        .py(px(10.))
                        .pl(px(18.))
                        .pr(px(12.))
                        .rounded(px(18.))
                        .bg(c(FLOAT))
                        .border_1()
                        .border_color(c(0xffffff2e))
                        .shadow(vec![drop_shadow(18., 44., 0x000000aa)])
                        .child(div().size(px(9.)).rounded_full().bg(c(PINK)))
                        .child(
                            div()
                                .font_weight(FontWeight(650.))
                                .child(need(asking.len())),
                        )
                        .child(
                            div()
                                .max_w(px(260.))
                                .truncate()
                                .text_color(c(SOFT))
                                .child(first.title.clone()),
                        )
                        .child(
                            btn("open-next", "Open  ⏎", Tone::Primary, cx)
                                .accessibility_label("Open next")
                                .tooltip_with_action("Next", &NextTicket, Some(KEYS))
                                .on_click(cx.listener(|this, _, window, cx| this.next(window, cx))),
                        ),
                ),
        )
    }
}
