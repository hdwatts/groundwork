//! What Claude writes for the app inside its messages: blocks that start with ```done-when
//! or ```chose. Plain text, so no tool or server is needed for it.

use crate::model::{Check, Line, Outcome};

#[derive(Debug, Default)]
pub struct Proposal {
    /// The message without the blocks.
    pub rest: String,
    pub lines: Vec<Line>,
    pub chose: Vec<String>,
}

/// How a block looks, for Claude's instructions.
pub const DONE_WHEN: &str = "```done-when\n- One thing that is true when the work is finished\n  $ a shell command that succeeds only if it is true\n- Something only a person can judge\n```";
pub const CHOSE: &str = "```chose\n- What you chose, and why if it is not obvious\n```";

pub fn read(text: &str) -> Proposal {
    let mut found = Proposal::default();
    let mut rest: Vec<&str> = vec![];
    let mut all = text.lines();
    while let Some(line) = all.next() {
        let kind = line.trim();
        let after = all.clone();
        let body: Vec<&str> = all.by_ref().take_while(|l| l.trim() != "```").collect();
        // A block that never ends is ordinary text.
        let closed = after.clone().count() > body.len();
        match kind {
            "```done-when" if closed => found.lines.extend(done_when(&body)),
            "```chose" if closed => found.chose.extend(items(&body)),
            _ => {
                rest.push(line);
                all = after;
            }
        }
    }
    found.rest = rest.join("\n").trim().to_string();
    found
}

fn items(body: &[&str]) -> Vec<String> {
    body.iter().filter_map(|l| l.trim().strip_prefix("- ")).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

fn done_when(body: &[&str]) -> Vec<Line> {
    let mut lines: Vec<Line> = vec![];
    for line in body.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        if let Some(text) = line.strip_prefix("- ") {
            // Without a command it is for the person to judge.
            lines.push(Line { text: text.trim().into(), check: Check::Look, result: Outcome::NotRun });
        } else if let Some(last) = lines.last_mut() {
            // Nothing is dropped: what the person approves is everything Claude wrote.
            match (&mut last.check, line.strip_prefix("$ ")) {
                (Check::Command(c), next) => *c = format!("{c}\n{}", next.unwrap_or(line)),
                (check, Some(command)) => *check = Check::Command(command.trim().into()),
                (_, None) => last.text = format!("{} {line}", last.text),
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_read_and_taken_out() {
        let p = read("Like invoices.rs.\n\n```done-when\n- Rounds half up\n  $ cargo test round | tail -1\n- Reads\n  well\n```\n\n```chose\n- Kept the name\n```\nReady.");
        assert_eq!(p.rest, "Like invoices.rs.\n\n\nReady.");
        assert_eq!(p.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["Rounds half up", "Reads well"]);
        assert_eq!(p.lines[0].check, Check::Command("cargo test round | tail -1".into()));
        assert_eq!(p.lines[1].check, Check::Look);
        assert_eq!(p.chose, ["Kept the name"]);
    }

    #[test]
    fn everything_else_stays_text() {
        for text in ["```rust\nfn a() {}\n```", "```done-when\n- never closed", "See ```done-when``` blocks", ""] {
            let p = read(text);
            assert_eq!((p.rest.as_str(), p.lines.len(), p.chose.len()), (text, 0, 0));
        }
    }

    #[test]
    fn a_command_keeps_all_its_lines() {
        let p = read("```done-when\n$ lost without a line\n- Works\n  $ one\n  $ two\n  three\n```");
        assert_eq!(p.lines[0].check, Check::Command("one\ntwo\nthree".into()));
        assert_eq!(read(DONE_WHEN).lines.len(), 2);
        assert_eq!(read(CHOSE).chose.len(), 1);
    }
}
