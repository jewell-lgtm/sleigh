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

Other patterns: literals (`0`, `'x'`, `true`), `n: int`, tuples `(a, b)`, lists `[first, ...rest]`, constructors `Rect(w, h)`. The same patterns work in fn parameters, `for`, and on the left of `=`.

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
xs |> reduce(_ + _)                       # each _ is the next parameter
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
- `/` is exact: `1 / 3 + 1 / 6 == 1 / 2`. Whole results are plain ints. `//` is floor division, `num den floor ceil round` take a fraction apart.
- `iterate(start) { step(it) }` is a lazy infinite sequence. `|> nth(1e9)` detects when the state repeats and skips ahead, without storing the states it passes.
- Tuples are vectors: `(1, 2) + (3, 4)`, `p - q`, `d * 3`, `d / 2`, `-d`, `(p + d) % dims(g)`, `manhattan(p, q)`.
- Number literals: `1_000_000`, `1e9`, `0xff`, `0b1010`.

**State and loops**

```
fn collatz(n) {
  var x = n                  # var: a binding that can be reassigned
  var steps = 0
  while x != 1 {
    x = if x % 2 == 0 { x // 2 } else { 3 * x + 1 }
    steps += 1
  }
  steps
}

var seen = #[]
for line in lines(input) {
  if line in seen { break }
  seen += #[line]            # in place: nothing else holds this set
}
m["key"] = 1                 # indexed assignment, nested too: g[r][c] += 1
```

- `x = e` reassigns the nearest enclosing `var x`. With no such var it binds a new name in the current block.
- Inside a fn, plain `x = e` never writes a global var. `x += e` and `x[k] = e` do.
- `for` takes any pattern and any sequence, endless ones included: `for i in 0.. { ... break }`.
- `return` leaves the enclosing `fn`, also from inside a block handed to `map` and friends.
- Collections stay values: `ys = xs` is a copy as far as anyone can tell, so nothing aliases.
- `push(xs, x)`, `pop(xs)` and `shift(xs)` change a var in place: a list is a stack (`pop` takes the last) or a short queue (`shift` takes the first).
- `heap()` is a priority queue: `push(q, (cost, item))`, and `pop(q)` always gives the smallest. It keeps duplicates. A set pops its smallest too.
- `x !in xs` is `!(x in xs)`.

**Grids**

A grid is a plain map from `(row, col)` to a char, so everything that works on maps works on grids.

```
g = grid(input)                              # [(0, 0): '#', (0, 1): '.', ...]
start = locate(g, 'S')                       # findAll(g, '#') for every match
neighbors4(p) within(g)                      # also neighbors8; drop `within` for all of them
(p + north * 3, turnRight(north) == east)    # north east south west, dirs4, dirs8
showGrid(g)                                  # back to text
```

**Search**

Written in Sleigh, in `src/prelude.slg`. Each takes a start and a block that lists a node's neighbours. A node can be any value. A goal is a node or a predicate. Nothing found gives `()`.

```
bfs(start) { open(it) }                      # map node -> steps
bfs(start) to(goal) { open(it) }             # steps
path(start) to(goal) { open(it) }            # nodes along a shortest path
floodfill(start) { open(it) }                # set of reachable nodes
components(nodes) { links[it] }              # list of sets
dfs(start) { links[it] }                     # depth-first order
toposort(nodes) { needs[it] }                # dependencies first

dijkstra(start) { [(next, cost), ...] }      # map node -> cost
dijkstra(start) to(goal) { ... }             # cost
cheapestPath(start) to(goal) { ... }         # (cost, nodes)
astar(start) to(goal) by(estimate) { ... }   # cost
bisect(lo, hi) { ok(it) }                    # smallest n where ok turns true
```

**Standard library**

| Area | Functions |
|---|---|
| Text | `lines words paragraphs chars ints split trim join replace..with upper lower startsWith endsWith indexOf matches(s, regex) md5` |
| Chars | `isDigit isAlpha isUpper isLower ord chr` |
| Convert | `str int int(s) base(b) base list set tuple` |
| Sequences | `map filter fold(_) from(z) reduce sum product count any all min max minBy maxBy sort sortBy reverse unique scan(_) from(z) flatMap` |
| Slicing | `first last take drop takeWhile dropWhile slice put nth windows chunks zip enumerate flatten transpose repeat range(lo, hi, step)` |
| Choosing | `combinations(xs, k) permutations pairs` |
| Maps | `keys values get(m, k) or(d) counts groupBy merge(a, b) with(f)`, `m + m2`, `m - #[keys]` |
| Sets | `+ - &`, `in`, `!in`, `first` / `last` |
| Queues | `heap push pop shift` |
| Numbers | `abs sign gcd lcm pow pow(b, e) mod(m) inverse(a) mod(m) crt sqrt digits primes isPrime factorize divisors num den floor ceil round`, bit ops `& \| ^ << >>` |
| Vectors, grids | `manhattan grid dims locate findAll neighbors4 neighbors8 turnLeft turnRight showGrid` |
| Search | `bfs bfsFrom path floodfill components dfs toposort dijkstra cheapestPath astar bisect`, `cycle(iterate(...))` |
| Graphs | `graph digraph` from pairs; union-find: `disjoint unite group groupSize groups` |
| Harness | `print trace stdin read env arg example` |

A function you define with the name of a prelude function is the one your code calls. The prelude goes on using its own, so redefining `bfs` cannot break `floodfill`.

**Syntax notes**

- Comments start with `#`. `//` is floor division.
- `|>` binds tighter than comparisons, so `xs |> sum == 6` works.
- A binary operator at the start of a line (`|>`, `&&`, `==`, `+`, anything but `-`) continues the previous expression.
- `xs[1..3]` and `xs[2..]` slice lists, tuples and strings.
- `b ** e` is `pow`. A name used twice in a pattern, `(a, a)`, matches only when both places hold equal values.
- `find` gives `()` when nothing matches; `fail("message")` stops with an error; an error inside a library function is reported at your line that called it.
- `<` and friends only order values of the same kind. `1 < 2 < 3` is an error, not a surprise.
- A function you define with the name of a native built-in adds overloads to it. With the name of a prelude function it takes that name over in your code; the prelude itself keeps its own.
- `&` and `|` bind looser than comparisons: write `(a & b) == 0`.
- Statements end at the line end. There is no `;`.

## Editor support

`sleigh lsp` is a language server on stdin/stdout: syntax errors as you type, failing tests on their lines when you save (run in a child process with a 5 second limit), hover, go to definition (your file, then the prelude), completion, signature help, document symbols, references, highlights, rename (a local within its fn, a fn or global across the file) and selection ranges (expand selection by scope). It works per file and by name; there is no type analysis. Built-in docs come from the book's reference tables, embedded at build time.

Neovim 0.11+:

```lua
vim.filetype.add { extension = { slg = 'sleigh' } }
vim.lsp.config('sleigh', { cmd = { 'sleigh', 'lsp' }, filetypes = { 'sleigh' }, root_markers = { '.git' } })
vim.lsp.enable 'sleigh'
```

## The book

`book/` holds *Sleigh for Puzzles*: the language, then one chapter per technique (parsing, grids, search, recursion, dynamic programming, number theory, linear algebra and more), each built around an invented puzzle. Every listing is a tested `.slg` file.

```
cargo install mdbook
mdbook build book        # then open book/book/index.html, no network needed
```

## Status

Built:

- Lexer, parser and tree-walking interpreter
- Sum types, overloading and memoization
- Operator overloading, labeled functions, partial application and trailing blocks
- String patterns with typed captures
- Collections and comprehensions
- Big integers, exact fractions and cycle skipping
- Mutable state: `var`, loops, early return
- A prelude written in Sleigh: grids and search
- The test runner and watch mode
- A language server (`sleigh lsp`)

Planned:

- [ ] `g"""` grid literals
- [ ] Counters as their own type
- [ ] Type inference that reports problems as warnings
- [ ] A bytecode VM
- [ ] Incremental recompilation and a long-running daemon
- [ ] Fetching inputs and submitting answers

## Layout

```
src/
  lexer.rs     tokens
  parser.rs    recursive descent + precedence climbing, string-pattern compiler
  ast.rs       syntax tree
  interp.rs    evaluator, overload dispatch, pattern matching, operators
  builtins.rs  standard library, native part
  prelude.slg  standard library, Sleigh part: grids and search
  value.rs     runtime values (ordered, hashable, immutable)
  main.rs      CLI, test runner, watch mode
  lsp.rs       language server
examples/
  day05.slg    AoC 2026 day 5
  *.slg        one tested tour per feature area
scripts/
  check.sh     build, then run every example's tests
book/          Sleigh for Puzzles (mdBook)
```

## License

[FASL](LICENSE): the Free As in Slop License. The legal terms are the BSD Zero Clause License (0BSD) word for word: do anything with it, no warranty. Only the preamble is a joke.
