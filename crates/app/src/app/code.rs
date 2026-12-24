//! Just enough colouring to make code readable in a diff, and to show the
//! simple Markdown agents write.

use super::look::*;
use gpui_kit::*;
use std::ops::Range;

const WORDS: &[&str] = &[
    "as",
    "async",
    "await",
    "break",
    "case",
    "class",
    "const",
    "continue",
    "def",
    "default",
    "do",
    "else",
    "elsif",
    "end",
    "enum",
    "export",
    "extends",
    "false",
    "fn",
    "for",
    "from",
    "function",
    "if",
    "impl",
    "import",
    "in",
    "interface",
    "let",
    "match",
    "mod",
    "module",
    "mut",
    "new",
    "nil",
    "null",
    "pub",
    "return",
    "scope",
    "self",
    "static",
    "struct",
    "switch",
    "this",
    "throw",
    "trait",
    "true",
    "try",
    "type",
    "unless",
    "use",
    "var",
    "when",
    "while",
    "yield",
    "belongs_to",
    "has_many",
    "retry_on",
    "require",
];

fn ink(hex: u32) -> HighlightStyle {
    HighlightStyle {
        color: Some(c(hex)),
        ..Default::default()
    }
}

/// A line of code with nothing hidden, coloured.
pub fn line(text: &str) -> StyledText {
    let text = super::parts::exact(text);
    let marks = colour(&text);
    StyledText::new(text).with_highlights(marks)
}

/// Strings, comments, words and numbers.
pub fn colour(text: &str) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut out = Vec::new();
    // A minified line is one nobody reads: leave it plain.
    if text.len() > 2_000 {
        return out;
    }
    let b = text.as_bytes();
    let first = text.trim_start();
    if first.starts_with("# ") || first.starts_with("//") {
        return vec![(text.len() - first.len()..text.len(), ink(DIM))];
    }
    let mut i = 0;
    while i < b.len() {
        let ch = b[i];
        if ch == b'"' || ch == b'`' || (ch == b'\'' && text[i + 1..].contains('\'')) {
            let mut j = i + 1;
            while j < b.len() && b[j] != ch {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            // Escapes can step past the end or into a wide character.
            let mut j = (j + 1).min(b.len());
            while !text.is_char_boundary(j) {
                j += 1;
            }
            out.push((i..j, ink(0x9bd48bff)));
            i = j;
        } else if ch == b'/' && b.get(i + 1) == Some(&b'/') && (i == 0 || b[i - 1] == b' ') {
            out.push((i..b.len(), ink(DIM)));
            break;
        } else if ch.is_ascii_alphabetic() || ch == b'_' {
            let j = i + b[i..]
                .iter()
                .take_while(|x| x.is_ascii_alphanumeric() || **x == b'_')
                .count();
            if WORDS.contains(&&text[i..j]) {
                out.push((i..j, ink(0xd58cf2ff)));
            } else if b.get(j) == Some(&b'(') {
                out.push((i..j, ink(0x7db5ffff)));
            }
            i = j;
        } else if ch.is_ascii_digit() {
            let j = i + b[i..]
                .iter()
                .take_while(|x| x.is_ascii_digit() || matches!(x, b'_' | b'.'))
                .count();
            out.push((i..j, ink(0xf0b26eff)));
            i = j;
        } else if ch == b':'
            && b.get(i + 1).is_some_and(|x| x.is_ascii_lowercase())
            && (i == 0 || matches!(b[i - 1], b' ' | b'('))
        {
            let j = i
                + 1
                + b[i + 1..]
                    .iter()
                    .take_while(|x| x.is_ascii_alphanumeric() || **x == b'_')
                    .count();
            out.push((i..j, ink(0xf0b26eff)));
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

pub enum Block {
    Text(String, Vec<(Range<usize>, HighlightStyle)>),
    Heading(String),
    Code(String),
}

/// Paragraphs, lists, headings, fenced code, `code` and **bold**. Anything else stays as written.
pub fn blocks(text: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut code: Option<String> = None;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            match code.take() {
                Some(done) => out.push(Block::Code(done)),
                None => code = Some(String::new()),
            }
        } else if let Some(open) = &mut code {
            if !open.is_empty() {
                open.push('\n');
            }
            open.push_str(line);
        } else if line.trim().is_empty() {
            continue;
        } else if line.starts_with('#') && line.trim_start_matches('#').starts_with(' ') {
            out.push(Block::Heading(line.trim_start_matches('#').trim().into()));
        } else {
            let (plain, marks) = inline(line);
            out.push(Block::Text(plain, marks));
        }
    }
    if let Some(open) = code {
        out.push(Block::Code(open));
    }
    out
}

pub fn inline(line: &str) -> (String, Vec<(Range<usize>, HighlightStyle)>) {
    let body = line.trim_start();
    let mut plain = " ".repeat(line.len() - body.len());
    let mut rest = match body.strip_prefix("- ").or_else(|| body.strip_prefix("* ")) {
        Some(item) => {
            plain.push_str("•  ");
            item
        }
        None => body,
    };
    let mut marks = Vec::new();
    while let Some(at) = rest.find(['`', '*']) {
        let mark = if rest[at..].starts_with('`') {
            "`"
        } else if rest[at..].starts_with("**") {
            "**"
        } else {
            plain.push_str(&rest[..=at]);
            rest = &rest[at + 1..];
            continue;
        };
        plain.push_str(&rest[..at]);
        let inner = &rest[at + mark.len()..];
        match inner.find(mark).filter(|n| *n > 0) {
            Some(n) => {
                let start = plain.len();
                plain.push_str(&inner[..n]);
                let style = if mark == "`" {
                    HighlightStyle {
                        color: Some(c(0xb4d0ffff)),
                        ..Default::default()
                    }
                } else {
                    HighlightStyle {
                        font_weight: Some(FontWeight::SEMIBOLD),
                        ..Default::default()
                    }
                };
                marks.push((start..plain.len(), style));
                rest = &inner[n + mark.len()..];
            }
            None => {
                plain.push_str(mark);
                rest = inner;
            }
        }
    }
    plain.push_str(rest);
    (plain, marks)
}

#[cfg(test)]
mod tests {
    use super::*;

    // `gpui_kit::*` also brings a `test` macro into scope.
    #[core::prelude::v1::test]
    fn inline_marks_survive_odd_input() {
        assert_eq!(inline("- use `a*b` **now**").0, "•  use a*b now");
        assert_eq!(inline("2 * 3 ** 4 `open").0, "2 * 3 ** 4 `open");
        assert_eq!(inline("``").0, "``");
    }

    #[core::prelude::v1::test]
    fn colouring_never_splits_a_character() {
        for text in ["\"a\\é\" 1", "'", "\"\\", "x = 'é' // ü", "é\"é"] {
            for (range, _) in colour(text) {
                assert!(text.get(range).is_some(), "{text}");
            }
        }
    }
}
