use crate::interp::{big_to_usize, int, set_of, Interp, R};
use crate::value::Value;
use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{Signed, ToPrimitive, Zero};
use std::collections::BTreeMap;
use std::rc::Rc;

const NAMES: &[&str] = &[
    "words", "lines", "paragraphs", "ints", "chars", "split", "trim", "join", "str", "int", "len", "sum",
    "product", "count", "map", "filter", "fold:from", "reduce", "any", "all", "min", "max", "sort", "sortBy",
    "reverse", "first", "last", "take", "drop", "find", "nth", "iterate", "list", "set", "keys", "values",
    "replace:with", "base", "abs", "gcd", "lcm", "print", "trace", "zip", "enumerate", "flatten", "range", "stdin", "read", "env", "arg", "example",
    "num", "den", "floor", "ceil", "round",
    "get:or", "counts", "windows", "chunks", "transpose", "combinations", "permutations", "minBy", "maxBy",
    "groupBy", "sign", "pow", "pow:mod", "sqrt", "digits", "startsWith", "endsWith", "indexOf", "unique",
    "takeWhile", "dropWhile", "slice", "repeat", "upper", "lower", "isDigit", "isAlpha", "isUpper", "isLower",
    "ord", "chr", "int:base", "manhattan",
];

pub fn exists(name: &str) -> bool {
    NAMES.contains(&name)
}

fn want_str(v: &Value) -> R<Rc<str>> {
    match v {
        Value::Str(s) => Ok(s.clone()),
        Value::Char(c) => Ok(Rc::from(c.to_string())),
        v => Err(format!("expected str, got {:?}", v)),
    }
}

fn want_int(v: &Value) -> R<BigInt> {
    match v {
        Value::Int(i) => Ok(i.clone()),
        v => Err(format!("expected int, got {:?}", v)),
    }
}

fn arity(name: &str, args: &[Value], n: usize) -> R<()> {
    if args.len() != n {
        return Err(format!("{} takes {} argument(s), got {}", name.replace(':', " "), n, args.len()));
    }
    Ok(())
}

pub fn call(it: &Interp, name: &str, args: Vec<Value>) -> R<Value> {
    let a = &args;
    Ok(match name {
        "words" => {
            arity(name, a, 1)?;
            Value::list(want_str(&a[0])?.split_whitespace().map(Value::str).collect())
        }
        "lines" => {
            arity(name, a, 1)?;
            Value::list(want_str(&a[0])?.lines().map(Value::str).collect())
        }
        "paragraphs" => {
            arity(name, a, 1)?;
            let s = want_str(&a[0])?.replace("\r\n", "\n");
            Value::list(s.trim().split("\n\n").map(Value::str).collect())
        }
        "ints" => {
            arity(name, a, 1)?;
            let re = regex::Regex::new(r"-?\d+").unwrap();
            let s = want_str(&a[0])?;
            Value::list(re.find_iter(&s).map(|m| Value::Int(m.as_str().parse().unwrap())).collect())
        }
        "chars" => {
            arity(name, a, 1)?;
            Value::list(want_str(&a[0])?.chars().map(Value::Char).collect())
        }
        "split" => {
            arity(name, a, 2)?;
            let s = want_str(&a[0])?;
            let sep = want_str(&a[1])?;
            Value::list(s.split(&*sep).map(Value::str).collect())
        }
        "trim" => Value::str(want_str(&a[0])?.trim()),
        "join" => {
            // join(xs) glues with nothing between
            let sep = if a.len() == 1 { Rc::from("") } else { want_str(&a[1])? };
            let parts: Vec<String> = it.iter(&a[0])?.iter().map(|v| v.to_string()).collect();
            Value::str(&parts.join(&sep))
        }
        "str" => {
            arity(name, a, 1)?;
            Value::str(&a[0].to_string())
        }
        "int" => {
            arity(name, a, 1)?;
            match &a[0] {
                Value::Int(_) => a[0].clone(),
                Value::Char(c) => int(c.to_digit(10).ok_or_else(|| format!("{:?} is not a digit", c))? as i64),
                Value::Str(s) => Value::Int(s.trim().parse().map_err(|_| format!("cannot parse {:?} as int", s))?),
                Value::Bool(b) => int(*b as i64),
                Value::Frac(..) => return Err(format!("{} is not whole: pick floor, ceil or round", a[0])),
                v => return Err(format!("cannot convert {:?} to int", v)),
            }
        }
        "len" => {
            arity(name, a, 1)?;
            int(match &a[0] {
                Value::Str(s) => s.chars().count(),
                Value::Map(m) => m.len(),
                Value::Set(s) => s.len(),
                v => it.iter(v)?.len(),
            } as i64)
        }
        "sum" | "product" => {
            arity(name, a, 1)?;
            // through the operators, so fractions, vectors and your own types add up too
            let op = if name == "sum" { "+" } else { "*" };
            let mut xs = it.iter(&a[0])?.into_iter();
            match xs.next() {
                None => int(if name == "sum" { 0 } else { 1 }),
                Some(first) => xs.try_fold(first, |acc, v| it.binop(op, acc, v))?,
            }
        }
        "count" => match a.len() {
            1 => int(it.iter(&a[0])?.len() as i64),
            2 => {
                let mut n = 0;
                for v in it.iter(&a[0])? {
                    if it.truthy(&it.apply(&a[1], vec![v])?)? {
                        n += 1;
                    }
                }
                int(n)
            }
            _ => return Err("count takes 1 or 2 arguments".into()),
        },
        "map" => {
            arity(name, a, 2)?;
            let out: Vec<Value> = it.iter(&a[0])?.into_iter().map(|v| it.apply(&a[1], vec![v])).collect::<R<_>>()?;
            match &a[0] {
                Value::Set(_) => set_of(out),
                _ => Value::list(out),
            }
        }
        "filter" => {
            arity(name, a, 2)?;
            let mut out = Vec::new();
            for v in it.iter(&a[0])? {
                if it.truthy(&it.apply(&a[1], vec![v.clone()])?)? {
                    out.push(v);
                }
            }
            match &a[0] {
                Value::Set(_) => set_of(out),
                _ => Value::list(out),
            }
        }
        "fold:from" => {
            arity(name, a, 3)?;
            let mut acc = a[1].clone();
            for v in it.iter(&a[0])? {
                acc = it.apply(&a[2], vec![acc, v])?;
            }
            acc
        }
        "reduce" => {
            arity(name, a, 2)?;
            let mut xs = it.iter(&a[0])?.into_iter();
            let mut acc = xs.next().ok_or("reduce of empty collection")?;
            for v in xs {
                acc = it.apply(&a[1], vec![acc, v])?;
            }
            acc
        }
        "any" | "all" => {
            arity(name, a, 2)?;
            let want = name == "any";
            for v in it.iter(&a[0])? {
                if it.truthy(&it.apply(&a[1], vec![v])?)? == want {
                    return Ok(Value::Bool(want));
                }
            }
            Value::Bool(!want)
        }
        // a set is ordered, so its ends are cheap: this is what makes a set a priority queue
        "first" | "min" if matches!(a.as_slice(), [Value::Set(_)]) => match &a[0] {
            Value::Set(s) => s.first().cloned().ok_or_else(|| format!("{} of an empty set", name))?,
            _ => unreachable!(),
        },
        "last" | "max" if matches!(a.as_slice(), [Value::Set(_)]) => match &a[0] {
            Value::Set(s) => s.last().cloned().ok_or_else(|| format!("{} of an empty set", name))?,
            _ => unreachable!(),
        },
        "min" | "max" => {
            let xs = if a.len() == 1 { it.iter(&a[0])? } else { a.clone() };
            let r = if name == "min" { xs.into_iter().min() } else { xs.into_iter().max() };
            r.ok_or_else(|| format!("{} of an empty collection", name))?
        }
        "sort" => {
            arity(name, a, 1)?;
            let mut xs = it.iter(&a[0])?;
            xs.sort();
            Value::list(xs)
        }
        "sortBy" => {
            arity(name, a, 2)?;
            let mut keyed: Vec<(Value, Value)> =
                it.iter(&a[0])?.into_iter().map(|v| Ok((it.apply(&a[1], vec![v.clone()])?, v))).collect::<R<_>>()?;
            keyed.sort_by(|x, y| x.0.cmp(&y.0));
            Value::list(keyed.into_iter().map(|(_, v)| v).collect())
        }
        "reverse" => {
            arity(name, a, 1)?;
            match &a[0] {
                Value::Str(s) => Value::str(&s.chars().rev().collect::<String>()),
                v => {
                    let mut xs = it.iter(v)?;
                    xs.reverse();
                    Value::list(xs)
                }
            }
        }
        "first" => it.iter(&a[0])?.into_iter().next().ok_or("first of empty collection")?,
        "last" => it.iter(&a[0])?.into_iter().last().ok_or("last of empty collection")?,
        "take" => {
            arity(name, a, 2)?;
            let n = big_to_usize(&want_int(&a[1])?)?;
            Value::list(lazy_take(it, &a[0], n)?)
        }
        "drop" => {
            arity(name, a, 2)?;
            let n = big_to_usize(&want_int(&a[1])?)?;
            Value::list(it.iter(&a[0])?.into_iter().skip(n).collect())
        }
        "find" => {
            arity(name, a, 2)?;
            match &a[0] {
                Value::Range(lo, None) => {
                    let mut i = lo.clone();
                    loop {
                        let v = Value::Int(i.clone());
                        if it.truthy(&it.apply(&a[1], vec![v.clone()])?)? {
                            return Ok(v);
                        }
                        i += 1;
                    }
                }
                Value::Iterate(st) => {
                    let mut cur = st.0.clone();
                    loop {
                        if it.truthy(&it.apply(&a[1], vec![cur.clone()])?)? {
                            return Ok(cur);
                        }
                        cur = it.apply(&st.1, vec![cur])?;
                    }
                }
                v => {
                    for x in it.iter(v)? {
                        if it.truthy(&it.apply(&a[1], vec![x.clone()])?)? {
                            return Ok(x);
                        }
                    }
                    return Err("find: nothing matched".into());
                }
            }
        }
        "nth" => {
            arity(name, a, 2)?;
            let n = want_int(&a[1])?;
            match &a[0] {
                Value::Iterate(st) => nth_with_cycles(it, &st.0, &st.1, &n)?,
                Value::Range(lo, hi) => {
                    let v = lo + &n;
                    if hi.as_ref().map_or(false, |h| &v >= h) {
                        return Err(format!("nth: {} out of range", n));
                    }
                    Value::Int(v)
                }
                v => {
                    let xs = it.iter(v)?;
                    let i = big_to_usize(&n)?;
                    xs.get(i).cloned().ok_or_else(|| format!("nth: index {} out of bounds", n))?
                }
            }
        }
        "iterate" => {
            arity(name, a, 2)?;
            Value::Iterate(Rc::new((a[0].clone(), a[1].clone())))
        }
        "list" => Value::list(it.iter(&a[0])?),
        "set" => set_of(it.iter(&a[0])?),
        "keys" => match &a[0] {
            Value::Map(m) => Value::list(m.keys().cloned().collect()),
            v => return Err(format!("keys of {}", v.type_name())),
        },
        "values" => match &a[0] {
            Value::Map(m) => Value::list(m.values().cloned().collect()),
            v => return Err(format!("values of {}", v.type_name())),
        },
        "replace:with" => {
            arity(name, a, 3)?;
            let s = want_str(&a[0])?;
            Value::str(&s.replace(&*want_str(&a[1])?, &want_str(&a[2])?))
        }
        "base" => {
            arity(name, a, 2)?;
            let n = want_int(&a[0])?;
            let b = want_int(&a[1])?.to_u32().filter(|b| (2..=36).contains(b)).ok_or("base must be 2..36")?;
            Value::str(&n.to_str_radix(b))
        }
        "abs" => match &a[0] {
            Value::Frac(n, d) => Value::Frac(n.abs(), d.clone()),
            v => Value::Int(want_int(v)?.abs()),
        },
        "num" | "den" | "floor" | "ceil" | "round" => {
            arity(name, a, 1)?;
            let (n, d) = a[0].as_ratio().ok_or_else(|| format!("{} of {}", name, a[0].type_name()))?;
            Value::Int(match name {
                "num" => n,
                "den" => d,
                "floor" => n.div_floor(&d),
                "ceil" => -(-n).div_floor(&d),
                // halves round up
                _ => {
                    let twice: BigInt = n * 2 + &d;
                    twice.div_floor(&(d * 2))
                }
            })
        }
        "gcd" => Value::Int(want_int(&a[0])?.gcd(&want_int(&a[1])?)),
        "lcm" => Value::Int(want_int(&a[0])?.lcm(&want_int(&a[1])?)),
        "print" | "trace" => {
            for v in a {
                eprintln!("{}", v);
            }
            a.last().cloned().unwrap_or(Value::Unit)
        }
        "zip" => {
            arity(name, a, 2)?;
            let (x, y) = (it.iter(&a[0])?, it.iter(&a[1])?);
            Value::list(x.into_iter().zip(y).map(|(p, q)| Value::Tuple(Rc::new(vec![p, q]))).collect())
        }
        "enumerate" => Value::list(
            it.iter(&a[0])?.into_iter().enumerate().map(|(i, v)| Value::Tuple(Rc::new(vec![int(i as i64), v]))).collect(),
        ),
        "flatten" => {
            let mut out = Vec::new();
            for v in it.iter(&a[0])? {
                out.extend(it.iter(&v)?);
            }
            Value::list(out)
        }
        "stdin" => {
            arity(name, a, 0)?;
            Value::str(&stdin_text()?)
        }
        "read" => {
            arity(name, a, 1)?;
            let path = want_str(&a[0])?;
            Value::str(&std::fs::read_to_string(&*path).map_err(|e| format!("cannot read {}: {}", path, e))?)
        }
        "env" => {
            arity(name, a, 1)?;
            Value::str(&std::env::var(&*want_str(&a[0])?).unwrap_or_default())
        }
        // the aoc harness: AOC_EXAMPLE=1 on example runs, AOC_ARGS={"size": 7} for per-example constants
        "example" => {
            arity(name, a, 0)?;
            Value::Bool(std::env::var("AOC_EXAMPLE").is_ok_and(|v| v == "1"))
        }
        "arg" => {
            arity(name, a, 2)?;
            harness_arg(&want_str(&a[0])?).unwrap_or_else(|| a[1].clone())
        }
        "get:or" => {
            arity(name, a, 3)?;
            match (&a[0], &a[1]) {
                (Value::Map(m), k) => m.get(k).cloned().unwrap_or_else(|| a[2].clone()),
                (Value::Str(s), Value::Int(n)) => {
                    n.to_usize().and_then(|n| s.chars().nth(n)).map(Value::Char).unwrap_or_else(|| a[2].clone())
                }
                (Value::List(xs) | Value::Tuple(xs), Value::Int(n)) => {
                    n.to_usize().and_then(|n| xs.get(n)).cloned().unwrap_or_else(|| a[2].clone())
                }
                (v, k) => return Err(format!("cannot get {:?} from {}", k, v.type_name())),
            }
        }
        "counts" => {
            arity(name, a, 1)?;
            let mut m: BTreeMap<Value, i64> = BTreeMap::new();
            for v in it.iter(&a[0])? {
                *m.entry(v).or_default() += 1;
            }
            Value::Map(Rc::new(m.into_iter().map(|(k, n)| (k, int(n))).collect()))
        }
        "groupBy" => {
            arity(name, a, 2)?;
            let mut m: BTreeMap<Value, Vec<Value>> = BTreeMap::new();
            for v in it.iter(&a[0])? {
                m.entry(it.apply(&a[1], vec![v.clone()])?).or_default().push(v);
            }
            Value::Map(Rc::new(m.into_iter().map(|(k, vs)| (k, Value::list(vs))).collect()))
        }
        "windows" | "chunks" => {
            arity(name, a, 2)?;
            let n = big_to_usize(&want_int(&a[1])?)?;
            if n == 0 {
                return Err(format!("{} of size 0", name));
            }
            let xs = it.iter(&a[0])?;
            let parts: Vec<&[Value]> = if name == "windows" { xs.windows(n).collect() } else { xs.chunks(n).collect() };
            Value::list(parts.into_iter().map(|p| like(&a[0], p.to_vec())).collect())
        }
        "transpose" => {
            arity(name, a, 1)?;
            let rows: Vec<Vec<Value>> = it.iter(&a[0])?.iter().map(|r| it.iter(r)).collect::<R<_>>()?;
            let w = rows.iter().map(|r| r.len()).min().unwrap_or(0);
            Value::list((0..w).map(|c| Value::list(rows.iter().map(|r| r[c].clone()).collect())).collect())
        }
        "combinations" => {
            arity(name, a, 2)?;
            let xs = it.iter(&a[0])?;
            let k = big_to_usize(&want_int(&a[1])?)?;
            let mut out = Vec::new();
            fn go(xs: &[Value], k: usize, from: usize, cur: &mut Vec<Value>, out: &mut Vec<Value>) {
                if cur.len() == k {
                    out.push(Value::list(cur.clone()));
                    return;
                }
                for i in from..xs.len() {
                    cur.push(xs[i].clone());
                    go(xs, k, i + 1, cur, out);
                    cur.pop();
                }
            }
            go(&xs, k, 0, &mut Vec::new(), &mut out);
            Value::list(out)
        }
        "permutations" => {
            arity(name, a, 1)?;
            let xs = it.iter(&a[0])?;
            let mut out = Vec::new();
            fn go(xs: &[Value], used: &mut Vec<bool>, cur: &mut Vec<Value>, out: &mut Vec<Value>) {
                if cur.len() == xs.len() {
                    out.push(Value::list(cur.clone()));
                    return;
                }
                for i in 0..xs.len() {
                    if !used[i] {
                        used[i] = true;
                        cur.push(xs[i].clone());
                        go(xs, used, cur, out);
                        cur.pop();
                        used[i] = false;
                    }
                }
            }
            go(&xs, &mut vec![false; xs.len()], &mut Vec::new(), &mut out);
            Value::list(out)
        }
        "minBy" | "maxBy" => {
            arity(name, a, 2)?;
            let mut best: Option<(Value, Value)> = None;
            for v in it.iter(&a[0])? {
                let k = it.apply(&a[1], vec![v.clone()])?;
                // the first of equals wins, either way
                if best.as_ref().is_none_or(|(bk, _)| if name == "minBy" { k < *bk } else { k > *bk }) {
                    best = Some((k, v));
                }
            }
            best.ok_or_else(|| format!("{} of an empty collection", name))?.1
        }
        "unique" => {
            arity(name, a, 1)?;
            let mut seen = std::collections::BTreeSet::new();
            Value::list(it.iter(&a[0])?.into_iter().filter(|v| seen.insert(v.clone())).collect())
        }
        "takeWhile" | "dropWhile" => {
            arity(name, a, 2)?;
            let xs = it.iter(&a[0])?;
            let mut n = 0;
            while n < xs.len() && it.truthy(&it.apply(&a[1], vec![xs[n].clone()])?)? {
                n += 1;
            }
            Value::list(if name == "takeWhile" { xs[..n].to_vec() } else { xs[n..].to_vec() })
        }
        "slice" => {
            arity(name, a, 3)?;
            let xs = it.iter(&a[0])?;
            let lo = big_to_usize(&want_int(&a[1])?)?.min(xs.len());
            let hi = big_to_usize(&want_int(&a[2])?)?.clamp(lo, xs.len());
            like(&a[0], xs[lo..hi].to_vec())
        }
        "repeat" => {
            arity(name, a, 2)?;
            Value::list(vec![a[0].clone(); big_to_usize(&want_int(&a[1])?)?])
        }
        "sign" => {
            arity(name, a, 1)?;
            let (n, _) = a[0].as_ratio().ok_or_else(|| format!("sign of {}", a[0].type_name()))?;
            int(if n.is_zero() { 0 } else if n.is_negative() { -1 } else { 1 })
        }
        "pow" => {
            arity(name, a, 2)?;
            let e = want_int(&a[1])?.to_u32().ok_or("pow: exponent must be a small non-negative int")?;
            let (n, d) = a[0].as_ratio().ok_or_else(|| format!("pow of {}", a[0].type_name()))?;
            Value::ratio(n.pow(e), d.pow(e))
        }
        "pow:mod" => {
            arity(name, a, 3)?;
            let (b, e, m) = (want_int(&a[0])?, want_int(&a[1])?, want_int(&a[2])?);
            if e.is_negative() || !m.is_positive() {
                return Err("pow mod: exponent must be >= 0 and modulus > 0".into());
            }
            Value::Int(b.mod_floor(&m).modpow(&e, &m))
        }
        "sqrt" => {
            arity(name, a, 1)?;
            let n = want_int(&a[0])?;
            if n.is_negative() {
                return Err("sqrt of a negative number".into());
            }
            Value::Int(n.sqrt())
        }
        "digits" => {
            arity(name, a, 1)?;
            Value::list(a[0].to_string().chars().filter_map(|c| c.to_digit(10)).map(|d| int(d as i64)).collect())
        }
        "startsWith" | "endsWith" => {
            arity(name, a, 2)?;
            let (s, p) = (want_str(&a[0])?, want_str(&a[1])?);
            Value::Bool(if name == "startsWith" { s.starts_with(&*p) } else { s.ends_with(&*p) })
        }
        // position of an item in a list, or of a char/substring in a string; -1 when absent
        "indexOf" => {
            arity(name, a, 2)?;
            let pos = match &a[0] {
                Value::Str(s) => s.find(&*want_str(&a[1])?).map(|b| s[..b].chars().count()),
                v => it.iter(v)?.iter().position(|x| *x == a[1]),
            };
            int(pos.map_or(-1, |p| p as i64))
        }
        "upper" | "lower" => {
            arity(name, a, 1)?;
            let s = want_str(&a[0])?;
            let out = if name == "upper" { s.to_uppercase() } else { s.to_lowercase() };
            match &a[0] {
                Value::Char(_) => Value::Char(out.chars().next().unwrap_or(' ')),
                _ => Value::str(&out),
            }
        }
        "isDigit" | "isAlpha" | "isUpper" | "isLower" => {
            arity(name, a, 1)?;
            let s = want_str(&a[0])?;
            let test: fn(char) -> bool = match name {
                "isDigit" => |c| c.is_ascii_digit(),
                "isAlpha" => char::is_alphabetic,
                "isUpper" => char::is_uppercase,
                _ => char::is_lowercase,
            };
            Value::Bool(!s.is_empty() && s.chars().all(test))
        }
        "ord" => match a.as_slice() {
            [Value::Char(c)] => int(*c as i64),
            _ => return Err("ord takes one char".into()),
        },
        "chr" => {
            arity(name, a, 1)?;
            Value::Char(want_int(&a[0])?.to_u32().and_then(char::from_u32).ok_or("chr: not a character code")?)
        }
        "int:base" => {
            arity(name, a, 2)?;
            let s = want_str(&a[0])?;
            let b = want_int(&a[1])?.to_u32().filter(|b| (2..=36).contains(b)).ok_or("base must be 2..36")?;
            Value::Int(BigInt::parse_bytes(s.trim().as_bytes(), b).ok_or_else(|| format!("cannot parse {:?} in base {}", s, b))?)
        }
        // manhattan(v): distance from the origin; manhattan(a, b): between two points
        "manhattan" => {
            let v = match a.as_slice() {
                [v] => v.clone(),
                [p, q] => it.binop("-", p.clone(), q.clone())?,
                _ => return Err("manhattan takes 1 or 2 arguments".into()),
            };
            let mut total = int(0);
            for x in it.iter(&v)? {
                total = it.binop("+", total, call(it, "abs", vec![x])?)?;
            }
            total
        }
        "range" => Value::Range(want_int(&a[0])?, Some(want_int(&a[1])?)),
        _ => return Err(format!("unknown function '{}'", name.replace(':', " "))),
    })
}

/// Pieces of a string are strings; pieces of anything else are lists.
fn like(whole: &Value, part: Vec<Value>) -> Value {
    match whole {
        Value::Str(_) => Value::str(&part.iter().map(|v| v.to_string()).collect::<String>()),
        _ => Value::list(part),
    }
}

/// All of stdin, read once and cached: tests and main can both ask for it.
fn stdin_text() -> R<String> {
    thread_local!(static STDIN: std::cell::OnceCell<R<String>> = const { std::cell::OnceCell::new() });
    STDIN.with(|c| c.get_or_init(|| std::io::read_to_string(std::io::stdin()).map_err(|e| format!("cannot read stdin: {}", e))).clone())
}

/// One value out of AOC_ARGS, a flat JSON object of numbers, strings and bools.
fn harness_arg(key: &str) -> Option<Value> {
    let json = std::env::var("AOC_ARGS").ok()?;
    let re = regex::Regex::new(&format!(r#""{}"\s*:\s*(?:"([^"]*)"|([^,}}\s]+))"#, regex::escape(key))).unwrap();
    let c = re.captures(&json)?;
    if let Some(s) = c.get(1) {
        return Some(Value::str(s.as_str()));
    }
    Some(match &c[2] {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        n => n.parse().map(Value::Int).unwrap_or_else(|_| Value::str(n)),
    })
}

fn lazy_take(it: &Interp, v: &Value, n: usize) -> R<Vec<Value>> {
    Ok(match v {
        Value::Range(lo, _) => (0..n).map(|i| Value::Int(lo + i)).collect(),
        Value::Iterate(st) => {
            let mut out = Vec::with_capacity(n);
            let mut cur = st.0.clone();
            for _ in 0..n {
                out.push(cur.clone());
                cur = it.apply(&st.1, vec![cur])?;
            }
            out
        }
        v => it.iter(v)?.into_iter().take(n).collect(),
    })
}

/// nth state of iterate(init, f). Detects a repeated state and skips ahead,
/// so `nth(1e9)` works whenever the sequence cycles.
fn nth_with_cycles(it: &Interp, init: &Value, f: &Value, n: &BigInt) -> R<Value> {
    let mut seen: BTreeMap<Value, usize> = BTreeMap::new();
    let mut states: Vec<Value> = Vec::new();
    let mut cur = init.clone();
    let mut i = 0usize;
    loop {
        if BigInt::from(i) == *n {
            return Ok(cur);
        }
        if let Some(&j) = seen.get(&cur) {
            let period = BigInt::from(i - j);
            let offset = (n - BigInt::from(j)).mod_floor(&period);
            return Ok(states[j + offset.to_usize().unwrap()].clone());
        }
        seen.insert(cur.clone(), i);
        states.push(cur.clone());
        cur = it.apply(f, vec![cur])?;
        i += 1;
    }
}
