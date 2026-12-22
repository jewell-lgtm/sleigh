use crate::ast::*;
use crate::value::*;
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{Signed, ToPrimitive, Zero};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

pub type R<T> = Result<T, String>;

const PRELUDE: &str = include_str!("prelude.slg");

pub struct FnDef {
    pub clauses: Vec<FnClause>,
    pub memo: Option<RefCell<BTreeMap<Vec<Value>, Value>>>,
    /// defined by the prelude: a user definition of the same name replaces it
    pub prelude: bool,
}

pub struct Interp {
    pub fns: HashMap<String, FnDef>,
    pub ctors: HashMap<String, usize>,
    pub types: HashMap<String, Vec<String>>,
    pub globals: Env,
    pub tests: Vec<(Option<String>, Expr, usize)>,
    /// value carried by a `return` on its way up to the enclosing fn
    ret: RefCell<Option<Value>>,
    /// how many fn calls are in progress, to stop runaway recursion with an error instead of a crash
    depth: std::cell::Cell<usize>,
    /// The fn call whose code is running (a block runs as part of the call it was written in),
    /// the last id handed out, and the call a pending `return` is heading for.
    frame: std::cell::Cell<u64>,
    frames: std::cell::Cell<u64>,
    ret_to: std::cell::Cell<u64>,
    /// Prelude functions a user definition has shadowed, and the prelude's globals as it left
    /// them. Prelude code keeps using both, so redefining `bfs` cannot break `floodfill`.
    own: HashMap<String, FnDef>,
    own_globals: Env,
    in_prelude: std::cell::Cell<bool>,
    /// fn calls still running, so a block that outlived its fn can tell
    live: RefCell<std::collections::HashSet<u64>>,
}

/// Each nested call costs several kilobytes of the interpreter's own stack; this stays inside it.
const MAX_DEPTH: usize = 400_000;

// Control flow rides the error channel as sentinels no real message can equal.
const BREAK: &str = "\0break";
const CONTINUE: &str = "\0continue";
const RETURN: &str = "\0return";

pub fn int(i: i64) -> Value {
    Value::Int(BigInt::from(i))
}

fn spec(p: &Pat) -> u32 {
    match p {
        Pat::Wild | Pat::Var(_) => 0,
        Pat::Typed(..) => 1,
        Pat::List(..) | Pat::Tuple(_) => 2,
        Pat::Ctor(_, args) => 3 + args.iter().map(spec).sum::<u32>(),
        Pat::StrPat(_) => 3,
        Pat::Int(_) | Pat::Str(_) | Pat::Char(_) | Pat::Bool(_) => 5,
    }
}

fn with_line(line: usize, e: String) -> String {
    if e.starts_with("line ") || e.starts_with('\0') || line == 0 {
        e
    } else {
        format!("line {}: {}", line, e)
    }
}

impl Interp {
    pub fn new() -> Self {
        Interp {
            fns: HashMap::new(),
            ctors: HashMap::new(),
            types: HashMap::new(),
            globals: Env::root(),
            tests: Vec::new(),
            ret: RefCell::new(None),
            depth: std::cell::Cell::new(0),
            frame: std::cell::Cell::new(0),
            frames: std::cell::Cell::new(0),
            ret_to: std::cell::Cell::new(0),
            own: HashMap::new(),
            own_globals: Env::root(),
            in_prelude: std::cell::Cell::new(false),
            live: RefCell::new(std::collections::HashSet::new()),
        }
    }

    /// The standard library written in Sleigh itself.
    pub fn load_prelude(&mut self) -> R<()> {
        let items = crate::lexer::lex(PRELUDE)
            .and_then(|t| crate::parser::Parser::new(t).program())
            .map_err(|e| format!("prelude:{}", e))?;
        self.own_globals = self.globals.clone();
        self.in_prelude.set(true);
        let r = self.load(items, true).map_err(|e| format!("prelude: {}", e));
        self.in_prelude.set(false);
        // a private copy: whatever the program does to its globals, the prelude sees its own
        let g = &self.globals.0;
        self.own_globals = Env(Rc::new(crate::value::Scope {
            vars: RefCell::new(g.vars.borrow().clone()),
            muts: RefCell::new(g.muts.borrow().clone()),
            parent: None,
        }));
        r
    }

    pub fn load(&mut self, items: Vec<Item>, prelude: bool) -> R<()> {
        let mut stmts = Vec::new();
        for it in items {
            match it {
                Item::Type { name, variants } => {
                    self.types.insert(name, variants.iter().map(|(n, _)| n.clone()).collect());
                    for (n, a) in variants {
                        self.ctors.insert(n, a);
                    }
                }
                Item::Fn { name, memo, clause } => {
                    if !prelude && self.fns.get(&name).is_some_and(|d| d.prelude) {
                        let theirs = self.fns.remove(&name).unwrap();
                        self.own.insert(name.clone(), theirs);
                    }
                    if !prelude {
                        self.globals.remove(&name);
                    }
                    let d = self.fns.entry(name).or_insert(FnDef { clauses: vec![], memo: None, prelude });
                    if memo {
                        d.memo = Some(RefCell::new(BTreeMap::new()));
                    }
                    d.clauses.push(clause);
                }
                Item::Test { name, body, line } => self.tests.push((name, body, line)),
                Item::Stmt(s) => stmts.push(s),
            }
        }
        // most specific overload first (stable: source order breaks ties)
        for d in self.fns.values_mut() {
            d.clauses.sort_by_key(|c| std::cmp::Reverse(c.params.iter().map(spec).sum::<u32>() + if c.guard.is_some() { 3 } else { 0 }));
        }
        let g = self.globals.clone();
        for s in stmts {
            self.exec(&s, &g)?;
        }
        Ok(())
    }

    /// Say where an error happened, unless it is inside the prelude: then the line that matters
    /// is the one in the program that called it, which gets its turn as the error travels out.
    fn with_line(&self, line: usize, e: String) -> String {
        if self.in_prelude.get() {
            e
        } else {
            with_line(line, e)
        }
    }

    // ---------- statements ----------

    fn exec(&self, s: &Stmt, env: &Env) -> R<Value> {
        match s {
            // `xs = xs + more` on a var: update in place, as `xs += more` does, not copy
            Stmt::Let(Pat::Var(n), Expr::BinOp { op, l, r, line }, _)
                if (op == "+" || op == "-")
                    && matches!(&**l, Expr::Var(m, _) if m == n)
                    && env.var_scope(n, false).zip(env.owner(n)).is_some_and(|(a, b)| Rc::ptr_eq(&a.0, &b.0)) =>
            {
                let rhs = self.eval(r, env)?;
                let scope = env.var_scope(n, false).unwrap();
                let cur = scope.0.vars.borrow_mut().insert(n.clone(), Value::Unit).unwrap();
                let new = self.binop(op, cur, rhs).map_err(|e| self.with_line(*line, e))?;
                scope.set(n, new);
                Ok(Value::Unit)
            }
            Stmt::Let(p, e, line) => {
                let v = self.eval(e, env)?;
                let mut b = Vec::new();
                if !self.match_pat(p, &v, &mut b).map_err(|e| self.with_line(*line, e))? {
                    return Err(self.with_line(*line, format!("pattern did not match {:?}", v)));
                }
                for (k, v) in b {
                    if let Err(v) = env.assign(&k, v) {
                        env.set(&k, v);
                    }
                }
                Ok(Value::Unit)
            }
            Stmt::Var(p, e) => {
                let v = self.eval(e, env)?;
                let mut b = Vec::new();
                if !self.match_pat(p, &v, &mut b)? {
                    return Err(format!("pattern did not match {:?}", v));
                }
                for (k, v) in b {
                    env.declare(&k, v);
                }
                Ok(Value::Unit)
            }
            Stmt::OpAssign { name, op, value, line } => {
                let rhs = self.eval(value, env)?;
                let (scope, cur) = env.take_var(name).ok_or_else(|| self.with_line(*line, not_var(name)))?;
                let new = self.binop(op, cur, rhs).map_err(|e| self.with_line(*line, e))?;
                scope.set(name, new);
                Ok(Value::Unit)
            }
            Stmt::SetIndex { name, path, op, value, line } => {
                let idx = path.iter().map(|i| self.eval(i, env)).collect::<R<Vec<_>>>()?;
                let rhs = self.eval(value, env)?;
                let (scope, mut cur) = env.take_var(name).ok_or_else(|| self.with_line(*line, not_var(name)))?;
                let r = self.set_path(&mut cur, &idx, op.as_deref(), rhs).map_err(|e| self.with_line(*line, e));
                scope.set(name, cur);
                r.map(|_| Value::Unit)
            }
            Stmt::While(cond, body) => {
                while self.truthy(&self.eval(cond, env)?)? {
                    if !self.loop_body(body, env)? {
                        break;
                    }
                }
                Ok(Value::Unit)
            }
            Stmt::For(p, e, body) => {
                let each = |x: Value| -> R<bool> {
                    let scope = env.child();
                    let mut b = Vec::new();
                    if !self.match_pat(p, &x, &mut b)? {
                        return Err(format!("for pattern did not match {:?}", x));
                    }
                    for (k, v) in b {
                        scope.set(&k, v);
                    }
                    self.loop_body(body, &scope)
                };
                match self.eval(e, env)? {
                    // endless sequences are walked lazily: leave with break or return
                    Value::Range(lo, hi) => {
                        let mut i = lo;
                        while hi.as_ref().is_none_or(|h| &i < h) {
                            if !each(Value::Int(i.clone()))? {
                                break;
                            }
                            i += 1;
                        }
                    }
                    Value::Iterate(st) => {
                        let mut cur = st.0.clone();
                        while each(cur.clone())? {
                            cur = self.apply(&st.1, vec![cur])?;
                        }
                    }
                    v => {
                        for x in self.iter(&v)? {
                            if !each(x)? {
                                break;
                            }
                        }
                    }
                }
                Ok(Value::Unit)
            }
            Stmt::Break => Err(BREAK.into()),
            Stmt::Continue => Err(CONTINUE.into()),
            Stmt::Return(e) => {
                let v = match e {
                    Some(e) => self.eval(e, env)?,
                    None => Value::Unit,
                };
                *self.ret.borrow_mut() = Some(v);
                self.ret_to.set(self.frame.get());
                Err(RETURN.into())
            }
            Stmt::Expr(e) => self.eval(e, env),
        }
    }

    /// push(q, x), pop(q), shift(q): builtins that change the var named by their first argument.
    fn mutate(&self, name: &str, args: &[Expr], env: &Env) -> R<Value> {
        let target = match args.first() {
            Some(Expr::Var(n, _)) => n,
            _ => return Err(format!("{} changes a var in place: its first argument must be the var's name", name)),
        };
        let rest = args[1..].iter().map(|a| self.eval(a, env)).collect::<R<Vec<_>>>()?;
        let (scope, mut cur) = env.take_var(target).ok_or_else(|| not_var(target))?;
        let r = crate::builtins::mutate(name, &mut cur, rest);
        scope.set(target, cur);
        r
    }

    /// One pass of a loop body. Ok(false) means the loop was left with `break`.
    fn loop_body(&self, body: &Expr, env: &Env) -> R<bool> {
        match self.eval(body, env) {
            Ok(_) => Ok(true),
            Err(e) if e == CONTINUE => Ok(true),
            Err(e) if e == BREAK => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Store into a nested list/map slot, in place when nothing else shares the collection.
    fn set_path(&self, v: &mut Value, idx: &[Value], op: Option<&str>, rhs: Value) -> R<()> {
        let (i, rest) = idx.split_first().expect("non-empty index path");
        let slot: &mut Value = match v {
            Value::Map(m) => {
                let m = Rc::make_mut(m);
                if rest.is_empty() && op.is_none() {
                    m.insert(i.clone(), rhs);
                    return Ok(());
                }
                m.get_mut(i).ok_or_else(|| format!("key {:?} not in map", i))?
            }
            Value::List(xs) => {
                let len = xs.len() as i64;
                let n = match i {
                    Value::Int(n) => n.to_i64().unwrap_or(i64::MAX),
                    i => return Err(format!("cannot index list with {}", i.type_name())),
                };
                let k = if n < 0 { len + n } else { n };
                if k < 0 || k >= len {
                    return Err(format!("index {} out of bounds (len {})", n, len));
                }
                &mut Rc::make_mut(xs)[k as usize]
            }
            v => return Err(format!("cannot assign into a {}", v.type_name())),
        };
        if !rest.is_empty() {
            return self.set_path(slot, rest, op, rhs);
        }
        *slot = match op {
            Some(op) => self.binop(op, std::mem::replace(slot, Value::Unit), rhs)?,
            None => rhs,
        };
        Ok(())
    }

    // ---------- expressions ----------

    pub fn eval(&self, e: &Expr, env: &Env) -> R<Value> {
        Ok(match e {
            Expr::Int(i) => Value::Int(i.clone()),
            Expr::Str(s) => Value::str(s),
            Expr::Char(c) => Value::Char(*c),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Placeholder => return Err("'_' used outside a call argument".into()),
            Expr::It => self.lookup("it", env, 0)?,
            Expr::Var(n, line) => self.lookup(n, env, *line)?,
            Expr::List(xs) => Value::list(xs.iter().map(|x| self.eval(x, env)).collect::<R<_>>()?),
            Expr::Tuple(xs) => {
                if xs.is_empty() {
                    Value::Unit
                } else {
                    Value::Tuple(Rc::new(xs.iter().map(|x| self.eval(x, env)).collect::<R<_>>()?))
                }
            }
            Expr::Set(xs) => Value::Set(Rc::new(xs.iter().map(|x| self.eval(x, env)).collect::<R<_>>()?)),
            Expr::Map(kvs) => {
                let mut m = BTreeMap::new();
                for (k, v) in kvs {
                    m.insert(self.eval(k, env)?, self.eval(v, env)?);
                }
                Value::Map(Rc::new(m))
            }
            Expr::Comp { kind, body, val, clauses } => {
                let mut out = Vec::new();
                self.comp(clauses, 0, body, val.as_deref(), env, &mut out)?;
                match kind {
                    CompKind::List => Value::list(out.into_iter().map(|(k, _)| k).collect()),
                    CompKind::Set => Value::Set(Rc::new(out.into_iter().map(|(k, _)| k).collect())),
                    CompKind::Map => Value::Map(Rc::new(out.into_iter().map(|(k, v)| (k, v.unwrap())).collect())),
                }
            }
            Expr::Range { lo, hi, inclusive } => {
                let lo = self.eval_int(lo, env)?;
                let hi = match hi {
                    Some(h) => {
                        let h = self.eval_int(h, env)?;
                        Some(if *inclusive { h + 1 } else { h })
                    }
                    None => None,
                };
                Value::Range(lo, hi)
            }
            Expr::Lambda(l) => Value::Closure(Rc::new(Closure { lambda: l.clone(), env: env.clone(), home: self.frame.get(), prelude: self.in_prelude.get() })),
            Expr::Call { name, args, line }
                if crate::builtins::MUTATORS.contains(&name.as_str())
                    && !self.fns.contains_key(name)
                    && env.get(name).is_none() =>
            {
                self.mutate(name, args, env).map_err(|e| self.with_line(*line, e))?
            }
            Expr::Call { name, args, line } => {
                let args = args.iter().map(|a| self.eval(a, env)).collect::<R<Vec<_>>>()?;
                self.call_named(name, args, env).map_err(|e| self.with_line(*line, e))?
            }
            Expr::Apply { f, args, line } => {
                let f = self.eval(f, env)?;
                let args = args.iter().map(|a| self.eval(a, env)).collect::<R<Vec<_>>>()?;
                self.apply(&f, args).map_err(|e| self.with_line(*line, e))?
            }
            Expr::Pipe { l, r, line } => {
                let lv = self.eval(l, env)?;
                match &**r {
                    Expr::Call { name, args, .. } => {
                        let mut a = vec![lv];
                        for x in args {
                            a.push(self.eval(x, env)?);
                        }
                        self.call_named(name, a, env).map_err(|e| self.with_line(*line, e))?
                    }
                    Expr::Var(name, _) if env.get(name).is_none() => {
                        self.call_named(name, vec![lv], env).map_err(|e| self.with_line(*line, e))?
                    }
                    other => {
                        let f = self.eval(other, env)?;
                        self.apply(&f, vec![lv]).map_err(|e| self.with_line(*line, e))?
                    }
                }
            }
            Expr::BinOp { op, l, r, line } => {
                if op == "&&" || op == "||" {
                    let lv = self.truthy(&self.eval(l, env)?)?;
                    if (op == "&&") != lv {
                        return Ok(Value::Bool(lv));
                    }
                    return Ok(Value::Bool(self.truthy(&self.eval(r, env)?)?));
                }
                let lv = self.eval(l, env)?;
                let rv = self.eval(r, env)?;
                self.binop(op, lv, rv).map_err(|e| self.with_line(*line, e))?
            }
            Expr::Unary { op, e, line } => {
                let v = self.eval(e, env)?;
                let key = format!("unop:{}", op);
                if self.fns.contains_key(&key) {
                    if let Some(r) = self.try_dispatch(&key, &[v.clone()])? {
                        return Ok(r);
                    }
                }
                match (op.as_str(), v) {
                    ("-", Value::Int(i)) => Value::Int(-i),
                    ("-", Value::Frac(n, d)) => Value::Frac(-n, d),
                    ("-", Value::Tuple(xs)) => self.binop("*", Value::Tuple(xs), int(-1))?,
                    ("!", Value::Bool(b)) => Value::Bool(!b),
                    (op, v) => return Err(self.with_line(*line, format!("no unary {} for {}", op, v.type_name()))),
                }
            }
            Expr::Index { e, idx, line } => {
                let v = self.eval(e, env)?;
                let i = self.eval(idx, env)?;
                self.index(&v, &i).map_err(|e| self.with_line(*line, e))?
            }
            Expr::If { cond, then, els } => {
                if self.truthy(&self.eval(cond, env)?)? {
                    self.eval(then, env)?
                } else if let Some(e) = els {
                    self.eval(e, env)?
                } else {
                    Value::Unit
                }
            }
            Expr::Match { subject, arms, line } => {
                let v = self.eval(subject, env)?;
                for arm in arms.iter() {
                    for p in &arm.pats {
                        let mut b = Vec::new();
                        if !self.match_pat(p, &v, &mut b)? {
                            continue;
                        }
                        let scope = env.child();
                        let mut pos = 0;
                        for (k, val) in b {
                            if k.starts_with('$') {
                                if let Some(n) = arm.binds.get(pos) {
                                    scope.set(n, val);
                                }
                                pos += 1;
                            } else {
                                scope.set(&k, val);
                            }
                        }
                        if let Some(g) = &arm.guard {
                            if !self.truthy(&self.eval(g, &scope)?)? {
                                continue;
                            }
                        }
                        return self.eval(&arm.body, &scope);
                    }
                }
                return Err(self.with_line(*line, format!("no case matches {:?}", v)));
            }
            Expr::Block(stmts) => {
                let scope = env.child();
                let mut last = Value::Unit;
                for s in stmts {
                    last = self.exec(s, &scope)?;
                }
                last
            }
        })
    }

    fn comp(
        &self,
        cs: &[Clause],
        i: usize,
        body: &Expr,
        val: Option<&Expr>,
        env: &Env,
        out: &mut Vec<(Value, Option<Value>)>,
    ) -> R<()> {
        if i == cs.len() {
            let k = self.eval(body, env)?;
            let v = match val {
                Some(v) => Some(self.eval(v, env)?),
                None => None,
            };
            out.push((k, v));
            return Ok(());
        }
        match &cs[i] {
            Clause::If(c) => {
                if self.truthy(&self.eval(c, env)?)? {
                    self.comp(cs, i + 1, body, val, env, out)?;
                }
            }
            Clause::For(p, e) => {
                let it = self.eval(e, env)?;
                for x in self.iter(&it)? {
                    let scope = env.child();
                    let mut b = Vec::new();
                    if self.match_pat(p, &x, &mut b)? {
                        for (k, v) in b {
                            scope.set(&k, v);
                        }
                        self.comp(cs, i + 1, body, val, &scope, out)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn eval_int(&self, e: &Expr, env: &Env) -> R<BigInt> {
        match self.eval(e, env)? {
            Value::Int(i) => Ok(i),
            v => Err(format!("expected int, got {}", v.type_name())),
        }
    }

    pub fn truthy(&self, v: &Value) -> R<bool> {
        match v {
            Value::Bool(b) => Ok(*b),
            v => Err(format!("expected bool, got {:?}", v)),
        }
    }

    fn lookup(&self, n: &str, env: &Env, line: usize) -> R<Value> {
        if let Some(v) = env.get(n) {
            return Ok(v);
        }
        if let Some(&a) = self.ctors.get(n) {
            return Ok(if a == 0 { Value::Variant(Rc::from(n), Rc::new(vec![])) } else { Value::Func(Rc::from(n)) });
        }
        if self.fns.contains_key(n) || crate::builtins::exists(n) {
            return Ok(Value::Func(Rc::from(n)));
        }
        Err(self.with_line(line, format!("unknown name '{}'", n)))
    }

    // ---------- calls ----------

    pub fn call_named(&self, name: &str, args: Vec<Value>, env: &Env) -> R<Value> {
        if let Some(v) = env.get(name) {
            return self.apply(&v, args);
        }
        self.call_global(name, args)
    }

    fn call_global(&self, name: &str, args: Vec<Value>) -> R<Value> {
        if self.fns.contains_key(name) {
            return match self.try_dispatch(name, &args)? {
                Some(v) => Ok(v),
                // your overloads add to a built-in of the same name instead of hiding it
                None if crate::builtins::exists(name) => crate::builtins::call(self, name, args),
                None => Err(format!(
                    "no overload of '{}' matches ({})",
                    name.replace(':', " "),
                    args.iter().map(|a| format!("{:?}", a)).collect::<Vec<_>>().join(", ")
                )),
            };
        }
        if let Some(&a) = self.ctors.get(name) {
            if args.len() != a {
                return Err(format!("{} takes {} values, got {}", name, a, args.len()));
            }
            return Ok(Value::Variant(Rc::from(name), Rc::new(args)));
        }
        crate::builtins::call(self, name, args)
    }

    /// Ok(None) if no clause matched.
    pub fn try_dispatch(&self, name: &str, args: &[Value]) -> R<Option<Value>> {
        let d = match self.own.get(name) {
            Some(d) if self.in_prelude.get() => d,
            _ => &self.fns[name],
        };
        if let Some(m) = &d.memo {
            if let Some(v) = m.borrow().get(args) {
                return Ok(Some(v.clone()));
            }
        }
        for c in &d.clauses {
            if c.params.len() != args.len() {
                continue;
            }
            let mut b = Vec::new();
            let mut ok = true;
            for (p, a) in c.params.iter().zip(args) {
                if !self.match_pat(p, a, &mut b)? {
                    ok = false;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let scope = if d.prelude { self.own_globals.child() } else { self.globals.child() };
            for (k, v) in b {
                scope.set(&k, v);
            }
            if let Some(g) = &c.guard {
                let was = self.in_prelude.replace(d.prelude);
                let pass = self.eval(g, &scope);
                self.in_prelude.set(was);
                if !self.truthy(&pass?)? {
                    continue;
                }
            }
            if self.depth.get() >= MAX_DEPTH {
                return Err(format!(
                    "recursion went {} calls deep in '{}': is a base case missing, or tried after the general case?",
                    MAX_DEPTH,
                    name.replace(':', " ")
                ));
            }
            self.depth.set(self.depth.get() + 1);
            self.frames.set(self.frames.get() + 1);
            let me = self.frames.get();
            let outer = self.frame.replace(me);
            let was = self.in_prelude.replace(d.prelude);
            self.live.borrow_mut().insert(me);
            let result = self.eval(&c.body, &scope);
            self.live.borrow_mut().remove(&me);
            self.in_prelude.set(was);
            self.frame.set(outer);
            self.depth.set(self.depth.get() - 1);
            let r = match result {
                // a `return` written in a block belongs to the fn the block was written in
                Err(e) if e == RETURN && self.ret_to.get() != me => return Err(e),
                Err(e) if e == RETURN => self.ret.borrow_mut().take().unwrap_or(Value::Unit),
                Err(e) if e == BREAK || e == CONTINUE => return Err("break/continue outside a loop".into()),
                r => r?,
            };
            if let Some(m) = &d.memo {
                m.borrow_mut().insert(args.to_vec(), r.clone());
            }
            return Ok(Some(r));
        }
        Ok(None)
    }

    pub fn apply(&self, f: &Value, args: Vec<Value>) -> R<Value> {
        match f {
            Value::Closure(c) => {
                let scope = c.env.child();
                let ps = &c.lambda.params;
                if ps.is_empty() {
                    match args.len() {
                        0 => {}
                        1 => scope.set("it", args.into_iter().next().unwrap()),
                        n => return Err(format!("block uses 'it' but got {} arguments", n)),
                    }
                } else {
                    // a single tuple argument may be spread over several params
                    let args = if ps.len() > 1 && args.len() == 1 {
                        match &args[0] {
                            Value::Tuple(t) | Value::List(t) if t.len() == ps.len() => t.to_vec(),
                            _ => args,
                        }
                    } else {
                        args
                    };
                    if ps.len() != args.len() {
                        return Err(format!("block takes {} arguments, got {}", ps.len(), args.len()));
                    }
                    let mut b = Vec::new();
                    for (p, a) in ps.iter().zip(&args) {
                        if !self.match_pat(p, a, &mut b)? {
                            return Err(format!("block argument {:?} does not match its pattern", a));
                        }
                    }
                    for (k, v) in b {
                        scope.set(&k, v);
                    }
                }
                if self.depth.get() >= MAX_DEPTH {
                    return Err(format!("recursion went {} calls deep in a block", MAX_DEPTH));
                }
                self.depth.set(self.depth.get() + 1);
                // A block whose fn has already finished (or that was written outside any fn) is a
                // function in its own right: `return` inside it returns from the block.
                let own = if self.live.borrow().contains(&c.home) {
                    None
                } else {
                    self.frames.set(self.frames.get() + 1);
                    Some(self.frames.get())
                };
                let outer = self.frame.replace(own.unwrap_or(c.home));
                let was = self.in_prelude.replace(c.prelude);
                let r = self.eval(&c.lambda.body, &scope);
                self.in_prelude.set(was);
                self.frame.set(outer);
                self.depth.set(self.depth.get() - 1);
                match r {
                    Err(e) if e == RETURN && own == Some(self.ret_to.get()) => Ok(self.ret.borrow_mut().take().unwrap_or(Value::Unit)),
                    r => r,
                }
            }
            Value::Func(n) => self.call_global(n, args),
            Value::Map(m) if args.len() == 1 => {
                m.get(&args[0]).cloned().ok_or_else(|| format!("key {:?} not in map", args[0]))
            }
            Value::Set(s) if args.len() == 1 => Ok(Value::Bool(s.contains(&args[0]))),
            v => Err(format!("{:?} is not callable", v)),
        }
    }

    // ---------- operators ----------

    pub fn binop(&self, op: &str, l: Value, r: Value) -> R<Value> {
        let key = format!("op:{}", op);
        if self.fns.contains_key(&key) {
            if let Some(v) = self.try_dispatch(&key, &[l.clone(), r.clone()])? {
                return Ok(v);
            }
        }
        use Value::*;
        Ok(match (op, l, r) {
            ("==", a, b) => Bool(a == b),
            ("!=", a, b) => Bool(a != b),
            (op @ ("<" | ">" | "<=" | ">="), a, b) if a.rank() != b.rank() => {
                let hint = if matches!(a, Bool(_)) { " (comparisons do not chain: write a < b && b < c)" } else { "" };
                return Err(format!("cannot order a {} against a {} with {}{}", a.type_name(), b.type_name(), op, hint));
            }
            ("<", a, b) => Bool(a < b),
            (">", a, b) => Bool(a > b),
            ("<=", a, b) => Bool(a <= b),
            (">=", a, b) => Bool(a >= b),
            ("in", x, coll) => Bool(match &coll {
                Set(s) => s.contains(&x),
                Map(m) => m.contains_key(&x),
                List(l) | Tuple(l) => l.contains(&x),
                Str(s) => match &x {
                    Str(sub) => s.contains(&**sub),
                    Char(c) => s.contains(*c),
                    _ => false,
                },
                Range(lo, hi) => match &x {
                    Int(i) => i >= lo && hi.as_ref().map_or(true, |h| i < h),
                    _ => false,
                },
                _ => return Err(format!("'in' not supported for {}", coll.type_name())),
            }),
            ("+", Int(a), Int(b)) => Int(a + b),
            ("-", Int(a), Int(b)) => Int(a - b),
            ("**", a, b) => crate::builtins::call(self, "pow", vec![a, b])?,
            ("*", Int(a), Int(b)) => Int(a * b),
            ("//", Int(a), Int(b)) => {
                if b.is_zero() {
                    return Err("division by zero".into());
                }
                Int(a.div_floor(&b))
            }
            ("%", Int(a), Int(b)) => {
                if b.is_zero() {
                    return Err("modulo by zero".into());
                }
                Int(a.mod_floor(&b))
            }
            // exact arithmetic: `/` never rounds, and anything touching a fraction stays exact
            (op @ ("+" | "-" | "*" | "/" | "//" | "%"), a @ (Int(_) | Frac(..)), b @ (Int(_) | Frac(..))) => {
                let ((an, ad), (bn, bd)) = (a.as_ratio().unwrap(), b.as_ratio().unwrap());
                if bn.is_zero() && matches!(op, "/" | "//" | "%") {
                    return Err("division by zero".into());
                }
                match op {
                    "+" => Value::ratio(&an * &bd + &bn * &ad, ad * bd),
                    "-" => Value::ratio(&an * &bd - &bn * &ad, ad * bd),
                    "*" => Value::ratio(an * bn, ad * bd),
                    "/" => Value::ratio(an * bd, ad * bn),
                    // floor(a / b), and the remainder that goes with it
                    _ => {
                        let (qn, qd) = Value::ratio(&an * &bd, &ad * &bn).as_ratio().unwrap();
                        let q = qn.div_floor(&qd);
                        if op == "//" { Int(q) } else { Value::ratio(&an * &bd - &q * &bn * &ad, ad * bd) }
                    }
                }
            }
            ("+", Str(a), Str(b)) => Value::str(&format!("{}{}", a, b)),
            ("+", Str(a), Char(b)) => Value::str(&format!("{}{}", a, b)),
            ("*", Str(a), Int(n)) => Value::str(&a.repeat(n.to_usize().unwrap_or(0))),
            // make_mut: when the left side is the only owner (as in `xs += ...`) these update in place
            ("+", List(mut a), List(b)) => {
                Rc::make_mut(&mut a).extend(b.iter().cloned());
                List(a)
            }
            ("+", Set(mut a), Set(b)) | ("|", Set(mut a), Set(b)) => {
                Rc::make_mut(&mut a).extend(b.iter().cloned());
                Set(a)
            }
            ("-", Set(mut a), Set(b)) => {
                let s = Rc::make_mut(&mut a);
                for x in b.iter() {
                    s.remove(x);
                }
                Set(a)
            }
            ("&", Set(a), Set(b)) => Set(Rc::new(a.intersection(&b).cloned().collect())),
            ("+", Map(mut a), Map(b)) => {
                Rc::make_mut(&mut a).extend(b.iter().map(|(k, v)| (k.clone(), v.clone())));
                Map(a)
            }
            // map - set of keys
            ("-", Map(mut a), Set(b)) => {
                let m = Rc::make_mut(&mut a);
                for k in b.iter() {
                    m.remove(k);
                }
                Map(a)
            }
            // tuples are vectors: + and - go element by element, * scales
            (op @ ("+" | "-"), Tuple(a), Tuple(b)) if a.len() == b.len() => {
                Tuple(Rc::new(a.iter().zip(b.iter()).map(|(x, y)| self.binop(op, x.clone(), y.clone())).collect::<R<_>>()?))
            }
            ("*", Tuple(a), k @ (Int(_) | Frac(..))) | ("*", k @ (Int(_) | Frac(..)), Tuple(a)) => {
                Tuple(Rc::new(a.iter().map(|x| self.binop("*", x.clone(), k.clone())).collect::<R<_>>()?))
            }
            // divide or wrap every component: by one number, or component by component
            (op @ ("/" | "//" | "%"), Tuple(a), k @ (Int(_) | Frac(..))) => {
                Tuple(Rc::new(a.iter().map(|x| self.binop(op, x.clone(), k.clone())).collect::<R<_>>()?))
            }
            (op @ ("//" | "%"), Tuple(a), Tuple(b)) if a.len() == b.len() => {
                Tuple(Rc::new(a.iter().zip(b.iter()).map(|(x, y)| self.binop(op, x.clone(), y.clone())).collect::<R<_>>()?))
            }
            ("&", Int(a), Int(b)) => Int(a & b),
            ("|", Int(a), Int(b)) => Int(a | b),
            ("^", Int(a), Int(b)) => Int(a ^ b),
            (op @ ("<<" | ">>"), Int(a), Int(b)) => {
                let n = big_to_usize(&b)?;
                Int(if op == "<<" { a << n } else { a >> n })
            }
            (op, a, b) => {
                let ov = if self.fns.contains_key(&key) { " (no overload matched)" } else { "" };
                return Err(format!("no operator {:?} {} {:?}{}", a, op, b, ov));
            }
        })
    }

    fn index(&self, v: &Value, i: &Value) -> R<Value> {
        match (v, i) {
            // xs[1..3], xs[2..]: a slice, clipped to what is there
            (Value::List(_) | Value::Tuple(_) | Value::Str(_), Value::Range(lo, hi)) => {
                let xs = self.iter(v)?;
                let clip = |n: &BigInt| n.to_usize().unwrap_or(if n.is_negative() { 0 } else { usize::MAX }).min(xs.len());
                let (a, b) = (clip(lo), hi.as_ref().map_or(xs.len(), clip));
                let part = xs[a..b.max(a)].to_vec();
                Ok(match v {
                    Value::Str(_) => Value::str(&part.iter().map(|c| c.to_string()).collect::<String>()),
                    Value::Tuple(_) => Value::Tuple(Rc::new(part)),
                    _ => Value::list(part),
                })
            }
            (Value::List(xs), Value::Int(n)) | (Value::Tuple(xs), Value::Int(n)) => {
                let len = xs.len() as i64;
                let n = n.to_i64().unwrap_or(i64::MAX);
                let k = if n < 0 { len + n } else { n };
                if k < 0 || k >= len {
                    return Err(format!("index {} out of bounds (len {})", n, len));
                }
                Ok(xs[k as usize].clone())
            }
            (Value::Str(s), Value::Int(n)) => {
                let len = s.chars().count() as i64;
                let n = n.to_i64().unwrap_or(i64::MAX);
                let k = if n < 0 { len + n } else { n };
                if k < 0 || k >= len {
                    return Err(format!("index {} out of bounds (len {})", n, len));
                }
                Ok(Value::Char(s.chars().nth(k as usize).unwrap()))
            }
            (Value::Map(m), k) => m.get(k).cloned().ok_or_else(|| format!("key {:?} not in map", k)),
            _ => Err(format!("cannot index {} with {}", v.type_name(), i.type_name())),
        }
    }

    // ---------- iteration ----------

    pub fn iter(&self, v: &Value) -> R<Vec<Value>> {
        Ok(match v {
            Value::List(xs) | Value::Tuple(xs) => xs.to_vec(),
            Value::Set(s) => s.iter().cloned().collect(),
            Value::Map(m) => m.iter().map(|(k, v)| Value::Tuple(Rc::new(vec![k.clone(), v.clone()]))).collect(),
            Value::Heap(h) => Value::heap_sorted(h),
            Value::Str(s) => s.chars().map(Value::Char).collect(),
            Value::Range(lo, Some(hi)) => {
                let mut out = Vec::new();
                let mut i = lo.clone();
                while &i < hi {
                    out.push(Value::Int(i.clone()));
                    i += 1;
                }
                out
            }
            Value::Range(_, None) | Value::Iterate(_) => {
                return Err("cannot materialize an infinite sequence (use nth, take or find)".into())
            }
            v => return Err(format!("{} is not iterable", v.type_name())),
        })
    }

    // ---------- patterns ----------

    pub fn match_pat(&self, p: &Pat, v: &Value, b: &mut Vec<(String, Value)>) -> R<bool> {
        Ok(match p {
            Pat::Wild => true,
            // a name used twice in one pattern must stand for equal values both times
            Pat::Var(n) => match b.iter().find(|(k, _)| k == n) {
                Some((_, first)) => first == v,
                None => {
                    b.push((n.clone(), v.clone()));
                    true
                }
            },
            Pat::Typed(n, ty) => {
                let ok = match (ty.as_str(), v) {
                    (t, v) if t == v.type_name() => true,
                    ("num", Value::Int(_) | Value::Frac(..)) => true,
                    ("any", _) => true,
                    (t, Value::Variant(name, _)) => {
                        self.types.get(t).map_or(false, |vs| vs.iter().any(|x| **x == **name))
                    }
                    _ => false,
                };
                if ok {
                    b.push((n.clone(), v.clone()));
                }
                ok
            }
            Pat::Int(i) => matches!(v, Value::Int(j) if i == j),
            Pat::Str(s) => matches!(v, Value::Str(t) if **t == **s),
            Pat::Char(c) => matches!(v, Value::Char(d) if c == d),
            Pat::Bool(b) => matches!(v, Value::Bool(d) if b == d),
            // a misspelt constructor would otherwise just never match
            Pat::Ctor(n, _) if !self.ctors.contains_key(n) => {
                return Err(format!("unknown constructor '{}' in a pattern", n));
            }
            Pat::Ctor(n, ps) => match v {
                Value::Variant(m, args) if **m == **n && args.len() == ps.len() => {
                    for (p, a) in ps.iter().zip(args.iter()) {
                        if !self.match_pat(p, a, b)? {
                            return Ok(false);
                        }
                    }
                    true
                }
                _ => false,
            },
            Pat::Tuple(ps) => match v {
                Value::Unit => ps.is_empty(),
                Value::Tuple(xs) if xs.len() == ps.len() => {
                    for (p, x) in ps.iter().zip(xs.iter()) {
                        if !self.match_pat(p, x, b)? {
                            return Ok(false);
                        }
                    }
                    true
                }
                _ => false,
            },
            Pat::List(ps, rest) => match v {
                Value::List(xs) if xs.len() == ps.len() || (rest.is_some() && xs.len() >= ps.len()) => {
                    for (p, x) in ps.iter().zip(xs.iter()) {
                        if !self.match_pat(p, x, b)? {
                            return Ok(false);
                        }
                    }
                    if let Some(r) = rest {
                        b.push((r.clone(), Value::list(xs[ps.len()..].to_vec())));
                    }
                    true
                }
                _ => false,
            },
            Pat::StrPat(sp) => {
                let s = match v {
                    Value::Str(s) => s,
                    _ => return Ok(false),
                };
                let caps = match sp.re.captures(s) {
                    Some(c) => c,
                    None => return Ok(false),
                };
                for (i, (name, conv)) in sp.caps.iter().enumerate() {
                    let raw = caps.name(&format!("c{}", i)).map_or("", |m| m.as_str());
                    let val = match conv {
                        Conv::Int => Value::Int(raw.trim_start_matches('+').parse().map_err(|_| format!("bad int {:?}", raw))?),
                        Conv::Char => Value::Char(raw.chars().next().unwrap_or(' ')),
                        Conv::Str => Value::str(raw),
                        Conv::Auto => match raw.trim_start_matches('+').parse::<BigInt>() {
                            Ok(i) => Value::Int(i),
                            Err(_) => Value::str(raw),
                        },
                    };
                    let key = name.clone().unwrap_or_else(|| format!("${}", i));
                    b.push((key, val));
                }
                true
            }
        })
    }
}

fn not_var(name: &str) -> String {
    format!("cannot update '{}': declare it with `var {} = ...` first", name, name)
}

pub fn big_to_usize(i: &BigInt) -> R<usize> {
    if i.is_negative() {
        return Err(format!("expected a non-negative number, got {}", i));
    }
    i.to_usize().ok_or_else(|| format!("number too large: {}", i))
}

pub fn set_of(v: Vec<Value>) -> Value {
    Value::Set(Rc::new(v.into_iter().collect::<BTreeSet<_>>()))
}
