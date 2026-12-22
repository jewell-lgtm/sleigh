use num_bigint::BigInt;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum Pat {
    Wild,
    Var(String),
    Typed(String, String), // name: type
    Int(BigInt),
    Str(String),
    Char(char),
    Bool(bool),
    Ctor(String, Vec<Pat>), // App(d), Oct
    Tuple(Vec<Pat>),
    List(Vec<Pat>, Option<String>), // [a, b, ...rest]
    StrPat(Rc<StrPattern>),          // "up {n:int}"
}

#[derive(Debug)]
pub struct StrPattern {
    pub source: String,
    pub re: regex::Regex,
    /// (name or None for positional, conversion)
    pub caps: Vec<(Option<String>, Conv)>,
}

#[derive(Debug, Clone, Copy)]
pub enum Conv {
    Auto,
    Int,
    Char,
    Str,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(BigInt),
    Str(String),
    Char(char),
    Bool(bool),
    Var(String, usize),
    It,
    List(Vec<Expr>),
    Set(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    Tuple(Vec<Expr>),
    Comp { kind: CompKind, body: Box<Expr>, val: Option<Box<Expr>>, clauses: Vec<Clause> },
    Range { lo: Box<Expr>, hi: Option<Box<Expr>>, inclusive: bool },
    Lambda(Rc<Lambda>),
    /// named call; name may be labeled e.g. "replace:with"
    Call { name: String, args: Vec<Expr>, line: usize },
    /// calling an arbitrary expression value
    Apply { f: Box<Expr>, args: Vec<Expr>, line: usize },
    BinOp { op: String, l: Box<Expr>, r: Box<Expr>, line: usize },
    Unary { op: String, e: Box<Expr>, line: usize },
    Index { e: Box<Expr>, idx: Box<Expr>, line: usize },
    Pipe { l: Box<Expr>, r: Box<Expr>, line: usize },
    If { cond: Box<Expr>, then: Box<Expr>, els: Option<Box<Expr>> },
    Match { subject: Box<Expr>, arms: Rc<Vec<Arm>>, line: usize },
    Block(Vec<Stmt>),
    Placeholder,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompKind {
    List,
    Set,
    Map,
}

#[derive(Debug, Clone)]
pub enum Clause {
    For(Pat, Expr),
    If(Expr),
}

#[derive(Debug)]
pub struct Lambda {
    pub params: Vec<Pat>,
    pub body: Expr,
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub pats: Vec<Pat>,
    pub binds: Vec<String>, // positional capture names after ':'
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    /// `x = e`: reassigns the nearest `var` of that name, otherwise binds in this scope
    Let(Pat, Expr, usize),
    /// `var x = e`: a binding that inner scopes may reassign
    Var(Pat, Expr),
    /// `x += e`
    OpAssign { name: String, op: String, value: Expr, line: usize },
    /// `m[k] = e`, `m[k][j] += e`
    SetIndex { name: String, path: Vec<Expr>, op: Option<String>, value: Expr, line: usize },
    While(Expr, Expr),
    For(Pat, Expr, Expr),
    Break,
    Continue,
    Return(Option<Expr>),
    Expr(Expr),
}

#[derive(Debug)]
pub struct FnClause {
    pub params: Vec<Pat>,
    pub guard: Option<Expr>,
    pub body: Expr,
    pub line: usize,
}

#[derive(Debug)]
pub enum Item {
    Type { name: String, variants: Vec<(String, usize)> },
    Fn { name: String, memo: bool, clause: FnClause },
    Test { name: Option<String>, body: Expr, line: usize },
    Stmt(Stmt),
}
