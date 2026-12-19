# SLEIGH

**S**tatically-inferred, **L**azily-evaluated, **E**xact-arithmetic, **I**ncrementally-compiled, **G**rid-first, **H**ot-reloading.

A small language built for puzzle-style competitive programming: Advent of Code, Everybody Codes, Project Euler. The goal is the shortest path from reading a puzzle to a correct answer: parsing in one line, tests next to the code, numbers that never overflow, and results moments after you save.

This repository is a proof of concept: a tree-walking interpreter in Rust that implements enough of the language to solve real puzzles.

```
# AoC 2026 day 5: the whole solution

type Btn = App(int) | Mul(int) | Div(int)
         | Rep(char, char) | Oct | Bksp

fn parse(text) = text |> words |> map(match {
  case "[{d:int}]"            => App(d)
  case "[*{a:int}]"           => Mul(a)
  case "[/{a:int}]"           => Div(a)
  case "[{a:char}->{b:char}]" => Rep(a, b)
  case "[oct]"                => Oct
  case "[bksp]"               => Bksp
})

fn n >> App(d)    = n * 10 + d
fn n >> Mul(a)    = n * a
fn n >> Div(a)    = n // a
fn n >> Rep(a, b) = int(str(n) |> replace(a) with(b))
fn n >> Oct       = int(n |> base(8))
fn n >> Bksp      = n // 10

fn main(input) {
  btns = parse(input)
  iterate(#[0]) { s => s + #[n >> b for n in s for b in btns] }
    |> nth(3)
    |> sum
}

test main("[9] [*9] [/2] [1->9] [oct] [bksp]") == 4268
```

## Quick start

```
cargo build --release
./target/release/sleigh examples/day05.slg               # run tests, then main(input.txt)
./target/release/sleigh examples/day05.slg other.txt     # use a different input file
./target/release/sleigh examples/day05.slg --watch       # re-run on every save
./target/release/sleigh examples/features.slg --test     # tests only
```

Every `test` runs first. `main` runs only if they all pass, and receives the input file as a string. The input defaults to `input.txt` next to the source file.

Puzzle inputs are personal and shouldn't be shared, so `input.txt` is ignored by git.

## The language in brief

**Entry point and tests**

```
fn main(input) = input |> lines |> len

test main("a\nb") == 2
test "a named test" {
  xs = [1, 2, 3]
  sum(xs) == 6
}
```

A failing `==` test shows both sides: `got 4268, expected 4359`.

**Reading input yourself**

```
fn main() = stdin() |> lines |> len        # no parameter: nothing is read for you
fn main() = read("other.txt") |> lines |> len
```

`sleigh day.slg -` passes standard input to `main(input)` instead of a file.

`stdin()` is all of standard input as a string, read once (asking again gives the same text). `read(path)` is a file as a string, relative to the working directory. Neither trims the trailing newline.

**Environment and the aoc harness**

```
env("HOME")              # "" when unset
example()                # true when AOC_EXAMPLE=1
arg("size", 71)          # value from AOC_ARGS ({"size": 7}), else the default
```

**Pattern matching on strings**

Captures are typed and converted as they're bound:

```
match line {
  case "move {n:int} from {a} to {b}" => ...   # named, typed
  case "up{\d+}": steps => ...                  # positional, bound after ':'
  case "L{n}" | "R{n}" if n > 0 => ...           # alternatives and guards
  case _ => ...
}
```

Capture types: `{n:int}`, `{c:char}`, `{w:word}`, `{s:str}`, and `{n}`, which becomes an int if the text is a number. A line that matches no case is an error that shows the line.

`match { ... }` with no subject is a one-argument function, so it works directly in a pipeline: `lines |> map(match { ... })`.

**Functions and overloading**

```
memo fn fib(0) = 0
memo fn fib(1) = 1
memo fn fib(n: int) = fib(n - 1) + fib(n - 2)

fn wrap(n) mod(m) = ((n % m) + m) % m      # labeled: wrap(x) mod(5)
fn sign(n) if n < 0 = -1                    # guards
```

Overloads are chosen by pattern, most specific first: literal values, then constructors, then typed parameters, then plain names.

**Operators you define**

```
type V = V(int, int)
fn V(a, b) + V(c, d) = V(a + c, b + d)
fn -V(a, b) = V(-a, -b)
fn n >> App(d) = n * 10 + d
```

Built-in operators can be overloaded for your own types, and new symbolic operators can be defined. As in Scala, precedence comes from the operator's first character.

**Functions as values**

```
xs |> map(_ * 2)                          # _ makes the argument a function
xs |> map(wrap(_) mod(5))                 # _ as the whole argument: the call becomes a function
xs |> filter { it % 2 == 0 }              # trailing block, `it` is the parameter
xs |> fold(_) from(0) { acc, x => acc + x }
```

**Literals**

| Kind | Example |
|---|---|
| List | `[1, 2, 3]` |
| Map | `["a": 1, (0, 0): '#']`, empty `[:]` |
| Set | `#[1, 2, 3]` |
| Tuple | `(1, "x")` |
| Range | `1..10`, `1..<10`, `0..` |
| Char | `'a'` |
| Number | `1_000_000`, `1e9` |
| Comprehension | `[x * 2 for x in xs if x > 0]`, `#[...]`, `[k: v for ...]` |

`{ }` is always code, never data.

**Numbers and sequences**

- Integers never overflow.
- `iterate(start) { step(it) }` is a lazy infinite sequence. `|> nth(1e9)` detects when the state repeats and skips ahead.

**Syntax notes**

- Comments start with `#`. `//` is floor division.
- `|>` binds tighter than comparisons, so `xs |> sum == 6` works. A `|>` at the start of a line continues the previous expression.

## Status

Built:

- Lexer, parser and tree-walking interpreter
- Sum types, overloading and memoization
- Operator overloading, labeled functions, partial application and trailing blocks
- String patterns with typed captures
- Collections and comprehensions
- Big integers and cycle skipping
- The test runner and watch mode

Planned:

- [ ] Fractions (`/` currently errors unless the division is exact)
- [ ] `vec2`/`vec3` and `<x, y>` literals
- [ ] Grids, including `g"""` literals
- [ ] Counters
- [ ] Search built-ins: `bfs`, `dijkstra`, `astar`, `floodfill`
- [ ] Type inference that reports problems as warnings
- [ ] A bytecode VM
- [ ] Incremental recompilation and a long-running daemon
- [ ] Editor integration (LSP) with inline results
- [ ] Fetching inputs and submitting answers

## Layout

```
src/
  lexer.rs     tokens
  parser.rs    recursive descent + precedence climbing, string-pattern compiler
  ast.rs       syntax tree
  interp.rs    evaluator, overload dispatch, pattern matching, operators
  builtins.rs  standard library
  value.rs     runtime values (ordered, hashable, immutable)
  main.rs      CLI, test runner, watch mode
examples/
  day05.slg    AoC 2026 day 5
  features.slg a tour of what runs today
```

## License

[FASL](LICENSE): the Free As in Slop License. The legal terms are the BSD Zero Clause License (0BSD) word for word: do anything with it, no warranty. Only the preamble is a joke.
