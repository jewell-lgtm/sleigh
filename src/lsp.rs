//! `sleigh lsp`: a language server over stdio.
//!
//! Diagnostics: syntax errors as you type; on open and save the file's tests run in a child
//! process (so a runaway loop cannot hang the editor) and failures are reported on their lines.
//! Also hover, go to definition, completion, signature help, document symbols, references and
//! highlights. Everything is per file and by name: there is no type or scope analysis.
//!
//! Docs for built-ins come from the book's reference tables, embedded at build time, so the
//! server and the book cannot disagree.

use crate::interp::Interp;
use crate::lexer::{self, Tok};
use regex::Regex;
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const REFERENCE: &str = include_str!("../book/src/a-reference.md");
const PRELUDE: &str = include_str!("prelude.slg");
const TEST_TIMEOUT: Duration = Duration::from_secs(5);

const KEYWORDS: &[(&str, &str)] = &[
    ("fn", "`fn name(params) = expr` or `fn name(params) { ... }`. Several definitions of one name are overloads, picked by pattern."),
    ("memo", "`memo fn`: results are cached by argument values."),
    ("type", "`type Shape = Circle(int) | Dot`: a sum type and its constructors."),
    ("test", "`test expr` or `test \"name\" { ... }`: runs before main; must be true."),
    ("match", "`match x { case pattern => ... }`. Without a subject it is a one-argument function."),
    ("case", "One arm of a `match`: `case pattern if guard => result`."),
    ("if", "`if cond { a } else { b }` is an expression."),
    ("else", "The other branch of an `if`."),
    ("for", "`for pattern in xs { ... }`, or a clause in a comprehension."),
    ("in", "`x in xs`: membership in a list, set, map (keys), string or range. `x !in xs` negates."),
    ("var", "`var x = e`: a binding that can be reassigned and updated in place."),
    ("while", "`while cond { ... }`"),
    ("break", "Leave the nearest loop."),
    ("continue", "Skip to the next pass of the nearest loop."),
    ("return", "`return value`: leave the enclosing fn, even from inside a block."),
    ("it", "The argument of a block that names no parameters."),
    ("true", "bool"),
    ("false", "bool"),
];

// ---------- diagnostics ----------

#[derive(Debug, Clone)]
pub struct Diag {
    /// 1-based; col 0 means the whole line
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

/// "12:5: expected ')'" or "12: bad pattern" from the lexer and parser.
fn parse_diag(e: &str) -> Diag {
    let re = Regex::new(r"^(\d+)(?::(\d+))?: (?s)(.*)$").unwrap();
    match re.captures(e) {
        Some(c) => Diag {
            line: c[1].parse().unwrap_or(1),
            col: c.get(2).map_or(0, |m| m.as_str().parse().unwrap_or(0)),
            msg: c[3].to_string(),
        },
        None => Diag { line: 1, col: 0, msg: e.to_string() },
    }
}

/// "line 7: unknown name 'x'" from the interpreter; `fallback` when it names no line.
fn runtime_diag(e: &str, fallback: usize) -> Diag {
    let re = Regex::new(r"^line (\d+): (?s)(.*)$").unwrap();
    match re.captures(e) {
        Some(c) => Diag { line: c[1].parse().unwrap_or(fallback), col: 0, msg: c[2].to_string() },
        None => Diag { line: fallback, col: 0, msg: e.to_string() },
    }
}

/// Syntax only: cheap enough for every keystroke.
pub fn check_syntax(src: &str) -> Vec<Diag> {
    let parsed = std::panic::catch_unwind(|| lexer::lex(src).and_then(|t| crate::parser::Parser::new(t).program()));
    match parsed {
        Ok(Ok(_)) => vec![],
        Ok(Err(e)) => vec![parse_diag(&e)],
        Err(_) => vec![Diag { line: 1, col: 0, msg: "the parser crashed on this file".into() }],
    }
}

/// Parse, load and run every test. This executes the program, so the server calls it in a child.
pub fn check_file(path: &Path) -> Vec<Diag> {
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => return vec![Diag { line: 1, col: 0, msg: format!("cannot read file: {}", e) }],
    };
    let items = match lexer::lex(&src).and_then(|t| crate::parser::Parser::new(t).program()) {
        Ok(i) => i,
        Err(e) => return vec![parse_diag(&e)],
    };
    let mut it = Interp::new();
    if let Err(e) = it.load_prelude().and_then(|_| it.load(items, false)) {
        return vec![runtime_diag(&e, 1)];
    }
    let mut out = Vec::new();
    for (_, body, line) in &std::mem::take(&mut it.tests) {
        match crate::run_test(&it, body) {
            Ok(None) => {}
            Ok(Some(why)) => out.push(Diag { line: *line, col: 0, msg: format!("test failed: {}", why) }),
            Err(e) => {
                let d = runtime_diag(&e, *line);
                if d.line != *line {
                    out.push(Diag { line: *line, col: 0, msg: format!("test errored at line {}: {}", d.line, d.msg) });
                }
                out.push(d);
            }
        }
    }
    out
}

pub fn diags_json(ds: &[Diag]) -> String {
    J::Array(ds.iter().map(|d| json!({"line": d.line, "col": d.col, "msg": d.msg})).collect()).to_string()
}

/// Run `sleigh <file> --diag` and collect what it reports, giving up after TEST_TIMEOUT.
fn check_in_child(path: &Path) -> Vec<Diag> {
    let note = |msg: &str| vec![Diag { line: 1, col: 0, msg: msg.to_string() }];
    let Ok(exe) = std::env::current_exe() else { return note("cannot find the sleigh binary to run tests") };
    let child = std::process::Command::new(exe)
        .arg(path)
        .arg("--diag")
        .current_dir(path.parent().unwrap_or(Path::new(".")))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return note("cannot start sleigh to run tests") };
    // drain stdout on a thread so a chatty child cannot block on a full pipe
    let mut pipe = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = pipe.read_to_string(&mut s);
        s
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > TEST_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return note("tests did not finish within 5s: not checked (run the file to see why)");
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(15)),
            Err(_) => return note("lost track of the test run"),
        }
    }
    let text = reader.join().unwrap_or_default();
    // the report is the last line: anything the program printed to stdout comes before it
    let Some(Ok(J::Array(items))) = text.lines().last().map(serde_json::from_str::<J>) else {
        return note("sleigh crashed while running this file's tests");
    };
    items
        .iter()
        .map(|d| Diag {
            line: d["line"].as_u64().unwrap_or(1) as usize,
            col: d["col"].as_u64().unwrap_or(0) as usize,
            msg: d["msg"].as_str().unwrap_or("").to_string(),
        })
        .collect()
}

// ---------- what the server knows about names ----------

#[derive(Clone)]
struct Def {
    line: usize, // 0-based
    col: usize,  // 0-based, in chars
    /// the definition line(s) with the comment block above
    doc: String,
}

struct Docs {
    /// built-in name -> (signature, meaning) rows of the reference
    builtins: BTreeMap<String, Vec<(String, String)>>,
    prelude: Vec<String>,
    prelude_path: Option<PathBuf>,
}

impl Docs {
    fn load() -> Docs {
        let mut builtins: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        let row = Regex::new(r"^\|\s*(.+?)\s*\|\s*(.*?)\s*\|\s*$").unwrap();
        let chunk = Regex::new(r"`([^`]+)`").unwrap();
        let named = Regex::new(r"^([a-z][A-Za-z0-9]*)(\(|$)").unwrap();
        let mut in_functions = false;
        for line in REFERENCE.lines() {
            if let Some(h) = line.strip_prefix("## ") {
                in_functions = !matches!(h.trim(), "Syntax at a glance" | "Operators" | "State" | "Types for parameters");
            }
            let Some(c) = row.captures(line) else { continue };
            if !in_functions || c[1].starts_with("---") {
                continue;
            }
            let meaning = c[2].replace("\\|", "|").replace("**(prelude)**", "").trim().to_string();
            let sig = c[1].replace("\\|", "|").replace("**(prelude)**", "").trim().to_string();
            for ch in chunk.captures_iter(&c[1]) {
                if let Some(n) = named.captures(&ch[1]) {
                    let rows = builtins.entry(n[1].to_string()).or_default();
                    if !rows.iter().any(|(s, _)| *s == sig) {
                        rows.push((sig.clone(), meaning.clone()));
                    }
                }
            }
        }
        // the state builtins live in a table of forms, not functions
        for (n, sig, m) in [
            ("push", "`push(xs, a, b, ...)`", "append to a list; add to a set or heap. Changes the var in place"),
            ("pop", "`pop(xs)`", "remove and return: a list's last, a set's or heap's smallest, a map's smallest (key, value)"),
            ("shift", "`shift(xs)`", "remove and return a list's first. Moves the rest, so keep it for short lists"),
        ] {
            builtins.entry(n.to_string()).or_default().push((sig.to_string(), m.to_string()));
        }
        // a copy of the prelude on disk, so "go to definition" has somewhere to go
        let prelude_path = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache/sleigh/prelude.slg")).filter(|p| {
            p.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok())
                && (std::fs::read_to_string(p).is_ok_and(|s| s == PRELUDE) || std::fs::write(p, PRELUDE).is_ok())
        });
        Docs { builtins, prelude: PRELUDE.lines().map(String::from).collect(), prelude_path }
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The identifier around a char column, with the column it starts at.
fn word_at(line: &str, col: usize) -> Option<(String, usize)> {
    let cs: Vec<char> = line.chars().collect();
    let mut a = col.min(cs.len());
    if a == cs.len() || !is_word(cs[a]) {
        // just past the end of a word still counts
        if a == 0 || !is_word(cs[a - 1]) {
            return None;
        }
        a -= 1;
    }
    let mut b = a;
    while a > 0 && is_word(cs[a - 1]) {
        a -= 1;
    }
    while b < cs.len() && is_word(cs[b]) {
        b += 1;
    }
    Some((cs[a..b].iter().collect(), a))
}

fn char_col(line: &str, byte: usize) -> usize {
    line[..byte].chars().count()
}

fn utf16_to_char(line: &str, units: usize) -> usize {
    let mut seen = 0;
    for (i, c) in line.chars().enumerate() {
        if seen >= units {
            return i;
        }
        seen += c.len_utf16();
    }
    line.chars().count()
}

fn char_to_utf16(line: &str, chars: usize) -> usize {
    line.chars().take(chars).map(char::len_utf16).sum()
}

/// Top-level definitions of `name`: fns (every overload), types, constructors, bindings.
fn top_defs(lines: &[String], name: &str) -> Vec<Def> {
    let n = regex::escape(name);
    let pats = [
        format!(r"^\s*(?:memo\s+)?fn\s+({})\s*\(", n),
        format!(r"^(?:var\s+)?({})\s*=[^=>]", n),
        format!(r"^\s*type\s+({})\b", n),
        format!(r"^\s*(?:type\s+\w+\s*=|\|).*?\b({})\b", n),
    ];
    let upper = name.chars().next().is_some_and(char::is_uppercase);
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        for (k, p) in pats.iter().enumerate() {
            // constructors are capitalised; don't mistake a type's field types for definitions
            if k == 3 && !upper {
                continue;
            }
            if let Some(c) = Regex::new(p).unwrap().captures(line) {
                let m = c.get(1).unwrap();
                let mut from = i;
                while from > 0 && lines[from - 1].trim_start().starts_with('#') {
                    from -= 1;
                }
                out.push(Def { line: i, col: char_col(line, m.start()), doc: lines[from..=i].join("\n") });
                break;
            }
        }
    }
    out
}

/// The nearest line at or above `from` that binds `name` as a local: an assignment, a `var`,
/// a `for` pattern, a block or fn parameter, or a `case` pattern.
fn local_def(lines: &[String], name: &str, from: usize) -> Option<Def> {
    let n = regex::escape(name);
    let pats = [
        format!(r"^\s*(?:var\s+)?[\w\s,()\[\]]*?\b({})\b[\w\s,()\[\]]*=[^=>]", n),
        format!(r"\bfor\s+[^{{]*?\b({})\b[^{{]*?\bin\b", n),
        format!(r"\{{\s*[\w\s,()\[\]:]*?\b({})\b[\w\s,()\[\]:]*=>", n),
        format!(r"\bfn\b[^=]*?\(.*?\b({})\b", n),
        format!(r"\bcase\b.*?[\s(\[,{{]({})\b.*=>", n),
    ];
    for i in (0..=from.min(lines.len().saturating_sub(1))).rev() {
        let line = &lines[i];
        let code = line.split(" #").next().unwrap_or(line);
        for p in &pats {
            if let Some(c) = Regex::new(p).unwrap().captures(code) {
                let m = c.get(1).unwrap();
                return Some(Def { line: i, col: char_col(line, m.start()), doc: line.trim().to_string() });
            }
        }
        // a fn's parameters do not reach past its header
        if i < from && Regex::new(r"^\s*(?:memo\s+)?fn\b").unwrap().is_match(line) && !line.starts_with(' ') {
            break;
        }
    }
    None
}

/// Every place an identifier is written, skipping strings and comments.
fn occurrences(text: &str, name: &str) -> Vec<(usize, usize)> {
    match lexer::lex(text) {
        Ok(toks) => toks
            .iter()
            .filter(|t| matches!(&t.tok, Tok::Ident(n) if n == name))
            .map(|t| (t.line - 1, t.col - 1))
            .collect(),
        // unlexable (say, an open string): fall back to whole-word matches
        Err(_) => {
            let re = Regex::new(&format!(r"\b{}\b", regex::escape(name))).unwrap();
            text.lines().enumerate().flat_map(|(i, l)| re.find_iter(l).map(move |m| (i, char_col(l, m.start()))).collect::<Vec<_>>()).collect()
        }
    }
}

type Pos = (usize, usize);

/// Ever larger spans around a position, innermost first: the word, the string, each pair of
/// brackets (contents, then with the brackets), the line, the top-level item, the file.
fn selection_chain(lines: &[String], at: Pos) -> Vec<(Pos, Pos)> {
    let mut cands: Vec<(Pos, Pos)> = Vec::new();
    let text = lines.get(at.0).map(String::as_str).unwrap_or("");
    if let Some((w, start)) = word_at(text, at.1) {
        cands.push(((at.0, start), (at.0, start + w.chars().count())));
    }
    // brackets and strings, skipping comments
    let mut stack: Vec<Pos> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let cs: Vec<char> = line.chars().collect();
        let mut j = 0;
        while j < cs.len() {
            match cs[j] {
                '#' => break,
                q @ ('"' | '\'') => {
                    let open = j;
                    j += 1;
                    while j < cs.len() && cs[j] != q {
                        j += if cs[j] == '\\' { 2 } else { 1 };
                    }
                    // an apostrophe with no partner on the line is not a char literal
                    if j >= cs.len() {
                        j = if q == '"' { cs.len() } else { open };
                    } else {
                        cands.push(((i, open + 1), (i, j)));
                        cands.push(((i, open), (i, j + 1)));
                    }
                }
                '(' | '[' | '{' => stack.push((i, j)),
                ')' | ']' | '}' => {
                    if let Some(open) = stack.pop() {
                        cands.push(((open.0, open.1 + 1), (i, j)));
                        cands.push((open, (i, j + 1)));
                    }
                }
                _ => {}
            }
            j += 1;
        }
    }
    let indent = text.chars().take_while(|c| c.is_whitespace()).count();
    cands.push(((at.0, indent), (at.0, text.trim_end().chars().count())));
    let starts_item = |l: &String| l.chars().next().is_some_and(|c| !c.is_whitespace() && !"})]".contains(c));
    let from = (0..=at.0.min(lines.len().saturating_sub(1))).rev().find(|i| starts_item(&lines[*i])).unwrap_or(0);
    let mut to = (at.0 + 1..lines.len()).find(|i| starts_item(&lines[*i])).unwrap_or(lines.len());
    while to > from + 1 && lines[to - 1].trim().is_empty() {
        to -= 1;
    }
    let eol = |i: usize| (i, lines.get(i).map_or(0, |l| l.chars().count()));
    cands.push(((from, 0), eol(to.saturating_sub(1))));
    cands.push(((0, 0), eol(lines.len().saturating_sub(1))));

    cands.retain(|(a, b)| *a <= at && at <= *b && a < b);
    cands.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    let mut chain: Vec<(Pos, Pos)> = Vec::new();
    for c in cands {
        match chain.last() {
            Some(last) if !(c.0 <= last.0 && last.1 <= c.1 && c != *last) => {}
            _ => chain.push(c),
        }
    }
    chain
}

// ---------- the server ----------

struct Doc {
    lines: Vec<String>,
    /// what the last test run found, shown again while the file still parses
    last_run: Vec<Diag>,
}

struct Server {
    out: Arc<Mutex<std::io::Stdout>>,
    docs: HashMap<String, Doc>,
    known: Docs,
}

fn send(out: &Mutex<std::io::Stdout>, msg: &J) {
    let body = msg.to_string();
    let mut o = out.lock().unwrap();
    let _ = write!(o, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = o.flush();
}

fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let p = uri.strip_prefix("file://")?;
    // percent-decoding, enough for spaces and the like
    let mut out = Vec::new();
    let b = p.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&p[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    Some(PathBuf::from(String::from_utf8(out).ok()?))
}

fn range(lines: &[String], line: usize, col: usize, len: usize) -> J {
    let text = lines.get(line).map(String::as_str).unwrap_or("");
    json!({
        "start": {"line": line, "character": char_to_utf16(text, col)},
        "end": {"line": line, "character": char_to_utf16(text, col + len)},
    })
}

fn diag_json(lines: &[String], d: &Diag) -> J {
    let line = d.line.saturating_sub(1).min(lines.len().saturating_sub(1));
    let text = lines.get(line).map(String::as_str).unwrap_or("");
    let total = text.chars().count();
    let (col, len) = if d.col > 0 {
        ((d.col - 1).min(total), 1)
    } else {
        let lead = total - text.trim_start().chars().count();
        (lead, text.trim().chars().count().max(1))
    };
    json!({"range": range(lines, line, col, len), "severity": 1, "source": "sleigh", "message": d.msg})
}

impl Server {
    fn publish(out: &Mutex<std::io::Stdout>, uri: &str, lines: &[String], ds: &[Diag]) {
        let items: Vec<J> = ds.iter().map(|d| diag_json(lines, d)).collect();
        send(out, &json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"uri": uri, "diagnostics": items}}));
    }

    fn set_text(&mut self, uri: &str, text: &str) {
        let lines: Vec<String> = text.lines().map(String::from).collect();
        let last_run = self.docs.remove(uri).map(|d| d.last_run).unwrap_or_default();
        let syntax = check_syntax(text);
        // while typing, a syntax error replaces the last test results; otherwise they stay up
        Self::publish(&self.out, uri, &lines, if syntax.is_empty() { &last_run } else { &syntax });
        self.docs.insert(uri.to_string(), Doc { lines, last_run });
    }

    /// Run the saved file's tests off the main loop and report when they finish.
    fn run_tests(&mut self, uri: &str) {
        let Some(path) = uri_to_path(uri) else { return };
        let Some(doc) = self.docs.get(uri) else { return };
        if !check_syntax(&doc.lines.join("\n")).is_empty() {
            return;
        }
        let ds = check_in_child(&path);
        let doc = self.docs.get_mut(uri).unwrap();
        doc.last_run = ds;
        Self::publish(&self.out, uri, &doc.lines, &doc.last_run);
    }

    fn cursor(&self, p: &J) -> Option<(&Doc, String, usize, usize)> {
        let doc = self.docs.get(p["textDocument"]["uri"].as_str()?)?;
        let line = p["position"]["line"].as_u64()? as usize;
        let text = doc.lines.get(line)?;
        let col = utf16_to_char(text, p["position"]["character"].as_u64()? as usize);
        let (word, start) = word_at(text, col)?;
        Some((doc, word, line, start))
    }

    fn definition(&self, p: &J) -> J {
        let Some((doc, word, line, _)) = self.cursor(p) else { return J::Null };
        let uri = p["textDocument"]["uri"].as_str().unwrap_or("");
        let here = |d: &Def| json!({"uri": uri, "range": range(&doc.lines, d.line, d.col, word.chars().count())});
        if let Some(d) = local_def(&doc.lines, &word, line) {
            return here(&d);
        }
        let tops = top_defs(&doc.lines, &word);
        if !tops.is_empty() {
            return J::Array(tops.iter().map(here).collect());
        }
        if let Some(path) = &self.known.prelude_path {
            let defs = top_defs(&self.known.prelude, &word);
            let uri = format!("file://{}", path.display());
            return J::Array(
                defs.iter().map(|d| json!({"uri": uri, "range": range(&self.known.prelude, d.line, d.col, word.chars().count())})).collect(),
            );
        }
        J::Null
    }

    /// Markdown describing a name: your definition, else the prelude's, plus the reference rows.
    fn describe(&self, doc: &Doc, word: &str, line: usize) -> Option<String> {
        let mut parts: Vec<String> = Vec::new();
        let code = |s: &str| format!("```sleigh\n{}\n```", s);
        let tops = top_defs(&doc.lines, word);
        if !tops.is_empty() {
            parts.push(code(&tops.iter().map(|d| d.doc.clone()).collect::<Vec<_>>().join("\n")));
        } else if let Some(d) = local_def(&doc.lines, word, line) {
            parts.push(code(&d.doc));
        } else {
            let pre = top_defs(&self.known.prelude, word);
            if !pre.is_empty() {
                parts.push(format!("{}\n\n*prelude*", code(&pre.iter().map(|d| d.doc.clone()).collect::<Vec<_>>().join("\n"))));
            }
        }
        if let Some(rows) = self.known.builtins.get(word) {
            parts.push(rows.iter().map(|(s, m)| format!("{} — {}", s, m)).collect::<Vec<_>>().join("\n\n"));
        }
        if let Some((_, d)) = KEYWORDS.iter().find(|(k, _)| *k == word) {
            parts.push(d.to_string());
        }
        if parts.is_empty() { None } else { Some(parts.join("\n\n---\n\n")) }
    }

    fn hover(&self, p: &J) -> J {
        let Some((doc, word, line, start)) = self.cursor(p) else { return J::Null };
        match self.describe(doc, &word, line) {
            Some(md) => json!({"contents": {"kind": "markdown", "value": md}, "range": range(&doc.lines, line, start, word.chars().count())}),
            None => J::Null,
        }
    }

    fn completion(&self, p: &J) -> J {
        let Some(doc) = p["textDocument"]["uri"].as_str().and_then(|u| self.docs.get(u)) else { return J::Null };
        let mut items: BTreeMap<String, J> = BTreeMap::new();
        let mut add = |name: &str, kind: u32, detail: &str, docs: Option<String>| {
            items.entry(name.to_string()).or_insert_with(|| {
                let mut it = json!({"label": name, "kind": kind, "detail": detail});
                if let Some(d) = docs {
                    it["documentation"] = json!({"kind": "markdown", "value": d});
                }
                it
            });
        };
        // nearest first: this file's definitions, then the prelude, built-ins, keywords, loose words
        let fn_re = Regex::new(r"^\s*(?:memo\s+)?fn\s+([a-z_]\w*)\s*\(").unwrap();
        let bind_re = Regex::new(r"^(?:var\s+)?([a-z_]\w*)\s*=[^=>]").unwrap();
        let ctor_re = Regex::new(r"\b([A-Z]\w*)\b").unwrap();
        for line in &doc.lines {
            if let Some(c) = fn_re.captures(line) {
                add(&c[1], 3, line.trim(), None);
            } else if let Some(c) = bind_re.captures(line) {
                add(&c[1], 6, line.trim(), None);
            } else if line.trim_start().starts_with("type ") || line.trim_start().starts_with('|') {
                for c in ctor_re.captures_iter(line) {
                    add(&c[1], 20, line.trim(), None);
                }
            }
        }
        for line in &self.known.prelude {
            let name = fn_re.captures(line).or_else(|| bind_re.captures(line)).map(|c| c[1].to_string());
            if let Some(n) = name.filter(|n| !n.starts_with('_')) {
                let kind = if fn_re.is_match(line) { 3 } else { 21 };
                let docs = self.known.builtins.get(&n).map(|r| r.iter().map(|(s, m)| format!("{} — {}", s, m)).collect::<Vec<_>>().join("\n\n"));
                add(&n, kind, "prelude", docs);
            }
        }
        for (n, rows) in &self.known.builtins {
            add(n, 3, &rows[0].0.replace('`', ""), Some(rows.iter().map(|(s, m)| format!("{} — {}", s, m)).collect::<Vec<_>>().join("\n\n")));
        }
        for (k, d) in KEYWORDS {
            add(k, 14, "keyword", Some(d.to_string()));
        }
        if let Ok(toks) = lexer::lex(&doc.lines.join("\n")) {
            for t in toks {
                if let Tok::Ident(n) = t.tok {
                    if n != "_" {
                        add(&n, 6, "", None);
                    }
                }
            }
        }
        json!({"isIncomplete": false, "items": items.into_values().collect::<Vec<_>>()})
    }

    fn signature(&self, p: &J) -> J {
        let found = (|| {
            let doc = self.docs.get(p["textDocument"]["uri"].as_str()?)?;
            let line = p["position"]["line"].as_u64()? as usize;
            let text = doc.lines.get(line)?;
            let cs: Vec<char> = text.chars().take(utf16_to_char(text, p["position"]["character"].as_u64()? as usize)).collect();
            // walk left to the bracket this cursor sits inside; the word before it is the callee
            let (mut depth, mut i, mut commas) = (0, cs.len(), 0);
            while i > 0 {
                i -= 1;
                match cs[i] {
                    ')' | ']' | '}' => depth += 1,
                    '[' | '{' if depth > 0 => depth -= 1,
                    '(' if depth > 0 => depth -= 1,
                    '(' => {
                        let (name, _) = word_at(&cs[..i].iter().collect::<String>(), i)?;
                        return Some((doc, name, line, commas));
                    }
                    ',' if depth == 0 => commas += 1,
                    _ => {}
                }
            }
            None
        })();
        let Some((doc, name, line, commas)) = found else { return J::Null };
        let mut sigs: Vec<J> = Vec::new();
        for d in top_defs(&doc.lines, &name).iter().chain(top_defs(&self.known.prelude, &name).iter()) {
            let head = d.doc.lines().last().unwrap_or("").trim();
            sigs.push(json!({"label": head.split(" = ").next().unwrap_or(head).trim_end_matches('{').trim()}));
        }
        if let Some(rows) = self.known.builtins.get(&name) {
            for (s, m) in rows {
                sigs.push(json!({"label": s.replace('`', ""), "documentation": m}));
            }
        }
        let _ = line;
        if sigs.is_empty() { J::Null } else { json!({"signatures": sigs, "activeSignature": 0, "activeParameter": commas}) }
    }

    fn symbols(&self, p: &J) -> J {
        let Some(doc) = p["textDocument"]["uri"].as_str().and_then(|u| self.docs.get(u)) else { return J::Null };
        let pats = [
            (Regex::new(r"^\s*(?:memo\s+)?fn\s+([^={]+?)\s*(?:=|\{|$)").unwrap(), 12),
            (Regex::new(r"^type\s+(\w+)").unwrap(), 10),
            (Regex::new(r"^(test\b.*)$").unwrap(), 6),
            (Regex::new(r"^(?:var\s+)?([a-z_]\w*)\s*=[^=>]").unwrap(), 13),
        ];
        let mut out = Vec::new();
        for (i, line) in doc.lines.iter().enumerate() {
            for (re, kind) in &pats {
                if let Some(c) = re.captures(line) {
                    let m = c.get(1).unwrap();
                    let name: String = m.as_str().chars().take(60).collect();
                    let whole = range(&doc.lines, i, 0, line.chars().count());
                    let sel = range(&doc.lines, i, char_col(line, m.start()), m.as_str().chars().count());
                    out.push(json!({"name": name, "kind": kind, "range": whole, "selectionRange": sel}));
                    break;
                }
            }
        }
        J::Array(out)
    }

    fn references(&self, p: &J, highlight: bool) -> J {
        let Some((doc, word, _, _)) = self.cursor(p) else { return J::Null };
        let uri = p["textDocument"]["uri"].as_str().unwrap_or("");
        let len = word.chars().count();
        J::Array(
            occurrences(&doc.lines.join("\n"), &word)
                .into_iter()
                .map(|(l, c)| {
                    let r = range(&doc.lines, l, c, len);
                    if highlight { json!({"range": r, "kind": 1}) } else { json!({"uri": uri, "range": r}) }
                })
                .collect(),
        )
    }

    /// Rename within this file. A local is renamed inside its own top-level item only; a fn, type
    /// or global everywhere. Names the file does not define (built-ins, the prelude) are refused.
    fn rename(&self, p: &J) -> J {
        let Some((doc, word, line, _)) = self.cursor(p) else { return J::Null };
        let new = p["newName"].as_str().unwrap_or("");
        if !Regex::new(r"^[A-Za-z_]\w*$").unwrap().is_match(new) {
            return J::Null;
        }
        let starts_item = |l: &String| l.chars().next().is_some_and(|c| !c.is_whitespace() && !"})]#".contains(c));
        let tops = top_defs(&doc.lines, &word);
        let local = local_def(&doc.lines, &word, line).filter(|d| {
            let l = &doc.lines[d.line];
            if tops.iter().any(|t| t.line == d.line && t.col == d.col) {
                return false;
            }
            l.starts_with(char::is_whitespace) || Regex::new(r"^(?:memo\s+)?(?:fn|for|test|while|if)\b").unwrap().is_match(l)
        });
        let (from, to) = if local.is_some() {
            let from = (0..=line).rev().find(|i| starts_item(&doc.lines[*i])).unwrap_or(0);
            let to = (line + 1..doc.lines.len()).find(|i| starts_item(&doc.lines[*i])).unwrap_or(doc.lines.len());
            (from, to)
        } else if !tops.is_empty() {
            (0, doc.lines.len())
        } else {
            return J::Null;
        };
        let len = word.chars().count();
        let edits: Vec<J> = occurrences(&doc.lines.join("\n"), &word)
            .into_iter()
            .filter(|(l, _)| (from..to).contains(l))
            .map(|(l, c)| json!({"range": range(&doc.lines, l, c, len), "newText": new}))
            .collect();
        let uri = p["textDocument"]["uri"].as_str().unwrap_or("");
        json!({"changes": {uri: edits}})
    }

    fn selection_ranges(&self, p: &J) -> J {
        let Some(doc) = p["textDocument"]["uri"].as_str().and_then(|u| self.docs.get(u)) else { return J::Null };
        let to_json = |(l, c): Pos| {
            let text = doc.lines.get(l).map(String::as_str).unwrap_or("");
            json!({"line": l, "character": char_to_utf16(text, c)})
        };
        let empty = Vec::new();
        J::Array(
            p["positions"]
                .as_array()
                .unwrap_or(&empty)
                .iter()
                .map(|pos| {
                    let line = pos["line"].as_u64().unwrap_or(0) as usize;
                    let text = doc.lines.get(line).map(String::as_str).unwrap_or("");
                    let col = utf16_to_char(text, pos["character"].as_u64().unwrap_or(0) as usize);
                    let mut node = J::Null;
                    for (a, b) in selection_chain(&doc.lines, (line, col)).into_iter().rev() {
                        let range = json!({"start": to_json(a), "end": to_json(b)});
                        node = if node.is_null() { json!({"range": range}) } else { json!({"range": range, "parent": node}) };
                    }
                    if node.is_null() {
                        node = json!({"range": {"start": pos, "end": pos}});
                    }
                    node
                })
                .collect(),
        )
    }

    fn handle(&mut self, method: &str, p: &J) -> Option<J> {
        let uri = p["textDocument"]["uri"].as_str().unwrap_or("").to_string();
        Some(match method {
            "initialize" => json!({
                "capabilities": {
                    "positionEncoding": "utf-16",
                    "textDocumentSync": {"openClose": true, "change": 1, "save": true},
                    "hoverProvider": true,
                    "definitionProvider": true,
                    "completionProvider": {},
                    "signatureHelpProvider": {"triggerCharacters": ["(", ","]},
                    "documentSymbolProvider": true,
                    "referencesProvider": true,
                    "documentHighlightProvider": true,
                    "renameProvider": true,
                    "selectionRangeProvider": true,
                },
                "serverInfo": {"name": "sleigh", "version": env!("CARGO_PKG_VERSION")},
            }),
            "textDocument/didOpen" => {
                self.set_text(&uri, p["textDocument"]["text"].as_str().unwrap_or(""));
                self.run_tests(&uri);
                return None;
            }
            "textDocument/didChange" => {
                if let Some(t) = p["contentChanges"].as_array().and_then(|c| c.last()).and_then(|c| c["text"].as_str()) {
                    self.set_text(&uri, t);
                }
                return None;
            }
            "textDocument/didSave" => {
                self.run_tests(&uri);
                return None;
            }
            "textDocument/didClose" => {
                self.docs.remove(&uri);
                send(&self.out, &json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"uri": uri, "diagnostics": []}}));
                return None;
            }
            "textDocument/hover" => self.hover(p),
            "textDocument/definition" => self.definition(p),
            "textDocument/completion" => self.completion(p),
            "textDocument/signatureHelp" => self.signature(p),
            "textDocument/documentSymbol" => self.symbols(p),
            "textDocument/references" => self.references(p, false),
            "textDocument/documentHighlight" => self.references(p, true),
            "textDocument/rename" => self.rename(p),
            "textDocument/selectionRange" => self.selection_ranges(p),
            "shutdown" => J::Null,
            _ => return None,
        })
    }
}

pub fn serve() -> bool {
    let mut server = Server { out: Arc::new(Mutex::new(std::io::stdout())), docs: HashMap::new(), known: Docs::load() };
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    loop {
        // headers, then a body of Content-Length bytes
        let mut len = 0usize;
        loop {
            let mut line = String::new();
            if input.read_line(&mut line).unwrap_or(0) == 0 {
                return true;
            }
            let line = line.trim();
            if line.is_empty() {
                break;
            }
            if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                len = v.trim().parse().unwrap_or(0);
            }
        }
        let mut body = vec![0u8; len];
        if input.read_exact(&mut body).is_err() {
            return true;
        }
        let Ok(msg) = serde_json::from_slice::<J>(&body) else { continue };
        let method = msg["method"].as_str().unwrap_or("");
        if method == "exit" {
            return true;
        }
        let result = server.handle(method, &msg["params"]);
        if let Some(id) = msg.get("id") {
            let reply = match result {
                Some(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
                None => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("{} is not supported", method)}}),
            };
            send(&server.out, &reply);
        }
    }
}
