# B. Gotchas

Things that trip people up, most common first within each group. Each entry shows a broken program, what Sleigh actually says when you run it, why, and the fix. The broken programs are in `book/examples/gotchas/` as `broken-*.txt` so that the test runner leaves them alone; the fixes are tested `.slg` files in the same directory.

Several of these give no error at all, only a wrong answer. Those are marked **silent**.

## Syntax

### `1..5` includes 5

```sleigh
{{#include ../examples/gotchas/broken-range.txt}}
```

```text
error in main: line 3: index 3 out of bounds (len 3)
```

`a..b` includes both ends, so `0..len(xs)` runs one past the last index. `a..<b` stops before `b`. When the range is not used as an index there is no error, only one iteration too many.

```sleigh
{{#include ../examples/gotchas/syntax.slg:range}}
```

### A block in the head of `if` or `while`

```sleigh
{{#include ../examples/gotchas/broken-if-block.txt}}
```

```text
error broken-if-block.txt:3:25: expected end of statement (found LBrace)
```

In the head of `if`, `while`, `for` and `match`, the first `{` starts the body. So `any(xs) { it < 0 }` is read as the condition `any(xs)` followed by a body, and the second `{` is left over. Bind the call to a name first, or pass the function inside the brackets.

```sleigh
{{#include ../examples/gotchas/syntax.slg:ifblock}}
```

### `&` and `|` bind looser than `==`

```sleigh
{{#include ../examples/gotchas/broken-amp.txt}}
```

```text
error in main: line 3: no operator 6 & true
```

As in C, `flags & 4 != 0` means `flags & (4 != 0)`. The message gives it away: one side of the `&` is a bool. Bracket every `&` and `|`. `^`, `<<` and `>>` bind tighter than comparisons and need no brackets.

```sleigh
{{#include ../examples/gotchas/syntax.slg:amp}}
```

### There is no `;`

```sleigh
{{#include ../examples/gotchas/broken-semicolon.txt}}
```

```text
error broken-semicolon.txt:2:8: unexpected character ';'
```

A statement ends at the end of its line. One statement per line.

### A line that starts with an operator

```sleigh
{{#include ../examples/gotchas/broken-continuation.txt}}
```

```text
error broken-continuation.txt:3:5: expected expression (found Op("+"))
```

Because a statement ends at the newline, `total = 1 + 2` is complete and the next line starts with a stray `+`. Only `|>` may begin a continuation line. For other operators, leave the operator at the end of the line above, which tells Sleigh more is coming.

```sleigh
{{#include ../examples/gotchas/syntax.slg:lines}}
```

### Capitalised names are constructors

A name with a leading capital is a constructor or a type, never a variable or function. What happens depends on where you write it.

As a function name:

```sleigh
{{#include ../examples/gotchas/broken-capital-fn.txt}}
```

```text
error broken-capital-fn.txt:1:16: expected operator or function name (found Ident("n"))
```

Sleigh reads `fn Double(n) ...` as the start of an operator definition whose left operand is the constructor pattern `Double(n)`, and then finds no operator.

As a parameter name:

```sleigh
{{#include ../examples/gotchas/broken-capital-param.txt}}
```

```text
error in main: line 2: no overload of 'area' matches (2, 3)
```

`Width` in a parameter list is a pattern that matches only the constructor `Width`, so no call with numbers fits.

In a `case` (**silent**):

```sleigh
{{#include ../examples/gotchas/broken-capital-case.txt}}
```

```text
not at the limit
```

`Limit = 3` appears to work as a binding, which makes this the nasty one. But `case Limit` does not compare with that value. It matches the constructor `Limit`, which 3 is not. A lower-case name would not compare either: `case limit` binds a new name and matches anything. To compare with a value you already have, use a guard.

```sleigh
{{#include ../examples/gotchas/syntax.slg:capital}}
```

### Naming a variable after a builtin

```sleigh
{{#include ../examples/gotchas/broken-shadow.txt}}
```

```text
error in main: line 4: 4 is not callable
```

Functions and variables share one namespace. After `first = xs[0]`, the name `first` is the number 4 for the rest of the block. The usual victims are `first`, `last`, `sum`, `count`, `len`, `min`, `max`, `path` and `grid`. The message always has this shape: a value, then "is not callable".

```sleigh
{{#include ../examples/gotchas/syntax.slg:shadow}}
```

### `{` in a string, and no interpolation

```sleigh
{{#include ../examples/gotchas/broken-braces.txt}}
```

```text
n is {n}

false
```

**Silent.** There is no string interpolation: in an expression, `"n is {n}"` is exactly those eight characters. Braces in a string mean a capture only where a pattern is expected, in a `case` or a function parameter. Comparing with `==` is an expression, so it compares text. Build strings with `+` and `str`, or `join`, which converts as it goes.

```sleigh
{{#include ../examples/gotchas/syntax.slg:braces}}
```

The reverse also bites: in a pattern, every `{` starts a capture, so a pattern cannot contain a literal brace. `replace` the braces out of the text first.

### `+` does not convert to a string

```sleigh
{{#include ../examples/gotchas/broken-concat.txt}}
```

```text
error in main: line 1: no operator "n=" + 5
```

Write `"n=" + str(5)`.

### A tuple pattern against a list

```sleigh
{{#include ../examples/gotchas/broken-tuple-pattern.txt}}
```

```text
[]
```

**Silent.** `combinations` and `permutations` return lists of lists, and a tuple pattern `(a, b)` does not match the list `[1, 2]`. In a comprehension, items that do not match the pattern are skipped, so you get nothing. A `for` statement is stricter and stops with `for pattern did not match [1, 2]`. Use a list pattern, or `pairs`, which does give tuples.

```sleigh
{{#include ../examples/gotchas/syntax.slg:tuplepattern}}
```

## State

### `=` without `var` inside a loop

```sleigh
{{#include ../examples/gotchas/broken-novar.txt}}
```

```text
✗ test total([1, 2, 3]) == 6
    line 8: got 0, expected 6
```

**Silent**, apart from your test. `acc = 0` makes a binding that cannot be reassigned. Inside the loop, `acc = acc + x` therefore creates a *new* `acc` that lives until the end of the loop body, and the outer one is still 0. Declare anything you mean to change with `var`.

```sleigh
{{#include ../examples/gotchas/state.slg:novar}}
```

Had the loop said `acc += x`, Sleigh would have told you: ``cannot update 'acc': declare it with `var acc = ...` first``. Prefer `+=` where it fits, for that reason.

### Plain `=` in a fn does not write a global

```sleigh
{{#include ../examples/gotchas/broken-global.txt}}
```

```text
0
```

**Silent.** Inside a function, `best = score` never assigns to a top-level `var`. It binds a local `best` that vanishes when the `if` body ends. The compound forms `+=` and `m[k] = v` do reach a global. Better, do not keep the state global: pass it in and return the new value.

```sleigh
{{#include ../examples/gotchas/state.slg:global}}
```

The same rule applies inside a `test` body. To reset a global counter between tests you cannot write `calls = 0`.

### `push` needs a `var`, by name

Four ways to get it wrong, and their messages:

```sleigh
{{#include ../examples/gotchas/broken-push-novar.txt}}
```

```text
error in main: line 3: cannot update 'xs': declare it with `var xs = ...` first
```

```sleigh
{{#include ../examples/gotchas/broken-push-pipe.txt}}
```

```text
error in main: line 3: push changes a var in place: call it as push(name, ...) on a `var`
```

```sleigh
{{#include ../examples/gotchas/broken-push-nested.txt}}
```

```text
error in main: line 3: push changes a var in place: its first argument must be the var's name
```

```sleigh
{{#include ../examples/gotchas/broken-push-param.txt}}
```

```text
error in main: line 2: cannot update 'xs': declare it with `var xs = ...` first
```

`push`, `pop` and `shift` change a variable, not a value, so the first argument must be the bare name of a `var`. A pipe hands over a value. An indexed place is not a name. A parameter is not a `var`, and even if it were, values never alias, so the caller's list would not change. A function that "adds to a list" returns the new list.

```sleigh
{{#include ../examples/gotchas/state.slg:push}}
```

### A missing map key

```sleigh
{{#include ../examples/gotchas/broken-key.txt}}
```

```text
error in main: line 4: key "a" not in map
```

`m[k]` on a key that is not there is an error, and `seen[w] += 1` reads before it writes. There is no default value. Use `get(m, k) or(default)`, test with `in`, or let `counts` do the tallying.

```sleigh
{{#include ../examples/gotchas/state.slg:key}}
```

### A `memo fn` that reads changing state

```sleigh
{{#include ../examples/gotchas/broken-memo.txt}}
```

```text
(10, 10)
```

**Silent.** The cache is keyed by the arguments and nothing else. The second `score(1)` is answered from the cache and never sees the new `bonus`. A `memo fn` must depend only on its arguments, plus things that never change after load, such as a parsed input held in a top-level name. Anything that varies becomes a parameter.

```sleigh
{{#include ../examples/gotchas/state.slg:memo}}
```

### Sets and maps iterate in sorted order

```sleigh
{{#include ../examples/gotchas/broken-sorted.txt}}
```

```text
["Al", "Mo", "Zed"]
```

**Silent.** A set does not remember the order you added things, and a map does not remember the order of its keys: both iterate smallest first. That is useful (`first` of a set is its minimum, and results are the same on every run), but it is not insertion order. For "distinct, in order of first appearance" use `unique`. If you need both a lookup and an order, keep a list beside the map.

```sleigh
{{#include ../examples/gotchas/state.slg:sorted}}
```

### A set as a queue loses duplicates

```sleigh
{{#include ../examples/gotchas/broken-set-queue.txt}}
```

```text
2
```

**Silent.** A set of `(cost, item)` tuples pops its smallest and so works as a priority queue, until two entries are equal. Then they are one entry. In a shortest-path search that is harmless or even helpful. In a simulation where two identical jobs really are two jobs, one disappears. `heap()` keeps duplicates. The other side of the coin: because a heap keeps duplicates, a search using one must check for nodes it has already finished when they come out, as the prelude's `dijkstra` does.

```sleigh
{{#include ../examples/gotchas/state.slg:queue}}
```

## Values

### `/` makes fractions

```sleigh
{{#include ../examples/gotchas/broken-fraction.txt}}
```

```text
error in main: line 3: cannot index list with frac
```

`/` is exact division: `5 / 2` is the fraction 5/2, not 2. Here you are lucky and get an error. In arithmetic you get no error, and a fraction quietly spreads through everything it touches, until your answer prints as `7/2`. Use `//` whenever you want a whole number.

### `int` of a fraction

```sleigh
{{#include ../examples/gotchas/broken-int-fraction.txt}}
```

```text
error in main: line 1: 7/2 is not whole: pick floor, ceil or round
```

`int` refuses to guess which way to round. Say which you mean. Note that `//` and `floor` round towards minus infinity, so `-7 // 2` is -4.

```sleigh
{{#include ../examples/gotchas/values.slg:fraction}}
```

### An endless sequence made into a list

```sleigh
{{#include ../examples/gotchas/broken-infinite.txt}}
```

```text
error in main: line 1: cannot materialize an infinite sequence (use nth, take or find)
```

`0..` and `iterate(...)` are endless. Only `take`, `nth`, `find` and a `for` loop can consume them lazily. `map`, `filter`, `takeWhile`, `len`, a comprehension and everything else want the whole sequence first. Sleigh catches this and tells you, so it costs a moment, not a hung terminal.

```sleigh
{{#include ../examples/gotchas/values.slg:infinite}}
```

### No case matches

```sleigh
{{#include ../examples/gotchas/broken-nocase.txt}}
```

```text
error in main: line 1: no case matches "U2"
```

A `match` with no fitting case stops the program and shows the value. This is usually what you want: it has found a line of input your parser did not expect. Add the missing case, or a `case _` if ignoring it is right.

```sleigh
{{#include ../examples/gotchas/values.slg:nocase}}
```

### `find` on a list with no match

```sleigh
{{#include ../examples/gotchas/broken-find.txt}}
```

```text
error in main: line 1: find: nothing matched
```

The searches (`bfs ... to`, `path`, `dijkstra ... to`) return `()` when there is nothing to find. `find` does not: on a finite collection, no match is an error, and on an endless one it never returns. `max`, `min`, `first` and `last` of something empty are errors too (`max of an empty collection`). Check before you ask.

```sleigh
{{#include ../examples/gotchas/values.slg:find}}
```

### `ints` and the minus sign

```sleigh
{{#include ../examples/gotchas/broken-ints.txt}}
```

```text
[3, -7]
```

**Silent.** `ints` picks out every number in a string, sign included, so the dash in a range `3-7` becomes a minus. Use a string pattern, or one of these:

```sleigh
{{#include ../examples/gotchas/values.slg:ints}}
```

## Functions

### Overload order

```sleigh
{{#include ../examples/gotchas/broken-overload.txt}}
```

```text
✗ test fizz(15) == "fizzbuzz"
    line 5: got "fizz", expected "fizzbuzz"
```

Sleigh tries overloads from most specific to least: literal values, then constructors and string patterns, then tuple and list patterns, then typed parameters such as `n: int`, then plain names. A guard counts as a little extra. Among overloads that are equally specific, the one written first wins. Sleigh cannot tell that one guard is narrower than another, so here both guarded clauses tie and `n % 3 == 0` is tried first. Put the narrower guard first.

```sleigh
{{#include ../examples/gotchas/functions.slg:overload}}
```

The scores are added up across parameters, and a guard on a plain name ties with a typed parameter. When two clauses could both match and it is not obvious which is more specific, order them yourself and write a test.

### `return` inside a block passed to your own function

```sleigh
{{#include ../examples/gotchas/broken-return-block.txt}}
```

```text
("carried on with", 5)
```

**Silent.** A `return` inside a block given to a builtin (`map`, `filter`, `fold` and friends) leaves the function the block was written in. Given to a function written in Sleigh, yours or the prelude's, it leaves *that* function instead: `each` returned 5 and `firstBig` carried on. Use a plain `for` loop, or carry the result out in a `var`.

```sleigh
{{#include ../examples/gotchas/functions.slg:returnblock}}
```

### Your function replaces the prelude's

```sleigh
{{#include ../examples/gotchas/broken-prelude.txt}}
```

```text
([(1, 2), (2, 3)], (0, 1), (-1, 0))
```

**Silent.** The grid and search functions are ordinary Sleigh, loaded before your program, and a definition of yours with the same name replaces theirs. No warning is given. That includes names you did not know were taken: `pairs`, `path`, `grid`, `dims`, `locate`, `crt`, `bisect`, `components`.

Globals are subtler. Your `north` is what your own code sees from then on, but `dirs4` and so `neighbors4` were built from the original before your program loaded, so the two now disagree.

Replacing a function can also break the prelude from inside:

```sleigh
{{#include ../examples/gotchas/broken-prelude-search.txt}}
```

```text
error in main: line 108: keys of str
```

`floodfill` is written in terms of `bfs`, and now calls yours. The line number is a line of the prelude, not of your file, which is the clue. Pick names of your own.

```sleigh
{{#include ../examples/gotchas/functions.slg:prelude}}
```

## Running and testing

### `print` goes to stderr, and returns its argument

```sleigh
{{#include ../examples/gotchas/broken-print.txt}}
```

```text
sorted:
[1, 2, 3]
6

12
```

Three surprises. `print` with several arguments prints each on its own line. It returns its last argument, so `print(sum(xs)) * 2` is 12 and you can wrap `print` around any part of an expression without changing the result. And it writes to standard error, while the answer goes to standard output, so `sleigh day.slg > out.txt` saves the answer alone and the debugging lines stay on the terminal.

It follows that `print` as the last line of `main` shows the value twice: once from `print`, once as the answer.

```sleigh
{{#include ../examples/gotchas/running.slg:print}}
```

### A test that is not a bool

```sleigh
{{#include ../examples/gotchas/broken-test-body.txt}}
```

```text
✗ sums
    line 1: test must be a bool, got 6
✗ test len([1, 2])
    line 5: test must be a bool, got 2
```

A test passes when its expression, or the last line of its block, is `true`. Any other value is a failure, not a truthy pass. Finish with a comparison.

```sleigh
{{#include ../examples/gotchas/running.slg:testbody}}
```

### Top-level statements run before the tests

```sleigh
{{#include ../examples/gotchas/broken-top-level.txt}}
```

```text
loading
error broken-top-level.txt: line 2: index 2 out of bounds (len 2)
```

Everything outside a `fn` or `test` runs when the file loads, in order, before any test. An error there stops the file, and no test runs at all. Slow work there delays every run. And `input` does not exist at the top level: only `main` receives it. Keep the top level to constants and example strings.

```sleigh
{{#include ../examples/gotchas/running.slg:toplevel}}
```

### The trailing newline

```sleigh
{{#include ../examples/gotchas/broken-newline.txt}}
```

Run with a two-line file on standard input:

```text
error in main: line 1: cannot parse "" as int
```

The `input` given to `main(input)` has its final newline removed for you. Text from `stdin()` or `read(path)` is exactly what was in the file, newline and all, so `split` produces an empty last piece. `lines` forgives one trailing newline. `trim` the text first and you need not remember which functions do.

```sleigh
{{#include ../examples/gotchas/running.slg:newline}}
```

The opposite mistake is to write a test whose example string ends in a newline when the real input will not, or the reverse. Make the examples in your tests look like what `main` gets: no final newline.
