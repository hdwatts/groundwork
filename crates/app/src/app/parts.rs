//! Small pieces shared by the screens.

use super::code;
use super::icons::{self, icon, weighted};
use super::look::*;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{base::SelectableText, *};
use groundwork_core::model::*;
use std::collections::HashSet;
use std::f32::consts::{PI, TAU};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Plain,
    Primary,
    Bad,
}

/// A push button in the look of the mockup.
pub fn btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    tone: Tone,
    cx: &App,
) -> Button {
    blank_btn(id, tone, cx).label(label).px(px(14.))
}

pub fn blank_btn(id: impl Into<ElementId>, tone: Tone, cx: &App) -> Button {
    let (top, bottom, hover, press, ink) = match tone {
        Tone::Plain => (0x4a4e57ff, 0x3e424aff, 0x535862ff, 0x363940ff, INK),
        Tone::Primary => (0x5b9dffff, 0x3b7fefff, 0x62a2ffff, 0x3273deff, 0xffffffff),
        Tone::Bad => (0x4a4e57ff, 0x3e424aff, 0x535862ff, 0x363940ff, 0xff938aff),
    };
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(c(bottom))
                .foreground(c(ink))
                .hover(c(hover))
                .hover_foreground(c(ink))
                .active(c(press)),
        )
        .h(px(32.))
        .text_color(c(ink))
        .font_weight(WEIGHT_MEDIUM)
        .bg(down(top, bottom))
        .shadow(vec![top_light(0xffffff38), drop_shadow(1., 2., 0x00000066)])
}

pub fn icon_btn(
    id: impl Into<ElementId>,
    path: &'static str,
    name: impl Into<SharedString>,
    cx: &App,
) -> Button {
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(c(0xffffff00))
                .foreground(c(0xc4c8d1ff))
                .hover(c(0xffffff14))
                .hover_foreground(c(0xffffffff))
                .active(c(0xffffff24)),
        )
        .accessibility_label(name)
        .child(icon(path, 18.))
        .w(px(36.))
        .h(px(28.))
        .px_0()
}

/// Dims a button that cannot be used now.
pub fn usable(button: Button, yes: bool) -> Button {
    button.disabled(!yes).when(!yes, |b| b.opacity(0.45))
}

/// Text the person approves, with nothing hidden: line breaks stay, and characters
/// that are invisible or reorder the text are spelled out.
pub fn exact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        // Unicode's Default_Ignorable_Code_Point, and every space that is not the plain one.
        let sly = matches!(ch, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
            | '\u{180b}'..='\u{180f}' | '\u{2060}'..='\u{206f}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fff8}'
            | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
            || (ch != ' ' && ch.is_whitespace());
        if ch == '\n' {
            out.push(ch);
        } else if ch == '\t' {
            // Drawn as wide as an editor would.
            out.push_str("    ");
        } else if ch.is_control() || sly {
            out.extend(ch.escape_unicode());
        } else {
            out.push(ch);
        }
    }
    out
}

// ---- progress ----

/// One arc per line of Done when, proven ones first.
#[derive(IntoElement)]
struct Ring {
    colours: Vec<u32>,
    turn: f32,
}

impl RenderOnce for Ring {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let n = self.colours.len();
                let (r, width) = (9., 4.);
                let gap = if n > 1 { 3.2 / r } else { 0. };
                let sweep = TAU / n as f32 - gap;
                let centre = bounds.center();
                let at = |a: f32| centre + point(px(r * a.cos()), px(r * a.sin()));
                for (i, colour) in self.colours.iter().enumerate() {
                    let from = self.turn * TAU - PI / 2. + i as f32 * (sweep + gap);
                    let mut path = PathBuilder::stroke(px(width));
                    path.move_to(at(from));
                    // Two halves, because an arc that ends where it starts draws nothing.
                    for half in [0.5, 1.] {
                        path.arc_to(
                            point(px(r), px(r)),
                            px(0.),
                            false,
                            true,
                            at(from + sweep * half),
                        );
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, c(*colour));
                    }
                }
            },
        )
        .size(px(22.))
        .flex_none()
    }
}

pub fn ring(place: &'static str, t: &Ticket, cx: &App) -> AnyElement {
    let mut colours: Vec<u32> = t
        .done_when
        .iter()
        .map(|l| match l.result {
            Outcome::Passed { .. } => GREEN,
            Outcome::Failed { .. } => RED,
            Outcome::Running => BLUE,
            Outcome::NotRun => GREY,
        })
        .collect();
    colours.sort_by_key(|x| *x != GREEN);
    if colours.is_empty() {
        colours.push(if t.state == State::Merged {
            GREEN
        } else {
            GREY
        });
    }
    turning(place, &t.id, colours, busy(t), cx)
}

/// One arc per child of a parent, merged ones first.
pub fn family_ring(place: &'static str, ws: &Workspace, parent: &Ticket, cx: &App) -> AnyElement {
    let children: Vec<&Ticket> = ws.children(parent).collect();
    let mut colours: Vec<u32> = children
        .iter()
        .map(|t| match t.state {
            State::Merged => GREEN,
            _ if asks(t) => PINK,
            _ if finished(t) => BLUE,
            _ => GREY,
        })
        .collect();
    colours.sort_by_key(|x| *x != GREEN);
    if colours.is_empty() {
        colours.push(GREEN);
    }
    turning(place, &parent.id, colours, children.iter().any(|t| busy(t)), cx)
}

fn turning(place: &'static str, id: &str, colours: Vec<u32>, busy: bool, cx: &App) -> AnyElement {
    let ring = Ring { colours, turn: 0. };
    if !busy || cx.reduce_motion() {
        return ring.into_any_element();
    }
    ring.with_animation(
        SharedString::from(format!("{place}-ring-{id}")),
        Animation::new(Duration::from_millis(1600))
            .repeat_synced()
            .with_max_fps(30.),
        |ring, turn| Ring { turn, ..ring },
    )
    .into_any_element()
}

/// The mark in front of a line of Done when.
pub fn mark(result: &Outcome) -> Div {
    let base = div()
        .size(px(20.))
        .flex_none()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center();
    match result {
        Outcome::Passed { .. } => base
            .bg(c(GREEN))
            .child(weighted(icons::CHECK, 14., 2.6).text_color(c(0x10331aff))),
        Outcome::Failed { .. } => base
            .bg(c(RED))
            .child(weighted(icons::CROSS, 13., 2.6).text_color(c(0x3c0d08ff))),
        Outcome::Running => base.border(px(3.)).border_color(c(BLUE)),
        Outcome::NotRun => base.border(px(1.6)).border_color(c(0x757a86ff)),
    }
}

pub fn result_name(result: &Outcome) -> &'static str {
    match result {
        Outcome::Passed { .. } => "proven",
        Outcome::Failed { .. } => "failed",
        Outcome::Running => "running",
        Outcome::NotRun => "not run",
    }
}

// ---- states ----

pub fn busy(t: &Ticket) -> bool {
    t.busy()
}

/// Waits for an answer or a decision. A finished ticket waits too, but gets its own group.
pub fn asks(t: &Ticket) -> bool {
    t.needs_you() && !finished(t)
}

pub fn finished(t: &Ticket) -> bool {
    t.question.is_none() && t.state == State::Ready
}

/// The groups of the sidebar, in order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Group {
    NeedsYou,
    Ready,
    Working,
    Merged,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::NeedsYou, Group::Ready, Group::Working, Group::Merged];

    pub fn name(self) -> &'static str {
        match self {
            Group::NeedsYou => "Needs you",
            Group::Ready => "Ready",
            Group::Working => "Working",
            Group::Merged => "Merged",
        }
    }
}

fn own_group(t: &Ticket) -> Option<Group> {
    if asks(t) {
        Some(Group::NeedsYou)
    } else if finished(t) {
        Some(Group::Ready)
    } else if busy(t) {
        Some(Group::Working)
    } else if t.state == State::Merged && t.question.is_none() {
        Some(Group::Merged)
    } else {
        None
    }
}

/// Where a ticket goes in the sidebar. A parent goes where its most urgent child would.
pub fn group(ws: &Workspace, t: &Ticket) -> Option<Group> {
    if !t.is_parent() {
        return own_group(t);
    }
    let most = ws.children(t).filter_map(own_group).min();
    match most {
        Some(Group::Merged) | None if t.state == State::Merged => Some(Group::Merged),
        Some(Group::Merged) | None => Some(Group::Working),
        some => some,
    }
}

/// A child whose parent is here is drawn under it.
pub fn top_level(ws: &Workspace, t: &Ticket) -> bool {
    t.parent.as_ref().is_none_or(|p| !ws.tickets.iter().any(|o| o.id == *p))
}

/// How many children of a parent wait for the person.
pub fn children_asking(ws: &Workspace, t: &Ticket) -> usize {
    ws.children(t).filter(|c| asks(c)).count()
}

// ---- transcript ----

fn dot(colour: u32) -> Div {
    div().size(px(7.)).flex_none().rounded_full().bg(c(colour))
}

fn tool_dot(id: &str, ix: usize, state: ToolState, cx: &App) -> AnyElement {
    match state {
        ToolState::Done => dot(GREEN).into_any_element(),
        ToolState::Failed => dot(RED).into_any_element(),
        ToolState::Running if cx.reduce_motion() => dot(YELLOW).into_any_element(),
        ToolState::Running => dot(YELLOW)
            .with_animation(
                SharedString::from(format!("pulse-{id}-{ix}")),
                Animation::new(Duration::from_secs(2))
                    .repeat_synced()
                    .with_max_fps(20.),
                |dot, t| dot.opacity(0.3 + 0.7 * (1. - 2. * t).abs()),
            )
            .into_any_element(),
    }
}

/// Removed and added lines, as shown under an edit.
pub fn snippet(diff: &[DiffLine], most: usize, cx: &App) -> Div {
    v_flex()
        .rounded(px(9.))
        .overflow_hidden()
        .bg(c(0xffffff0a))
        .border_1()
        .border_color(c(0xffffff12))
        .font_family(mono(cx))
        .text_size(px(12.5))
        .line_height(px(20.6))
        .children(diff.iter().take(most).enumerate().map(|(i, l)| {
            let (sign, tint) = match l.kind {
                LineKind::Added => ("+", ADDED),
                LineKind::Removed => ("−", REMOVED),
                LineKind::Same => (" ", 0),
            };
            h_flex()
                .items_start()
                .px(px(12.))
                .bg(c(tint))
                // Clipping is square here, so the tint has to follow the corners itself.
                .when(i == 0, |d| d.rounded_t(px(8.)))
                .when(i + 1 == diff.len(), |d| d.rounded_b(px(8.)))
                .child(div().w(px(16.)).flex_none().child(sign))
                .child(
                    div().flex_1().min_w_0().child(
                        code::line(&l.text),
                    ),
                )
        }))
        .when(diff.len() > most, |d| {
            d.child(
                div()
                    .px(px(28.))
                    .text_color(c(DIM))
                    .child(format!("{} more", diff.len() - most)),
            )
        })
}

/// Lines of code or tool output shown before the rest is asked for.
pub const KEEP: usize = 6;

/// The first lines of `text` and how many lines follow them, when there are more than [`KEEP`].
pub fn compacted(text: &str) -> Option<(&str, usize)> {
    let text = text.trim_end_matches('\n');
    let lines = text.split('\n').count();
    if lines <= KEEP {
        return None;
    }
    let end = text.match_indices('\n').nth(KEEP - 1).map_or(text.len(), |(at, _)| at);
    Some((&text[..end], lines - KEEP))
}

/// Shows the rest of a compacted block, or hides it again.
fn more(
    key: &SharedString,
    ix: usize,
    hidden: usize,
    line: f32,
    open: bool,
    (rest, hover): (u32, u32),
    cx: &mut Context<super::Shell>,
) -> AnyElement {
    let label = match (open, hidden) {
        (true, _) => "Show less".to_string(),
        (false, 1) => "Show 1 more line".to_string(),
        (false, n) => format!("Show {n} more lines"),
    };
    let key = key.clone();
    div()
        .id(SharedString::from(format!("more-{key}")))
        .role(Role::Button)
        .test_support()
        .aria_label(label.clone())
        .aria_expanded(open)
        .w_full()
        .mt(px(2.))
        .cursor_pointer()
        .text_color(c(rest))
        .hover(move |s| s.text_color(c(hover)))
        .child(label)
        .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
            this.toggle_code(key.clone(), ix, px(hidden as f32 * line), e.position(), cx)
        }))
        .into_any_element()
}

/// An entry in full size, for the ticket. Long code shows its first lines until
/// its key is in `open`.
pub fn entry(
    id: &str,
    ix: usize,
    e: &Entry,
    open: &HashSet<SharedString>,
    cx: &mut Context<super::Shell>,
) -> AnyElement {
    let row = |mark: AnyElement, top: f32, body: Div| {
        h_flex()
            .w_full()
            .items_start()
            .px(px(24.))
            .pb(px(9.))
            .child(div().w(px(20.)).flex_none().pt(px(top)).child(mark))
            .child(body.flex_1().min_w_0())
    };
    let words = |colour: u32, text: &str, cx: &mut Context<super::Shell>| {
        v_flex()
            .gap(px(6.))
            .max_w(px(760.))
            .text_size(px(15.))
            .line_height(px(22.))
            .text_color(c(colour))
            .children(
                code::blocks(text)
                    .into_iter()
                    .enumerate()
                    .map(|(n, block)| {
                        let key = SharedString::from(format!("t-{id}-{ix}-{n}"));
                        match block {
                            code::Block::Text(text, marks) => div()
                                .child(SelectableText::new(key, text).highlights(marks))
                                .into_any_element(),
                            code::Block::Heading(text) => div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(SelectableText::new(key, text))
                                .into_any_element(),
                            code::Block::Code(text) => {
                                let cut = compacted(&text).map(|(head, n)| (head.to_string(), n));
                                let shown = open.contains(&key);
                                let block = div()
                                    .id(SharedString::from(format!("code-{key}")))
                                    .test_support()
                                    .px(px(12.))
                                    .py(px(8.))
                                    .rounded(px(9.))
                                    .bg(c(0xffffff0a))
                                    .font_family(mono(cx))
                                    .text_size(px(12.5))
                                    .line_height(px(20.));
                                match cut {
                                    None => block.child(SelectableText::new(key, text)),
                                    Some((head, hidden)) => block
                                        .child(SelectableText::new(
                                            key.clone(),
                                            if shown { text } else { head },
                                        ))
                                        .child(more(&key, ix, hidden, 20., shown, (DIM, SOFT), cx)),
                                }
                                .into_any_element()
                            }
                        }
                    }),
            )
    };
    match e {
        Entry::You(text) => {
            row(dot(BLUE).into_any_element(), 8., words(YOU, text, cx)).into_any_element()
        }
        Entry::Claude(text) => row(
            dot(0xd9dbe1ff).into_any_element(),
            8.,
            words(0xffffffff, text, cx),
        )
        .into_any_element(),
        Entry::Note(text) => row(
            dot(GREY).into_any_element(),
            7.,
            div()
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(c(SOFT))
                .child(text.clone()),
        )
        .into_any_element(),
        Entry::Tool {
            title,
            detail,
            state,
            diff,
            ..
        } => row(
            tool_dot(id, ix, *state, cx),
            7.,
            v_flex()
                .gap(px(6.))
                .max_w(px(760.))
                .font_family(mono(cx))
                .text_size(px(13.))
                .line_height(px(21.))
                .child(
                    div()
                        .text_color(c(if *state == ToolState::Failed {
                            RED
                        } else {
                            INK
                        }))
                        .child(exact(title)),
                )
                .when(!detail.is_empty(), |d| {
                    let key = SharedString::from(format!("out-{id}-{ix}"));
                    let shown = open.contains(&key);
                    let out = div()
                        .id(SharedString::from(format!("code-{key}")))
                        .test_support()
                        .mt(px(-4.))
                        .text_size(px(12.5))
                        .line_height(px(19.))
                        .text_color(c(DIM));
                    d.child(match compacted(detail) {
                        Some((_, hidden)) if shown => out
                            .child(exact(detail))
                            .child(more(&key, ix, hidden, 19., true, (SOFT, INK), cx)),
                        // A single long line still wraps to no more than the kept lines.
                        Some((head, hidden)) => out
                            .child(div().line_clamp(KEEP).child(exact(head)))
                            .child(more(&key, ix, hidden, 19., false, (SOFT, INK), cx)),
                        None => out.line_clamp(KEEP).child(exact(detail)),
                    })
                })
                .when(!diff.is_empty(), |d| d.child(snippet(diff, 40, cx))),
        )
        .into_any_element(),
    }
}

/// The last few entries, small, bottom aligned and fading out at the top.
pub fn tail(t: &Ticket, cx: &App) -> Div {
    let skip = t.transcript.len().saturating_sub(6);
    let rows = t.transcript.iter().enumerate().skip(skip).map(|(ix, e)| {
        let row = |mark: AnyElement, body: Div| {
            h_flex()
                .flex_none()
                .w_full()
                .items_start()
                .child(div().w(px(14.)).flex_none().pt(px(7.)).child(mark))
                .child(body.flex_1().min_w_0())
        };
        let words = |colour: u32, text: &str| {
            // Enough for a card, however long the message is.
            let start = text.char_indices().rev().nth(400).map_or(0, |(at, _)| at);
            v_flex()
                .text_size(px(14.))
                .line_height(px(21.))
                .text_color(c(colour))
                .children(
                    text[start..]
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(|l| {
                            let (plain, marks) = code::inline(l);
                            div().child(StyledText::new(plain).with_highlights(marks))
                        }),
                )
        };
        match e {
            Entry::You(text) => row(dot(BLUE).into_any_element(), words(YOU, text)),
            Entry::Claude(text) => row(dot(0xd9dbe1ff).into_any_element(), words(0xffffffff, text)),
            Entry::Note(text) => row(
                dot(GREY).into_any_element(),
                div()
                    .text_size(px(13.))
                    .line_height(px(21.))
                    .text_color(c(SOFT))
                    .child(text.clone()),
            ),
            Entry::Tool {
                title, state, diff, ..
            } => row(
                tool_dot(&t.id, ix, *state, cx),
                v_flex()
                    .font_family(mono(cx))
                    .text_size(px(12.5))
                    .line_height(px(21.))
                    .child(
                        div()
                            .truncate()
                            .text_color(c(if *state == ToolState::Failed {
                                RED
                            } else {
                                INK
                            }))
                            .child(exact(title)),
                    )
                    .when(!diff.is_empty(), |d| {
                        d.child(snippet(diff, 4, cx).my(px(3.)))
                    }),
            ),
        }
    });
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .child(
            v_flex()
                .absolute()
                .left(px(14.))
                .right(px(14.))
                .bottom(px(10.))
                .gap(px(3.))
                .children(rows),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(34.))
                .bg(down(CARD, CARD & 0xffffff00)),
        )
}

/// The number in front of an answer.
pub fn number(n: usize) -> Div {
    div()
        .size(px(24.))
        .flex_none()
        .rounded(px(7.))
        .bg(c(0xffffff1f))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(n.to_string())
}

pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(15.))
        .font_weight(FontWeight(650.))
        .child(text.into())
}

/// A list forgets how tall its undrawn rows are when its width changes, and then
/// cannot scroll past the drawn ones. Gives it the guess back.
pub fn keep_heights(
    list: &ListState,
    width: &mut Pixels,
    guess: f32,
    window: &mut Window,
    cx: &mut Context<super::Shell>,
) {
    let now = list.viewport_bounds().size.width;
    if now == *width && now > px(0.) {
        return;
    }
    *width = now;
    // Cloned states share their items, so this changes the list itself.
    let _ = list.clone().with_uniform_item_height(px(guess));
    // The width is only known once the list was laid out.
    cx.on_next_frame(window, |_, _, cx| cx.notify());
}

/// `1.2M`, `48k`, `900`.
pub fn short(n: u64) -> String {
    match n {
        1_000_000.. => format!("{:.1}M", n as f64 / 1e6),
        1_000.. => format!("{}k", n / 1_000),
        _ => n.to_string(),
    }
}

/// `14:20` in the person's own time zone.
pub fn clock(at: Time) -> String {
    jiff::Timestamp::from_second(at as i64)
        .map(|t| {
            t.to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%H:%M")
                .to_string()
        })
        .unwrap_or_default()
}
