# A. The standard library

Everything Sleigh gives you without asking. The first argument of almost every function is the thing it works on, so each can also be written with a pipe: `len(xs)` is `xs |> len`, and `take(xs, 3)` is `xs |> take(3)`.

A function marked **(prelude)** is written in Sleigh, in `src/prelude.slg`. Read it there. A function of the same name in your program takes the name over in your code; the prelude's other functions go on using the original.

"Sequence" below means anything you can loop over: a list, tuple, set, map (as `(key, value)` pairs), string (as chars), finite range or heap.

## Syntax at a glance

| Form | Meaning |
|---|---|
| `[1, 2]`, `#[1, 2]`, `["a": 1]`, `(1, "x")` | list, set, map, tuple |
| `[]`, `#[]`, `[:]`, `()` | empty list, set, map; unit |
| `1..5`, `1..<5`, `0..` | 1 to 5 inclusive; 1 to 4; endless |
| `[f(x) for x in xs if ok(x)]` | comprehension; also `#[...]` and `[k: v for ...]` |
| `xs[i]`, `m[k]`, `s[i]` | index; lists accept negative `i`; a missing map key is an error |
| `xs[1..3]`, `xs[2..]`, `s[0..<3]` | slice of a list, tuple or string, clipped to what is there |
| `0xff`, `0b1010`, `1_000`, `1e9` | number literals |
| `x in xs`, `x !in xs` | membership in a list, set, map (keys), string, range |
| `a \|> f(b)` | `f(a, b)` |
| `{ it + 1 }`, `{ a, b => a + b }`, `_ + 1`, `_ + _` | functions as values; each `_` is the next parameter |
| `(a, b) = pair`, `[x, ...rest] = xs`, `Rect(w, h) = r` | take a value apart with any pattern |
| `fn f(x) = ...`, `fn f(x) { ... }`, `memo fn` | definitions |
| `fn f(a) label(b) = ...` | labeled function, called as `f(1) label(2)` |
| `type T = A(int) \| B` | sum type |
| `match x { case p => ... }` | pattern match; `match { ... }` alone is a function |
| `var x = 0`, `x += 1`, `m[k] = v` | mutable state |
| `while c { }`, `for p in xs { }`, `break`, `continue`, `return v` | control flow |
| `test expr`, `test "name" { ... }` | tests, run before `main` |

## Operators

| Operator | On | Meaning |
|---|---|---|
| `+ - *` | numbers | exact, never overflow |
| `/` | numbers | exact division: a fraction unless it comes out whole |
| `//`, `%` | numbers | floor division and its remainder; `%` takes the sign of the divisor |
| `& \| ^ << >>` | ints | bitwise and, or, xor, shifts |
| `+` | strings, lists, maps | join; for maps the right side wins on a shared key |
| `*` | string, int | repeat |
| `+ \| - &` | sets | union, union, difference, intersection |
| `-` | map, set | the map without those keys |
| `+ -` | tuples of equal length | element by element |
| `*` `/` `//` `%` | tuple, number | scale, divide or wrap every component |
| `//` `%` | tuples of equal length | component by component: `(p + d) % dims(g)` wraps around a grid |
| `-x`, `!b` | number or tuple; bool | negate; not |
| `== !=` | any two values | |
| `< > <= >=` | two values of the same kind | numbers, strings, tuples, lists... Ordering an int against a string is an error, and so is `a < b < c` |
| `&& \|\|` | bools | short-circuit |

An expression continues onto the next line when that line starts with a binary operator other than `-`: `|>`, `&&`, `||`, `==`, `+` and so on.

Loosest to tightest: `|`, `&`, `== !=`, `< > <= >= in`, `|>`, `..`, `+ -`, `* / // %`, `**`, then anything else. `**` is `pow` and groups to the right; a leading minus binds tighter still, so write `-(2 ** 2)`. A new operator takes the precedence of its first character. Note that `&` and `|` sit below the comparisons.

## Text

| Function | Result |
|---|---|
| `lines(s)` | list of lines |
| `words(s)` | list of whitespace-separated words |
| `paragraphs(s)` | list of blocks separated by a blank line |
| `chars(s)` | list of chars |
| `ints(s)` | every integer in the text, negative ones included |
| `split(s, sep)` | list of pieces |
| `trim(s)` | without surrounding whitespace |
| `join(xs)`, `join(xs, sep)` | one string |
| `replace(s, a) with(b)` | every `a` replaced |
| `upper(s)`, `lower(s)` | case changed; works on a char too |
| `startsWith(s, p)`, `endsWith(s, p)` | bool |
| `indexOf(s, sub)` | char position of the first match, or -1 |
| `matches(s, regex)` | every match: the text, the one group, or a tuple of groups; numeric text becomes ints |
| `md5(s)` | hex digest |
| `reverse(s)` | reversed string |
| `isDigit(c)`, `isAlpha(c)`, `isUpper(c)`, `isLower(c)` | bool; on a string, true if every char passes |
| `ord(c)`, `chr(n)` | char code and back |

## Conversion

| Function | Result |
|---|---|
| `str(x)` | text of any value |
| `int(x)` | from a string, a digit char, or a bool |
| `int(s) base(b)` | parse in base 2 to 36 |
| `base(n, b)` | string of `n` in base `b` |
| `digits(n)` | list of decimal digits |
| `list(xs)`, `set(xs)`, `tuple(xs)` | collect any sequence |
| `heap()`, `heap(xs)` | a priority queue |

## Sequences

| Function | Result |
|---|---|
| `len(xs)` | size |
| `map(xs, f)`, `filter(xs, f)` | as you expect; on a set they return a set |
| `flatMap(xs, f)` | `map`, then one level flattened |
| `fold(xs) from(z) { acc, x => ... }` | left fold |
| `scan(xs) from(z) { acc, x => ... }` | every intermediate fold value, `z` first |
| `reduce(xs, f)` | fold with the first item as the start |
| `sum(xs)`, `product(xs)` | through `+` and `*`, so fractions and tuples work |
| `count(xs)`, `count(xs, f)` | size; how many pass |
| `any(xs, f)`, `all(xs, f)` | bool, stopping early |
| `min(xs)`, `max(xs)`, `min(a, b, ...)` | by the ordering of values |
| `minBy(xs, f)`, `maxBy(xs, f)` | the item with the smallest or largest key; the first on a tie |
| `sort(xs)`, `sortBy(xs, f)` | new list; stable |
| `reverse(xs)`, `unique(xs)` | `unique` keeps first appearances, in order |
| `find(xs, f)` | first item that passes; works on endless sequences; `()` if a finite one has none |
| `first(xs)`, `last(xs)` | ends; cheap on sets and heaps |
| `nth(xs, n)` | item at `n`; on `iterate` it skips cycles, storing nothing on the way |
| `take(xs, n)`, `drop(xs, n)` | prefix; the rest. `take` works on endless sequences; from a string both give a string |
| `fail(message)` | stop with an error |
| `takeWhile(xs, f)`, `dropWhile(xs, f)` | split at the first failure. `takeWhile` works on endless sequences |
| `put(xs, i, v)` | a copy of a list, tuple or map with one slot changed |
| `slice(xs, lo, hi)` | items `lo` up to but not including `hi`; a string gives a string |
| `windows(xs, n)`, `chunks(xs, n)` | overlapping runs; consecutive pieces. Strings give strings |
| `zip(xs, ys)` | list of pairs, as long as the shorter |
| `enumerate(xs)` | list of `(index, item)` |
| `flatten(xss)` | one level removed |
| `transpose(rows)` | columns as lists |
| `repeat(x, n)` | list of `n` copies |
| `range(lo, hi)`, `range(lo, hi, step)` | `lo..<hi`; a stepped list |
| `iterate(start) { step(it) }` | endless sequence `start, step(start), ...` |
| `cycle(seq)` | `(steps before the loop, loop length)` of an `iterate` |
| `combinations(xs, k)` | every k-subset, as lists |
| `permutations(xs)` | every ordering, as lists |
| `pairs(xs)` **(prelude)** | every unordered pair, as tuples |
| `sumBy(xs, f)` **(prelude)** | `sum(map(xs, f))` |

## Maps and sets

| Function | Result |
|---|---|
| `keys(m)`, `values(m)` | lists, in key order |
| `get(m, k) or(d)` | value, or `d` when absent; also for list and string indexes |
| `counts(xs)` | map from item to how often it appears |
| `groupBy(xs, f)` | map from `f(x)` to the list of such `x` |
| `merge(a, b) with { x, y => ... }` | union of two maps, combining values on shared keys |
| `m + m2`, `m - #[k]`, `k in m` | add or overwrite; remove; test |

Maps and sets keep their items in sorted order. Looping over one always visits it smallest first.

## State

These need a `var`, and change it in place.

| Form | Effect |
|---|---|
| `x = e` | reassign the nearest enclosing `var x` |
| `x += e` and `-= *= //= /= %= \|= &=` | update |
| `m[k] = v`, `g[r][c] += 1` | store into a list or map, nested too |
| `push(xs, a, b, ...)` | append to a list; add to a set or heap |
| `pop(xs)` | remove and return: a list's last, a set's or heap's smallest, a map's smallest `(key, value)` |
| `shift(xs)` | remove and return a list's first. Moves the rest, so keep it for short lists |

## Numbers

| Function | Result |
|---|---|
| `dot(a, b)` **(prelude)** | sum of the products, component by component |
| `abs(n)`, `sign(n)` | magnitude; -1, 0 or 1. On a tuple, of each component |
| `gcd(a, b)`, `lcm(a, b)` | |
| `pow(b, e)`, `b ** e` | exact power, `e` a non-negative int |
| `pow(b, e) mod(m)` | modular power, fast for huge `e` |
| `inverse(a) mod(m)` | the `x` with `a * x % m == 1` |
| `crt(pairs)` **(prelude)** | from `[(r, m), ...]` the `(x, M)` with `x % m == r` for each pair; the moduli may share factors; `()` if no `x` exists |
| `sqrt(n)` | integer square root, rounded down |
| `primes(n)` | every prime up to `n` |
| `isPrime(n)` | bool |
| `factorize(n)` | list of `(prime, exponent)` |
| `divisors(n)` | sorted list |
| `num(q)`, `den(q)` | parts of a fraction |
| `floor(q)`, `ceil(q)`, `round(q)` | to an int; halves round up |
| `bisect(lo, hi) { ok(it) }` **(prelude)** | smallest `n` in `lo..hi` where `ok` holds, if it stays true once true |

## Vectors and grids

A position or direction is a tuple. A grid is a map from `(row, col)` to a char.

| Function | Result |
|---|---|
| `manhattan(v)`, `manhattan(p, q)` | sum of absolute components; distance between two points |
| `north`, `east`, `south`, `west` **(prelude)** | `(-1, 0)`, `(0, 1)`, `(1, 0)`, `(0, -1)` |
| `dirs4`, `dirs8` **(prelude)** | lists of directions |
| `turnRight(d)`, `turnLeft(d)` **(prelude)** | quarter turns |
| `grid(text)` **(prelude)** | the map |
| `dims(g)` **(prelude)** | `(rows, cols)` |
| `locate(g, ch)`, `findAll(g, ch)` **(prelude)** | first position; every position, in reading order |
| `neighbors4(p)`, `neighbors8(p)` **(prelude)** | adjacent positions |
| `neighbors4(p) within(g)`, `neighbors8(p) within(g)` **(prelude)** | only those that are cells of `g` |
| `showGrid(g)` **(prelude)** | text again |

## Search

All **(prelude)**. The trailing block receives a node and returns its neighbours. A node is any value. A goal is a node, or a function that says whether a node is one. A search that finds nothing returns `()`.

| Function | Result |
|---|---|
| `bfs(start) { ... }` | map from each reachable node to its number of steps |
| `bfsFrom(starts) { ... }` | the same from several starts at once |
| `bfs(start) to(goal) { ... }` | steps to the goal |
| `path(start) to(goal) { ... }` | list of nodes on a shortest path |
| `floodfill(start) { ... }` | set of reachable nodes |
| `components(nodes) { ... }` | list of sets of connected nodes |
| `dfs(start) { ... }` | nodes in depth-first order |
| `graph(pairs)`, `digraph(pairs)` **(prelude)** | adjacency map of sets from `(a, b)` links: both ways, or `a` to `b` only |
| `disjoint(nodes)` **(prelude)** | disjoint sets (union-find), every node in a group of its own. Keep it in a `var` |
| `unite(d, a, b)` | join the groups of `a` and `b`, in place; `true` if they were apart. New nodes are added as they appear |
| `group(d, x)`, `groupSize(d, x)` | the representative of `x`'s group; how many are in it |
| `groups(d)` **(prelude)** | the groups, as a list of sets |
| `toposort(nodes) { needs(it) }` | every node after the nodes it needs; an error if they go round in a circle |
| `dijkstra(start) { [(next, cost), ...] }` | map from each reachable node to its cheapest cost |
| `dijkstra(start) to(goal) { ... }` | cheapest cost |
| `cheapestPath(start) to(goal) { ... }` | `(cost, nodes)` |
| `astar(start) to(goal) by(estimate) { ... }` | cheapest cost, guided by an estimate that never overshoots |

## The harness

| Function | Result |
|---|---|
| `print(x, ...)`, `trace(x)` | write to stderr, return the last argument, so it can sit in a pipeline |
| `stdin()` | all of standard input |
| `read(path)` | a file as a string |
| `env(name)` | environment variable, `""` if unset |
| `example()` | true when `AOC_EXAMPLE=1` |
| `arg(name, default)` | a value from the JSON in `AOC_ARGS` |

## Types for parameters

A parameter may name a type: `fn f(n: int)`. The names are `int`, `frac`, `num` (either), `bool`, `char`, `str`, `tuple`, `list`, `set`, `map`, `heap`, `range`, `fn`, `any`, and any type you declare with `type`.
