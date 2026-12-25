//! The frame around the screens: toolbar, sidebar, status bar.

use super::icons::{self, icon};
use super::look::*;
use super::parts::{Group, Tone, asks, btn, busy, children_asking, clock, family_ring, group, icon_btn, ring, short, top_level};
use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::{ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Selectable as _, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::*;

pub const SIDEBAR: f32 = 236.;

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.viewport = window.viewport_size();
        let main = match (&self.open, self.tab) {
            (None, _) => self.overview(window, cx).into_any_element(),
            (Some(_), Tab::Agent) => self.agent(window, cx).into_any_element(),
            (Some(_), Tab::Changes) => self.changes_tab(window, cx).into_any_element(),
            (Some(_), Tab::Files) => self.files_tab(window, cx).into_any_element(),
            (Some(_), Tab::Terminal) => self.terminal_tab(window, cx).into_any_element(),
        };
        let sheet = self.sheet_layer(window, cx);
        let trust = self.trust_layer(cx);
        // Asking about unsaved files must be answerable even while trust covers the window.
        let layers: Vec<AnyElement> = if matches!(self.sheet, Some(Sheet::Unsaved(_))) {
            trust.into_iter().chain(sheet).collect()
        } else {
            sheet.into_iter().chain(trust).collect()
        };
        v_flex()
            .id("groundwork")
            .key_context(KEYS)
            .test_support()
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .font_family(".SystemUIFont")
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(c(INK))
            .on_action(cx.listener(|this, _: &NewTicket, window, cx| this.open_new(window, cx)))
            .on_action(cx.listener(|this, _: &NextTicket, window, cx| {
                if !this.covered() {
                    this.next(window, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &OpenNext, window, cx| {
                if !this.covered() && this.open.is_none() {
                    this.next(window, cx)
                }
            }))
            .on_action(
                cx.listener(|this, _: &ShowAgent, window, cx| {
                    this.show_tab(Tab::Agent, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ShowFiles, window, cx| {
                this.show_tab(Tab::Files, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowTerminal, window, cx| {
                this.show_tab(Tab::Terminal, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowChanges, window, cx| {
                this.show_tab(Tab::Changes, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SaveFile, window, cx| this.save_file(false, window, cx)))
            .on_action(cx.listener(|this, _: &FindFile, window, cx| this.find_file(window, cx)))
            .on_action(cx.listener(|this, _: &ShowCallers, window, cx| this.show_callers(window, cx)))
            .on_action(cx.listener(|this, _: &RenameSymbol, window, cx| this.start_rename(window, cx)))
            .on_action(cx.listener(Self::on_stop))
            .on_action(cx.listener(Self::on_back))
            .on_action(cx.listener(Self::on_submit))
            .on_action(cx.listener(Self::on_answer))
            .on_action(cx.listener(|this, _: &CloseWindow, window, cx| this.guard(After::CloseWindow, window, cx)))
            .on_action(cx.listener(|this, _: &Quit, window, cx| this.guard(After::Quit, window, cx)))
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .child(self.toolbar(cx))
            .child(
                div().flex_1().min_h_0().child(
                    h_resizable("panes")
                        .with_state(&self.panels)
                        .child(
                            resizable_panel()
                                .size(px(SIDEBAR))
                                .size_range(px(180.)..px(380.))
                                .fixed()
                                .child(self.sidebar(cx)),
                        )
                        .child(resizable_panel().child(div().size_full().bg(c(FLOOR)).child(main))),
                ),
            )
            .child(self.status_bar(cx))
            .children(layers)
    }
}

impl Shell {
    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.current();
        let asking = self.ws.tickets.iter().filter(|t| asks(t)).count();
        let working = self.ws.tickets.iter().filter(|t| busy(t)).count();
        let title: SharedString = t.map_or(&self.ws.repo_name, |t| &t.title).clone().into();
        TitleBar::new()
            .h(px(52.))
            .pl(px(88.))
            .pr(px(12.))
            .bg(down(0x31343aeb, 0x282b30eb))
            .child(
                h_flex()
                    .size_full()
                    .gap(px(10.))
                    .when(t.is_some(), |d| {
                        d.child(
                            icon_btn("back", icons::BACK, "Back", cx)
                                .tooltip_with_action("Back", &Back, None)
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.show(None, window, cx)),
                                ),
                        )
                    })
                    .child(
                        div()
                            .id("title")
                            .role(Role::Heading)
                            .test_support()
                            .aria_label(title.clone())
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(15.))
                            .font_weight(FontWeight(650.))
                            .child(title),
                    )
                    .when(t.is_none() && asking > 0, |d| {
                        d.child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(PINK))
                                .child(need(asking)),
                        )
                    })
                    .when(t.is_none(), |d| {
                        d.child(
                            div()
                                .text_color(c(SOFT))
                                .child(format!("{working} working")),
                        )
                    })
                    .when(t.is_some(), |d| d.child(self.tabs(cx)))
                    .child(
                        h_flex()
                            .gap(px(2.))
                            .p(px(2.))
                            .rounded(px(11.))
                            .bg(c(0xffffff0f))
                            .border_1()
                            .border_color(c(0xffffff12))
                            .child(
                                icon_btn("all", icons::GRID, "Every agent", cx)
                                    .tooltip("Every agent")
                                    .when(t.is_none(), |b| b.bg(c(0xffffff1f)))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.show(None, window, cx)
                                    })),
                            )
                            .child(
                                icon_btn("new", icons::PLUS, "New", cx)
                                    .tooltip_with_action("New", &NewTicket, Some(KEYS))
                                    .on_click(
                                        cx.listener(|this, _, window, cx| {
                                            this.open_new(window, cx)
                                        }),
                                    ),
                            ),
                    ),
            )
    }

    fn tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tab = |id: &'static str, name: &'static str, tab: Tab, action: &dyn Action| {
            let on = self.tab == tab;
            btn(id, name, Tone::Plain, cx)
                .h(px(28.))
                .rounded(px(8.))
                .toggled(on)
                .selected(false)
                .when(!on, |b| {
                    b.custom(
                        ButtonCustomVariant::new(cx)
                            .color(c(0))
                            .foreground(c(INK))
                            .hover(c(0xffffff12))
                            .hover_foreground(c(INK))
                            .active(c(0xffffff1f)),
                    )
                    .bg(c(0))
                    .shadow(vec![])
                    .text_color(c(0xc4c8d1ff))
                })
                .when(on, |b| b.bg(down(0x5a5e68ff, 0x4b4f58ff)))
                .tooltip_with_action(name, action, Some(KEYS))
                .on_click(cx.listener(move |this, _, window, cx| this.show_tab(tab, window, cx)))
        };
        h_flex()
            .p(px(2.))
            .rounded(px(10.))
            .bg(c(0x0000004d))
            .shadow(vec![
                BoxShadow::new(px(0.), px(1.), c(0x00000066))
                    .blur_radius(px(2.))
                    .inset(),
            ])
            .child(tab("tab-agent", "Agent", Tab::Agent, &ShowAgent))
            .child(tab("tab-changes", "Changes", Tab::Changes, &ShowChanges))
            .child(tab("tab-files", "Files", Tab::Files, &ShowFiles))
            .child(tab("tab-terminal", "Terminal", Tab::Terminal, &ShowTerminal))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ws = self.ws.clone();
        let rows = Group::ALL.into_iter().flat_map(|g| {
            let tickets: Vec<_> = ws
                .tickets
                .iter()
                .filter(|t| top_level(&ws, t) && group(&ws, t) == Some(g))
                .collect();
            let head = (!tickets.is_empty()).then(|| {
                div()
                    .id(SharedString::from(format!("group-{}", g.name())))
                    .role(Role::Heading)
                    .test_support()
                    .aria_label(g.name())
                    .px(px(8.))
                    .pt(px(12.))
                    .pb(px(4.))
                    .text_size(px(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(0x9aa0adff))
                    .child(g.name())
                    .into_any_element()
            });
            head.into_iter()
                .chain(tickets.into_iter().map(|t| {
                    if t.is_parent() {
                        self.sidebar_family(&ws, t, cx)
                    } else {
                        self.sidebar_row(t, cx)
                    }
                }))
                .collect::<Vec<_>>()
        });
        div()
            .size_full()
            .bg(c(SIDE))
            .border_r_1()
            .border_color(c(0x00000077))
            .child(
                v_flex()
                    .id("tickets")
                    .size_full()
                    .p(px(10.))
                    .pt(px(0.))
                    .gap(px(2.))
                    .children(rows)
                    .overflow_y_scrollbar(),
            )
    }

    /// A parent's row, with its children indented beneath unless it is folded.
    fn sidebar_family(&self, ws: &Workspace, t: &Ticket, cx: &mut Context<Self>) -> AnyElement {
        let id = t.id.clone();
        let on = self.open.as_ref() == Some(&t.id);
        let open = !self.folded.contains(&t.id);
        let asking = children_asking(ws, t);
        let status = if asking > 0 { need(asking) } else { t.status.clone() };
        let row = h_flex()
            .w_full()
            .rounded(px(9.))
            .hover(move |s| if on { s } else { s.bg(c(0xffffff0d)) })
            .when(on, |b| b.bg(c(0xffffff1f)))
            .child(
                gpui_kit::base::Button::new(SharedString::from(format!("ticket-{id}")))
                    .accessibility_label(t.title.clone())
                    .aria_description(status.clone())
                    .aria_selected(on)
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(10.))
                    .pl(px(8.))
                    .py(px(6.))
                    .child(family_ring("side", ws, t, cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .line_height(px(19.))
                                    .font_weight(WEIGHT_MEDIUM)
                                    .child(t.title.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .line_height(px(17.))
                                    .text_size(px(12.5))
                                    .text_color(c(if asking > 0 { PINK } else { SOFT }))
                                    .child(status),
                            ),
                    )
                    .on_click(cx.listener({
                        let id = id.clone();
                        move |this, _, window, cx| this.show(Some(id.clone()), window, cx)
                    })),
            )
            .child(fold_button(SharedString::from(format!("fold-{id}")), t, open, cx));
        let children: Vec<AnyElement> = if open {
            ws.children(t).map(|c| self.sidebar_row(c, cx)).collect()
        } else {
            vec![]
        };
        v_flex()
            .flex_none()
            .w_full()
            .gap(px(2.))
            .child(row)
            .when(!children.is_empty(), |d| {
                d.child(
                    v_flex()
                        .id(SharedString::from(format!("children-{id}")))
                        .role(Role::Group)
                        .test_support()
                        .aria_label(t.title.clone())
                        .ml(px(18.))
                        .pl(px(6.))
                        .gap(px(2.))
                        .border_l_1()
                        .border_color(c(0xffffff1a))
                        .children(children),
                )
            })
            .into_any_element()
    }

    fn sidebar_row(&self, t: &Ticket, cx: &mut Context<Self>) -> AnyElement {
        let id = t.id.clone();
        let on = self.open.as_ref() == Some(&t.id);
        gpui_kit::base::Button::new(SharedString::from(format!("ticket-{id}")))
            .accessibility_label(t.title.clone())
            .aria_description(t.status.clone())
            .aria_selected(on)
            .flex()
            .flex_none()
            .w_full()
            .items_center()
            .gap(px(10.))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(9.))
            .hover(move |s| if on { s } else { s.bg(c(0xffffff0d)) })
            .when(on, |b| b.bg(c(0xffffff1f)))
            .child(ring("side", t, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .line_height(px(19.))
                            .font_weight(WEIGHT_MEDIUM)
                            .child(t.title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .line_height(px(17.))
                            .text_size(px(12.5))
                            .text_color(c(if asks(t) { PINK } else { SOFT }))
                            .child(t.status.clone()),
                    ),
            )
            .on_click(
                cx.listener(move |this, _, window, cx| this.show(Some(id.clone()), window, cx)),
            )
            .into_any_element()
    }

    fn status_bar(&self, _: &mut Context<Self>) -> impl IntoElement {
        let usage = &self.ws.usage;
        let item = |id: &'static str, text: String| {
            div()
                .id(id)
                .role(Role::Status)
                .test_support()
                .aria_label(text.clone())
                .child(text)
        };
        h_flex()
            .h(px(32.))
            .flex_none()
            .px(px(14.))
            .gap(px(14.))
            .bg(c(BAR))
            .border_t_1()
            .border_color(c(0x00000077))
            .shadow(vec![top_light(0xffffff0d)])
            .text_size(px(12.5))
            .text_color(c(SOFT))
            .child(item("tokens", format!("{} tokens", short(usage.tokens))))
            .when_some(usage.limited_until, |d, until| {
                d.child(
                    item("limit", format!("Limit reached, resets {}", clock(until)))
                        .text_color(c(YELLOW)),
                )
            })
            .child(div().flex_1())
            .when_some(self.ws.problem.clone(), |d, problem| {
                d.child(
                    h_flex()
                        .gap(px(6.))
                        .text_color(c(RED))
                        .child(icon(icons::WARN, 15.))
                        .child(item("problem", problem)),
                )
            })
    }
}

/// Hides or shows the children of a parent.
pub fn fold_button(id: SharedString, t: &Ticket, open: bool, cx: &mut Context<Shell>) -> gpui_kit::component::button::Button {
    let parent = t.id.clone();
    let name = if open { "Hide tickets" } else { "Show tickets" };
    icon_btn(id, if open { icons::DOWN } else { icons::RIGHT }, format!("{name} of {}", t.title), cx)
        .aria_expanded(open)
        .w(px(28.))
        .tooltip(name)
        .on_click(cx.listener(move |this, _, _, cx| this.fold(&parent, cx)))
}

pub fn need(n: usize) -> String {
    if n == 1 {
        "1 needs you".into()
    } else {
        format!("{n} need you")
    }
}

/// The message field of a card or a ticket.
pub fn message_field(
    text: &Entity<TextareaState>,
    name: &str,
) -> gpui_kit::component::input::Textarea {
    gpui_kit::component::input::Textarea::new(text)
        .appearance(false)
        .bordered(false)
        .aria_label(format!("Message {name}"))
        .accessibility_id(format!("message-{name}"))
}
