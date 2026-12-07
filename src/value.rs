use crate::ast::Lambda;
use num_bigint::BigInt;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::rc::Rc;

#[derive(Clone)]
pub enum Value {
    Unit,
    Bool(bool),
    Int(BigInt),
    Char(char),
    Str(Rc<str>),
    Tuple(Rc<Vec<Value>>),
    List(Rc<Vec<Value>>),
    Set(Rc<BTreeSet<Value>>),
    Map(Rc<BTreeMap<Value, Value>>),
    Variant(Rc<str>, Rc<Vec<Value>>),
    Range(BigInt, Option<BigInt>), // [lo, hi) ; None = infinite
    Iterate(Rc<(Value, Value)>),   // (initial state, step fn) — infinite lazy sequence
    Closure(Rc<Closure>),
    Func(Rc<str>), // named function / builtin / constructor
}

pub struct Closure {
    pub lambda: Rc<Lambda>,
    pub env: Env,
}

#[derive(Clone)]
pub struct Env(pub Rc<Scope>);

pub struct Scope {
    pub vars: RefCell<HashMap<String, Value>>,
    pub parent: Option<Env>,
}

impl Env {
    pub fn root() -> Env {
        Env(Rc::new(Scope { vars: RefCell::new(HashMap::new()), parent: None }))
    }
    pub fn child(&self) -> Env {
        Env(Rc::new(Scope { vars: RefCell::new(HashMap::new()), parent: Some(self.clone()) }))
    }
    pub fn get(&self, k: &str) -> Option<Value> {
        let mut s = Some(self);
        while let Some(e) = s {
            if let Some(v) = e.0.vars.borrow().get(k) {
                return Some(v.clone());
            }
            s = e.0.parent.as_ref();
        }
        None
    }
    pub fn set(&self, k: &str, v: Value) {
        self.0.vars.borrow_mut().insert(k.to_string(), v);
    }
}

impl Value {
    fn rank(&self) -> u8 {
        match self {
            Value::Unit => 0,
            Value::Bool(_) => 1,
            Value::Int(_) => 2,
            Value::Char(_) => 3,
            Value::Str(_) => 4,
            Value::Tuple(_) => 5,
            Value::List(_) => 6,
            Value::Set(_) => 7,
            Value::Map(_) => 8,
            Value::Variant(..) => 9,
            Value::Range(..) => 10,
            Value::Iterate(_) => 11,
            Value::Closure(_) => 12,
            Value::Func(_) => 13,
        }
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Unit => "unit",
            Value::Bool(_) => "bool",
            Value::Int(_) => "int",
            Value::Char(_) => "char",
            Value::Str(_) => "str",
            Value::Tuple(_) => "tuple",
            Value::List(_) => "list",
            Value::Set(_) => "set",
            Value::Map(_) => "map",
            Value::Variant(..) => "variant",
            Value::Range(..) => "range",
            Value::Iterate(_) => "sequence",
            Value::Closure(_) | Value::Func(_) => "fn",
        }
    }
    pub fn str(s: &str) -> Value {
        Value::Str(Rc::from(s))
    }
    pub fn list(v: Vec<Value>) -> Value {
        Value::List(Rc::new(v))
    }
}

impl Ord for Value {
    fn cmp(&self, o: &Self) -> Ordering {
        use Value::*;
        match (self, o) {
            (Unit, Unit) => Ordering::Equal,
            (Bool(a), Bool(b)) => a.cmp(b),
            (Int(a), Int(b)) => a.cmp(b),
            (Char(a), Char(b)) => a.cmp(b),
            (Str(a), Str(b)) => a.cmp(b),
            (Tuple(a), Tuple(b)) | (List(a), List(b)) => a.cmp(b),
            (Set(a), Set(b)) => a.cmp(b),
            (Map(a), Map(b)) => a.cmp(b),
            (Variant(n, a), Variant(m, b)) => n.cmp(m).then_with(|| a.cmp(b)),
            (Range(a, b), Range(c, d)) => a.cmp(c).then_with(|| b.cmp(d)),
            (Iterate(a), Iterate(b)) => (Rc::as_ptr(a) as usize).cmp(&(Rc::as_ptr(b) as usize)),
            (Closure(a), Closure(b)) => (Rc::as_ptr(a) as usize).cmp(&(Rc::as_ptr(b) as usize)),
            (Func(a), Func(b)) => a.cmp(b),
            _ => self.rank().cmp(&o.rank()),
        }
    }
}
impl PartialOrd for Value {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl PartialEq for Value {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Value {}

fn join<'a, I: Iterator<Item = &'a Value>>(f: &mut fmt::Formatter, it: I) -> fmt::Result {
    for (i, v) in it.enumerate() {
        if i > 0 {
            write!(f, ", ")?;
        }
        write!(f, "{:?}", v)?;
    }
    Ok(())
}

/// Debug = source-like repr (strings quoted)
impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use Value::*;
        match self {
            Unit => write!(f, "()"),
            Bool(b) => write!(f, "{}", b),
            Int(i) => write!(f, "{}", i),
            Char(c) => write!(f, "{:?}", c),
            Str(s) => write!(f, "{:?}", s),
            Tuple(xs) => {
                write!(f, "(")?;
                join(f, xs.iter())?;
                write!(f, ")")
            }
            List(xs) => {
                write!(f, "[")?;
                join(f, xs.iter())?;
                write!(f, "]")
            }
            Set(xs) => {
                write!(f, "#[")?;
                join(f, xs.iter())?;
                write!(f, "]")
            }
            Map(m) => {
                if m.is_empty() {
                    return write!(f, "[:]");
                }
                write!(f, "[")?;
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{:?}: {:?}", k, v)?;
                }
                write!(f, "]")
            }
            Variant(n, args) => {
                write!(f, "{}", n)?;
                if !args.is_empty() {
                    write!(f, "(")?;
                    join(f, args.iter())?;
                    write!(f, ")")?;
                }
                Ok(())
            }
            Range(a, Some(b)) => write!(f, "{}..<{}", a, b),
            Range(a, None) => write!(f, "{}..", a),
            Iterate(_) => write!(f, "<sequence>"),
            Closure(_) => write!(f, "<fn>"),
            Func(n) => write!(f, "<fn {}>", n),
        }
    }
}

/// Display = plain output (top-level strings unquoted)
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Str(s) => write!(f, "{}", s),
            Value::Char(c) => write!(f, "{}", c),
            other => write!(f, "{:?}", other),
        }
    }
}
