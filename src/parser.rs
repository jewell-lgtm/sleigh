use crate::ast::*;
use crate::lexer::{Tok, Token};
use std::rc::Rc;

const KEYWORDS: &[&str] = &[
    "fn", "memo", "type", "test", "match", "case", "if", "else", "for", "in", "true", "false", "var", "while", "break", "continue", "return",
];

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
    no_block: bool, // inside if/match/for heads: `{` does not start a trailing block
    ph_counter: usize,
}

type PResult<T> = Result<T, String>;

fn is_kw(s: &str) -> bool {
    KEYWORDS.contains(&s)
}

fn is_upper(s: &str) -> bool {
    s.chars().next().map_or(false, |c| c.is_uppercase())
}

/// Scala-style: precedence from the operator's first character.
/// `|>` sits between comparisons and ranges, so `xs |> sum == 6` and
/// `x + 1 |> f` both read as expected.
pub const PIPE_PREC: u8 = 11;

/// `+=` gives `+`. Comparisons end in `=` too, but are not assignments.
fn assign_op(op: &str) -> Option<&str> {
    if matches!(op, "==" | "!=" | "<=" | ">=") {
        return None;
    }
    op.strip_suffix('=').filter(|o| !o.is_empty())
}

fn bin_prec(op: &str) -> Option<u8> {
    if op == "." || op == "!" || assign_op(op).is_some() {
        return None;
    }
    if op == "|>" {
        return Some(PIPE_PREC);
    }
    if op == "**" {
        return Some(17);
    }
    if op == ".." || op == "..<" {
        return Some(12);
    }
    if op == "==" || op == "!=" {
        return Some(8);
    }
    Some(match op.chars().next().unwrap() {
        '|' => 4,
        '&' => 6,
        '=' | '!' => 8,
        '<' | '>' => 10,
        '+' | '-' => 14,
        '*' | '/' | '%' => 16,
        _ => 18,
    })
}

impl Parser {
    pub fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0, no_block: false, ph_counter: 0 }
    }

    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }
    fn peek_at(&self, n: usize) -> &Tok {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)].tok
    }
    fn tok_at(&self, n: usize) -> &Token {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)]
    }
    fn line(&self) -> usize {
        self.toks[self.pos].line
    }
    fn advance(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }
    fn err<T>(&self, msg: &str) -> PResult<T> {
        let t = &self.toks[self.pos];
        Err(format!("{}:{}: {} (found {:?})", t.line, t.col, msg, t.tok))
    }
    fn expect(&mut self, t: Tok, what: &str) -> PResult<()> {
        if *self.peek() == t {
            self.advance();
            Ok(())
        } else {
            self.err(&format!("expected {}", what))
        }
    }
    fn skip_nl(&mut self) {
        while *self.peek() == Tok::Newline {
            self.advance();
        }
    }
    fn is_ident(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Ident(x) if x == s)
    }
    fn is_op(&self, s: &str) -> bool {
        matches!(self.peek(), Tok::Op(x) if x == s)
    }
    /// next token is on the same line and immediately adjacent (no whitespace)
    fn adjacent(&self) -> bool {
        !self.toks[self.pos].space_before
    }

    // ---------- program ----------

    pub fn program(&mut self) -> PResult<Vec<Item>> {
        let mut items = Vec::new();
        loop {
            self.skip_nl();
            if *self.peek() == Tok::Eof {
                break;
            }
            items.push(self.item()?);
            match self.peek() {
                Tok::Newline | Tok::Eof => {}
                _ => return self.err("expected end of line"),
            }
        }
        Ok(items)
    }

    fn item(&mut self) -> PResult<Item> {
        if self.is_ident("type") {
            self.advance();
            let tname = match self.advance() {
                Tok::Ident(n) => n,
                _ => return self.err("expected type name"),
            };
            self.expect(Tok::Eq, "'='")?;
            let mut variants = Vec::new();
            loop {
                self.skip_nl();
                let name = match self.advance() {
                    Tok::Ident(n) if is_upper(&n) => n,
                    _ => return self.err("expected variant name"),
                };
                let mut arity = 0;
                if *self.peek() == Tok::LParen {
                    self.advance();
                    while *self.peek() != Tok::RParen {
                        match self.advance() {
                            Tok::Ident(_) => arity += 1,
                            Tok::Comma => {}
                            _ => return self.err("expected type"),
                        }
                    }
                    self.advance();
                }
                variants.push((name, arity));
                // allow `|` on next line
                let save = self.pos;
                self.skip_nl();
                if self.is_op("|") {
                    self.advance();
                } else {
                    self.pos = save;
                    break;
                }
            }
            return Ok(Item::Type { name: tname, variants });
        }
        if self.is_ident("memo") || self.is_ident("fn") {
            let memo = self.is_ident("memo");
            if memo {
                self.advance();
            }
            if !self.is_ident("fn") {
                return self.err("expected 'fn'");
            }
            self.advance();
            return self.fn_def(memo);
        }
        if self.is_ident("test") {
            let line = self.line();
            self.advance();
            if let Tok::Str(s) = self.peek().clone() {
                if *self.peek_at(1) == Tok::LBrace {
                    self.advance();
                    let body = self.body()?;
                    return Ok(Item::Test { name: Some(s), body, line });
                }
            }
            let body = self.expr()?;
            return Ok(Item::Test { name: None, body, line });
        }
        Ok(Item::Stmt(self.stmt()?))
    }

    fn fn_def(&mut self, memo: bool) -> PResult<Item> {
        let line = self.line();
        let (name, params) = match (self.peek().clone(), self.peek_at(1).clone()) {
            (Tok::Ident(n), Tok::LParen) if !is_upper(&n) => {
                self.advance();
                let mut name = n;
                let mut params = self.param_list()?;
                // labels: `with(b)`
                while let (Tok::Ident(l), Tok::LParen) = (self.peek().clone(), self.peek_at(1).clone()) {
                    if is_kw(&l) || self.tok_at(1).space_before {
                        break;
                    }
                    self.advance();
                    name = format!("{}:{}", name, l);
                    params.extend(self.param_list()?);
                }
                (name, params)
            }
            (Tok::Op(op), _) => {
                // unary operator: fn -v = ...
                self.advance();
                let p = self.pattern(true)?;
                (format!("unop:{}", op), vec![p])
            }
            _ => {
                let l = self.pattern(true)?;
                let op = match self.advance() {
                    Tok::Op(op) => op,
                    _ => return self.err("expected operator or function name"),
                };
                let r = self.pattern(true)?;
                (format!("op:{}", op), vec![l, r])
            }
        };
        let guard = if self.is_ident("if") {
            self.advance();
            let nb = std::mem::replace(&mut self.no_block, true);
            let g = self.expr();
            self.no_block = nb;
            Some(g?)
        } else {
            None
        };
        let body = if *self.peek() == Tok::Eq {
            self.advance();
            self.skip_nl();
            self.expr()?
        } else if *self.peek() == Tok::LBrace {
            self.body()?
        } else {
            return self.err("expected '=' or '{' after function signature");
        };
        Ok(Item::Fn { name, memo, clause: FnClause { params, guard, body, line } })
    }

    fn param_list(&mut self) -> PResult<Vec<Pat>> {
        self.expect(Tok::LParen, "'('")?;
        let mut ps = Vec::new();
        self.skip_nl();
        while *self.peek() != Tok::RParen {
            ps.push(self.pattern(true)?);
            self.skip_nl();
            if *self.peek() == Tok::Comma {
                self.advance();
                self.skip_nl();
            }
        }
        self.advance();
        Ok(ps)
    }

    // ---------- patterns ----------

    fn pattern(&mut self, allow_typed: bool) -> PResult<Pat> {
        let t = self.advance();
        Ok(match t {
            Tok::Ident(n) if n == "_" => Pat::Wild,
            Tok::Ident(n) if n == "true" || n == "false" => Pat::Bool(n == "true"),
            Tok::Ident(n) if is_upper(&n) => {
                let mut args = Vec::new();
                if *self.peek() == Tok::LParen && self.adjacent() {
                    self.advance();
                    while *self.peek() != Tok::RParen {
                        args.push(self.pattern(allow_typed)?);
                        if *self.peek() == Tok::Comma {
                            self.advance();
                        }
                    }
                    self.advance();
                }
                Pat::Ctor(n, args)
            }
            Tok::Ident(n) if !is_kw(&n) => {
                if allow_typed && *self.peek() == Tok::Colon {
                    self.advance();
                    match self.advance() {
                        Tok::Ident(ty) => Pat::Typed(n, ty),
                        _ => return self.err("expected type name"),
                    }
                } else {
                    Pat::Var(n)
                }
            }
            Tok::Int(i) => Pat::Int(i),
            Tok::Op(o) if o == "-" => match self.advance() {
                Tok::Int(i) => Pat::Int(-i),
                _ => return self.err("expected number"),
            },
            Tok::Char(c) => Pat::Char(c),
            Tok::Str(s) => {
                if s.contains('{') {
                    Pat::StrPat(Rc::new(compile_strpat(&s).map_err(|e| {
                        format!("{}: bad pattern {:?}: {}", self.line(), s, e)
                    })?))
                } else {
                    Pat::Str(s)
                }
            }
            Tok::LParen => {
                let mut ps = Vec::new();
                while *self.peek() != Tok::RParen {
                    ps.push(self.pattern(allow_typed)?);
                    if *self.peek() == Tok::Comma {
                        self.advance();
                    }
                }
                self.advance();
                if ps.len() == 1 {
                    ps.pop().unwrap()
                } else {
                    Pat::Tuple(ps)
                }
            }
            Tok::LBracket => {
                let mut ps = Vec::new();
                let mut rest = None;
                while *self.peek() != Tok::RBracket {
                    if self.is_op("...") {
                        self.advance();
                        match self.advance() {
                            Tok::Ident(n) => rest = Some(n),
                            _ => return self.err("expected name after '...'"),
                        }
                        if *self.peek() != Tok::RBracket {
                            return self.err("'...rest' must come last in a list pattern");
                        }
                    } else {
                        ps.push(self.pattern(allow_typed)?);
                    }
                    if *self.peek() == Tok::Comma {
                        self.advance();
                    }
                }
                self.advance();
                Pat::List(ps, rest)
            }
            _ => {
                self.pos -= 1;
                return self.err("expected pattern");
            }
        })
    }

    // ---------- statements ----------

    fn body(&mut self) -> PResult<Expr> {
        self.expect(Tok::LBrace, "'{'")?;
        let stmts = self.stmts_until_rbrace()?;
        Ok(Expr::Block(stmts))
    }

    fn stmts_until_rbrace(&mut self) -> PResult<Vec<Stmt>> {
        let nb = std::mem::replace(&mut self.no_block, false);
        let mut stmts = Vec::new();
        loop {
            self.skip_nl();
            if *self.peek() == Tok::RBrace {
                self.advance();
                break;
            }
            stmts.push(self.stmt()?);
            match self.peek() {
                Tok::Newline | Tok::RBrace => {}
                _ => return self.err("expected end of statement"),
            }
        }
        self.no_block = nb;
        Ok(stmts)
    }

    fn head_expr(&mut self) -> PResult<Expr> {
        let nb = std::mem::replace(&mut self.no_block, true);
        let e = self.expr();
        self.no_block = nb;
        e
    }

    fn stmt(&mut self) -> PResult<Stmt> {
        if let Tok::Ident(kw) = self.peek().clone() {
            match kw.as_str() {
                "var" => {
                    self.advance();
                    let pat = self.pattern(false)?;
                    self.expect(Tok::Eq, "'=' after var name")?;
                    self.skip_nl();
                    return Ok(Stmt::Var(pat, self.expr()?));
                }
                "while" => {
                    self.advance();
                    let cond = self.head_expr()?;
                    return Ok(Stmt::While(cond, self.body()?));
                }
                "for" => {
                    self.advance();
                    let pat = self.pattern(false)?;
                    if !self.is_ident("in") {
                        return self.err("expected 'in'");
                    }
                    self.advance();
                    let it = self.head_expr()?;
                    return Ok(Stmt::For(pat, it, self.body()?));
                }
                "break" | "continue" => {
                    self.advance();
                    return Ok(if kw == "break" { Stmt::Break } else { Stmt::Continue });
                }
                "return" => {
                    self.advance();
                    let bare = matches!(self.peek(), Tok::Newline | Tok::RBrace | Tok::Eof);
                    return Ok(Stmt::Return(if bare { None } else { Some(self.expr()?) }));
                }
                _ => {}
            }
        }
        let line = self.line();
        // `pattern = value`: tried first, so constructors and `[first, ...rest]` can be taken apart too
        let save = self.pos;
        if let Ok(pat) = self.pattern(false) {
            if *self.peek() == Tok::Eq && !matches!(pat, Pat::Int(_) | Pat::Str(_) | Pat::Char(_) | Pat::Bool(_)) {
                self.advance();
                self.skip_nl();
                return Ok(Stmt::Let(pat, self.expr()?, line));
            }
        }
        self.pos = save;
        let e = self.expr()?;
        let op = match self.peek() {
            Tok::Eq => None,
            Tok::Op(o) if assign_op(o).is_some() => assign_op(o).map(str::to_string),
            _ => return Ok(Stmt::Expr(e)),
        };
        self.advance();
        self.skip_nl();
        let value = self.expr()?;
        if let Some((name, path)) = index_target(&e) {
            return Ok(Stmt::SetIndex { name, path, op, value, line });
        }
        match (op, &e) {
            (Some(op), Expr::Var(name, _)) => Ok(Stmt::OpAssign { name: name.clone(), op, value, line }),
            (None, _) => {
                let pat = expr_to_pat(&e).ok_or_else(|| format!("{}: invalid assignment target", line))?;
                Ok(Stmt::Let(pat, value, line))
            }
            _ => Err(format!("{}: invalid assignment target", line)),
        }
    }

    // ---------- expressions ----------

    pub fn expr(&mut self) -> PResult<Expr> {
        self.binary(0)
    }

    fn binary(&mut self, min: u8) -> PResult<Expr> {
        let mut l = self.unary()?;
        loop {
            // A binary operator at the start of the next line continues the expression: `|>`, `&&`,
            // `==`, `+` ... but not `-` or `!`, which could just as well begin a new statement.
            if *self.peek() == Tok::Newline {
                let save = self.pos;
                self.skip_nl();
                let continues = match self.peek() {
                    Tok::Op(op) => op != "-" && op != "!" && bin_prec(op).is_some_and(|p| p >= min),
                    _ => false,
                };
                if !continues {
                    self.pos = save;
                    break;
                }
            }
            let not_in = self.is_op("!") && matches!(self.peek_at(1), Tok::Ident(s) if s == "in");
            let (op, prec) = match self.peek() {
                _ if not_in => ("!in".to_string(), 10),
                Tok::Op(op) => match bin_prec(op) {
                    Some(p) => (op.clone(), p),
                    None => break,
                },
                Tok::Ident(s) if s == "in" => ("in".to_string(), 10),
                _ => break,
            };
            if prec < min {
                break;
            }
            let line = self.line();
            self.advance();
            if not_in {
                self.advance();
                let r = self.binary(prec + 1)?;
                let inside = Expr::BinOp { op: "in".into(), l: Box::new(l), r: Box::new(r), line };
                l = Expr::Unary { op: "!".into(), e: Box::new(inside), line };
                continue;
            }
            if op == ".." || op == "..<" {
                let hi = if self.starts_expr() { Some(Box::new(self.binary(prec + 1)?)) } else { None };
                l = Expr::Range { lo: Box::new(l), hi, inclusive: op == ".." };
                continue;
            }
            self.skip_nl();
            let r = self.binary(if op == "**" { prec } else { prec + 1 })?;
            l = if op == "|>" {
                Expr::Pipe { l: Box::new(l), r: Box::new(r), line }
            } else {
                Expr::BinOp { op, l: Box::new(l), r: Box::new(r), line }
            };
        }
        Ok(l)
    }

    fn starts_expr(&self) -> bool {
        match self.peek() {
            Tok::Int(_) | Tok::Str(_) | Tok::Char(_) | Tok::LParen | Tok::LBracket | Tok::HashBracket => true,
            Tok::Ident(s) => !is_kw(s) || s == "true" || s == "false",
            Tok::Op(o) => o == "-" || o == "!",
            _ => false,
        }
    }

    fn unary(&mut self) -> PResult<Expr> {
        if let Tok::Op(op) = self.peek().clone() {
            if op == "-" || op == "!" {
                let line = self.line();
                self.advance();
                let e = self.unary()?;
                return Ok(Expr::Unary { op, e: Box::new(e), line });
            }
        }
        let p = self.primary()?;
        self.postfix(p)
    }

    fn postfix(&mut self, mut e: Expr) -> PResult<Expr> {
        loop {
            match self.peek() {
                Tok::LParen if self.adjacent() => {
                    let line = self.line();
                    let args = self.call_args()?;
                    e = self.finish_call(CallTarget::Expr(e), args, line)?;
                }
                Tok::LBracket if self.adjacent() => {
                    let line = self.line();
                    self.advance();
                    self.skip_nl();
                    let idx = self.expr()?;
                    self.skip_nl();
                    self.expect(Tok::RBracket, "']'")?;
                    e = Expr::Index { e: Box::new(e), idx: Box::new(idx), line };
                }
                Tok::Op(o) if o == "." => {
                    let line = self.line();
                    self.advance();
                    let name = match self.advance() {
                        Tok::Ident(n) => n,
                        _ => return self.err("expected method name after '.'"),
                    };
                    let mut args = vec![e];
                    if *self.peek() == Tok::LParen && self.adjacent() {
                        args.extend(self.call_args()?);
                    }
                    e = self.finish_call(CallTarget::Named(name), args, line)?;
                }
                _ => break,
            }
        }
        Ok(e)
    }

    fn call_args(&mut self) -> PResult<Vec<Expr>> {
        self.expect(Tok::LParen, "'('")?;
        let nb = std::mem::replace(&mut self.no_block, false);
        let mut args = Vec::new();
        self.skip_nl();
        while *self.peek() != Tok::RParen {
            // named argument `from: x` — name is documentation only in the PoC
            if let (Tok::Ident(_), Tok::Colon) = (self.peek(), self.peek_at(1)) {
                self.advance();
                self.advance();
            }
            args.push(self.expr()?);
            self.skip_nl();
            if *self.peek() == Tok::Comma {
                self.advance();
                self.skip_nl();
            } else if *self.peek() != Tok::RParen {
                self.no_block = nb;
                return self.err("expected ',' or ')'");
            }
        }
        self.advance();
        self.no_block = nb;
        Ok(args)
    }

    /// After `name(args)`: labeled groups `with(b)`, trailing blocks, then partial application.
    fn finish_call(&mut self, target: CallTarget, mut args: Vec<Expr>, line: usize) -> PResult<Expr> {
        let mut target = target;
        loop {
            match self.peek().clone() {
                Tok::Ident(l) if !is_kw(&l) && matches!(target, CallTarget::Named(_)) => {
                    let next = self.tok_at(1);
                    let is_group = next.tok == Tok::LParen && !next.space_before;
                    let is_block = next.tok == Tok::LBrace && !self.no_block;
                    if !(is_group || is_block) {
                        break;
                    }
                    self.advance();
                    if let CallTarget::Named(n) = &mut target {
                        *n = format!("{}:{}", n, l);
                    }
                    if is_group {
                        args.extend(self.call_args()?);
                    } else {
                        args.push(self.lambda()?);
                    }
                }
                Tok::LBrace if !self.no_block => {
                    args.push(self.lambda()?);
                }
                _ => break,
            }
        }
        // partial application
        let mut params = Vec::new();
        for a in args.iter_mut() {
            if matches!(a, Expr::Placeholder) {
                let n = self.fresh();
                params.push(Pat::Var(n.clone()));
                *a = Expr::Var(n, line);
            } else if contains_ph(a) {
                // each `_` is the next parameter: `_ + 1` takes one, `_ + _` takes two
                let mut names = Vec::new();
                let body = replace_ph(a.clone(), &mut names, &mut self.ph_counter);
                *a = Expr::Lambda(Rc::new(Lambda { params: names.into_iter().map(Pat::Var).collect(), body }));
            }
        }
        let call = match target {
            CallTarget::Named(name) => Expr::Call { name, args, line },
            CallTarget::Expr(f) => Expr::Apply { f: Box::new(f), args, line },
        };
        if params.is_empty() {
            Ok(call)
        } else {
            Ok(Expr::Lambda(Rc::new(Lambda { params, body: call })))
        }
    }

    fn fresh(&mut self) -> String {
        self.ph_counter += 1;
        format!("__p{}", self.ph_counter)
    }

    fn lambda(&mut self) -> PResult<Expr> {
        self.expect(Tok::LBrace, "'{'")?;
        // try `params =>`
        let save = self.pos;
        self.skip_nl();
        let mut params = Vec::new();
        let mut ok = false;
        loop {
            match self.pattern(true) {
                Ok(p) => params.push(p),
                Err(_) => break,
            }
            if *self.peek() == Tok::Comma {
                self.advance();
                continue;
            }
            if *self.peek() == Tok::Arrow {
                self.advance();
                ok = true;
            }
            break;
        }
        if !ok {
            self.pos = save;
            params.clear();
        }
        let stmts = self.stmts_until_rbrace()?;
        let body = single_or_block(stmts);
        Ok(Expr::Lambda(Rc::new(Lambda { params, body })))
    }

    fn primary(&mut self) -> PResult<Expr> {
        let line = self.line();
        let t = self.advance();
        Ok(match t {
            Tok::Int(i) => Expr::Int(i),
            Tok::Str(s) => Expr::Str(s),
            Tok::Char(c) => Expr::Char(c),
            Tok::Ident(n) => match n.as_str() {
                "true" => Expr::Bool(true),
                "false" => Expr::Bool(false),
                "_" => Expr::Placeholder,
                "if" => return self.if_expr(),
                "match" => return self.match_expr(line),
                _ if is_kw(&n) => {
                    self.pos -= 1;
                    return self.err("unexpected keyword");
                }
                _ => {
                    if *self.peek() == Tok::LParen && self.adjacent() {
                        let args = self.call_args()?;
                        return self.finish_call(CallTarget::Named(n), args, line);
                    }
                    // bare name followed by a trailing block: `filter { it > 0 }`
                    if *self.peek() == Tok::LBrace && !self.no_block && !is_upper(&n) {
                        return self.finish_call(CallTarget::Named(n), vec![], line);
                    }
                    Expr::Var(n, line)
                }
            },
            Tok::LParen => {
                self.skip_nl();
                if *self.peek() == Tok::RParen {
                    self.advance();
                    return Ok(Expr::Tuple(vec![]));
                }
                let nb = std::mem::replace(&mut self.no_block, false);
                let first = self.expr()?;
                self.skip_nl();
                let r = if *self.peek() == Tok::Comma {
                    let mut items = vec![first];
                    while *self.peek() == Tok::Comma {
                        self.advance();
                        self.skip_nl();
                        if *self.peek() == Tok::RParen {
                            break;
                        }
                        items.push(self.expr()?);
                        self.skip_nl();
                    }
                    Expr::Tuple(items)
                } else {
                    first
                };
                self.no_block = nb;
                self.expect(Tok::RParen, "')'")?;
                r
            }
            Tok::LBracket => return self.bracket(false),
            Tok::HashBracket => return self.bracket(true),
            Tok::LBrace => {
                self.pos -= 1;
                return self.lambda();
            }
            _ => {
                self.pos -= 1;
                return self.err("expected expression");
            }
        })
    }

    fn bracket(&mut self, hash: bool) -> PResult<Expr> {
        let nb = std::mem::replace(&mut self.no_block, false);
        let close = |p: &mut Parser| -> PResult<()> {
            p.skip_nl();
            p.expect(Tok::RBracket, "']'")
        };
        self.skip_nl();
        // empty forms
        if *self.peek() == Tok::RBracket {
            self.advance();
            self.no_block = nb;
            return Ok(if hash { Expr::Set(vec![]) } else { Expr::List(vec![]) });
        }
        if *self.peek() == Tok::Colon && *self.peek_at(1) == Tok::RBracket {
            self.advance();
            self.advance();
            self.no_block = nb;
            if hash {
                return self.err("counters are not in the PoC yet");
            }
            return Ok(Expr::Map(vec![]));
        }
        let first = self.expr()?;
        self.skip_nl();
        let r = if *self.peek() == Tok::Colon {
            if hash {
                return self.err("counters are not in the PoC yet");
            }
            self.advance();
            self.skip_nl();
            let v = self.expr()?;
            self.skip_nl();
            if self.is_ident("for") {
                let clauses = self.comp_clauses()?;
                close(self)?;
                Expr::Comp { kind: CompKind::Map, body: Box::new(first), val: Some(Box::new(v)), clauses }
            } else {
                let mut entries = vec![(first, v)];
                while *self.peek() == Tok::Comma {
                    self.advance();
                    self.skip_nl();
                    if *self.peek() == Tok::RBracket {
                        break;
                    }
                    let k = self.expr()?;
                    self.expect(Tok::Colon, "':'")?;
                    self.skip_nl();
                    let v = self.expr()?;
                    self.skip_nl();
                    entries.push((k, v));
                }
                close(self)?;
                Expr::Map(entries)
            }
        } else if self.is_ident("for") {
            let clauses = self.comp_clauses()?;
            close(self)?;
            let kind = if hash { CompKind::Set } else { CompKind::List };
            Expr::Comp { kind, body: Box::new(first), val: None, clauses }
        } else {
            let mut items = vec![first];
            while *self.peek() == Tok::Comma {
                self.advance();
                self.skip_nl();
                if *self.peek() == Tok::RBracket {
                    break;
                }
                items.push(self.expr()?);
                self.skip_nl();
            }
            close(self)?;
            if hash {
                Expr::Set(items)
            } else {
                Expr::List(items)
            }
        };
        self.no_block = nb;
        Ok(r)
    }

    fn comp_clauses(&mut self) -> PResult<Vec<Clause>> {
        let mut cs = Vec::new();
        loop {
            self.skip_nl();
            if self.is_ident("for") {
                self.advance();
                let p = self.pattern(false)?;
                if !self.is_ident("in") {
                    return self.err("expected 'in'");
                }
                self.advance();
                let e = self.expr_no_in()?;
                cs.push(Clause::For(p, e));
            } else if self.is_ident("if") {
                self.advance();
                let e = self.expr()?;
                cs.push(Clause::If(e));
            } else {
                break;
            }
        }
        Ok(cs)
    }

    fn expr_no_in(&mut self) -> PResult<Expr> {
        // iterable after `in`; ordinary expression (comprehension keywords end it)
        self.expr()
    }

    fn if_expr(&mut self) -> PResult<Expr> {
        let nb = std::mem::replace(&mut self.no_block, true);
        let cond = self.expr();
        self.no_block = nb;
        let cond = cond?;
        let then = self.body()?;
        let save = self.pos;
        self.skip_nl();
        let els = if self.is_ident("else") {
            self.advance();
            if self.is_ident("if") {
                self.advance();
                Some(Box::new(self.if_expr()?))
            } else {
                Some(Box::new(self.body()?))
            }
        } else {
            self.pos = save;
            None
        };
        Ok(Expr::If { cond: Box::new(cond), then: Box::new(then), els })
    }

    fn case_pattern(&mut self) -> PResult<Pat> {
        let typed = !matches!(self.peek(), Tok::Str(_));
        self.pattern(typed)
    }

    fn match_expr(&mut self, line: usize) -> PResult<Expr> {
        let subject_less = *self.peek() == Tok::LBrace;
        let subject = if subject_less {
            Expr::Var("__m".into(), line)
        } else {
            let nb = std::mem::replace(&mut self.no_block, true);
            let s = self.expr();
            self.no_block = nb;
            s?
        };
        self.expect(Tok::LBrace, "'{'")?;
        let nb = std::mem::replace(&mut self.no_block, false);
        let mut arms = Vec::new();
        loop {
            self.skip_nl();
            if *self.peek() == Tok::RBrace {
                self.advance();
                break;
            }
            if !self.is_ident("case") {
                self.no_block = nb;
                return self.err("expected 'case'");
            }
            self.advance();
            // `case n: int` is a typed pattern; after a string pattern the ':' names its captures instead
            let mut pats = vec![self.case_pattern()?];
            while self.is_op("|") {
                self.advance();
                pats.push(self.case_pattern()?);
            }
            let mut binds = Vec::new();
            if *self.peek() == Tok::Colon {
                self.advance();
                loop {
                    match self.advance() {
                        Tok::Ident(n) => binds.push(n),
                        _ => return self.err("expected capture name"),
                    }
                    if *self.peek() == Tok::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
            }
            let guard = if self.is_ident("if") {
                self.advance();
                Some(self.expr()?)
            } else {
                None
            };
            self.expect(Tok::Arrow, "'=>'")?;
            self.skip_nl();
            let body = if *self.peek() == Tok::LBrace { self.body()? } else { self.expr()? };
            arms.push(Arm { pats, binds, guard, body });
        }
        self.no_block = nb;
        let m = Expr::Match { subject: Box::new(subject), arms: Rc::new(arms), line };
        if subject_less {
            Ok(Expr::Lambda(Rc::new(Lambda { params: vec![Pat::Var("__m".into())], body: m })))
        } else {
            Ok(m)
        }
    }
}

enum CallTarget {
    Named(String),
    Expr(Expr),
}

fn single_or_block(mut stmts: Vec<Stmt>) -> Expr {
    if stmts.len() == 1 {
        if let Stmt::Expr(_) = &stmts[0] {
            if let Stmt::Expr(e) = stmts.pop().unwrap() {
                return e;
            }
        }
    }
    Expr::Block(stmts)
}

fn contains_ph(e: &Expr) -> bool {
    match e {
        Expr::Placeholder => true,
        Expr::BinOp { l, r, .. } => contains_ph(l) || contains_ph(r),
        Expr::Unary { e, .. } => contains_ph(e),
        Expr::Index { e, idx, .. } => contains_ph(e) || contains_ph(idx),
        Expr::Pipe { l, r, .. } => contains_ph(l) || contains_ph(r),
        Expr::Tuple(xs) | Expr::List(xs) | Expr::Set(xs) => xs.iter().any(contains_ph),
        _ => false,
    }
}

/// Swap each `_` for a fresh parameter name, left to right, collecting the names.
fn replace_ph(e: Expr, names: &mut Vec<String>, counter: &mut usize) -> Expr {
    let mut r = |b: Box<Expr>| Box::new(replace_ph(*b, names, counter));
    match e {
        Expr::Placeholder => {
            *counter += 1;
            let n = format!("__p{}", counter);
            names.push(n.clone());
            Expr::Var(n, 0)
        }
        Expr::BinOp { op, l, r: rr, line } => {
            let l = r(l);
            Expr::BinOp { op, l, r: r(rr), line }
        }
        Expr::Unary { op, e, line } => Expr::Unary { op, e: r(e), line },
        Expr::Index { e, idx, line } => {
            let e = r(e);
            Expr::Index { e, idx: r(idx), line }
        }
        Expr::Pipe { l, r: rr, line } => {
            let l = r(l);
            Expr::Pipe { l, r: r(rr), line }
        }
        Expr::Tuple(xs) => Expr::Tuple(xs.into_iter().map(|x| replace_ph(x, names, counter)).collect()),
        Expr::List(xs) => Expr::List(xs.into_iter().map(|x| replace_ph(x, names, counter)).collect()),
        Expr::Set(xs) => Expr::Set(xs.into_iter().map(|x| replace_ph(x, names, counter)).collect()),
        other => other,
    }
}

/// `m[a][b]` as ("m", [a, b])
fn index_target(e: &Expr) -> Option<(String, Vec<Expr>)> {
    match e {
        Expr::Index { e, idx, .. } => match &**e {
            Expr::Var(n, _) => Some((n.clone(), vec![(**idx).clone()])),
            inner => {
                let (n, mut path) = index_target(inner)?;
                path.push((**idx).clone());
                Some((n, path))
            }
        },
        _ => None,
    }
}

fn expr_to_pat(e: &Expr) -> Option<Pat> {
    Some(match e {
        Expr::Var(n, _) => Pat::Var(n.clone()),
        Expr::Placeholder => Pat::Wild,
        Expr::Tuple(xs) => Pat::Tuple(xs.iter().map(expr_to_pat).collect::<Option<_>>()?),
        Expr::List(xs) => Pat::List(xs.iter().map(expr_to_pat).collect::<Option<_>>()?, None),
        _ => return None,
    })
}

/// "move {n:int} from {a} to {b}"  /  "up{\d+}"
pub fn compile_strpat(s: &str) -> Result<StrPattern, String> {
    let mut re = String::from("^");
    let mut caps = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut lit = String::new();
    while i < chars.len() {
        // \{ and \} are the braces themselves
        if chars[i] == '\\' && matches!(chars.get(i + 1), Some('{' | '}')) {
            lit.push(chars[i + 1]);
            i += 2;
        } else if chars[i] == '{' {
            re.push_str(&regex::escape(&lit));
            lit.clear();
            let mut depth = 1;
            let mut j = i + 1;
            while j < chars.len() && depth > 0 {
                match chars[j] {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            if depth != 0 {
                return Err("unclosed '{'".into());
            }
            let inner: String = chars[i + 1..j - 1].iter().collect();
            let named = regex::Regex::new(r"^([a-z_][A-Za-z0-9_]*)(?::(.*))?$").unwrap();
            let (name, sub, conv) = if let Some(c) = named.captures(&inner) {
                let name = c[1].to_string();
                match c.get(2).map(|m| m.as_str()) {
                    None => (Some(name), r".+?".to_string(), Conv::Auto),
                    Some("int") => (Some(name), r"[-+]?\d+".to_string(), Conv::Int),
                    Some("char") => (Some(name), r".".to_string(), Conv::Char),
                    Some("word") => (Some(name), r"\w+".to_string(), Conv::Str),
                    Some("str") => (Some(name), r".*?".to_string(), Conv::Str),
                    Some(rx) => (Some(name), rx.to_string(), Conv::Auto),
                }
            } else {
                (None, inner, Conv::Auto)
            };
            re.push_str(&format!("(?P<c{}>{})", caps.len(), sub));
            caps.push((name, conv));
            i = j;
        } else {
            lit.push(chars[i]);
            i += 1;
        }
    }
    re.push_str(&regex::escape(&lit));
    re.push('$');
    let re = regex::Regex::new(&re).map_err(|e| e.to_string())?;
    Ok(StrPattern { source: s.to_string(), re, caps })
}
