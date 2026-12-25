//! Typing `@` in a message field lists the ticket's files and folders, and picking one writes
//! its path into the message.
//!
//! The list comes from git on the background executor, kept per folder, so ignored files never
//! appear and drawing never waits for the disk.

use super::files::Tree;
use super::icons::{self, icon};
use super::look::*;
use super::parts::exact;
use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use groundwork_core::git;
use std::path::{Path, PathBuf};

/// How many entries the menu holds.
const SHOWN: usize = 50;
/// How many fit before it scrolls.
const VISIBLE: usize = 6;
const ROW: f32 = 26.;
/// Padding and border around the rows.
const PAD: f32 = 12.;
/// Between the field and the menu.
const GAP: Pixels = px(6.);
/// Kept free at the window's edge.
const MARGIN: Pixels = px(8.);
/// How long a listing is used before git is asked again.
const FRESH: Duration = Duration::from_secs(4);

actions!(groundwork, [AtUp, AtDown, AtPick, AtClose]);

pub const CONTEXT: &str = "AtMenu";

pub fn bind(cx: &mut App) {
    let menu = Some("AtMenu > Input");
    cx.bind_keys([
        KeyBinding::new("up", AtUp, menu),
        KeyBinding::new("down", AtDown, menu),
        KeyBinding::new("enter", AtPick, menu),
        KeyBinding::new("tab", AtPick, menu),
        KeyBinding::new("escape", AtClose, menu),
    ]);
}

/// The menu of one draft.
#[derive(Default)]
pub struct Menu {
    /// Where the `@` is, in bytes.
    at: usize,
    query: String,
    /// What matches, best first: the path and whether it is a folder.
    pub found: Vec<(String, bool)>,
    pub chosen: usize,
    scroll: ScrollHandle,
}

/// The files of one folder, as git last listed them.
#[derive(Default)]
pub struct Listing {
    tree: Option<Arc<Tree>>,
    listing: bool,
    listed: Option<Instant>,
}

/// The `@` being typed just before the cursor, and what follows it. An `@` inside a word,
/// as in an email address, is not one.
pub fn token(text: &str, cursor: usize) -> Option<(usize, &str)> {
    let before = text.get(..cursor)?;
    let at = before.rfind('@')?;
    let query = &before[at + 1..];
    if query.chars().any(char::is_whitespace) {
        return None;
    }
    let starts = before[..at]
        .chars()
        .next_back()
        .is_none_or(|c| c.is_whitespace() || "([{<\"'`".contains(c));
    starts.then_some((at, query))
}

/// What the menu lists for a query: a folder's contents when it names one with a `/` at the
/// end, everything at the top when it is empty, otherwise the best matches.
pub fn entries(tree: &Tree, query: &str) -> Vec<(String, bool)> {
    let nodes: Vec<usize> = match query.strip_suffix('/') {
        _ if query.is_empty() => tree.children("").map(<[usize]>::to_vec).unwrap_or_default(),
        Some(dir) if tree.children(dir).is_some() => tree.children(dir).map(<[usize]>::to_vec).unwrap_or_default(),
        _ => tree.find_any(query),
    };
    nodes
        .into_iter()
        .take(SHOWN)
        .map(|n| (tree.path(n).to_string(), tree.is_dir(n)))
        .collect()
}

/// What picking an entry writes in place of the `@` and the query.
pub fn written(path: &str, dir: bool) -> String {
    if dir { format!("@{path}/") } else { format!("@{path} ") }
}

/// A field that takes `@`: a ticket's message, or the request of a new ticket.
#[derive(Clone, PartialEq, Debug)]
pub enum Field {
    Draft(TicketId),
    Request,
}

impl Field {
    /// The name its menu and rows go by.
    fn key(&self) -> &str {
        match self {
            Field::Draft(id) => id,
            Field::Request => "request",
        }
    }
}

/// The menu of one field, and the `@` whose menu was closed with Escape, so it stays closed.
#[derive(Default)]
pub struct At {
    pub menu: Option<Menu>,
    dismissed: Option<usize>,
}

impl At {
    pub fn clear(&mut self) {
        *self = At::default();
    }
}

impl Shell {
    fn at_of(&self, f: &Field) -> Option<&At> {
        match f {
            Field::Draft(id) => self.drafts.get(id).map(|d| &d.at),
            Field::Request => Some(&self.request_at),
        }
    }

    fn at_of_mut(&mut self, f: &Field) -> Option<&mut At> {
        match f {
            Field::Draft(id) => self.drafts.get_mut(id).map(|d| &mut d.at),
            Field::Request => Some(&mut self.request_at),
        }
    }

    fn at_text(&self, f: &Field) -> Option<Entity<TextareaState>> {
        match f {
            Field::Draft(id) => self.drafts.get(id).map(|d| d.text.clone()),
            Field::Request => Some(self.request.clone()),
        }
    }

    /// The folder a field's `@` lists: the ticket's own, or the main checkout without one.
    fn at_root(&self, f: &Field) -> Option<PathBuf> {
        match f {
            Field::Draft(id) => {
                let t = self.ticket(id)?;
                Some(t.place.as_ref().map_or_else(|| self.ws.repo.clone(), |p| p.path.clone()))
            }
            Field::Request => Some(self.ws.repo.clone()),
        }
    }

    /// Whether the field's menu is on screen and takes the keys.
    pub(super) fn at_open(&self, f: &Field) -> bool {
        self.at_of(f).and_then(|a| a.menu.as_ref()).is_some_and(|m| !m.found.is_empty())
    }

    /// Opens, follows or closes the menu after the field changed.
    pub(super) fn at_changed(&mut self, f: &Field, cx: &mut Context<Self>) {
        let Some(text) = self.at_text(f) else { return };
        let (text, cursor) = {
            let t = text.read(cx);
            (t.value().to_string(), t.cursor())
        };
        let Some((at, query)) = token(&text, cursor) else {
            if let Some(a) = self.at_of_mut(f) {
                a.clear();
            }
            cx.notify();
            return;
        };
        if self.at_of(f).is_some_and(|a| a.dismissed == Some(at)) {
            return;
        }
        let Some(root) = self.at_root(f) else { return };
        self.list(&root, cx);
        let tree = self.at_lists.get(&root).and_then(|l| l.tree.clone());
        let Some(a) = self.at_of_mut(f) else { return };
        a.dismissed = None;
        let menu = a.menu.get_or_insert_with(Menu::default);
        if menu.at != at || menu.query != query || menu.found.is_empty() {
            menu.at = at;
            menu.query = query.to_string();
            menu.found = tree.map(|t| entries(&t, query)).unwrap_or_default();
            menu.chosen = 0;
            menu.scroll.scroll_to_item(0);
        }
        cx.notify();
    }

    /// Asks git for the folder's files unless a fresh list is there or on its way.
    fn list(&mut self, root: &Path, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let l = self.at_lists.entry(root.to_path_buf()).or_default();
        if l.listing || l.listed.is_some_and(|at| now.saturating_duration_since(at) < FRESH) {
            return;
        }
        l.listing = true;
        let dir = root.to_path_buf();
        let key = root.to_path_buf();
        cx.spawn(async move |this, cx| {
            let tree = cx
                .background_executor()
                .spawn(async move { git::files(&dir).ok().map(|l| Arc::new(Tree::build(l))) })
                .await;
            this.update(cx, |this, cx| {
                let now = cx.background_executor().now();
                if let Some(l) = this.at_lists.get_mut(&key) {
                    l.listing = false;
                    l.listed = Some(now);
                    if tree.is_some() {
                        l.tree = tree;
                    }
                }
                // Open menus over this folder take the new list and keep what is highlighted.
                let Some(tree) = this.at_lists.get(&key).and_then(|l| l.tree.clone()) else { return };
                let waiting: Vec<Field> = this
                    .drafts
                    .keys()
                    .map(|id| Field::Draft(id.clone()))
                    .chain([Field::Request])
                    .filter(|f| {
                        this.at_of(f).is_some_and(|a| a.menu.is_some()) && this.at_root(f).as_ref() == Some(&key)
                    })
                    .collect();
                for f in waiting {
                    let Some(m) = this.at_of_mut(&f).and_then(|a| a.menu.as_mut()) else { continue };
                    let kept = m.found.get(m.chosen).cloned();
                    m.found = entries(&tree, &m.query);
                    m.chosen = kept.and_then(|k| m.found.iter().position(|e| *e == k)).unwrap_or(0);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn at_choose(&mut self, f: &Field, by: isize, cx: &mut Context<Self>) {
        let Some(m) = self.at_of_mut(f).and_then(|a| a.menu.as_mut()) else { return };
        if m.found.is_empty() {
            return;
        }
        m.chosen = m.chosen.saturating_add_signed(by).min(m.found.len() - 1);
        m.scroll.scroll_to_item(m.chosen);
        cx.notify();
    }

    /// Writes the highlighted entry's path in place of the `@` and what was typed after it.
    pub(super) fn at_pick(&mut self, f: &Field, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = self.at_text(f) else { return };
        let Some(m) = self.at_of_mut(f).and_then(|a| a.menu.take()) else { return };
        let Some((path, dir)) = m.found.get(m.chosen) else { return };
        let insert = written(path, *dir);
        text.update(cx, |t, cx| {
            let end = t.cursor().max(m.at);
            t.set_selected_range(m.at..end, cx);
            t.replace(insert, window, cx);
        });
        // A folder goes on to what it holds.
        self.at_changed(f, cx);
    }

    /// Closes the menu and leaves what was typed. It stays closed for this `@`.
    fn at_close(&mut self, f: &Field, cx: &mut Context<Self>) {
        if let Some(a) = self.at_of_mut(f) {
            a.dismissed = a.menu.take().map(|m| m.at);
        }
        cx.notify();
    }

    /// A field with its menu, if one is open. The menu sits above the `@`.
    pub(super) fn with_at_menu(&self, f: Field, field: impl IntoElement, cx: &mut Context<Self>) -> AnyElement {
        let (Some(a), Some(text)) = (self.at_of(&f), self.at_text(&f)) else {
            return field.into_any_element();
        };
        let menu = a.menu.as_ref().filter(|m| !m.found.is_empty());
        let (up, down, pick, close) = (f.clone(), f.clone(), f.clone(), f.clone());
        let wrapper = div()
            .when(menu.is_some(), |d| d.key_context(CONTEXT))
            .on_action(cx.listener(move |this, _: &AtUp, _, cx| this.at_choose(&up, -1, cx)))
            .on_action(cx.listener(move |this, _: &AtDown, _, cx| this.at_choose(&down, 1, cx)))
            .on_action(cx.listener(move |this, _: &AtPick, window, cx| this.at_pick(&pick, window, cx)))
            .on_action(cx.listener(move |this, _: &AtClose, _, cx| this.at_close(&close, cx)))
            .child(field);
        let Some(m) = menu else { return wrapper.into_any_element() };
        // Never over the field: above it where there is room, otherwise below, and shorter
        // rather than over it when neither side has room. In line with the `@`.
        let state = text.read(cx);
        let field = state.text_bounds().unwrap_or_else(|| state.input_bounds());
        let left = state.range_to_bounds(&(m.at..m.at + 1)).map_or(field.left(), |b| b.left());
        let want = px(ROW * m.found.len().min(VISIBLE) as f32 + PAD);
        let above = field.top() - GAP - MARGIN;
        let below = self.viewport.height - field.bottom() - GAP - MARGIN;
        let (anchor, corner, room) = if above >= want || above >= below {
            (point(left - px(10.), field.top() - GAP), Anchor::BottomLeft, above)
        } else {
            (point(left - px(10.), field.bottom() + GAP), Anchor::TopLeft, below)
        };
        let height = want.min(room).max(px(ROW + PAD));
        let rows: Vec<AnyElement> = m
            .found
            .iter()
            .enumerate()
            .map(|(i, (path, dir))| self.at_row(&f, i, path, *dir, i == m.chosen, cx))
            .collect();
        let list = v_flex()
            .id(SharedString::from(format!("at-menu-{}", f.key())))
            .role(Role::ListBox)
            .test_support()
            .aria_label("Files")
            .w(px(290.))
            .max_h(height)
            .overflow_y_scroll()
            .track_scroll(&m.scroll)
            .p(px(5.))
            .rounded(px(10.))
            .bg(c(FLOAT))
            .border_1()
            .border_color(c(0xffffff1f))
            .shadow(vec![top_light(0xffffff14), drop_shadow(10., 28., 0x00000088)])
            .children(rows);
        wrapper
            .child(deferred(
                anchored()
                    .position(anchor)
                    .anchor(corner)
                    .snap_to_window_with_margin(px(8.))
                    .child(list),
            )
            // Over the sheet the New field sits in.
            .with_priority(1))
            .into_any_element()
    }

    fn at_row(&self, f: &Field, i: usize, path: &str, dir: bool, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let name = if dir { format!("{name}/") } else { name.to_string() };
        let f = f.clone();
        gpui_kit::base::Button::new(SharedString::from(format!("at-{}-{path}", f.key())))
            .accessibility_label(if dir { format!("{path}/") } else { path.to_string() })
            .aria_selected(on)
            .flex()
            .w_full()
            .h(px(ROW))
            .flex_none()
            .items_center()
            .gap(px(6.))
            .px(px(6.))
            .rounded(px(6.))
            .hover(move |s| if on { s } else { s.bg(c(0xffffff0d)) })
            .when(on, |b| b.bg(c(0x5e9eff38)))
            .text_size(px(13.))
            .line_height(px(18.))
            .child(
                div()
                    .flex_none()
                    .w(px(12.))
                    .text_color(c(DIM))
                    .when(dir, |d| d.child(icon(icons::RIGHT, 12.))),
            )
            .child(div().flex_none().max_w(px(180.)).truncate().child(exact(&name)))
            .child(div().flex_1().min_w_0().truncate().text_color(c(DIM)).child(exact(folder)))
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(m) = this.at_of_mut(&f).and_then(|a| a.menu.as_mut()) {
                    m.chosen = i;
                }
                this.at_pick(&f, window, cx);
                if let Some(text) = this.at_text(&f) {
                    text.update(cx, |t, cx| t.focus(window, cx));
                }
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[core::prelude::v1::test]
    fn an_at_counts_only_at_the_start_of_a_word() {
        let at = |text: &str| token(text, text.len()).map(|(at, q)| (at, q.to_string()));
        assert_eq!(at("@"), Some((0, "".into())));
        assert_eq!(at("see @src/ma"), Some((4, "src/ma".into())));
        assert_eq!(at("(@a"), Some((1, "a".into())));
        assert_eq!(at("mail a@b.com"), None);
        assert_eq!(at("@a b"), None);
        assert_eq!(at("no at"), None);
        // Only what is before the cursor counts.
        assert_eq!(token("@abc def", 3), Some((0, "ab")));
    }

    #[core::prelude::v1::test]
    fn a_folder_lists_what_it_holds() {
        let listed = ["src/main.rs", "src/app/mod.rs", "README.md"]
            .map(|p| git::Listed { path: p.into(), changed: false })
            .to_vec();
        let tree = Tree::build(listed);
        let paths = |q: &str| entries(&tree, q).into_iter().map(|(p, d)| if d { format!("{p}/") } else { p }).collect::<Vec<_>>();
        assert_eq!(paths(""), ["src/", "README.md"]);
        assert_eq!(paths("src/"), ["src/app/", "src/main.rs"]);
        assert_eq!(paths("app")[0], "src/app/");
        assert_eq!(written("src/app", true), "@src/app/");
        assert_eq!(written("src/main.rs", false), "@src/main.rs ");
    }
}
