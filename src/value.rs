use crate::ast::Lambda;
use num_bigint::BigInt;
use std::cell::RefCell;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

#[derive(Clone)]
pub enum Value {
    Unit,
    Bool(bool),
    Int(BigInt),
    /// exact fraction in lowest terms, denominator > 1 (whole results are always Int)
    Frac(BigInt, BigInt),
    Char(char),
    Str(Rc<str>),
    Tuple(Rc<Vec<Value>>),
    List(Rc<Vec<Value>>),
    Set(Rc<BTreeSet<Value>>),
    Map(Rc<BTreeMap<Value, Value>>),
    /// priority queue, smallest first; unlike a set it keeps duplicates
    Heap(Rc<BinaryHeap<Reverse<Value>>>),
    Variant(Rc<str>, Rc<Vec<Value>>),
    Range(BigInt, Option<BigInt>), // [lo, hi) ; None = infinite
    Iterate(Rc<(Value, Value)>),   // (initial state, step fn) — infinite lazy sequence
    Closure(Rc<Closure>),
    Func(Rc<str>), // named function / builtin / constructor
}

pub struct Closure {
    pub lambda: Rc<Lambda>,
    pub env: Env,
    /// the fn call the block was written in: where a `return` inside it goes
    pub home: u64,
    /// written in the prelude: it keeps calling the prelude's own functions
    pub prelude: bool,
}

#[derive(Clone)]
pub struct Env(pub Rc<Scope>);

pub struct Scope {
    pub vars: RefCell<HashMap<String, Value>>,
    /// names declared with `var` in this scope
    pub muts: RefCell<HashSet<String>>,
    pub parent: Option<Env>,
}

impl Env {
    pub fn root() -> Env {
        Env(Rc::new(Scope { vars: RefCell::new(HashMap::new()), muts: RefCell::new(HashSet::new()), parent: None }))
    }
    pub fn child(&self) -> Env {
        Env(Rc::new(Scope { vars: RefCell::new(HashMap::new()), muts: RefCell::new(HashSet::new()), parent: Some(self.clone()) }))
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
    pub fn remove(&self, k: &str) {
        self.0.vars.borrow_mut().remove(k);
        self.0.muts.borrow_mut().remove(k);
    }
    pub fn declare(&self, k: &str, v: Value) {
        self.0.muts.borrow_mut().insert(k.to_string());
        self.set(k, v);
    }
    /// The scope holding the nearest `var` named k.
    pub fn var_scope(&self, k: &str, globals: bool) -> Option<&Env> {
        let mut s = Some(self);
        while let Some(e) = s {
            let skip = !globals && e.0.parent.is_none() && !Rc::ptr_eq(&e.0, &self.0);
            if !skip && !e.0.muts.borrow().is_empty() && e.0.muts.borrow().contains(k) {
                return Some(e);
            }
            s = e.0.parent.as_ref();
        }
        None
    }
    /// Reassign the nearest `var` named k. Gives the value back if there is none.
    /// Inside a fn, plain `x = e` never reaches a global var: it would turn every local
    /// binding into a possible write to someone else's global. `x += e` and `x[i] = e` do reach.
    /// The nearest scope that holds `k` at all.
    pub fn owner(&self, k: &str) -> Option<&Env> {
        let mut s = Some(self);
        while let Some(e) = s {
            if e.0.vars.borrow().contains_key(k) {
                return Some(e);
            }
            s = e.0.parent.as_ref();
        }
        None
    }
    pub fn assign(&self, k: &str, v: Value) -> Result<(), Value> {
        match self.var_scope(k, false) {
            Some(e) => {
                e.set(k, v);
                Ok(())
            }
            None => Err(v),
        }
    }
    /// Move a `var`'s value out (leaving unit) so it can be updated in place, with the scope to put it back in.
    pub fn take_var(&self, k: &str) -> Option<(Env, Value)> {
        let e = self.var_scope(k, true)?;
        let v = e.0.vars.borrow_mut().insert(k.to_string(), Value::Unit)?;
        Some((e.clone(), v))
    }
}

impl Value {
    pub fn rank(&self) -> u8 {
        match self {
            Value::Unit => 0,
            Value::Bool(_) => 1,
            Value::Int(_) | Value::Frac(..) => 2,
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
            Value::Heap(_) => 14,
        }
    }
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Unit => "unit",
            Value::Bool(_) => "bool",
            Value::Int(_) => "int",
            Value::Frac(..) => "frac",
            Value::Char(_) => "char",
            Value::Str(_) => "str",
            Value::Tuple(_) => "tuple",
            Value::List(_) => "list",
            Value::Set(_) => "set",
            Value::Map(_) => "map",
            Value::Heap(_) => "heap",
            Value::Variant(..) => "variant",
            Value::Range(..) => "range",
            Value::Iterate(_) => "sequence",
            Value::Closure(_) | Value::Func(_) => "fn",
        }
    }
    /// n/d in lowest terms; an Int when it comes out whole. d must not be zero.
    pub fn ratio(n: BigInt, d: BigInt) -> Value {
        use num_integer::Integer;
        use num_traits::{One, Signed};
        let g = n.gcd(&d);
        let (mut n, mut d) = (n / &g, d / &g);
        if d.is_negative() {
            n = -n;
            d = -d;
        }
        if d.is_one() { Value::Int(n) } else { Value::Frac(n, d) }
    }
    /// (numerator, denominator) of an int or frac
    pub fn as_ratio(&self) -> Option<(BigInt, BigInt)> {
        match self {
            Value::Int(i) => Some((i.clone(), BigInt::from(1))),
            Value::Frac(n, d) => Some((n.clone(), d.clone())),
            _ => None,
        }
    }
    /// a heap's items, smallest first
    pub fn heap_sorted(h: &BinaryHeap<Reverse<Value>>) -> Vec<Value> {
        let mut xs: Vec<Value> = h.iter().map(|r| r.0.clone()).collect();
        xs.sort();
        xs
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
            (Int(a), Frac(n, d)) => (a * d).cmp(n),
            (Frac(n, d), Int(b)) => n.cmp(&(b * d)),
            (Frac(a, b), Frac(c, d)) => (a * d).cmp(&(c * b)),
            (Char(a), Char(b)) => a.cmp(b),
            (Str(a), Str(b)) => a.cmp(b),
            // the very same collection needs no walk: this is what keeps a grid cheap as a memo key
            (Tuple(a), Tuple(b)) | (List(a), List(b)) if Rc::ptr_eq(a, b) => Ordering::Equal,
            (Set(a), Set(b)) if Rc::ptr_eq(a, b) => Ordering::Equal,
            (Map(a), Map(b)) if Rc::ptr_eq(a, b) => Ordering::Equal,
            (Tuple(a), Tuple(b)) | (List(a), List(b)) => a.cmp(b),
            (Set(a), Set(b)) => a.cmp(b),
            (Map(a), Map(b)) => a.cmp(b),
            (Heap(a), Heap(b)) => Value::heap_sorted(a).cmp(&Value::heap_sorted(b)),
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
        // quick answers first: the very same collection, or collections of different sizes
        match (self, o) {
            (Value::List(a), Value::List(b)) | (Value::Tuple(a), Value::Tuple(b)) => {
                if Rc::ptr_eq(a, b) {
                    return true;
                }
                if a.len() != b.len() {
                    return false;
                }
            }
            (Value::Map(a), Value::Map(b)) => {
                if Rc::ptr_eq(a, b) {
                    return true;
                }
                if a.len() != b.len() {
                    return false;
                }
            }
            (Value::Set(a), Value::Set(b)) => {
                if Rc::ptr_eq(a, b) {
                    return true;
                }
                if a.len() != b.len() {
                    return false;
                }
            }
            _ => {}
        }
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
            Frac(n, d) => write!(f, "{}/{}", n, d),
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
            Heap(h) => {
                write!(f, "heap[")?;
                join(f, Value::heap_sorted(h).iter())?;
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
