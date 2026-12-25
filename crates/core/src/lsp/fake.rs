//! A small language server that stands in for the real ones in tests. Costs nothing, starts at
//! once, and behaves the same for every language.
//!
//! - A line holding `ERROR` is an error there, one holding `WARN` a warning. Messages start with
//!   the server's name, so a test can tell which server spoke.
//! - Hover names the word under the position.
//! - A definition is a line `fn NAME`, `function NAME`, `def NAME` or `const NAME`, in any file of
//!   the folder. Callers are uses `NAME(` in the function they are in.
//! - Renaming `escape` also edits a file outside the folder.
//! - A server named with `ruby` has no call hierarchy, only references.
//! - One named with `broken`, or run with FAKE_LSP_BROKEN, writes to stderr and ends at once.
//!
//! With FAKE_LSP_PIDS set, it writes its pid and its `initialize` params into that folder.

use super::{receive, write_message};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};

struct Fake {
    name: String,
    root: Option<PathBuf>,
    docs: BTreeMap<String, String>,
}

pub fn serve(name: &str, input: impl Read, mut output: impl Write) {
    if name.contains("broken") || std::env::var_os("FAKE_LSP_BROKEN").is_some() {
        eprintln!("{name}: could not load the toolchain");
        return;
    }
    let mut fake = Fake { name: name.to_string(), root: None, docs: BTreeMap::new() };
    let mut input = BufReader::new(input);
    while let Some(m) = receive(&mut input) {
        let method = m["method"].as_str().unwrap_or("");
        let params = &m["params"];
        let reply = match method {
            "initialize" => {
                fake.root = params["rootUri"].as_str().and_then(super::path_of);
                if let Some(dir) = std::env::var_os("FAKE_LSP_PIDS") {
                    let pid = std::process::id();
                    let _ = fs::write(Path::new(&dir).join(format!("{name}-{pid}")), pid.to_string());
                    let _ = fs::write(Path::new(&dir).join(format!("{name}-{pid}.init.json")), params.to_string());
                }
                // Real servers ask things of the client too.
                let _ = write_message(&mut output, &json!({ "jsonrpc": "2.0", "id": "p1", "method": "window/workDoneProgress/create", "params": { "token": "x" } }));
                let mut caps = json!({
                    "textDocumentSync": 1,
                    "hoverProvider": true,
                    "definitionProvider": true,
                    "referencesProvider": true,
                    "renameProvider": true,
                    "callHierarchyProvider": true
                });
                if name.contains("ruby") {
                    caps["callHierarchyProvider"] = json!(false);
                }
                Some(json!({ "capabilities": caps, "serverInfo": { "name": name } }))
            }
            "textDocument/didOpen" => {
                let uri = params["textDocument"]["uri"].as_str().unwrap_or("").to_string();
                fake.docs.insert(uri.clone(), params["textDocument"]["text"].as_str().unwrap_or("").to_string());
                fake.publish(&uri, &mut output);
                None
            }
            "textDocument/didChange" => {
                let uri = params["textDocument"]["uri"].as_str().unwrap_or("").to_string();
                if let Some(text) = params["contentChanges"].as_array().and_then(|c| c.last()).and_then(|c| c["text"].as_str()) {
                    fake.docs.insert(uri.clone(), text.to_string());
                }
                fake.publish(&uri, &mut output);
                None
            }
            "textDocument/didClose" => {
                fake.docs.remove(params["textDocument"]["uri"].as_str().unwrap_or(""));
                None
            }
            "textDocument/hover" => {
                let word = fake.word(params);
                Some(if word.is_empty() {
                    Value::Null
                } else {
                    json!({ "contents": { "kind": "markdown", "value": format!("```\nfn {word}\n```\n{}", fake.name) } })
                })
            }
            "textDocument/definition" => {
                let word = fake.word(params);
                Some(json!(fake.definition(&word).map(|(uri, r)| json!([{ "uri": uri, "range": r }])).unwrap_or(json!([]))))
            }
            "textDocument/prepareCallHierarchy" => {
                let word = fake.word(params);
                Some(match fake.definition(&word) {
                    Some((uri, r)) => json!([{ "name": word, "kind": 12, "uri": uri, "range": r, "selectionRange": r }]),
                    None => json!([]),
                })
            }
            "callHierarchy/incomingCalls" => {
                let word = params["item"]["name"].as_str().unwrap_or("").to_string();
                let mut by: BTreeMap<(String, String), Vec<Value>> = BTreeMap::new();
                for (uri, line, col, len) in fake.uses(&word, true) {
                    let text = fake.text(&uri);
                    let caller = text.lines().take(line + 1).collect::<Vec<_>>().iter().rev().find_map(|l| def_name(l)).unwrap_or_default();
                    by.entry((uri, caller)).or_default().push(span(line, col, len));
                }
                Some(json!(by
                    .into_iter()
                    .map(|((uri, name), ranges)| json!({
                        "from": { "name": name, "kind": 12, "uri": uri, "range": ranges[0], "selectionRange": ranges[0] },
                        "fromRanges": ranges
                    }))
                    .collect::<Vec<_>>()))
            }
            "textDocument/references" => {
                let word = fake.word(params);
                Some(json!(fake.uses(&word, false).into_iter().map(|(uri, line, col, len)| json!({ "uri": uri, "range": span(line, col, len) })).collect::<Vec<_>>()))
            }
            "textDocument/rename" => {
                let word = fake.word(params);
                let to = params["newName"].as_str().unwrap_or("");
                let mut changes: BTreeMap<String, Vec<Value>> = BTreeMap::new();
                for (uri, line, col, len) in fake.all(&word) {
                    changes.entry(uri).or_default().push(json!({ "range": span(line, col, len), "newText": to }));
                }
                if word == "escape"
                    && let Some(root) = &fake.root
                {
                    let outside = super::uri_of(&root.parent().unwrap_or(root).join("outside.rs"));
                    changes.insert(outside, vec![json!({ "range": span(0, 0, 0), "newText": to })]);
                }
                Some(json!({ "changes": changes }))
            }
            "shutdown" => Some(Value::Null),
            "exit" => return,
            _ => None,
        };
        if let (Some(result), Some(id)) = (reply, m.get("id")) {
            if write_message(&mut output, &json!({ "jsonrpc": "2.0", "id": id, "result": result })).is_err() {
                return;
            }
        } else if m.get("id").is_some() && m.get("method").is_some() && m.get("result").is_none() {
            let _ = write_message(&mut output, &json!({ "jsonrpc": "2.0", "id": m["id"], "result": null }));
        }
    }
}

fn span(line: usize, col: usize, len: usize) -> Value {
    json!({ "start": { "line": line, "character": col }, "end": { "line": line, "character": col + len } })
}

fn utf16(s: &str) -> usize {
    s.encode_utf16().count()
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The name a line defines, if it defines one.
fn def_name(line: &str) -> Option<String> {
    for key in ["fn ", "function ", "def ", "const "] {
        let mut from = 0;
        while let Some(at) = line[from..].find(key) {
            let start = from + at;
            let before_ok = start == 0 || !line[..start].ends_with(is_word);
            let rest = &line[start + key.len()..];
            let name: String = rest.chars().take_while(|c| is_word(*c)).collect();
            if before_ok && !name.is_empty() {
                return Some(name);
            }
            from = start + key.len();
        }
    }
    None
}

impl Fake {
    fn publish(&self, uri: &str, out: &mut impl Write) {
        let text = self.docs.get(uri).cloned().unwrap_or_default();
        let mut list = vec![];
        for (n, line) in text.lines().enumerate() {
            for (mark, severity, message) in [("ERROR", 1, "expected item, found `ERROR`"), ("WARN", 2, "unused")] {
                if let Some(at) = line.find(mark) {
                    list.push(json!({
                        "range": span(n, utf16(&line[..at]), mark.len()),
                        "severity": severity,
                        "source": self.name,
                        "message": format!("{}: {message}", self.name)
                    }));
                }
            }
        }
        let _ = write_message(out, &json!({ "jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": { "uri": uri, "diagnostics": list } }));
    }

    fn text(&self, uri: &str) -> String {
        self.docs
            .get(uri)
            .cloned()
            .or_else(|| fs::read_to_string(super::path_of(uri)?).ok())
            .unwrap_or_default()
    }

    fn word(&self, params: &Value) -> String {
        let text = self.text(params["textDocument"]["uri"].as_str().unwrap_or(""));
        let line_no = params["position"]["line"].as_u64().unwrap_or(0) as usize;
        let col = params["position"]["character"].as_u64().unwrap_or(0) as usize;
        let Some(line) = text.lines().nth(line_no) else { return String::new() };
        let chars: Vec<char> = line.chars().collect();
        let mut units = 0;
        let mut at = chars.len();
        for (i, c) in chars.iter().enumerate() {
            if units >= col {
                at = i;
                break;
            }
            units += c.len_utf16();
        }
        let mut start = at;
        while start > 0 && is_word(chars[start - 1]) {
            start -= 1;
        }
        let mut end = at;
        while end < chars.len() && is_word(chars[end]) {
            end += 1;
        }
        chars[start..end].iter().collect()
    }

    /// Every file of the folder by URI, open ones as they are open.
    fn files(&self) -> Vec<String> {
        let mut out: Vec<String> = self.docs.keys().cloned().collect();
        let Some(root) = &self.root else { return out };
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "target" | "bin") {
                    continue;
                }
                let path = e.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    let uri = super::uri_of(&path);
                    if !out.contains(&uri) {
                        out.push(uri);
                    }
                }
            }
        }
        out.sort();
        out
    }

    /// Every whole-word use of a name: URI, line, UTF-16 column, length.
    fn all(&self, word: &str) -> Vec<(String, usize, usize, usize)> {
        let mut out = vec![];
        if word.is_empty() {
            return out;
        }
        for uri in self.files() {
            for (n, line) in self.text(&uri).lines().enumerate() {
                let mut from = 0;
                while let Some(at) = line[from..].find(word) {
                    let start = from + at;
                    let end = start + word.len();
                    if !line[..start].ends_with(is_word) && !line[end..].starts_with(is_word) {
                        out.push((uri.clone(), n, utf16(&line[..start]), utf16(word)));
                    }
                    from = end;
                }
            }
        }
        out
    }

    fn definition(&self, word: &str) -> Option<(String, Value)> {
        self.all(word).into_iter().find_map(|(uri, line, col, len)| {
            let text = self.text(&uri);
            (def_name(text.lines().nth(line)?)? == word).then(|| (uri, span(line, col, len)))
        })
    }

    /// Uses that are not the definition. With `calls`, only those followed by `(`.
    fn uses(&self, word: &str, calls: bool) -> Vec<(String, usize, usize, usize)> {
        let def = self.definition(word);
        self.all(word)
            .into_iter()
            .filter(|(uri, line, col, _)| {
                let at_def = def.as_ref().is_some_and(|(u, r)| {
                    u == uri && r["start"]["line"].as_u64() == Some(*line as u64) && r["start"]["character"].as_u64() == Some(*col as u64)
                });
                let text = self.text(uri);
                let l = text.lines().nth(*line).unwrap_or("");
                let after: String = l.encode_utf16().skip(col + word.encode_utf16().count()).take(1).map(|u| u as u8 as char).collect();
                !at_def && (!calls || after == "(")
            })
            .collect()
    }
}

/// Servers for these languages that run on threads of this process, for [`super::Config::serve`].
/// Any other language has none.
pub fn local(languages: &'static [super::Language]) -> super::Serve {
    std::sync::Arc::new(move |language, _root| {
        if !languages.contains(&language) {
            return None;
        }
        let (from_server, to_client) = std::io::pipe().ok()?;
        let (from_client, to_server) = std::io::pipe().ok()?;
        let name = language.program();
        std::thread::spawn(move || serve(name, from_client, to_client));
        Some((Box::new(from_server) as Box<dyn Read + Send>, Box::new(to_server) as Box<dyn Write + Send>))
    })
}
