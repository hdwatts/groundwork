//! What an agent changed: files on the left, one long list of lines on the right.

use super::code;
use super::look::*;
use super::parts::{self, Tone, btn, exact, usable};
use super::ticket::merge_button;
use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::input::Input;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::{ScrollableElement as _, Scrollbar};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;

const ROW: f32 = 23.;

pub struct Changes {
    diff: Option<Result<Arc<Diff>, String>>,
    /// How far the ticket was when the diff was asked for.
    asked: Option<Progress>,
    loading: bool,
    rows: Vec<Row>,
    list: ListState,
    width: Pixels,
    /// When the diff on screen was put there.
    since: Option<Instant>,
    /// The line being commented on.
    at: Option<(String, u32)>,
    /// The file last picked in the list on the left.
    picked: Option<usize>,
}

/// Changes whenever the worktree may have.
type Progress = (usize, State, u64);

#[derive(Clone, PartialEq, Debug)]
enum Row {
    File(usize),
    Why(usize),
    /// Something no line shows, such as a rename.
    Note(usize, usize),
    /// Lines left out between two parts of a file.
    Gap(usize, usize),
    Line(usize, usize, usize),
    Comment(Comment),
    Field,
}

impl Row {
    fn file(&self) -> Option<usize> {
        match self {
            Row::File(f) | Row::Why(f) | Row::Note(f, _) | Row::Gap(f, _) | Row::Line(f, _, _) => Some(*f),
            _ => None,
        }
    }
}

/// Suspicious files first, otherwise in the order git gave them.
fn sorted(mut diff: Diff) -> Diff {
    diff.files.sort_by_key(|f| f.suspicion.is_none());
    diff
}

fn rows(diff: &Diff, comments: &[Comment], at: Option<&(String, u32)>) -> Vec<Row> {
    let mut out = Vec::new();
    for (f, file) in diff.files.iter().enumerate() {
        out.push(Row::File(f));
        if file.suspicion.is_some() {
            out.push(Row::Why(f));
        }
        let mut placed = 0;
        let here: Vec<_> = comments.iter().filter(|c| c.file == file.path).collect();
        let notes = |empty: bool| file.hunks.iter().enumerate().filter(move |(_, h)| h.lines.is_empty() == empty);
        out.extend(notes(true).map(|(h, _)| Row::Note(f, h)));
        for (part, (h, hunk)) in notes(false).enumerate() {
            if part > 0 {
                out.push(Row::Gap(f, h));
            }
            for (l, line) in hunk.lines.iter().enumerate() {
                out.push(Row::Line(f, h, l));
                let Some(n) = line.new else { continue };
                for comment in here.iter().filter(|c| c.line == n) {
                    out.push(Row::Comment((*comment).clone()));
                    placed += 1;
                }
                if at.is_some_and(|(path, line)| *path == file.path && *line == n) {
                    out.push(Row::Field);
                }
            }
        }
        // The line may be gone after another round. The comment is still going to be sent, so show it.
        if placed < here.len() {
            let lines: Vec<u32> = file
                .hunks
                .iter()
                .flat_map(|h| &h.lines)
                .filter_map(|l| l.new)
                .collect();
            out.extend(
                here.iter()
                    .filter(|c| !lines.contains(&c.line))
                    .map(|c| Row::Comment((*c).clone())),
            );
        }
    }
    for comment in comments
        .iter()
        .filter(|c| !diff.files.iter().any(|f| f.path == c.file))
    {
        out.push(Row::Comment(comment.clone()));
    }
    out
}

impl Changes {
    fn new() -> Changes {
        Changes {
            diff: None,
            asked: None,
            loading: false,
            rows: vec![],
            list: ListState::new(0, ListAlignment::Top, px(400.)).with_uniform_item_height(px(ROW)),
            width: px(0.),
            since: None,
            at: None,
            picked: None,
        }
    }

    /// Rebuilds the rows, touching only the part of the list that differs.
    fn arrange(&mut self, comments: &[Comment]) {
        let new = match &self.diff {
            Some(Ok(diff)) => rows(diff, comments, self.at.as_ref()),
            _ => vec![],
        };
        let old = &self.rows;
        let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
        let most = old.len().min(new.len()) - head;
        let tail = old
            .iter()
            .rev()
            .zip(new.iter().rev())
            .take(most)
            .take_while(|(a, b)| a == b)
            .count();
        if head + tail < old.len().max(new.len()) {
            self.list
                .splice(head..old.len() - tail, new.len() - head - tail);
        }
        self.rows = new;
    }
}

impl Shell {
    /// Fetches the diff of the open ticket if it is on screen and may have changed.
    pub fn refresh_changes(&mut self, cx: &mut Context<Self>) {
        let ws = self.ws.clone();
        let Some(t) = self
            .open
            .as_ref()
            .and_then(|id| ws.tickets.iter().find(|t| t.id == *id))
        else {
            return;
        };
        if self.tab != Tab::Changes {
            return;
        }
        let ch = self
            .changes
            .entry(t.id.clone())
            .or_insert_with(Changes::new);
        ch.arrange(&t.comments);
        let progress = (t.transcript.len(), t.state, t.tokens);
        if ch.loading || ch.asked == Some(progress) {
            return;
        }
        ch.loading = true;
        ch.asked = Some(progress);
        let (backend, id) = (self.backend.clone(), t.id.clone());
        cx.spawn(async move |this, cx| {
            let wanted = id.clone();
            let diff = cx
                .background_executor()
                .spawn(async move { backend.diff(&wanted).map(sorted) })
                .await;
            this.update(cx, |this, cx| {
                let comments = this
                    .ticket(&id)
                    .map(|t| t.comments.clone())
                    .unwrap_or_default();
                let Some(ch) = this.changes.get_mut(&id) else {
                    return;
                };
                ch.loading = false;
                let diff = diff.map(Arc::new).map_err(|e| e.to_string());
                if ch.diff.as_ref() != Some(&diff) {
                    // Same rows can hold other text now, so measure again but stay in place.
                    let top = ch.list.logical_scroll_top();
                    ch.since = Some(cx.background_executor().now());
                    redraw_after(SETTLE, cx);
                    ch.diff = Some(diff);
                    ch.arrange(&comments);
                    ch.list.reset_with_uniform_height(ch.rows.len(), px(ROW));
                    ch.list.scroll_to(top);
                    ch.picked = None;
                }
                cx.notify();
                // The agent may have moved on while git was running.
                this.refresh_changes(cx);
            })
            .ok();
        })
        .detach();
    }

    fn comment_on(&mut self, file: String, line: u32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.open.clone() else { return };
        let comments = self
            .current()
            .map(|t| t.comments.clone())
            .unwrap_or_default();
        if let Some(ch) = self.changes.get_mut(&id) {
            ch.at = Some((file, line));
            ch.arrange(&comments);
        }
        self.comment.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// Closes the comment field. What was typed stays for the next line picked.
    pub fn stop_commenting(&mut self, cx: &mut Context<Self>) -> bool {
        let comments = self
            .current()
            .map(|t| t.comments.clone())
            .unwrap_or_default();
        let Some(ch) = self.open.as_ref().and_then(|id| self.changes.get_mut(id)) else {
            return false;
        };
        if self.tab != Tab::Changes || ch.at.take().is_none() {
            return false;
        }
        ch.arrange(&comments);
        cx.notify();
        true
    }

    pub fn add_comment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.comment.read(cx).value().trim().to_string();
        let Some(id) = self.open.clone() else { return };
        let Some((file, line)) = self.changes.get(&id).and_then(|c| c.at.clone()) else {
            return;
        };
        if text.is_empty() {
            return;
        }
        self.comment
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.stop_commenting(cx);
        self.focus.focus(window, cx);
        self.send(Command::Comment(id, Comment { file, line, text }));
    }

    pub fn changes_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ws = self.ws.clone();
        let Some(t) = self
            .open
            .as_ref()
            .and_then(|id| ws.tickets.iter().find(|t| t.id == *id))
        else {
            return div().into_any_element();
        };
        if let Some(ch) = self.changes.get_mut(&t.id)
            && !ch.rows.is_empty()
        {
            parts::keep_heights(&ch.list, &mut ch.width, ROW, window, cx);
        }
        let found = self
            .changes
            .get(&t.id)
            .map(|c| (c.diff.clone(), c.list.clone()));
        let empty = |text: String| {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(c(DIM))
                .child(text)
                .into_any_element()
        };
        let body = match found {
            Some((Some(Ok(diff)), list_state)) if !diff.files.is_empty() => h_resizable("changes")
                .child(
                    resizable_panel()
                        .size(px(248.))
                        .size_range(px(180.)..px(420.))
                        .fixed()
                        .child(self.files(t, &diff, cx)),
                )
                .child(
                    resizable_panel().child(
                        div()
                            .id("diff")
                            .role(Role::Group)
                            .test_support()
                            .aria_label("Changes")
                            .relative()
                            .size_full()
                            .child(
                                list(list_state.clone(), cx.processor(Self::change_row))
                                    .size_full(),
                            )
                            .children(self.pinned_file(&diff, &list_state))
                            .child(Scrollbar::vertical(&list_state)),
                    ),
                )
                .into_any_element(),
            Some((Some(Ok(_)), _)) => empty("No changes".into()),
            Some((Some(Err(problem)), _)) => empty(problem),
            _ => empty(String::new()),
        };
        v_flex()
            .size_full()
            .child(div().flex_1().min_h_0().child(body))
            .child(self.review_bar(t, cx))
            .into_any_element()
    }

    /// The file at the top of the list, or the one just picked.
    pub fn current_file(&self) -> usize {
        let Some(ch) = self.open.as_ref().and_then(|id| self.changes.get(id)) else {
            return 0;
        };
        let top = ch.list.logical_scroll_top().item_ix;
        let seen = ch
            .rows
            .iter()
            .take(top + 1)
            .rev()
            .find_map(Row::file)
            .unwrap_or(0);
        // At the end of the list a picked file cannot reach the top.
        ch.picked.filter(|p| *p >= seen).unwrap_or(seen)
    }

    fn files(&self, t: &Ticket, diff: &Diff, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.current_file();
        let mut out: Vec<AnyElement> = Vec::new();
        for (f, file) in diff.files.iter().enumerate() {
            let careful = file.suspicion.is_some();
            if f == 0 || careful != diff.files[f - 1].suspicion.is_some() {
                out.push(
                    div()
                        .px(px(8.))
                        .pt(px(if f == 0 { 2. } else { 14. }))
                        .pb(px(4.))
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(if careful { YELLOW } else { SOFT }))
                        .child(if careful { "Look closely" } else { "Files" })
                        .into_any_element(),
                );
            }
            let (name, id) = (
                file.path
                    .rsplit('/')
                    .next()
                    .unwrap_or(&file.path)
                    .to_string(),
                t.id.clone(),
            );
            out.push(
                gpui_kit::component::button::Button::new(("file", f))
                    .custom(
                        gpui_kit::component::button::ButtonCustomVariant::new(cx)
                            .color(c(if f == current { 0x5e9eff38 } else { 0 }))
                            .foreground(c(INK))
                            .hover(c(if f == current { 0x5e9eff38 } else { 0xffffff0d }))
                            .hover_foreground(c(INK))
                            .active(c(0x5e9eff38)),
                    )
                    .accessibility_label(file.path.clone())
                    .tooltip(exact(&file.path))
                    .aria_selected(f == current)
                    .w_full()
                    .bg(c(if f == current { 0x5e9eff38 } else { 0 }))
                    .h(px(32.))
                    .px(px(8.))
                    .rounded(px(7.))
                    .child(
                        h_flex()
                            .size_full()
                            .gap(px(8.))
                            .child(div().flex_1().min_w_0().truncate().child(exact(&name)))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(c(GREEN))
                                    .child(format!("+{}", file.added)),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(c(RED))
                                    .child(format!("−{}", file.removed)),
                            ),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(ch) = this.changes.get_mut(&id)
                            && let Some(ix) = ch.rows.iter().position(|r| *r == Row::File(f))
                        {
                            ch.list.scroll_to(ListOffset {
                                item_ix: ix,
                                offset_in_item: px(0.),
                            });
                            ch.picked = Some(f);
                            cx.notify();
                        }
                    }))
                    .into_any_element(),
            );
        }
        div()
            .size_full()
            .bg(c(PANEL))
            .border_r_1()
            .border_color(c(0x00000077))
            .child(
                v_flex()
                    .id("files")
                    .size_full()
                    .p(px(10.))
                    .gap(px(1.))
                    .children(out)
                    .overflow_y_scrollbar(),
            )
    }

    /// Keeps the name of the file in view while its lines scroll.
    fn pinned_file(&self, diff: &Diff, list: &ListState) -> Option<Div> {
        let ch = self.changes.get(self.open.as_ref()?)?;
        let top = list.logical_scroll_top();
        let file = ch
            .rows
            .iter()
            .take(top.item_ix + 1)
            .rev()
            .find_map(Row::file)?;
        Some(
            file_head(&diff.files.get(file)?.path)
                .absolute()
                .top_0()
                .left_0()
                .right_0(),
        )
    }

    fn change_row(&mut self, ix: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(ch) = self.open.as_ref().and_then(|id| self.changes.get(id)) else {
            return div().into_any_element();
        };
        let (Some(Ok(diff)), Some(row)) = (ch.diff.clone(), ch.rows.get(ix).cloned()) else {
            return div().into_any_element();
        };
        let bubble = || {
            h_flex()
                .w_full()
                .max_w(px(560.))
                .gap(px(10.))
                .rounded(px(12.))
                .bg(c(0x33363eff))
                .border_1()
                .border_color(c(0xffffff26))
                .shadow(vec![drop_shadow(10., 24., 0x00000077)])
                .font_family(".SystemUIFont")
                .text_size(px(14.))
                .line_height(px(20.))
        };
        // Padding, because the list does not count the margin of a row.
        let place = |bubble: AnyElement| {
            div()
                .w_full()
                .pl(px(58.))
                .pr(px(16.))
                .py(px(6.))
                .child(bubble)
                .into_any_element()
        };
        match row {
            Row::File(f) => div()
                .when(ix > 0, |d| d.pt(px(14.)))
                .child(file_head(&diff.files[f].path))
                .into_any_element(),
            Row::Why(f) => h_flex()
                .px(px(16.))
                .py(px(8.))
                .font_family(".SystemUIFont")
                .text_size(px(14.))
                .text_color(c(YELLOW))
                .gap(px(8.))
                .child(super::icons::icon(super::icons::WARN, 16.))
                .children(diff.files[f].suspicion.as_deref().map(exact))
                .into_any_element(),
            Row::Note(f, h) => {
                let text = exact(&diff.files[f].hunks[h].header);
                div()
                    .id(SharedString::from(format!("note-{f}-{h}")))
                    .role(Role::Note)
                    .test_support()
                    .aria_label(text.clone())
                    .px(px(16.))
                    .py(px(8.))
                    .font_family(".SystemUIFont")
                    .text_size(px(14.))
                    .line_height(px(20.))
                    .font_weight(WEIGHT_MEDIUM)
                    .child(text)
                    .into_any_element()
            }
            Row::Gap(f, h) => div()
                .pl(px(72.))
                .pr(px(16.))
                .py(px(4.))
                .bg(c(0xffffff08))
                .font_family(mono(cx))
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(c(DIM))
                .child(exact(&diff.files[f].hunks[h].header))
                .into_any_element(),
            Row::Comment(comment) => place(
                bubble()
                    .id(("comment", ix))
                    .role(Role::Comment)
                    .test_support()
                    .aria_label(comment.text.clone())
                    .items_start()
                    .px(px(14.))
                    .py(px(10.))
                    .child(div().flex_1().min_w_0().child(exact(&comment.text)))
                    .into_any_element(),
            ),
            Row::Field => {
                place(
                    bubble()
                        .p(px(6.))
                        .child(
                            div().flex_1().min_w_0().child(
                                Input::new(&self.comment)
                                    .id("comment-field")
                                    .appearance(false)
                                    .bordered(false)
                                    .aria_label("Comment on this line"),
                            ),
                        )
                        .child(btn("add-comment", "Comment", Tone::Primary, cx).on_click(
                            cx.listener(|this, _, window, cx| this.add_comment(window, cx)),
                        ))
                        .into_any_element(),
                )
            }
            Row::Line(f, h, l) => {
                let file = &diff.files[f];
                let line = &file.hunks[h].lines[l];
                let (sign, tint, number) = match line.kind {
                    LineKind::Added => ("+", ADDED, line.new),
                    LineKind::Removed => ("−", REMOVED, line.old),
                    LineKind::Same => (" ", 0, line.new),
                };
                let row = h_flex()
                    .font_family(mono(cx))
                    .text_size(px(13.))
                    .line_height(px(23.))
                    .w_full()
                    .items_start()
                    .min_h(px(23.))
                    .bg(c(tint))
                    .child(
                        div()
                            .w(px(52.))
                            .flex_none()
                            .pr(px(14.))
                            .text_right()
                            .text_color(c(0x6e7380ff))
                            .children(number.map(|n| n.to_string())),
                    )
                    .child(div().w(px(20.)).flex_none().child(sign))
                    .child(
                        div().flex_1().min_w_0().pr(px(16.)).child(
                            code::line(&line.text),
                        ),
                    );
                match line.new.filter(|_| line.kind == LineKind::Added) {
                    None => row.into_any_element(),
                    Some(n) => {
                        let path = file.path.clone();
                        row.id(SharedString::from(format!("add-{f}-{n}")))
                            .role(Role::Button)
                            .test_support()
                            .aria_label(format!(
                                "Comment on {} line {n}",
                                path.rsplit('/').next().unwrap_or(&path)
                            ))
                            .hover(|s| s.bg(c(0x62c9743d)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.comment_on(path.clone(), n, window, cx)
                            }))
                            .into_any_element()
                    }
                }
            }
        }
    }

    /// The version of the diff on screen, once it was there long enough to be the one read.
    fn read_tree(&self, cx: &App) -> Option<String> {
        let ch = self.changes.get(self.open.as_ref()?)?;
        let Some(Ok(diff)) = &ch.diff else { return None };
        let read = ch.since.is_some_and(|at| settled(at, SETTLE, cx));
        (read && !diff.tree.is_empty()).then(|| diff.tree.clone())
    }

    fn review_bar(&self, t: &Ticket, cx: &mut Context<Self>) -> impl IntoElement {
        let n = t.comments.len();
        let id = t.id.clone();
        h_flex()
            .flex_none()
            .justify_end()
            .gap(px(8.))
            .px(px(14.))
            .py(px(11.))
            .bg(c(BAR))
            .border_t_1()
            .border_color(c(0x00000077))
            .shadow(vec![top_light(0xffffff0d)])
            .when(t.state != State::Merged, |d| {
                let send_back = if n > 0 {
                    format!("Send back {n}")
                } else {
                    "Send back".into()
                };
                d.child(
                    btn("discard-changes", "Discard", Tone::Bad, cx).on_click(cx.listener(
                        move |this, _, window, cx| {
                            this.open_sheet(Sheet::Discard(id.clone()), window, cx)
                        },
                    )),
                )
                .child(div().flex_1())
                .child(
                    usable(btn("send-back", send_back, Tone::Plain, cx), n > 0)
                        .on_click(sends(Command::SendBack(t.id.clone()), cx)),
                )
            })
            .when(parts::finished(t), |d| {
                d.child(
                    usable(merge_button("merge-changes", t, cx), self.read_tree(cx).is_some())
                        .on_click(cx.listener(|this, _, window, cx| {
                            if let (Some(id), Some(tree)) = (this.open.clone(), this.read_tree(cx)) {
                                this.guard(After::Merge(id, Some(tree)), window, cx);
                            }
                        })),
                )
            })
    }
}

fn file_head(path: &str) -> Div {
    let (dir, name) = path.rsplit_once('/').map_or(("", path), |(d, n)| (d, n));
    h_flex()
        .h(px(36.))
        .px(px(16.))
        .gap(px(8.))
        .bg(c(0x2a2d34ff))
        .border_b_1()
        .border_color(c(0x00000077))
        .font_family(".SystemUIFont")
        .text_size(px(13.5))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(exact(name)))
        .child(div().text_color(c(DIM)).child(exact(dir)))
}
