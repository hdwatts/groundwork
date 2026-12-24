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
