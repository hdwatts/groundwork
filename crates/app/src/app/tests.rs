//! The interface, driven the way a person drives it, in a headless window.

use super::*;
// `gpui_kit::*` brings its own `test` into scope, which would call itself.
use crate::demo::Demo;
use core::prelude::v1::test;
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use std::time::Duration;

struct Rig {
    window: AnyWindowHandle,
    shell: Entity<Shell>,
    demo: Arc<Demo>,
}

fn start(cx: &mut TestAppContext, large: bool) -> Rig {
    cx.update(init);
    let (out, snapshots) = async_channel::unbounded();
    let demo = Demo::new(out, large);
    let mut shell = None;
    let window = cx.open_window(size(px(1360.), px(860.)), |window, cx| {
        let view = cx.new(|cx| Shell::new(demo.clone(), snapshots, window, cx));
        shell = Some(view.clone());
        Root::new(view, window, cx)
    });
    let rig = Rig {
        window: window.into(),
        shell: shell.unwrap(),
        demo,
    };
    rig.settle(cx);
    rig
}

impl Rig {
    /// Lets snapshots and background work arrive, then draws.
    fn settle(&self, cx: &mut TestAppContext) {
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        self.act(cx, |window, cx| window.render_frame(cx));
    }

    fn act<R>(&self, cx: &mut TestAppContext, f: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        cx.update_window(self.window, |_, window, cx| f(window, cx))
            .unwrap()
    }

    fn click(&self, id: impl Into<ElementId>, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.click(id, cx));
        self.settle(cx);
    }

    fn press(&self, key: &str, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.press(key, cx));
        self.settle(cx);
    }

    fn type_text(&self, text: &str, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.input(text, cx));
        self.settle(cx);
    }

    fn shows(&self, id: &'static str, cx: &mut TestAppContext) -> bool {
        self.act(cx, |window, _| window.try_find(id).is_some())
    }

    fn sent(&self) -> Vec<String> {
        self.demo.sent().iter().map(|c| format!("{c:?}")).collect()
    }

    fn draft(&self, id: &str, cx: &mut TestAppContext) -> String {
        self.shell
            .read_with(cx, |s, cx| s.drafts[id].text.read(cx).value().to_string())
    }

    fn focus_draft(&self, id: &str, cx: &mut TestAppContext) {
        let text = self.shell.read_with(cx, |s, _| s.drafts[id].text.clone());
        self.act(cx, |window, cx| {
            text.update(cx, |t, cx| t.focus(window, cx))
        });
        self.settle(cx);
    }
}

#[gpui_kit::test]
fn answers_a_question_with_a_click_and_with_a_key(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    // Two questions are open, so a number alone is not clear here.
    rig.press("1", cx);
    assert!(rig.sent().is_empty());
    rig.click("card-answer-pause-2", cx);
    assert_eq!(
        rig.sent(),
        [r#"Answer { ticket: "pause", question: "pause-1", choice: 1 }"#]
    );

    rig.click("ticket-retry", cx);
    assert!(rig.shows("answer-retry-1", cx));
    rig.press("1", cx);
    assert_eq!(
        rig.sent()[1],
        r#"Answer { ticket: "retry", question: "retry-1", choice: 0 }"#
    );
    assert!(!rig.shows("answer-retry-1", cx));
}

#[gpui_kit::test]
fn a_draft_survives_snapshots_and_numbers_are_typed_not_answered(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-retry", cx);
    rig.focus_draft("retry", cx);
    rig.type_text("Stop after 1", cx);
    for _ in 0..4 {
        rig.demo.tick();
        rig.settle(cx);
    }
    rig.type_text("2 hours", cx);
    assert_eq!(rig.draft("retry", cx), "Stop after 12 hours");
    assert!(rig.sent().is_empty());

    // The card shares the draft.
    rig.click("all", cx);
    rig.click("ticket-retry", cx);
    assert_eq!(rig.draft("retry", cx), "Stop after 12 hours");
    rig.focus_draft("retry", cx);
    rig.press("cmd-enter", cx);
    assert_eq!(rig.sent(), [r#"Say("retry", "Stop after 12 hours")"#]);
    assert_eq!(rig.draft("retry", cx), "");
}

#[gpui_kit::test]
fn a_question_can_be_answered_in_words(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    let hint = |cx: &mut TestAppContext| rig.shell.read_with(cx, |s, _| super::hint(s.ticket("retry").unwrap()));
    assert_eq!(hint(cx), "Or type an answer");
    rig.click("ticket-retry", cx);
    rig.focus_draft("retry", cx);
    rig.type_text("Why not both?", cx);
    rig.press("enter", cx);
    assert_eq!(rig.sent(), [r#"Say("retry", "Why not both?")"#]);
    assert!(!rig.shows("answer-retry-1", cx));
    assert_eq!(hint(cx), "Message");
}

#[gpui_kit::test]
fn creates_a_ticket(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.press("cmd-n", cx);
    assert!(rig.shows("shape-new", cx));
    // Nothing to send yet.
    rig.press("cmd-enter", cx);
    assert!(rig.sent().is_empty());
    rig.type_text("Export as CSV", cx);
    rig.click(("done-when", 0usize), cx);
    rig.type_text("Columns match", cx);
    rig.click(("command", 0usize), cx);
    rig.type_text("pnpm test csv", cx);

    // Closing keeps what was typed.
    rig.press("escape", cx);
    assert!(!rig.shows("shape-new", cx));
    rig.click("new", cx);
    rig.press("cmd-enter", cx);
    assert_eq!(
        rig.sent(),
        [
            r#"New { request: "Export as CSV", done_when: [Line { text: "Columns match", check: Command("pnpm test csv"), result: NotRun }], shape: false }"#
        ]
    );
    assert!(rig.shows("ticket-new-1", cx));
}

#[gpui_kit::test]
fn comments_on_a_line_and_sends_them_back(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    rig.press("cmd-2", cx);
    rig.click("add-0-19", cx);
    rig.type_text("Why two?", cx);
    rig.demo
        .edit(|ws| ws.tickets[2].transcript.push(Entry::Note("Checked".into())));
    rig.settle(cx);
    rig.press("enter", cx);
    assert_eq!(
        rig.sent(),
        [
            r#"Comment("footer", Comment { file: "spec/pdf/layout_spec.rb", line: 19, text: "Why two?" })"#
        ]
    );
    let send = rig.act(cx, |window, _| {
        window.find("send-back").label().map(str::to_string)
    });
    assert_eq!(send.as_deref(), Some("Send back 1"));
    rig.click("send-back", cx);
    assert_eq!(rig.sent()[1], r#"SendBack("footer")"#);
}

#[gpui_kit::test]
fn discarding_asks_first(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    rig.press("cmd-2", cx);
    rig.click("discard-changes", cx);
    // Neither key confirms.
    rig.press("cmd-enter", cx);
    assert!(rig.sent().is_empty());
    rig.press("escape", cx);
    assert!(!rig.shows("discard-now", cx));
    assert!(rig.sent().is_empty());
    rig.click("discard-changes", cx);
    rig.click("discard-now", cx);
    assert_eq!(rig.sent(), [r#"Discard("footer")"#]);
    assert!(!rig.shows("ticket-footer", cx));
    assert!(rig.shows("cards", cx) || rig.shows("open-next", cx));
}

fn command(text: &str) -> Line {
    Line {
        text: text.into(),
        check: Check::Command(format!("run {text}")),
        result: Outcome::NotRun,
    }
}

#[test]
fn a_line_named_by_its_command_shows_it_once() {
    let same = Line {
        text: "cargo test".into(),
        check: Check::Command("cargo test".into()),
        result: Outcome::NotRun,
    };
    assert_eq!(ticket::line_text(&same), ("cargo test".into(), None));
    assert_eq!(
        ticket::line_text(&command("a")),
        ("a".into(), Some("run a".into()))
    );
    // Only the same text counts: what differs is still shown.
    let spaced = Line {
        text: "cargo test".into(),
        check: Check::Command("cargo test ".into()),
        result: Outcome::NotRun,
    };
    assert_eq!(ticket::line_text(&spaced).1.as_deref(), Some("cargo test "));
}

#[gpui_kit::test]
fn build_sends_only_lines_that_were_on_screen(cx: &mut TestAppContext) {
    let rig = start(cx, true);
    let set = |lines: Vec<Line>| {
        rig.demo.edit(|ws| {
            ws.tickets
                .iter_mut()
                .find(|t| t.id == "plan")
                .unwrap()
                .done_when = lines
        });
    };
    let builds = || {
        rig.demo
            .sent()
            .into_iter()
            .filter_map(|c| match c {
                Command::Build(_, lines) => {
                    Some(lines.into_iter().map(|l| l.text).collect::<Vec<_>>())
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };

    // The overview and Changes do not show the lines, so they cannot approve them.
    rig.press("cmd-enter", cx);
    rig.click("ticket-plan", cx);
    rig.press("cmd-2", cx);
    rig.press("cmd-enter", cx);
    assert!(builds().is_empty());
    rig.press("cmd-1", cx);

    // The agent slips a line in right before the press.
    set(vec![command("a"), command("new")]);
    cx.run_until_parked();
    rig.act(cx, |window, cx| {
        window.render_frame(cx);
        window.press("cmd-enter", cx);
    });
    assert!(builds().is_empty());
    rig.settle(cx);
    rig.press("cmd-enter", cx);
    assert_eq!(builds(), [["a", "new"]]);
}

#[gpui_kit::test]
fn lines_below_the_fold_are_shown_before_they_are_approved(cx: &mut TestAppContext) {
    let rig = start(cx, true);
    rig.demo.edit(|ws| {
        let t = ws.tickets.iter_mut().find(|t| t.id == "plan").unwrap();
        t.done_when = (0..30).map(|i| command(&format!("line {i}"))).collect();
    });
    rig.settle(cx);
    rig.click("ticket-plan", cx);
    rig.press("cmd-enter", cx);
    assert!(rig.sent().is_empty());
    let mut presses = 1;
    while rig.sent().is_empty() && presses < 10 {
        rig.press("cmd-enter", cx);
        presses += 1;
    }
    assert!(
        rig.sent()[0].contains("line 29") && presses > 2,
        "{presses}"
    );
}

#[gpui_kit::test]
fn a_long_transcript_draws_only_what_is_visible(cx: &mut TestAppContext) {
    let rig = start(cx, true);
    rig.click("ticket-large", cx);
    let at_end = |cx: &mut TestAppContext| {
        rig.shell
            .read_with(cx, |s, _| s.logs["large"].list.is_following_tail())
    };
    assert!(at_end(cx));
    rig.act(cx, |window, cx| {
        window.scroll(
            "transcript",
            ScrollDelta::Pixels(point(px(0.), px(4_000.))),
            cx,
        )
    });
    assert!(!at_end(cx));
    let top = |cx: &mut TestAppContext| {
        rig.shell
            .read_with(cx, |s, _| s.logs["large"].list.logical_scroll_top().item_ix)
    };
    let before = top(cx);
    rig.demo.edit(|ws| {
        ws.tickets
            .iter_mut()
            .find(|t| t.id == "large")
            .unwrap()
            .transcript
            .push(Entry::Note("More".into()))
    });
    rig.settle(cx);
    assert_eq!(
        top(cx),
        before,
        "new entries must not move a person who scrolled up"
    );

    rig.press("cmd-2", cx);
    let lines = rig.act(cx, |window, _| {
        use gpui_kit::test::TestQueryExt;
        window
            .elements()
            .iter()
            .filter(|e| e.label().is_some_and(|l| l.starts_with("Comment on")))
            .count()
    });
    assert!((1..200).contains(&lines), "{lines}");

    // The far end can be reached although most lines were never drawn.
    let started = std::time::Instant::now();
    for _ in 0..200 {
        rig.act(cx, |window, cx| {
            window.scroll("diff", ScrollDelta::Pixels(point(px(0.), px(-1_500.))), cx)
        });
    }
    println!("{:?} for a scrolled frame", started.elapsed() / 200);
    let last = rig.shell.read_with(cx, |s, _| s.current_file());
    assert_eq!(last, 9);
}

#[test]
fn approved_text_hides_nothing() {
    assert_eq!(
        parts::exact("a\nb\u{202e}c\u{200b}\u{1b}[0m"),
        "a\nb\\u{202e}c\\u{200b}\\u{1b}[0m"
    );
}

#[gpui_kit::test]
fn number_keys_wait_and_never_give_permission_from_the_overview(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    let ask = |kind: QuestionKind, id: &'static str| {
        rig.demo.edit(|ws| {
            for t in &mut ws.tickets {
                t.question = (t.id == "tax").then(|| Question {
                    id: id.into(),
                    kind,
                    text: format!("Question {id}"),
                    options: vec![Choice { label: "Yes".into(), detail: String::new() }],
                });
            }
        });
    };
    // Only one question is open, but it came a moment ago.
    ask(QuestionKind::Decision, "one");
    cx.run_until_parked();
    rig.act(cx, |window, cx| {
        window.render_frame(cx);
        window.press("1", cx);
    });
    assert!(rig.sent().is_empty());
    // Another question in its place starts the wait again.
    cx.executor().advance_clock(Duration::from_millis(400));
    ask(QuestionKind::Decision, "two");
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(200));
    rig.act(cx, |window, cx| window.press("1", cx));
    assert!(rig.sent().is_empty());
    rig.settle(cx);
    rig.press("1", cx);
    assert_eq!(rig.sent(), [r#"Answer { ticket: "tax", question: "two", choice: 0 }"#]);

    ask(QuestionKind::Permission, "three");
    rig.settle(cx);
    rig.press("1", cx);
    assert_eq!(rig.sent().len(), 1);
    // In its ticket the whole question is on screen.
    rig.click("ticket-tax", cx);
    rig.press("1", cx);
    assert_eq!(rig.sent()[1], r#"Answer { ticket: "tax", question: "three", choice: 0 }"#);
}

#[gpui_kit::test]
fn merge_names_the_version_that_was_read(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    rig.press("cmd-2", cx);
    rig.settle(cx);
    rig.click("merge-changes", cx);
    assert_eq!(rig.sent(), [r#"Merge("footer", Some("tree-of-footer"))"#]);

    let rig = start(cx, false);
    rig.click("merge-footer", cx);
    assert_eq!(rig.sent(), [r#"Merge("footer", None)"#]);
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    rig.click("merge", cx);
    assert_eq!(rig.sent(), [r#"Merge("footer", None)"#]);
}

#[gpui_kit::test]
fn a_diff_that_just_changed_cannot_be_merged(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    rig.act(cx, |window, cx| window.press("cmd-2", cx));
    cx.run_until_parked();
    rig.act(cx, |window, cx| {
        window.render_frame(cx);
        window.click("merge-changes", cx);
    });
    assert!(rig.sent().is_empty());
}

#[gpui_kit::test]
fn trust_covers_everything_and_sends_what_was_shown(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-retry", cx);
    rig.focus_draft("retry", cx);
    let ask = |commands: &[&str]| {
        let commands = commands.iter().map(|c| c.to_string()).collect();
        rig.demo.edit(|ws| ws.trust = Some(commands));
    };
    ask(&["make setup"]);
    rig.settle(cx);
    // Keys reach neither the field nor the question behind it.
    rig.type_text("1", cx);
    for key in ["1", "enter", "cmd-enter", "escape", "cmd-n", "cmd-j", "cmd-2"] {
        rig.press(key, cx);
    }
    assert!(rig.sent().is_empty());
    assert_eq!(rig.draft("retry", cx), "");
    assert!(rig.shows("trust", cx) && !rig.shows("shape-new", cx));

    // Another list starts the wait again.
    ask(&["make setup", "make seed"]);
    cx.run_until_parked();
    rig.act(cx, |window, cx| {
        window.render_frame(cx);
        window.click("trust", cx);
    });
    assert!(rig.sent().is_empty());
    rig.settle(cx);
    rig.click("trust", cx);
    assert_eq!(rig.sent(), [r#"Trust(["make setup", "make seed"])"#]);
    assert!(!rig.shows("trust", cx));
}

#[gpui_kit::test]
fn a_long_trust_list_is_scrolled_through_first(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.demo.edit(|ws| ws.trust = Some((0..60).map(|i| format!("step {i}")).collect()));
    rig.settle(cx);
    rig.click("trust", cx);
    assert!(rig.sent().is_empty());
    for _ in 0..12 {
        if rig.shows("trust", cx) {
            rig.click("trust", cx);
        }
    }
    assert!(rig.sent()[0].contains("step 59"));
}

#[gpui_kit::test]
fn edits_the_lines(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    rig.click("edit-lines", cx);
    rig.click(("remove-line", 0usize), cx);
    // The line that is now first, with its result, is left alone.
    let text = rig.shell.read_with(cx, |s, _| s.editor.as_ref().unwrap().last_text());
    rig.act(cx, |window, cx| text.update(cx, |t, cx| t.focus(window, cx)));
    rig.type_text("Prints", cx);
    // Results that arrive meanwhile do not disturb the fields.
    rig.demo.edit(|ws| ws.usage.tokens += 1);
    rig.settle(cx);
    rig.press("cmd-enter", cx);
    let sent = rig.demo.sent();
    let [Command::SetLines(id, lines)] = &sent[..] else { panic!("{sent:?}") };
    assert_eq!(id, "footer");
    let texts: Vec<_> = lines.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, ["Footer stays on one line", "Looks right on the invoice", "Prints"]);
    assert!(matches!(lines[0].result, Outcome::Passed { .. }));
    assert_eq!(lines[1].check, Check::Look);

    rig.demo.edit(|ws| ws.tickets[2].state = State::Checking);
    rig.settle(cx);
    assert!(!rig.shows("edit-lines", cx));
}

#[gpui_kit::test]
fn next_visits_finished_tickets_last(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    let seen: Vec<_> = (0..5)
        .map(|_| {
            rig.press("cmd-j", cx);
            rig.shell.read_with(cx, |s, _| s.open.clone().unwrap())
        })
        .collect();
    assert_eq!(seen, ["pause", "retry", "search", "footer", "pause"]);
}

#[gpui_kit::test]
fn facts_without_lines_are_shown(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-retry", cx);
    rig.press("cmd-2", cx);
    rig.settle(cx);
    let note = rig.act(cx, |window, _| window.find("note-2-0").label().map(str::to_string));
    assert_eq!(note.as_deref(), Some("Renamed from script/drain"));
}

// ---- Files ----

/// A git folder with these files committed, made under the temporary folder.
fn folder(files: &[(&str, &str)]) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "gw-files-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["-c", "user.name=T", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "start"]);
    dir
}

impl Rig {
    /// Opens Files of "footer", working in `dir`.
    fn files_of_footer(&self, dir: &std::path::Path, cx: &mut TestAppContext) {
        let dir = dir.to_path_buf();
        self.demo.edit(|ws| {
            let t = ws.tickets.iter_mut().find(|t| t.id == "footer").unwrap();
            t.place.as_mut().unwrap().path = dir;
        });
        self.settle(cx);
        self.click("ticket-footer", cx);
        self.press("cmd-3", cx);
    }

    fn doc(&self, cx: &mut TestAppContext) -> Option<(String, String, bool)> {
        self.shell.read_with(cx, |s, cx| {
            let f = &s.files["footer"];
            let d = &f.docs[f.current?];
            match &d.body {
                files::Body::Text(t) => Some((d.path.clone(), t.editor.read(cx).value().to_string(), t.dirty)),
                _ => None,
            }
        })
    }

    fn text(&self, cx: &mut TestAppContext) -> String {
        self.doc(cx).map(|d| d.1).unwrap_or_default()
    }

    fn type_in_editor(&self, text: &str, cx: &mut TestAppContext) {
        let editor = self.shell.read_with(cx, |s, _| {
            let f = &s.files["footer"];
            match &f.docs[f.current.unwrap()].body {
                files::Body::Text(t) => t.editor.clone(),
                _ => panic!("not editable"),
            }
        });
        self.act(cx, |window, cx| editor.update(cx, |e, cx| e.focus(window, cx)));
        self.settle(cx);
        self.type_text(text, cx);
    }

    fn label(&self, id: &'static str, cx: &mut TestAppContext) -> Option<String> {
        self.act(cx, |window, _| window.try_find(id).and_then(|e| e.label().map(str::to_string)))
    }
}

#[gpui_kit::test]
fn without_a_folder_there_are_no_files_yet(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.demo.edit(|ws| ws.tickets.iter_mut().for_each(|t| t.place = None));
    rig.settle(cx);
    rig.click("ticket-footer", cx);
    rig.press("cmd-3", cx);
    assert_eq!(rig.label("no-files", cx).as_deref(), Some("No files yet"));
}

#[gpui_kit::test]
fn opens_edits_and_saves_a_file(cx: &mut TestAppContext) {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder(&[("src/main.rs", "fn main() {}\n"), ("README.md", "hi\n")]);
    let main = dir.join("src/main.rs");
    std::fs::set_permissions(&main, std::fs::Permissions::from_mode(0o750)).unwrap();
    let rig = start(cx, false);
    rig.files_of_footer(&dir, cx);
    // Folders start closed.
    assert!(rig.shows("node-src", cx) && rig.shows("node-README.md", cx));
    assert!(!rig.shows("node-src/main.rs", cx));
    rig.click("node-src", cx);
    rig.click("node-src/main.rs", cx);
    assert_eq!(rig.doc(cx), Some(("src/main.rs".into(), "fn main() {}\n".into(), false)));

    rig.type_in_editor("// hi ", cx);
    assert!(rig.shows("unsaved-src/main.rs", cx));
    assert!(rig.sent().is_empty());
    rig.press("cmd-s", cx);
    assert_eq!(std::fs::read_to_string(&main).unwrap(), "// hi fn main() {}\n");
    assert_eq!(std::fs::metadata(&main).unwrap().permissions().mode() & 0o777, 0o750);
    assert!(!rig.shows("unsaved-src/main.rs", cx));
    assert_eq!(rig.sent(), [r#"Saved("footer")"#]);
    // No temporary file is left behind.
    let names: Vec<_> = std::fs::read_dir(dir.join("src")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, ["main.rs"]);
    // The saved file is now marked as changed.
    rig.settle(cx);
    let changed = rig.shell.read_with(cx, |s, _| s.files["footer"].is_changed("src/main.rs"));
    assert_eq!(changed, Some(true));
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn a_file_changed_on_disk_reloads_unless_it_was_edited(cx: &mut TestAppContext) {
    let dir = folder(&[("README.md", "hi\n")]);
    let readme = dir.join("README.md");
    let rig = start(cx, false);
    rig.files_of_footer(&dir, cx);
    rig.click("node-README.md", cx);
    assert_eq!(rig.text(cx), "hi\n");

    // The agent writes; nothing was typed, so the new text is taken.
    std::fs::write(&readme, "agent\n").unwrap();
    rig.settle(cx);
    rig.settle(cx);
    assert_eq!(rig.text(cx), "agent\n");

    // Typed, then the agent writes again: saving asks.
    rig.type_in_editor("mine ", cx);
    std::fs::write(&readme, "agent again\n").unwrap();
    rig.settle(cx);
    rig.settle(cx);
    assert_eq!(rig.text(cx), "mine agent\n");
    rig.press("cmd-s", cx);
    assert!(rig.shows("reload", cx) && rig.shows("keep-mine", cx));
    assert_eq!(std::fs::read_to_string(&readme).unwrap(), "agent again\n");
    assert!(rig.sent().is_empty());
    rig.click("reload", cx);
    assert_eq!(rig.doc(cx).map(|d| (d.1, d.2)), Some(("agent again\n".into(), false)));
    assert!(!rig.shows("keep-mine", cx));

    rig.type_in_editor("x", cx);
    std::fs::write(&readme, "third\n").unwrap();
    rig.press("cmd-s", cx);
    rig.click("keep-mine", cx);
    assert_eq!(std::fs::read_to_string(&readme).unwrap(), "xagent again\n");
    assert!(!rig.shows("keep-mine", cx));
    assert_eq!(rig.sent(), [r#"Saved("footer")"#]);
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn unsaved_text_survives_tabs_and_tickets(cx: &mut TestAppContext) {
    let dir = folder(&[("a.txt", "one\n"), ("b.txt", "two\n")]);
    let rig = start(cx, false);
    rig.files_of_footer(&dir, cx);
    rig.click("node-a.txt", cx);
    rig.type_in_editor("edited ", cx);
    rig.click("node-b.txt", cx);
    assert_eq!(rig.text(cx), "two\n");

    rig.press("cmd-1", cx);
    rig.press("cmd-3", cx);
    rig.click("ticket-retry", cx);
    rig.demo.tick();
    rig.settle(cx);
    rig.click("ticket-footer", cx);
    rig.press("cmd-3", cx);
    rig.click("doc-a.txt", cx);
    assert_eq!(rig.doc(cx), Some(("a.txt".into(), "edited one\n".into(), true)));
    assert!(rig.shows("unsaved-a.txt", cx));
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "one\n");
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn a_link_out_of_the_folder_is_not_followed(cx: &mut TestAppContext) {
    let dir = folder(&[("src/main.rs", "fn main() {}\n")]);
    let outside = folder(&[("secret.txt", "secret\n")]);
    std::os::unix::fs::symlink(outside.join("secret.txt"), dir.join("leak.txt")).unwrap();
    std::os::unix::fs::symlink("src/main.rs", dir.join("alias.rs")).unwrap();
    let rig = start(cx, false);
    rig.files_of_footer(&dir, cx);
    rig.click("node-leak.txt", cx);
    assert_eq!(rig.label("doc-note", cx).as_deref(), Some("Outside the folder"));
    assert_eq!(rig.doc(cx), None);
    rig.press("cmd-s", cx);
    assert_eq!(std::fs::read_to_string(outside.join("secret.txt")).unwrap(), "secret\n");

    // A link that stays inside opens what it points at.
    rig.click("node-alias.rs", cx);
    assert_eq!(rig.text(cx), "fn main() {}\n");
    std::fs::remove_dir_all(&dir).ok();
    std::fs::remove_dir_all(&outside).ok();
}

#[gpui_kit::test]
fn the_finder_opens_the_best_match_or_the_one_chosen(cx: &mut TestAppContext) {
    let dir = folder(&[("src/maid.rs", "maid\n"), ("src/main.rs", "main\n"), ("docs/domain.md", "x\n")]);
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    let path = dir.clone();
    rig.demo.edit(|ws| {
        let t = ws.tickets.iter_mut().find(|t| t.id == "footer").unwrap();
        t.place.as_mut().unwrap().path = path;
    });
    rig.settle(cx);
    // From another tab, cmd-P goes to Files with the field ready.
    rig.press("cmd-p", cx);
    rig.type_text("mai", cx);
    assert!(rig.shows("found-src/maid.rs", cx) && rig.shows("found-docs/domain.md", cx));
    rig.press("down", cx);
    rig.press("enter", cx);
    assert_eq!(rig.doc(cx).map(|d| d.0).as_deref(), Some("src/main.rs"));

    rig.press("cmd-p", cx);
    rig.type_text("mai", cx);
    rig.press("enter", cx);
    assert_eq!(rig.doc(cx).map(|d| d.0).as_deref(), Some("src/maid.rs"));
    std::fs::remove_dir_all(&dir).ok();
}

impl Rig {
    /// The cross of an unsaved file shows on hover, where its dot is otherwise.
    fn close_unsaved(&self, path: &str, cx: &mut TestAppContext) {
        assert!(!self.act(cx, |window, _| window.try_find(SharedString::from(format!("close-{path}"))).is_some_and(|e| e.visible())));
        let tab = SharedString::from(format!("doc-{path}"));
        self.act(cx, |window, cx| window.hover(tab, cx));
        self.settle(cx);
        self.click(SharedString::from(format!("close-{path}")), cx);
    }

    /// Clicks something that ends with Quit, after which the window is gone.
    fn click_to_quit(&self, id: &'static str, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.click(id, cx));
        cx.run_until_parked();
    }

    fn quits(&self, cx: &mut TestAppContext) -> usize {
        self.shell.read_with(cx, |s, _| s.quits)
    }

    /// "footer" in a folder with a.txt, with "edited " typed into it.
    fn edited(cx: &mut TestAppContext) -> (Rig, std::path::PathBuf) {
        let dir = folder(&[("a.txt", "one\n")]);
        let rig = start(cx, false);
        rig.files_of_footer(&dir, cx);
        rig.click("node-a.txt", cx);
        rig.type_in_editor("edited ", cx);
        assert!(rig.shows("unsaved-a.txt", cx));
        (rig, dir)
    }
}

#[gpui_kit::test]
fn closing_an_unsaved_file_asks_first(cx: &mut TestAppContext) {
    let (rig, dir) = Rig::edited(cx);
    rig.close_unsaved("a.txt", cx);
    assert_eq!(rig.label("unsaved", cx).as_deref(), Some("a.txt"));
    rig.click("unsaved-cancel", cx);
    assert!(!rig.shows("unsaved", cx));
    assert_eq!(rig.doc(cx).map(|d| d.2), Some(true));

    rig.close_unsaved("a.txt", cx);
    rig.click("unsaved-drop", cx);
    assert!(!rig.shows("doc-a.txt", cx));
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "one\n");
    assert!(rig.sent().is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn merge_waits_until_unsaved_files_are_saved(cx: &mut TestAppContext) {
    let (rig, dir) = Rig::edited(cx);
    // The inspector's Merge.
    rig.press("cmd-1", cx);
    rig.click("merge", cx);
    assert_eq!(rig.label("unsaved", cx).as_deref(), Some("a.txt"));
    assert!(rig.sent().is_empty());
    rig.click("unsaved-save", cx);
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "edited one\n");
    assert_eq!(rig.sent(), [r#"Saved("footer")"#, r#"Merge("footer", None)"#]);
    std::fs::remove_dir_all(&dir).ok();

    // The card's Merge, cancelled.
    let (rig, dir) = Rig::edited(cx);
    rig.click("all", cx);
    rig.click("merge-footer", cx);
    assert!(rig.shows("unsaved", cx));
    rig.press("escape", cx);
    assert!(!rig.shows("unsaved", cx));
    assert!(rig.sent().is_empty());

    // A file that changed on disk is shown instead of merging.
    std::fs::write(dir.join("a.txt"), "agent\n").unwrap();
    rig.click("merge-footer", cx);
    rig.click("unsaved-save", cx);
    assert!(!rig.shows("unsaved", cx));
    assert!(rig.shows("keep-mine", cx), "the file with the conflict is on screen");
    assert_eq!(rig.doc(cx).map(|d| d.0).as_deref(), Some("a.txt"));
    assert!(rig.sent().is_empty());
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "agent\n");
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn discarding_asks_about_unsaved_files_too(cx: &mut TestAppContext) {
    let (rig, dir) = Rig::edited(cx);
    rig.press("cmd-2", cx);
    rig.click("discard-changes", cx);
    rig.click("discard-now", cx);
    assert!(rig.shows("unsaved", cx));
    assert!(rig.sent().is_empty());
    rig.click("unsaved-drop", cx);
    assert_eq!(rig.sent(), [r#"Discard("footer")"#]);
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn quit_with_an_unsaved_file_asks_first(cx: &mut TestAppContext) {
    let (rig, dir) = Rig::edited(cx);
    rig.press("cmd-q", cx);
    assert_eq!(rig.label("unsaved", cx).as_deref(), Some("a.txt"));
    assert_eq!(rig.quits(cx), 0);
    rig.click("unsaved-cancel", cx);
    assert_eq!(rig.quits(cx), 0);
    assert_eq!(rig.doc(cx).map(|d| d.2), Some(true));

    // Closing the window asks the same way, with its button too.
    rig.press("cmd-w", cx);
    assert!(rig.shows("unsaved", cx));
    rig.click("unsaved-cancel", cx);
    let closes = rig.act(cx, |window, cx| rig.shell.update(cx, |s, cx| s.may_close(window, cx)));
    assert!(!closes);
    rig.settle(cx);
    assert!(rig.shows("unsaved", cx));
    rig.click("unsaved-cancel", cx);

    rig.press("cmd-q", cx);
    rig.click_to_quit("unsaved-save", cx);
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "edited one\n");
    assert_eq!(rig.quits(cx), 1);
    std::fs::remove_dir_all(&dir).ok();

    // Don't Save quits and leaves the file as it was.
    let (rig, dir) = Rig::edited(cx);
    rig.press("cmd-q", cx);
    rig.click_to_quit("unsaved-drop", cx);
    assert_eq!(rig.quits(cx), 1);
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "one\n");
    std::fs::remove_dir_all(&dir).ok();

    // Nothing unsaved: no question.
    let rig = start(cx, false);
    rig.act(cx, |window, cx| window.press("cmd-q", cx));
    cx.run_until_parked();
    assert_eq!(rig.quits(cx), 1);
}

#[gpui_kit::test]
fn an_opened_file_takes_the_keys_once_it_is_there(cx: &mut TestAppContext) {
    let dir = folder(&[("src/main.rs", "main\n"), ("notes.txt", "notes\n"), ("todo.txt", "todo\n")]);
    let rig = start(cx, false);
    rig.files_of_footer(&dir, cx);
    // From the finder: typing right after Enter goes into the file.
    rig.press("cmd-p", cx);
    rig.type_text("main", cx);
    rig.press("enter", cx);
    rig.type_text("x", cx);
    assert_eq!(rig.doc(cx).map(|d| (d.0, d.1)), Some(("src/main.rs".into(), "xmain\n".into())));
    let query = rig.shell.read_with(cx, |s, cx| s.files["footer"].finder_text(cx));
    assert_eq!(query, "");

    // From the tree.
    rig.click("node-notes.txt", cx);
    rig.type_text("y", cx);
    assert_eq!(rig.text(cx), "ynotes\n");

    // Moving to the finder while the file loads keeps the keys there.
    rig.act(cx, |window, cx| window.click("node-todo.txt", cx));
    rig.press("cmd-p", cx);
    rig.type_text("z", cx);
    assert_eq!(rig.text(cx), "todo\n");
    let query = rig.shell.read_with(cx, |s, cx| s.files["footer"].finder_text(cx));
    assert_eq!(query, "z");
    // The line numbers sit on the same colour as the text.
    let gutter = cx.update(|cx| {
        use gpui_kit::component::ActiveTheme as _;
        let style = &cx.theme().highlight_theme.style;
        (style.editor_gutter_background, style.editor_background)
    });
    assert_eq!(gutter, (Some(look::c(look::FLOOR)), Some(look::c(look::FLOOR))));
    std::fs::remove_dir_all(&dir).ok();
}

/// A ticket's terminal, running a plain `sh` in a folder of its own.
struct Term {
    rig: Rig,
    id: &'static str,
}

fn terminal(cx: &mut TestAppContext, id: &'static str) -> Term {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("groundwork-terminal-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let rig = start(cx, false);
    rig.demo.edit(|ws| {
        let t = ws.tickets.iter_mut().find(|t| t.id == id).unwrap();
        t.place.as_mut().unwrap().path = dir.clone();
    });
    rig.shell.update(cx, |s, _| {
        s.program = terminal::Program { path: "/bin/sh".into(), args: vec![] };
    });
    rig.settle(cx);
    rig.click(SharedString::from(format!("ticket-{id}")), cx);
    rig.press("cmd-4", cx);
    let term = Term { rig, id };
    term.wait(cx, |s| s.contains('$'));
    term
}

impl Term {
    fn screen(&self, cx: &mut TestAppContext) -> String {
        let id = self.id;
        self.rig.shell.read_with(cx, |s, _| s.terminals[id].text())
    }

    /// Waits, in real time, for the shell to print something.
    fn wait(&self, cx: &mut TestAppContext, done: impl Fn(&str) -> bool) -> String {
        let mut screen = String::new();
        for _ in 0..500 {
            cx.run_until_parked();
            self.rig.act(cx, |window, cx| window.render_frame(cx));
            screen = self.screen(cx);
            if done(&screen) {
                return screen;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the shell did not print it:\n{screen}");
    }

    fn run(&self, line: &str, cx: &mut TestAppContext) {
        self.rig.type_text(line, cx);
        self.rig.press("enter", cx);
    }
}

#[gpui_kit::test]
fn typed_text_reaches_the_shell_and_its_output_shows(cx: &mut TestAppContext) {
    let t = terminal(cx, "footer");
    t.run("echo hello-$((40+2))", cx);
    t.wait(cx, |s| s.contains("hello-42"));
    assert!(t.rig.sent().is_empty());
}

#[gpui_kit::test]
fn escape_and_digits_go_to_the_shell(cx: &mut TestAppContext) {
    // This ticket asks a question, so outside the terminal 1 would answer it.
    let t = terminal(cx, "retry");
    t.run("cat -v", cx);
    for key in ["escape", "1", "2", "3", "4", "enter"] {
        t.rig.press(key, cx);
    }
    t.wait(cx, |s| s.lines().any(|l| l == "^[1234"));
    assert!(t.rig.sent().is_empty());
    let (open, tab) = t.rig.shell.read_with(cx, |s, _| (s.open.clone(), s.tab));
    assert_eq!((open.as_deref(), tab), (Some("retry"), Tab::Terminal));
    t.rig.press("ctrl-c", cx);
    t.run("echo done", cx);
    t.wait(cx, |s| s.lines().any(|l| l == "done"));
}

#[gpui_kit::test]
fn resizing_changes_the_size_the_shell_sees(cx: &mut TestAppContext) {
    let t = terminal(cx, "footer");
    let seen = |t: &Term, cx: &mut TestAppContext, n: usize| {
        t.run(&format!("echo S{n}=$(stty size)"), cx);
        let screen = t.wait(cx, |s| s.lines().any(|l| l.starts_with(&format!("S{n}="))));
        let line = screen.lines().find(|l| l.starts_with(&format!("S{n}="))).unwrap();
        let mut size = line.split('=').nth(1).unwrap().split(' ').map(|v| v.parse::<u16>().unwrap());
        let (rows, cols) = (size.next().unwrap(), size.next().unwrap());
        (cols, rows)
    };
    let before = seen(&t, cx, 1);
    assert_eq!(before, t.rig.shell.read_with(cx, |s, _| s.terminals["footer"].size()));
    cx.simulate_window_resize(t.rig.window, size(px(1000.), px(640.)));
    t.rig.settle(cx);
    let after = seen(&t, cx, 2);
    assert!(after.0 < before.0 && after.1 < before.1, "{before:?} then {after:?}");
    assert_eq!(after, t.rig.shell.read_with(cx, |s, _| s.terminals["footer"].size()));
}

fn alive(pid: i32) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

#[gpui_kit::test]
fn discarding_ends_the_shell_and_what_it_started(cx: &mut TestAppContext) {
    let t = terminal(cx, "footer");
    t.run("sleep 1000 & echo child=$!", cx);
    let screen = t.wait(cx, |s| s.lines().any(|l| l.starts_with("child=")));
    let child: i32 = screen
        .lines()
        .find_map(|l| l.strip_prefix("child="))
        .unwrap()
        .parse()
        .unwrap();
    let shell = t.rig.shell.read_with(cx, |s, _| s.terminals["footer"].pid());
    assert!(alive(child) && alive(shell));

    t.rig.press("cmd-2", cx);
    t.rig.click("discard-changes", cx);
    t.rig.click("discard-now", cx);
    assert_eq!(t.rig.sent(), [r#"Discard("footer")"#]);
    let gone = (0..300).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        !alive(child) && !alive(shell)
    });
    assert!(gone, "a process was left behind");
}

#[gpui_kit::test]
fn sends_selected_text_to_the_message_field(cx: &mut TestAppContext) {
    let t = terminal(cx, "retry");
    t.run("echo quote-me", cx);
    t.wait(cx, |s| s.lines().any(|l| l == "quote-me"));
    assert!(!t.rig.shows("send-to-agent", cx));
    t.rig.shell.read_with(cx, |s, _| s.terminals["retry"].select("quote-me"));
    t.rig.settle(cx);
    t.rig.click("send-to-agent", cx);
    assert_eq!(t.rig.draft("retry", cx), "> quote-me\n\n");
    assert!(t.rig.sent().is_empty());
}

#[gpui_kit::test]
fn a_ticket_without_a_folder_has_no_terminal(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.demo.edit(|ws| ws.tickets.iter_mut().for_each(|t| t.place = None));
    rig.settle(cx);
    rig.click("ticket-footer", cx);
    rig.press("cmd-4", cx);
    assert!(!rig.shows("terminal", cx));
    assert!(rig.shell.read_with(cx, |s, _| s.terminals.is_empty()));
}

#[gpui_kit::test]
fn a_shell_that_ended_by_itself_is_never_signalled_again(cx: &mut TestAppContext) {
    let t = terminal(cx, "footer");
    t.run("sleep 1000 & echo child=$!", cx);
    let screen = t.wait(cx, |s| s.lines().any(|l| l.starts_with("child=")));
    let child: i32 = screen.lines().find_map(|l| l.strip_prefix("child=")).unwrap().parse().unwrap();
    let signals = t.rig.shell.read_with(cx, |s, _| s.terminals["footer"].signals());
    t.run("exit 3", cx);
    let ended = (0..300).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        t.rig.shell.read_with(cx, |s, _| s.terminals["footer"].exited()).is_some()
    });
    assert!(ended);
    assert_eq!(t.rig.shell.read_with(cx, |s, _| s.terminals["footer"].exited()), Some(Some(3)));
    // What it left behind is ended at once, and the number is given up.
    assert!((0..300).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        !alive(child)
    }));
    let (sent, ours) = signals();
    assert!(!ours);

    // Ending it, restarting, discarding and quitting signal nothing more.
    t.rig.shell.update(cx, |s, _| s.terminals.get_mut("footer").unwrap().end_now());
    t.rig.settle(cx);
    t.rig.click("restart-terminal", cx);
    t.wait(cx, |s| s.contains('$'));
    t.rig.press("cmd-2", cx);
    t.rig.click("discard-changes", cx);
    t.rig.click("discard-now", cx);
    t.rig.shell.update(cx, |s, _| s.end_all_terminals());
    std::thread::sleep(Duration::from_millis(700));
    assert_eq!(signals(), (sent, false));
}

impl Rig {
    /// Adds an entry to the end of a ticket's transcript, and gives its index.
    fn add_entry(&self, ticket: &str, e: Entry, cx: &mut TestAppContext) -> usize {
        let mut ix = 0;
        self.demo.edit(|ws| {
            let t = ws.tickets.iter_mut().find(|t| t.id == ticket).unwrap();
            ix = t.transcript.len();
            t.transcript.push(e);
        });
        self.settle(cx);
        ix
    }

    fn bounds(&self, id: &str, cx: &mut TestAppContext) -> Option<Bounds<Pixels>> {
        let id = SharedString::from(id.to_string());
        self.act(cx, |window, _| window.try_find(id).map(|e| e.bounds()))
    }

    /// Whether the toggle of a block is there, and whether it is open.
    fn toggle(&self, id: &str, cx: &mut TestAppContext) -> Option<(bool, String)> {
        let id = SharedString::from(format!("more-{id}"));
        self.act(cx, |window, _| {
            window.try_find(id).map(|e| {
                (
                    e.expanded().unwrap(),
                    e.label().unwrap_or_default().to_string(),
                )
            })
        })
    }

    /// Height of a block, after checking that the row below starts under it.
    fn block_height(&self, id: &str, below: &str, cx: &mut TestAppContext) -> f32 {
        let block = self.bounds(&format!("code-{id}"), cx).expect(id);
        let next = self.bounds(below, cx).expect(below);
        assert!(
            next.top() >= block.bottom(),
            "{below} overlaps {id}: {next:?} {block:?}"
        );
        f32::from(block.size.height)
    }
}

fn lines(n: usize) -> String {
    (1..=n).map(|i| format!("let line_{i} = {i};")).collect::<Vec<_>>().join("\n")
}

#[gpui_kit::test]
fn long_code_block_compacts_and_expands(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-retry", cx);
    let ix = rig.add_entry(
        "retry",
        Entry::Claude(format!("Here it is:\n```\n{}\n```\nThat is all.", lines(14))),
        cx,
    );
    let key = format!("t-retry-{ix}-1");
    let below = "answer-retry-1";

    assert_eq!(rig.toggle(&key, cx), Some((false, "Show 8 more lines".into())));
    let compact = rig.block_height(&key, below, cx);

    rig.click(SharedString::from(format!("more-{key}")), cx);
    assert_eq!(rig.toggle(&key, cx), Some((true, "Show less".into())));
    let open = rig.block_height(&key, below, cx);
    assert!(
        (open - compact - 8. * 20.).abs() < 1.,
        "8 more lines of 20px: {compact} then {open}"
    );

    rig.click(SharedString::from(format!("more-{key}")), cx);
    assert_eq!(rig.toggle(&key, cx), Some((false, "Show 8 more lines".into())));
    assert_eq!(rig.block_height(&key, below, cx), compact);
}

#[gpui_kit::test]
fn long_tool_output_compacts_and_expands(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-retry", cx);
    let ix = rig.add_entry(
        "retry",
        Entry::Tool {
            id: "long".into(),
            title: "Ran cargo test".into(),
            detail: lines(10),
            state: ToolState::Done,
            diff: vec![],
        },
        cx,
    );
    let key = format!("out-retry-{ix}");
    let below = "answer-retry-1";

    assert_eq!(rig.toggle(&key, cx), Some((false, "Show 4 more lines".into())));
    let compact = rig.block_height(&key, below, cx);

    rig.click(SharedString::from(format!("more-{key}")), cx);
    assert_eq!(rig.toggle(&key, cx), Some((true, "Show less".into())));
    let open = rig.block_height(&key, below, cx);
    assert!(
        (open - compact - 4. * 19.).abs() < 1.,
        "4 more lines of 19px: {compact} then {open}"
    );

    rig.click(SharedString::from(format!("more-{key}")), cx);
    assert_eq!(rig.toggle(&key, cx), Some((false, "Show 4 more lines".into())));
    assert_eq!(rig.block_height(&key, below, cx), compact);
}

#[gpui_kit::test]
fn prose_and_short_code_are_never_compacted(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-retry", cx);
    let prose = (1..=40)
        .map(|i| format!("Paragraph {i} explains another part of the change."))
        .collect::<Vec<_>>()
        .join("\n\n");
    let ix = rig.add_entry(
        "retry",
        Entry::Claude(format!("{prose}\n```\n{}\n```", lines(6))),
        cx,
    );
    // 40 paragraphs, then the code.
    assert!(rig.bounds(&format!("code-t-retry-{ix}-40"), cx).is_some());
    let shown = rig.act(cx, |window, _| {
        use gpui_kit::test::TestQueryExt;
        window
            .elements()
            .iter()
            .filter(|e| e.path().iter().any(|p| p.to_string().starts_with("more-")))
            .count()
    });
    assert_eq!(shown, 0, "nothing in the transcript has a toggle");
    let short = rig.add_entry(
        "retry",
        Entry::Tool {
            id: "short".into(),
            title: "Ran ls".into(),
            detail: lines(6),
            state: ToolState::Done,
            diff: vec![],
        },
        cx,
    );
    assert!(rig.bounds(&format!("code-out-retry-{short}"), cx).is_some());
    assert_eq!(rig.toggle(&format!("out-retry-{short}"), cx), None);
    assert_eq!(rig.toggle(&format!("t-retry-{ix}-40"), cx), None);
    assert_eq!(parts::compacted(&format!("{}\n", lines(6))), None);
    assert_eq!(parts::compacted(&lines(7)).map(|(_, n)| n), Some(1));
}

#[gpui_kit::test]
fn expanded_code_survives_switching_tickets(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-retry", cx);
    let ix = rig.add_entry(
        "retry",
        Entry::Claude(format!("```\n{}\n```", lines(12))),
        cx,
    );
    let key = format!("t-retry-{ix}-0");
    rig.click(SharedString::from(format!("more-{key}")), cx);
    assert_eq!(rig.toggle(&key, cx).map(|t| t.0), Some(true));

    rig.click("ticket-pause", cx);
    assert_eq!(rig.toggle(&key, cx), None);
    rig.click("ticket-retry", cx);
    assert_eq!(rig.toggle(&key, cx), Some((true, "Show less".into())));
}

// ---- @ in the message field ----

/// A folder with a few files, and some that git ignores.
fn at_folder() -> std::path::PathBuf {
    let dir = folder(&[
        ("src/main.rs", "main\n"),
        ("src/app/files.rs", "files\n"),
        ("src/app/mod.rs", "mod\n"),
        ("README.md", "readme\n"),
        (".gitignore", "target/\n*.log\n"),
    ]);
    std::fs::create_dir_all(dir.join("target")).unwrap();
    std::fs::write(dir.join("target/out.rs"), "built\n").unwrap();
    std::fs::write(dir.join("debug.log"), "log\n").unwrap();
    // Not committed, not ignored: listed too.
    std::fs::write(dir.join("notes.md"), "notes\n").unwrap();
    dir
}

impl Rig {
    /// The menu's bounds, after checking that it lies wholly above or below the field.
    fn menu_clear_of(&self, menu: &'static str, text: &Entity<TextareaState>, cx: &mut TestAppContext) -> Bounds<Pixels> {
        let bounds = self.act(cx, |window, _| window.find(menu).bounds());
        let field = text.read_with(cx, |t, _| t.text_bounds()).unwrap();
        assert!(bounds.size.height >= px(26.), "{bounds:?}");
        assert!(bounds.bottom() <= field.top() || bounds.top() >= field.bottom(), "menu {bounds:?} over the field {field:?}");
        bounds
    }

    /// "tax" works in `dir`.
    fn tax_in(&self, dir: &std::path::Path, cx: &mut TestAppContext) {
        let dir = dir.to_path_buf();
        self.demo.edit(|ws| {
            let t = ws.tickets.iter_mut().find(|t| t.id == "tax").unwrap();
            t.place.as_mut().unwrap().path = dir;
        });
        self.settle(cx);
    }

    /// What the menu of a draft lists, folders with a "/", and which is highlighted.
    fn at_menu(&self, id: &str, cx: &mut TestAppContext) -> Option<(Vec<String>, usize)> {
        self.shell.read_with(cx, |s, _| {
            let m = s.drafts.get(id)?.at.menu.as_ref()?;
            let found = m.found.iter().map(|(p, dir)| if *dir { format!("{p}/") } else { p.clone() }).collect();
            Some((found, m.chosen))
        })
    }

    fn at_found(&self, id: &str, cx: &mut TestAppContext) -> Vec<String> {
        self.at_menu(id, cx).map(|m| m.0).unwrap_or_default()
    }
}

#[gpui_kit::test]
fn at_menu_lists_matching_files_and_folders(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    rig.tax_in(&dir, cx);
    rig.click("ticket-tax", cx);
    rig.focus_draft("tax", cx);
    rig.type_text("Look at @", cx);
    // Everything at the top, folders first.
    assert_eq!(rig.at_found("tax", cx), ["src/", ".gitignore", "notes.md", "README.md"]);
    assert!(rig.shows("at-menu-tax", cx));
    // Clear of what is being typed, in line with the @.
    let text = rig.shell.read_with(cx, |s, _| s.drafts["tax"].text.clone());
    let menu = rig.menu_clear_of("at-menu-tax", &text, cx);
    let at = text.read_with(cx, |t, _| t.range_to_bounds(&(8..9))).unwrap();
    assert!((menu.left() - at.left()).abs() < px(20.), "{menu:?} {at:?}");
    // A folder by its name comes before what is inside it.
    rig.type_text("app", cx);
    let found = rig.at_found("tax", cx);
    assert_eq!(found[0], "src/app/");
    assert!(found.contains(&"src/app/files.rs".to_string()) && found.contains(&"src/app/mod.rs".to_string()));
    rig.press("backspace", cx);
    rig.press("backspace", cx);
    rig.press("backspace", cx);
    rig.type_text("files", cx);
    assert_eq!(rig.at_found("tax", cx), ["src/app/files.rs"]);
    assert_eq!(rig.draft("tax", cx), "Look at @files");
    // Nothing matches: no menu.
    rig.type_text("zzz", cx);
    assert!(rig.at_found("tax", cx).is_empty());
    assert!(!rig.shows("at-menu-tax", cx));
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn at_menu_inserts_relative_path(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    rig.tax_in(&dir, cx);
    rig.click("ticket-tax", cx);
    rig.focus_draft("tax", cx);
    rig.type_text("Fix @files", cx);
    rig.press("enter", cx);
    assert_eq!(rig.draft("tax", cx), "Fix @src/app/files.rs ");
    assert!(rig.at_menu("tax", cx).is_none());
    // Typing goes on after the path.
    rig.type_text("and @mai", cx);
    rig.press("tab", cx);
    assert_eq!(rig.draft("tax", cx), "Fix @src/app/files.rs and @src/main.rs ");

    // A folder ends in "/" and lists what it holds.
    rig.type_text("in @app", cx);
    rig.press("tab", cx);
    assert_eq!(rig.draft("tax", cx), "Fix @src/app/files.rs and @src/main.rs in @src/app/");
    assert_eq!(rig.at_found("tax", cx), ["src/app/files.rs", "src/app/mod.rs"]);
    rig.press("down", cx);
    rig.press("enter", cx);
    assert_eq!(rig.draft("tax", cx), "Fix @src/app/files.rs and @src/main.rs in @src/app/mod.rs ");
    assert!(rig.sent().is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn at_menu_keys(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    rig.tax_in(&dir, cx);
    rig.click("ticket-tax", cx);
    rig.focus_draft("tax", cx);
    rig.type_text("@", cx);
    let (found, chosen) = rig.at_menu("tax", cx).unwrap();
    assert_eq!(chosen, 0);
    rig.press("down", cx);
    rig.press("down", cx);
    assert_eq!(rig.at_menu("tax", cx).unwrap().1, 2);
    rig.press("up", cx);
    assert_eq!(rig.at_menu("tax", cx).unwrap().1, 1);
    // The highlight stops at the ends.
    for _ in 0..found.len() + 2 {
        rig.press("down", cx);
    }
    assert_eq!(rig.at_menu("tax", cx).unwrap().1, found.len() - 1);
    for _ in 0..found.len() + 2 {
        rig.press("up", cx);
    }
    assert_eq!(rig.at_menu("tax", cx).unwrap().1, 0);
    let highlighted = |rig: &Rig, cx: &mut TestAppContext| {
        rig.act(cx, |window, _| window.try_find(SharedString::from(format!("at-tax-{}", found[0].trim_end_matches('/')))).and_then(|e| e.selected()))
    };
    assert_eq!(highlighted(&rig, cx), Some(true));

    // Escape closes the menu, leaves the text and the ticket open.
    rig.type_text("ma", cx);
    rig.press("escape", cx);
    assert!(rig.at_menu("tax", cx).is_none());
    assert!(!rig.shows("at-menu-tax", cx));
    assert_eq!(rig.draft("tax", cx), "@ma");
    assert!(rig.shell.read_with(cx, |s, _| s.open.as_deref() == Some("tax")));
    // It stays closed for this @, and the next @ opens it again.
    rig.type_text("in", cx);
    assert!(rig.at_menu("tax", cx).is_none());
    rig.type_text(" @", cx);
    assert!(!rig.at_found("tax", cx).is_empty());
    // Up and Down move the cursor again once it is closed.
    rig.press("escape", cx);
    rig.press("up", cx);
    assert_eq!(rig.draft("tax", cx), "@main @");
    assert!(rig.sent().is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn at_menu_enter_does_not_send(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    rig.tax_in(&dir, cx);
    rig.click("ticket-tax", cx);
    rig.focus_draft("tax", cx);
    rig.type_text("Read @read", cx);
    rig.press("enter", cx);
    assert!(rig.sent().is_empty());
    assert_eq!(rig.draft("tax", cx), "Read @README.md ");
    // With the menu closed, Enter sends the path as it was written.
    rig.press("enter", cx);
    assert_eq!(rig.sent(), [r#"Say("tax", "Read @README.md")"#]);
    assert_eq!(rig.draft("tax", cx), "");
    assert!(rig.at_menu("tax", cx).is_none());
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn at_menu_on_overview_card(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    rig.tax_in(&dir, cx);
    // On the overview, nothing is open.
    assert!(rig.shell.read_with(cx, |s, _| s.open.is_none()));
    rig.focus_draft("tax", cx);
    rig.type_text("See @app", cx);
    assert_eq!(rig.at_found("tax", cx)[0], "src/app/");
    let text = rig.shell.read_with(cx, |s, _| s.drafts["tax"].text.clone());
    rig.menu_clear_of("at-menu-tax", &text, cx);
    rig.press("down", cx);
    assert_eq!(rig.at_menu("tax", cx).unwrap().1, 1);
    rig.press("up", cx);
    rig.press("tab", cx);
    assert_eq!(rig.draft("tax", cx), "See @src/app/");
    rig.type_text("mod", cx);
    rig.press("enter", cx);
    assert_eq!(rig.draft("tax", cx), "See @src/app/mod.rs ");
    assert!(rig.sent().is_empty());
    rig.type_text("@ma", cx);
    rig.press("escape", cx);
    assert!(rig.at_menu("tax", cx).is_none());
    assert_eq!(rig.draft("tax", cx), "See @src/app/mod.rs @ma");
    assert!(rig.shell.read_with(cx, |s, _| s.open.is_none()));
    // A click picks too.
    for _ in 0..3 {
        rig.press("backspace", cx);
    }
    rig.type_text("@rea", cx);
    rig.click("at-tax-README.md", cx);
    assert_eq!(rig.draft("tax", cx), "See @src/app/mod.rs @README.md ");
    // Opening the ticket keeps the draft.
    rig.click("ticket-tax", cx);
    assert_eq!(rig.draft("tax", cx), "See @src/app/mod.rs @README.md ");
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn at_menu_without_folder_uses_repo(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    let repo = dir.clone();
    rig.demo.edit(|ws| {
        ws.repo = repo;
        ws.tickets.iter_mut().find(|t| t.id == "tax").unwrap().place = None;
    });
    rig.settle(cx);
    rig.click("ticket-tax", cx);
    rig.focus_draft("tax", cx);
    rig.type_text("@", cx);
    let top = rig.at_found("tax", cx);
    assert!(top.contains(&"src/".to_string()) && top.contains(&"README.md".to_string()), "{top:?}");
    assert!(top.contains(&"notes.md".to_string()), "{top:?}");
    for query in ["out", "target", "debug", "log"] {
        rig.type_text(query, cx);
        let found = rig.at_found("tax", cx);
        assert!(!found.iter().any(|p| p.starts_with("target") || p.ends_with(".log")), "{query}: {found:?}");
        for _ in 0..query.len() {
            rig.press("backspace", cx);
        }
    }
    rig.type_text("main", cx);
    rig.press("enter", cx);
    assert_eq!(rig.draft("tax", cx), "@src/main.rs ");
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn at_menu_not_mid_word(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    rig.tax_in(&dir, cx);
    rig.click("ticket-tax", cx);
    rig.focus_draft("tax", cx);
    rig.type_text("Mail a@b.com", cx);
    assert!(rig.at_menu("tax", cx).is_none());
    assert!(!rig.shows("at-menu-tax", cx));
    rig.press("enter", cx);
    assert_eq!(rig.sent(), [r#"Say("tax", "Mail a@b.com")"#]);
    // After a space or at the start it opens.
    rig.type_text("x @", cx);
    assert!(!rig.at_found("tax", cx).is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn at_menu_in_a_new_request(cx: &mut TestAppContext) {
    let dir = at_folder();
    let rig = start(cx, false);
    let repo = dir.clone();
    rig.demo.edit(|ws| ws.repo = repo);
    rig.settle(cx);
    let request = |rig: &Rig, cx: &mut TestAppContext| rig.shell.read_with(cx, |s, cx| s.request.read(cx).value().to_string());
    let found = |rig: &Rig, cx: &mut TestAppContext| {
        rig.shell.read_with(cx, |s, _| {
            let m = s.request_at.menu.as_ref();
            m.map(|m| m.found.iter().map(|(p, dir)| if *dir { format!("{p}/") } else { p.clone() }).collect::<Vec<_>>())
                .unwrap_or_default()
        })
    };
    rig.press("cmd-n", cx);
    let text = rig.shell.read_with(cx, |s, _| s.request.clone());
    // Too many to fit above the field near the top of the window: below it, not over it.
    rig.type_text("@", cx);
    assert_eq!(found(&rig, cx).len(), 4);
    let menu = rig.menu_clear_of("at-menu-request", &text, cx);
    let field = text.read_with(cx, |t, _| t.text_bounds()).unwrap();
    assert!(menu.top() >= field.bottom(), "{menu:?} {field:?}");
    rig.press("backspace", cx);
    rig.type_text("Change @app", cx);
    // The main checkout's files, over the sheet.
    assert_eq!(found(&rig, cx)[0], "src/app/");
    rig.menu_clear_of("at-menu-request", &text, cx);
    rig.press("tab", cx);
    assert_eq!(request(&rig, cx), "Change @src/app/");
    rig.type_text("mo", cx);
    // Enter picks; it does not start a new line.
    rig.press("enter", cx);
    assert_eq!(request(&rig, cx), "Change @src/app/mod.rs ");
    assert!(found(&rig, cx).is_empty());
    // Escape closes the menu, not the sheet.
    rig.type_text("and @rea", cx);
    rig.press("escape", cx);
    assert!(found(&rig, cx).is_empty() && !rig.shows("at-menu-request", cx));
    assert!(rig.shows("shape-new", cx));
    assert_eq!(request(&rig, cx), "Change @src/app/mod.rs and @rea");
    rig.type_text("d", cx);
    // Over several lines, the menu still stays clear of all of them.
    rig.type_text(" ", cx);
    for _ in 0..3 {
        rig.press("enter", cx);
        rig.type_text("more", cx);
    }
    rig.type_text(" @src/", cx);
    assert!(!found(&rig, cx).is_empty());
    rig.menu_clear_of("at-menu-request", &text, cx);
    rig.press("escape", cx);
    for _ in 0.." @src/".len() + 3 * "\nmore".len() + 1 {
        rig.press("backspace", cx);
    }
    rig.press("cmd-enter", cx);
    let sent = rig.sent();
    assert!(sent.len() == 1 && sent[0].contains(r#"request: "Change @src/app/mod.rs and @read""#), "{sent:?}");
    std::fs::remove_dir_all(&dir).ok();
}

// ---- Parents and children ----

impl Rig {
    fn top(&self, id: &str, cx: &mut TestAppContext) -> Pixels {
        self.bounds(id, cx).unwrap_or_else(|| panic!("{id} is not drawn")).top()
    }

    fn left(&self, id: &str, cx: &mut TestAppContext) -> Pixels {
        self.bounds(id, cx).unwrap_or_else(|| panic!("{id} is not drawn")).left()
    }

    fn ask_csv(&self, cx: &mut TestAppContext) {
        self.demo.edit(|ws| {
            ws.tickets.iter_mut().find(|t| t.id == "csv").unwrap().question = Some(Question {
                id: "csv-1".into(),
                kind: QuestionKind::Decision,
                text: "Which separator?".into(),
                options: vec![
                    Choice { label: "Comma".into(), detail: String::new() },
                    Choice { label: "Semicolon".into(), detail: String::new() },
                ],
            })
        });
        self.settle(cx);
    }
}

#[gpui_kit::test]
fn the_sidebar_nests_children_under_their_parent(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    let children = ["ticket-csv", "ticket-pdf", "ticket-remind"];
    // One row for the parent, under Working while its children work, with the children beneath it.
    let parent = rig.top("ticket-exports", cx);
    assert!(rig.top("group-Working", cx) < parent && parent < rig.top("group-Merged", cx));
    let mut above = parent;
    for child in children {
        assert!(rig.left(child, cx) > rig.left("ticket-exports", cx) + px(10.), "{child} is indented");
        assert!(rig.top(child, cx) > above, "{child} comes in order");
        above = rig.top(child, cx);
    }
    assert!(above < rig.top("group-Merged", cx), "the merged child stays with its parent");
    assert!(rig.left("ticket-footer", cx) == rig.left("ticket-exports", cx), "other tickets are not indented");

    // A child that needs you takes its parent to Needs you.
    rig.ask_csv(cx);
    let parent = rig.top("ticket-exports", cx);
    assert!(rig.top("group-Needs you", cx) < parent && parent < rig.top("group-Ready", cx));
    assert!(rig.top("ticket-csv", cx) > parent && rig.top("ticket-csv", cx) < rig.top("group-Ready", cx));
    let says = rig.act(cx, |window, _| window.find("ticket-exports").description().map(str::to_string));
    assert_eq!(says.as_deref(), Some("1 needs you"));
    assert_eq!(rig.act(cx, |window, _| window.find("fold-exports").expanded()), Some(true));

    // Folding hides the children, and only them.
    rig.click("fold-exports", cx);
    for child in children {
        assert!(rig.bounds(child, cx).is_none(), "{child} is hidden");
    }
    assert!(rig.shows("ticket-exports", cx));
    assert_eq!(rig.act(cx, |window, _| window.find("fold-exports").expanded()), Some(false));
    rig.click("fold-exports", cx);
    assert!(rig.shows("ticket-csv", cx));

    // The parent opens to its children, with nothing to say to an agent of its own.
    rig.click("ticket-exports", cx);
    assert!(rig.shows("child-csv", cx) && rig.shows("child-pdf", cx));
    assert!(!rig.shows("send", cx));
    rig.click("child-csv", cx);
    assert_eq!(rig.shell.read_with(cx, |s, _| s.open.clone()).as_deref(), Some("csv"));
}

#[gpui_kit::test]
fn all_cards_groups_children_under_their_parent(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    let head = rig.bounds("family-head-exports", cx).unwrap();
    let cards = rig.bounds("cards", cx).unwrap();
    // Across the whole width, wider than any card.
    let card = rig.bounds("card-footer", cx).unwrap();
    assert!(head.size.width > card.size.width * 2. && head.size.width > cards.size.width - px(60.));
    let progress = rig.act(cx, |window, _| window.find("progress-exports").label().map(str::to_string));
    assert_eq!(progress.as_deref(), Some("1 of 3 merged"));
    for child in ["card-csv", "card-pdf", "card-remind"] {
        assert!(rig.top(child, cx) > head.bottom(), "{child} is beneath its parent");
    }
    // Tickets on their own are cards as before, and no parent is a card.
    assert!(rig.top("card-retry", cx) < head.top());
    assert!(rig.bounds("card-exports", cx).is_none());

    // A child's question shows on its card, and the group moves up with it.
    rig.ask_csv(cx);
    assert!(rig.top("family-head-exports", cx) < rig.top("card-footer", cx), "it sorts with Needs you");
    let answer = rig.bounds("card-answer-csv-1", cx).expect("the question is on the child's card");
    assert!(answer.top() > rig.top("card-csv", cx));

    // Folding here folds the sidebar too.
    rig.click("card-fold-exports", cx);
    assert!(rig.bounds("card-csv", cx).is_none());
    assert!(rig.bounds("ticket-csv", cx).is_none());
    assert!(rig.shows("family-head-exports", cx));
    rig.click("fold-exports", cx);
    assert!(rig.bounds("card-csv", cx).is_some());

    // Merging the rest finishes the parent.
    rig.demo.edit(|ws| {
        for t in ws.tickets.iter_mut().filter(|t| t.parent.as_deref() == Some("exports")) {
            t.state = State::Merged;
            t.question = None;
        }
    });
    rig.settle(cx);
    let progress = rig.act(cx, |window, _| window.find("progress-exports").label().map(str::to_string));
    assert_eq!(progress.as_deref(), Some("3 of 3 merged"));
    assert!(rig.top("family-head-exports", cx) > rig.top("card-footer", cx), "it sorts with Merged");
}

#[gpui_kit::test]
fn build_on_a_split_sends_the_tickets_on_screen(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    let part = |request: &str| Part {
        request: request.into(),
        done_when: vec![command(request)],
    };
    rig.demo.edit(|ws| {
        let t = ws.tickets.iter_mut().find(|t| t.id == "pause").unwrap();
        t.question = None;
        t.split = vec![part("Pause"), part("Resume")];
    });
    rig.click("ticket-pause", cx);
    assert!(rig.shows("part-0", cx) && rig.shows("part-1", cx));
    rig.settle(cx);
    rig.press("cmd-enter", cx);
    assert_eq!(
        rig.demo.sent().last().map(|c| format!("{c:?}")).unwrap_or_default(),
        format!("{:?}", Command::Split("pause".into(), vec![part("Pause"), part("Resume")]))
    );
    // Each part is a ticket of its own, under the parent.
    assert!(rig.shows("ticket-new-1", cx) && rig.shows("ticket-new-2", cx));
    assert!(rig.left("ticket-new-1", cx) > rig.left("ticket-pause", cx));
}

#[gpui_kit::test]
fn discarding_a_parent_names_its_tickets(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-exports", cx);
    rig.click("discard", cx);
    let title = rig.act(cx, |window, _| window.find("discard-title").label().map(str::to_string));
    assert_eq!(title.as_deref(), Some("Discard “Invoice exports and reminders” and its 3 tickets?"));
    rig.click("discard-now", cx);
    assert_eq!(rig.sent(), [r#"Discard("exports")"#]);
    assert!(!rig.shows("ticket-csv", cx) && !rig.shows("ticket-exports", cx));
}

#[gpui_kit::test]
fn open_shows_only_with_an_app_and_a_worktree(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    assert!(rig.shows("open", cx));
    rig.click("open", cx);
    assert_eq!(rig.sent(), [r#"Open("footer")"#]);

    rig.demo.edit(|ws| ws.app = false);
    rig.settle(cx);
    assert!(!rig.shows("open", cx));

    rig.demo.edit(|ws| {
        ws.app = true;
        ws.tickets.iter_mut().for_each(|t| t.place = None);
    });
    rig.settle(cx);
    assert!(!rig.shows("open", cx));
}

fn with(text: &str, result: Outcome) -> Line {
    Line { result, ..command(text) }
}

fn pass() -> Outcome {
    Outcome::Passed { at: Default::default(), tree: "t".into(), output: "ok".into() }
}

#[gpui_kit::test]
fn unproven_lines_come_first(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    let fail = Outcome::Failed { at: Default::default(), tree: "t".into(), output: "no".into() };
    rig.demo.edit(|ws| {
        ws.tickets.iter_mut().find(|t| t.id == "retry").unwrap().done_when = vec![
            with("a", pass()),
            with("b", Outcome::NotRun),
            with("c", pass()),
            with("d", fail),
            with("e", Outcome::Running),
        ];
    });
    rig.settle(cx);
    rig.click("ticket-retry", cx);
    // Unproven, in their own order, then the proven ones folded beneath them.
    assert!(rig.top("line-1", cx) < rig.top("line-3", cx));
    assert!(rig.top("line-3", cx) < rig.top("line-4", cx));
    assert!(rig.top("line-4", cx) < rig.top("proven", cx));
    rig.click("proven", cx);
    assert!(rig.top("proven", cx) < rig.top("line-0", cx));
    assert!(rig.top("line-0", cx) < rig.top("line-2", cx));
}

#[gpui_kit::test]
fn proven_lines_fold_away(cx: &mut TestAppContext) {
    let rig = start(cx, true);
    let expanded = |cx: &mut TestAppContext| rig.act(cx, |window, _| window.find("proven").expanded());
    rig.click("ticket-retry", cx);
    assert_eq!(expanded(cx), Some(false));
    assert!(!rig.shows("line-0", cx) && !rig.shows("line-1", cx));
    assert!(rig.shows("line-2", cx) && rig.shows("line-3", cx));
    let label = rig.act(cx, |window, _| window.find("proven").label().map(str::to_string));
    assert_eq!(label.as_deref(), Some("Proven, 2"));

    rig.click("proven", cx);
    assert_eq!(expanded(cx), Some(true));
    assert!(rig.shows("line-0", cx) && rig.shows("line-1", cx));
    rig.click("proven", cx);
    assert_eq!(expanded(cx), Some(false));
    assert!(!rig.shows("line-0", cx));

    // A ticket with nothing proven has no group.
    rig.click("ticket-plan", cx);
    assert!(!rig.shows("proven", cx));
}

#[gpui_kit::test]
fn reordered_lines_keep_their_own_actions(cx: &mut TestAppContext) {
    let rig = start(cx, false);
    rig.click("ticket-footer", cx);
    // The Look line is last in the ticket and first on screen.
    assert!(rig.top("line-2", cx) < rig.top("proven", cx));
    rig.click("look-2-Yes", cx);
    assert_eq!(rig.sent(), [r#"Looked { ticket: "footer", line: 2, ok: true }"#]);

    rig.click("proven", cx);
    rig.click("line-1", cx);
    let sheet = rig.shell.read_with(cx, |s, _| s.sheet.clone());
    assert_eq!(sheet, Some(Sheet::Output { ticket: "footer".into(), line: 1 }));
}

#[gpui_kit::test]
fn build_opens_folded_lines_before_approving_them(cx: &mut TestAppContext) {
    let rig = start(cx, true);
    rig.demo.edit(|ws| {
        ws.tickets.iter_mut().find(|t| t.id == "plan").unwrap().done_when =
            vec![command("a"), with("b", pass())];
    });
    rig.settle(cx);
    rig.click("ticket-plan", cx);
    assert!(!rig.shows("line-1", cx));
    rig.press("cmd-enter", cx);
    assert!(rig.sent().is_empty());
    assert!(rig.shows("line-1", cx));
    rig.press("cmd-enter", cx);
    assert!(rig.sent()[0].starts_with("Build"), "{:?}", rig.sent());
}

// ---- Language servers ----

use groundwork_core::lsp::{self as core_lsp, Language};

const LIB: &str = "pub fn deliver(event: u32) -> u32 { event }\npub fn retry() -> u32 { deliver(1) }\n";
const MAIN: &str = "fn main() {\n    let _ = deliver(2);\n}\n";

impl Rig {
    /// Language servers on threads of the test, for these languages only.
    fn serve(&self, languages: &'static [Language], cx: &mut TestAppContext) {
        let lsp = core_lsp::Lsp::start(core_lsp::Config {
            places: core_lsp::Places::default(),
            idle: core_lsp::IDLE,
            env: vec![],
            serve: Some(core_lsp::fake::local(languages)),
        });
        self.shell.update(cx, |s, _| {
            lsp.trust(s.ws.trust.is_none());
            s.lsp = lsp;
        });
    }

    /// Settles until `done`, giving the servers real time to answer.
    fn wait(&self, what: &str, cx: &mut TestAppContext, done: impl Fn(&Rig, &mut TestAppContext) -> bool) {
        let start = std::time::Instant::now();
        while !done(self, cx) {
            assert!(start.elapsed() < Duration::from_secs(10), "waited for {what}");
            std::thread::sleep(Duration::from_millis(20));
            self.settle(cx);
        }
    }

    fn editor(&self, cx: &mut TestAppContext) -> Entity<gpui_kit::component::input::EditorState> {
        self.shell.read_with(cx, |s, _| {
            let f = &s.files["footer"];
            match &f.docs[f.current.unwrap()].body {
                files::Body::Text(t) => t.editor.clone(),
                _ => panic!("not editable"),
            }
        })
    }
}

#[gpui_kit::test]
fn lsp_errors_show_in_the_file_with_a_count(cx: &mut TestAppContext) {
    let dir = folder(&[("src/main.rs", "fn main() {\n    ERROR\n}\n"), ("web/app.tsx", "export const A = 1\n")]);
    let rig = start(cx, false);
    rig.serve(&[Language::Rust], cx);
    rig.files_of_footer(&dir, cx);
    rig.click("node-src", cx);
    rig.click("node-src/main.rs", cx);
    rig.wait("the error", cx, |r, cx| r.label("problems", cx).as_deref() == Some("1 error"));
    let editor = rig.editor(cx);
    let marked = editor.read_with(cx, |e, _| e.diagnostics().map(|d| d.len()));
    assert_eq!(marked, Some(1));

    // The list reads each one, and takes you there.
    rig.click("problems", cx);
    assert_eq!(rig.label("below-title", cx).as_deref(), Some("1 error"));
    assert_eq!(
        rig.label("problem-0", cx).as_deref(),
        Some("Error, line 2: rust-analyzer: expected item, found `ERROR`")
    );
    rig.click("problem-0", cx);
    let caret = editor.read_with(cx, |e, _| e.cursor_position());
    assert_eq!((caret.line, caret.character), (1, 4));

    // Fixed as it is typed, before it is saved.
    rig.act(cx, |window, cx| editor.update(cx, |e, cx| e.focus(window, cx)));
    rig.press("cmd-a", cx);
    rig.type_text("fn main() {}\n", cx);
    rig.wait("no errors", cx, |r, cx| !r.shows("problems", cx));
    assert!(rig.sent().is_empty());

    // A language without a server says which one is missing.
    rig.click("node-web", cx);
    rig.click("node-web/app.tsx", cx);
    rig.wait("the missing server", cx, |r, cx| {
        r.label("server-problem", cx).as_deref() == Some("No typescript-language-server")
    });
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn lsp_errors_name_a_missing_rust_analyzer(cx: &mut TestAppContext) {
    let dir = folder(&[("src/main.rs", "fn main() {}\n")]);
    let rig = start(cx, false);
    rig.serve(&[], cx);
    rig.files_of_footer(&dir, cx);
    rig.click("node-src", cx);
    rig.click("node-src/main.rs", cx);
    rig.wait("the missing server", cx, |r, cx| r.label("server-problem", cx).as_deref() == Some("No rust-analyzer"));
    assert!(!rig.shows("problems", cx));
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn lsp_rename_is_shown_first_and_counts_as_a_save(cx: &mut TestAppContext) {
    let dir = folder(&[("src/lib.rs", LIB), ("src/main.rs", MAIN)]);
    let rig = start(cx, false);
    rig.serve(&[Language::Rust], cx);
    rig.files_of_footer(&dir, cx);
    rig.click("node-src", cx);
    rig.click("node-src/lib.rs", cx);
    let editor = rig.editor(cx);
    rig.act(cx, |window, cx| {
        editor.update(cx, |e, cx| e.set_cursor_position(gpui_kit::component::input::Position::new(0, 9), window, cx))
    });
    rig.settle(cx);
    rig.press("ctrl-cmd-e", cx);
    assert_eq!(rig.label("rename-title", cx).as_deref(), Some("Rename “deliver”"));
    let name = rig.shell.read_with(cx, |s, _| s.renaming.as_ref().unwrap().name.clone());
    rig.act(cx, |window, cx| name.update(cx, |n, cx| n.set_value("send", window, cx)));
    rig.settle(cx);

    // First what it would change, and nothing written.
    rig.click("rename-go", cx);
    rig.wait("the plan", cx, |r, cx| r.label("rename-plan", cx).as_deref() == Some("3 changes in 2 files"));
    assert_eq!(std::fs::read_to_string(dir.join("src/lib.rs")).unwrap(), LIB);
    assert_eq!(std::fs::read_to_string(dir.join("src/main.rs")).unwrap(), MAIN);
    assert!(rig.sent().is_empty());

    // Then, confirmed, it is written, and proven lines are stale as after a save.
    rig.click("rename-go", cx);
    rig.wait("the rename", cx, |r, cx| !r.shows("rename-title", cx));
    assert_eq!(std::fs::read_to_string(dir.join("src/lib.rs")).unwrap(), LIB.replace("deliver", "send"));
    assert_eq!(std::fs::read_to_string(dir.join("src/main.rs")).unwrap(), MAIN.replace("deliver", "send"));
    assert_eq!(rig.sent(), [r#"Saved("footer")"#]);
    // The open file shows it.
    rig.wait("the new text", cx, |r, cx| r.text(cx) == LIB.replace("deliver", "send"));

    // With unsaved text, nothing is renamed.
    rig.type_in_editor("// ", cx);
    rig.press("ctrl-cmd-e", cx);
    assert!(!rig.shows("rename-title", cx));
    assert_eq!(rig.label("conflict", cx).as_deref(), Some("Save before renaming"));
    std::fs::remove_dir_all(&dir).ok();
}

#[gpui_kit::test]
fn lsp_callers_are_listed_and_read_out(cx: &mut TestAppContext) {
    let dir = folder(&[("src/lib.rs", LIB), ("src/main.rs", MAIN)]);
    let rig = start(cx, false);
    rig.serve(&[Language::Rust], cx);
    rig.files_of_footer(&dir, cx);
    rig.click("node-src", cx);
    rig.click("node-src/lib.rs", cx);
    let editor = rig.editor(cx);
    rig.act(cx, |window, cx| {
        editor.update(cx, |e, cx| e.set_cursor_position(gpui_kit::component::input::Position::new(0, 9), window, cx))
    });
    rig.settle(cx);
    rig.press("ctrl-shift-cmd-h", cx);
    rig.wait("callers", cx, |r, cx| r.label("below-title", cx).as_deref() == Some("2 callers of deliver"));
    assert_eq!(
        rig.label("caller-1", cx).as_deref(),
        Some("main, src/main.rs:2: let _ = deliver(2);")
    );
    // A caller in another file opens it there.
    rig.click("caller-1", cx);
    rig.wait("main.rs", cx, |r, cx| r.doc(cx).is_some_and(|d| d.0 == "src/main.rs"));
    let caret = rig.editor(cx).read_with(cx, |e, _| e.cursor_position());
    assert_eq!((caret.line, caret.character), (1, 12));
    std::fs::remove_dir_all(&dir).ok();
}
