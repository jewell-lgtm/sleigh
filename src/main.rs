mod ast;
mod builtins;
mod interp;
mod lexer;
mod lsp;
mod parser;
mod value;

use ast::Expr;
use interp::Interp;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use value::Value;

/// Tree-walking recursion is deep. The stack is only reserved address space until it is touched.
const STACK_BYTES: usize = 8 << 30;

const USAGE: &str = "usage: sleigh <file.slg> [input.txt | -] [--watch] [--test]
       sleigh lsp        language server on stdin/stdout, for editors

Runs every `test`, then `main` if all pass.
`fn main(input)` gets the input file (default: input.txt next to the source file; - is stdin).
`fn main()` gets nothing: read with stdin() or read(path).";

struct Opts {
    file: PathBuf,
    input: Option<PathBuf>,
    watch: bool,
    test_only: bool,
    /// print problems (syntax, load, failing tests) as one line of JSON: what `sleigh lsp` runs
    diag: bool,
}

fn main() {
    let mut file = None;
    let mut input = None;
    let (mut watch, mut test_only, mut diag) = (false, false, false);
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--watch" | "-w" => watch = true,
            "--test" | "-t" => test_only = true,
            "--diag" => diag = true,
            "-h" | "--help" => {
                println!("{}", USAGE);
                return;
            }
            _ if file.is_none() => file = Some(PathBuf::from(a)),
            _ => input = Some(PathBuf::from(a)),
        }
    }
    let Some(file) = file else {
        eprintln!("{}", USAGE);
        std::process::exit(2);
    };
    let opts = Opts { file, input, watch, test_only, diag };
    // tree-walking recursion is deep: run on a thread with a big stack
    let child = std::thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || {
            if opts.file == Path::new("lsp") {
                lsp::serve()
            } else if opts.diag {
                println!("{}", lsp::diags_json(&lsp::check_file(&opts.file)));
                true
            } else if opts.watch {
                watch_loop(&opts)
            } else {
                run(&opts)
            }
        })
        .unwrap();
    let ok = child.join().unwrap_or(false);
    std::process::exit(if ok { 0 } else { 1 });
}

fn input_path(o: &Opts) -> PathBuf {
    o.input.clone().unwrap_or_else(|| o.file.parent().unwrap_or(Path::new(".")).join("input.txt"))
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

fn watch_loop(o: &Opts) -> bool {
    let inp = input_path(o);
    let mut last = (None, None);
    loop {
        let now = (mtime(&o.file), mtime(&inp));
        if now != last {
            last = now;
            print!("\x1b[2J\x1b[H");
            run(o);
            println!("\n\x1b[2m— watching {} (ctrl-c to quit)\x1b[0m", o.file.display());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn run(o: &Opts) -> bool {
    let t0 = Instant::now();
    let src = match std::fs::read_to_string(&o.file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read {}: {}", o.file.display(), e);
            return false;
        }
    };
    let lines: Vec<&str> = src.lines().collect();
    let name = o.file.display().to_string();

    let items = match lexer::lex(&src).and_then(|t| parser::Parser::new(t).program()) {
        Ok(i) => i,
        Err(e) => {
            println!("\x1b[31merror\x1b[0m {}:{}", name, e);
            return false;
        }
    };
    let mut it = Interp::new();
    if let Err(e) = it.load_prelude() {
        println!("\x1b[31merror\x1b[0m {}", e);
        return false;
    }
    if let Err(e) = it.load(items, false) {
        println!("\x1b[31merror\x1b[0m {}: {}", name, e);
        return false;
    }

    // ---- tests ----
    let tests = std::mem::take(&mut it.tests);
    let mut failed = 0;
    for (tname, body, line) in &tests {
        let label = tname.clone().unwrap_or_else(|| lines.get(line - 1).unwrap_or(&"").trim().to_string());
        match run_test(&it, body) {
            Ok(None) => println!("\x1b[32m✓\x1b[0m {}", label),
            Ok(Some(why)) => {
                failed += 1;
                println!("\x1b[31m✗\x1b[0m {}\n    line {}: {}", label, line, why);
            }
            Err(e) => {
                failed += 1;
                println!("\x1b[31m✗\x1b[0m {}\n    {}", label, e);
            }
        }
    }
    if failed > 0 {
        println!("\n{} of {} tests failed — not running main", failed, tests.len());
        return false;
    }
    if o.test_only {
        return true;
    }

    // ---- main ----
    if !it.fns.contains_key("main") {
        if tests.is_empty() {
            println!("nothing to run: no tests and no `fn main(input)`");
        }
        return true;
    }
    // `fn main()` takes no input: it reads what it needs itself, with stdin() or read(path)
    let args = if it.fns["main"].clauses.iter().all(|c| c.params.is_empty()) {
        vec![]
    } else {
        let inp = input_path(o);
        let text = if inp == Path::new("-") { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(&inp) };
        match text {
            Ok(s) => vec![Value::str(s.replace("\r\n", "\n").trim_end_matches('\n'))],
            Err(_) => {
                println!("\x1b[33m!\x1b[0m no input at {} — tests passed, skipping main", inp.display());
                return true;
            }
        }
    };
    // time main alone: loading the file and running its tests are not part of the answer's cost
    let t0 = Instant::now();
    match it.call_named("main", args, &it.globals) {
        Ok(v) => {
            println!("\n{}", v);
            // timing goes to stderr: the answer stays the last line of stdout
            eprintln!("\x1b[2m{:.1?}\x1b[0m", t0.elapsed());
            true
        }
        Err(e) => {
            println!("\x1b[31merror\x1b[0m in main: {}", e);
            false
        }
    }
}

/// Ok(None) = pass, Ok(Some(reason)) = fail
pub(crate) fn run_test(it: &Interp, body: &Expr) -> Result<Option<String>, String> {
    let g = &it.globals;
    if let Expr::BinOp { op, l, r, .. } = body {
        if op == "==" {
            let lv = it.eval(l, g)?;
            let rv = it.eval(r, g)?;
            let eq = it.binop("==", lv.clone(), rv.clone())?;
            return Ok(if it.truthy(&eq)? { None } else { Some(format!("got {:?}, expected {:?}", lv, rv)) });
        }
    }
    let v = it.eval(body, g)?;
    Ok(match v {
        Value::Bool(true) | Value::Unit => None,
        Value::Bool(false) => Some("was false".into()),
        v => Some(format!("test must be a bool, got {:?}", v)),
    })
}
