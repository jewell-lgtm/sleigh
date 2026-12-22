# C. Performance

Sleigh is a tree-walking interpreter. It does not compile your program to anything: it walks the syntax tree each time a line runs, and every value is a boxed, arbitrary-precision, reference-counted thing. That makes it roughly as fast as a slow scripting language. For most puzzles that is plenty, and when it is not, the cure is nearly always a better algorithm rather than a faster loop.

This appendix gives measured numbers so that you can estimate before you run, and then says where the time goes.

## How these were measured

After `main` returns, `sleigh` prints the time it took on standard error. The benchmark programs are in `book/examples/perf/`. Each takes a mode and a size as its input, so one line runs one measurement:

```text
$ echo "while 1000000" | sleigh book/examples/perf/loops.slg -

499999500000
421.5ms
```

`sh book/examples/perf/run.sh` runs them all, which takes a few minutes. The numbers below are from one run of that script on a recent laptop, with the release build of the interpreter. They wobble by ten or twenty per cent from run to run, so read them as "about".

## Loops and calls

```sleigh
{{#include ../examples/perf/loops.slg:loops}}
```

```sleigh
{{#include ../examples/perf/loops.slg:calls}}
```

| What | Size | Time | Rate |
|---|---|---|---|
| `while` loop, two `+=` and a comparison | 1,000,000 turns | 420 ms | 2.4 million turns/s |
| `for` over a range, one `+=` | 1,000,000 turns | 300 ms | 3.4 million turns/s |
| the `for` loop calling `add(total, i)` | 1,000,000 calls | 720 ms | 1.4 million turns/s |
| `fib(25)`, plain recursion | 242,785 calls | 117 ms | 2.1 million calls/s |

A function call costs about 0.4 microseconds on top of what its body does. The book's rule of thumb, a million simple operations a second, is on the cautious side for a bare loop and about right once each turn does some real work.

## One sum, six ways

The sum of the squares up to a million:

```sleigh
{{#include ../examples/perf/loops.slg:squares}}
```

| Version | Time |
|---|---|
| `for` loop with `+=` | 400 ms |
| `fold` with a block | 365 ms |
| comprehension, then `sum` | 300 ms |
| `map` with a block, then `sum` | 240 ms |
| `sum(1..n)` (no squaring, for scale) | 50 ms |
| the closed formula | 2 ms |

The first four differ by less than a factor of two. A comprehension or a `map` beats the hand loop because the looping itself is native, but your block still runs through the interpreter a million times, and that dominates. The large steps come from elsewhere: `sum` over a range involves no Sleigh code per item and is eight times faster, and the formula does not loop at all.

So do not rewrite a loop as a pipeline to save time. Do it because it is clearer. The time is saved by making the interpreter run *fewer* of your expressions.

## Collections

Each line is 200,000 operations inside a `for` loop, on keys that arrive in scrambled order. The loop and the scrambling alone take about 120 ms of each figure.

```sleigh
{{#include ../examples/perf/collections.slg:maps}}
```

| What | Time for 200,000 |
|---|---|
| loop and key arithmetic alone | 125 ms |
| `m[k] = v` on a `var` map, int keys | 200 ms |
| the same, then 200,000 lookups `m[k]` | 420 ms |
| `m[(r, c)] = v`, tuple keys | 225 ms |
| `s += #[k]` on a `var` set | 205 ms |
| the same, then 200,000 `k in s` tests | 410 ms |
| build a set of 200,000, then `pop` them all | 112 ms |
| `push` onto a heap | 155 ms |
| push them all, then `pop` them all | 285 ms |
| `xs += [i]` | 78 ms |
| `push(xs, i)` | 77 ms |
| build a list, then `pop` them all (counted loop) | 88 ms |
| `xs[i]` for every index | 80 ms |
| `counts` of a 200,000-item list | 140 ms |
| `sort` of a 200,000-item list | 133 ms |

Taking off the loop, a map insert, map lookup, set insert or membership test each cost somewhat under half a microsecond: plan on **a million map or set operations a second**. Maps and sets are ordered trees, so each operation costs a number of comparisons that grows with the logarithm of the size, and comparing tuples is a little dearer than comparing ints. Heap pushes and pops are cheaper still. `counts` and `sort` spend nearly all of their time in the comprehension that builds their input: the builtins themselves take 10 to 20 ms.

## Search

An open n × n grid, corner to corner, using the prelude's searches. The Dijkstra and A\* runs have step costs of 1 to 3.

```sleigh
{{#include ../examples/perf/search.slg:grid}}
```

| Search | 50 × 50 | 100 × 100 | 200 × 200 |
|---|---|---|---|
| `bfs ... to` | 28 ms | 99 ms | 400 ms |
| `dijkstra ... to` | 44 ms | 168 ms | 690 ms |
| `astar ... to ... by` | 46 ms | 178 ms | 740 ms |

That is about 100,000 nodes a second for `bfs` and 55,000 for `dijkstra`. Most of it is not the search: it is the neighbour block, which builds four tuples and tests them, plus two map updates per node. A\* does no better than Dijkstra here because the goal is in the far corner and there are no walls, so there is nothing for the estimate to rule out.

A 200 × 200 grid is larger than most puzzle grids. The danger is not the grid but the state: add a direction and a count of steps taken to each node and 40,000 nodes become a million, or twenty seconds.

## Memo, table, rows

Counting monotone routes through a 300 × 300 grid, which is 90,000 cells, three ways:

```sleigh
{{#include ../examples/perf/search.slg:memo}}
```

| Version | Time |
|---|---|
| `memo fn routes(r, c)` | 170 ms |
| `memo fn routesIn(walls, r, c)`, a 100,000-item set passed along | 205 ms |
| a map filled in by loops | 230 ms |
| one list, updated in place | 68 ms |

Passing a large collection as a memo argument costs little as long as it is the *same* value handed on from call to call: Sleigh sees that it is identical without comparing its contents. (The 205 ms includes building the set.) It is slow only if each call builds an equal but separate copy, since those must be compared item by item.

A `memo fn` is as fast as a hand-built map table, and shorter, so there is no speed reason to turn a memoised recursion into loops. About half a million memoised calls a second. What does pay is replacing the map by a list indexed by position, when the shape of the problem allows it: list indexing is constant-time and three times faster here.

## The cost model

Every expression you write is evaluated by walking its tree: looking up names, checking types, allocating results. Call that one step. A builtin, however much it does, is one step plus native work at compiled speed. So the single most useful habit is to **push work into builtins**:

- `sum(xs)`, `max(xs)`, `count(xs)`, `sort(xs)`, `counts(xs)`, `set(xs)`, `ints(text)` and `join` do in one step what a loop does in thousands.
- `x in someSet` beats any loop you could write to search.
- A comprehension is a native loop around your expression. A `for` statement with `+=` is an interpreted loop around the same expression.
- Parsing with `ints`, `words`, `matches` or a string pattern beats walking characters.

The second habit is to make the expression inside the loop small. Hoist anything that does not change out of the loop. A call to one of your own functions costs more than a whole turn of a simple loop, so a tiny helper called a million times is worth writing inline, and a helper called a thousand times is not worth a thought.

## In place, or a copy

Collections are values: `ys = xs` behaves as a copy and nothing ever aliases. Under the surface Sleigh shares the storage and copies only when it must. An update is done in place when the collection is held by exactly one `var` and the update is written on that var: `xs += [x]` or `xs = xs + [x]`, `s += #[x]`, `m[k] = v`, `xs[i] = v`, `push`, `pop`, `shift`. Otherwise the whole collection is copied first, which turns a loop of n cheap updates into n² work.

The programs in `copies.slg` build a collection of n items one at a time. In-place versions take twice as long when n doubles. Copying versions take four times as long.

```sleigh
{{#include ../examples/perf/copies.slg:inplace}}
```

```sleigh
{{#include ../examples/perf/copies.slg:shared}}
```

| How the collection grows | n = 10,000 | n = 20,000 | |
|---|---|---|---|
| `xs += [i]` | 5 ms | 9 ms | in place |
| `xs = xs + [i]` | 5 ms | 9 ms | in place |
| `last = xs` then `xs += [i]` | 0.25 s | 1.5 s | copies |
| `xs = grow(xs, i)`, a fn returning `xs + [x]` | 0.33 s | 1.5 s | copies |
| `fold ... { acc, i => acc + [i] }` | 0.24 s | 1.1 s | copies |
| `m[i] = i` | 6 ms | 12 ms | in place |
| `m += [i: i]` | 7 ms | 13 ms | in place |
| `m = m + [i: i]` | 8 ms | 14 ms | in place |
| `s += #[i]` | 7 ms | 13 ms | in place |
| `s = s + #[i]` | 7 ms | 13 ms | in place |
| `m[i % 10] += [i]`, a list inside a map | 7 ms | 12 ms | in place |
| `xs[i] = i` | 5 ms | 8 ms | in place |

What this says:

- **Growing a `var` is cheap however you spell it.** `xs += [x]` and `xs = xs + [x]` are the same operation, for lists, maps and sets.
- **A second reference forces a copy.** If you save `xs` anywhere (another name, a list of snapshots, a tuple in a queue) the next update to `xs` copies it. That is what makes snapshots safe, and it is the price of them. Saving one snapshot per step of a long loop is quadratic: a hundred times slower than the in-place loop at 20,000 items, and worse beyond.
- **Passing a collection to your own function and getting a bigger one back copies.** While the function runs, the caller still holds the original. Growing a collection is best done in the scope that owns the `var`.
- **`fold` with `acc + [x]` copies** on every step, because the accumulator is not a `var`. For a result of a few hundred items nobody will notice. For tens of thousands, use a comprehension, `map`, `flatMap` or a `var` in a loop.
- **Nested updates are in place.** `m[k] += [x]` and `g[r][c] = v` do not copy the outer collection.

## Lists: which operations are cheap

Lists are arrays. Indexing with `xs[i]` and `xs[-1]`, `len`, `first`, `last`, appending and `pop` are constant-time. Three things are not.

**`shift` is O(n).** Taking the first item moves all the others down.

| `shift` every item of a list of | Time |
|---|---|
| 20,000 | 0.25 s |
| 40,000 | 0.98 s |
| 80,000 | 4.0 s |

A list is fine as a queue while it holds a few hundred items. For a long breadth-first search, do what the prelude does: keep the current frontier as a list, loop over it, and build the next frontier with `+=`. No `shift` is needed.

**`x in xs` on a list is a linear search.** If you test membership more than a handful of times, make it a set.

**Slices and rest patterns copy.** `xs[1..]`, `drop(xs, 1)` and the `...rest` of a pattern `[x, ...rest]` each build a new list. That is harmless once, and quadratic when a recursion does it at every level:

```sleigh
{{#include ../examples/perf/recursion.slg:rest}}
```

| Summing a list of | 4,000 | 8,000 |
|---|---|---|
| `[x, ...rest]` recursion | 83 ms | 370 ms |
| recursion on an index | 10 ms | 18 ms |
| `fold` | 2 ms | 3 ms |

The head-and-rest style is pleasant to read and fine for lists of a few hundred items, which covers most recursive puzzle code. For long lists pass an index, or better, let a builtin walk the list.

Depth is not the problem. The index version recursing 100,000 levels deep takes 0.2 s, and Sleigh allows 400,000 nested calls before it concludes that a base case is missing.

## Sets and heaps as queues

`first(s)`, `last(s)` and `pop(s)` on a set, and `first(h)` and `pop(h)` on a heap, cost a few comparisons however large the collection. Draining a 200,000-item set took 112 ms including building it. Both make good priority queues. The difference is duplicates (see Gotchas): a heap keeps them, a set merges them.

## `iterate`, `nth` and `cycle`

`iterate(start) { step(it) } |> nth(n)` detects cycles, which is what lets it step a billion times in an instant when the state repeats. It does so without storing the states it has passed: it keeps one saved state and makes one equality check per step, so memory stays flat however long the walk.

The detection is not free. Finding a cycle takes about three times as many steps as the walk to the first repeat:

| A counter that wraps after 1,000,000 steps | Time |
|---|---|
| `nth(999999)`, no cycle reached | 0.24 s |
| `nth(1e15)`, cycle found and skipped | 0.73 s |
| `cycle`, where it starts and how long it is | 0.73 s |

So a simulation whose state repeats after a million steps is comfortable, and one that repeats after a hundred million is not, whatever n is.

The equality check compares whole states, and the saved state is a second reference to the collection, so a step that grows a large state copies it (see "In place, or a copy" above):

| `iterate` over a map that gains one entry per step, then `nth` | Time |
|---|---|
| 1,000 steps | 9 ms |
| 2,000 steps | 34 ms |
| 20,000 steps | 3.8 s |

That is quadratic: `it + [k: v]` builds a new map every step. If the state is a large collection and you do not expect a cycle, use a `var` and a `for` loop and update in place, which does 20,000 steps in about 11 ms. If you do expect a cycle, see whether a smaller summary of the state (a tuple of the few numbers that determine the future) can stand in for it.

## Compact states

Search and memoisation put states into maps and sets, where they are compared over and over. The form of the state matters:

```sleigh
{{#include ../examples/perf/states.slg:states}}
```

| A four-field state as | Build 200,000 | Build, insert and look up 100,000 |
|---|---|---|
| tuple | 165 ms | 367 ms |
| list | 163 ms | 391 ms |
| map with four keys | 193 ms | 764 ms |
| string | 396 ms | 660 ms |

Taking off the building, the set operations on map-shaped states cost nearly three times those on tuples. Strings are the slowest to build. Use tuples of ints. Leave out anything that does not affect the future, and anything that can be recomputed from the rest: every field you remove also shrinks the number of distinct states, which is the larger saving by far.

## Reduce the problem first

Everything above is worth, at best, a factor of ten. The gaps between a workable solution and a hopeless one are usually factors of a million, and they are closed by changing what is computed:

- **Skip the cycle.** A simulation asked for step 10¹² repeats long before then. `nth` does this for you, `cycle` tells you where (see Simulation and cycles).
- **Count, do not list.** If the question is "how many", look for a formula, a memoised count, or a tally with `counts` where equal items are processed together (see Combinatorics and brute force, and Dynamic programming).
- **Work on endpoints, not values.** Ranges of billions are two numbers (see Intervals and sweeps).
- **Use the arithmetic.** Modular inverses, `crt`, `gcd`, `pow(b, e) mod(m)` and exact fractions are native and take big numbers in their stride (see Number theory).
- **Shrink the state.** Fewer distinct states beat faster states.
- **Bisect.** If a check is monotone, forty checks cover a trillion candidates.

Estimate before running. Count the states or candidates, divide by a million, and that is the number of seconds. If it comes to an hour, the program is not slow. The approach is wrong.

## When to reach for another language

Sometimes the honest count is a few hundred million simple steps and no cleverer idea is on offer: a dense simulation over a large grid for many generations, a brute force over a 32-bit space, a hash computed tens of millions of times. A compiled language does 10⁸ to 10⁹ simple operations a second, a hundred to a thousand times what Sleigh does. Sleigh has no parallelism and no way to drop into native code for a hot loop.

A reasonable rule: if your estimate, after you have really tried to reduce the problem, is over ten minutes in Sleigh, write the inner loop elsewhere. It is still worth sketching the solution in Sleigh on the example first. The tests, the parsing and the exact arithmetic get you to a correct method quickly, and porting a method you know to be right is the easy part.
