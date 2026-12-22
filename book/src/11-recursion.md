# Recursion and memoisation

A recursive function answers a question by asking the same question about something smaller. You need two things: a case small enough to answer outright, and a way to shrink every other case towards it.

Puzzles call for recursion in two situations. The first is data that is itself nested: expressions inside expressions, boxes inside boxes, lists inside lists. The function has the same shape as the data. The second is counting or optimising over a sequence of choices, where "the answer from here" depends only on a small description of where "here" is. That second kind is usually hopeless when written plainly, and instant once the function remembers its answers. Sleigh spells that `memo fn`, and most of this chapter is about using it well.

## Base cases are overloads

Sleigh picks an overload by pattern, so the base case gets a line of its own and the general case never has to test for it.

```sleigh
{{#include ../examples/ch11/shapes.slg:literal}}
```

The literal `0` outranks the plain name `n`, whatever order you write them in. Integers never overflow, so the only limit on `fact` is your patience.

The same works on the shape of a list. `[]` matches the empty list and `[x, ...rest]` matches any other, binding the first item and the remainder.

```sleigh
{{#include ../examples/ch11/shapes.slg:list}}
```

Read `total` as two facts: the total of nothing is 0, and the total of a list is its first item plus the total of the rest. Recursion is easier to write when you state facts like these and resist tracing the calls in your head. Assume the recursive call already works on the smaller input, and check only that your line is right given that.

You would not write `total` in practice: `sum` exists, and `fold` covers most walks along a flat list. Each `...rest` also copies the remainder, so a walk down a list of n items this way costs about n²/2 copies. That is fine for a few hundred items, and a reason to prefer `fold` or an index for thousands.

A pattern can take more than one item from the front, and you can have more than one base case:

```sleigh
{{#include ../examples/ch11/shapes.slg:pairs}}
```

## Recursion shaped like the data

Flat lists do not need recursion. Nested ones do, because you cannot know how deep to loop. A type test separates "a list, so look inside" from "anything else, so a leaf".

```sleigh
{{#include ../examples/ch11/shapes.slg:nested}}
```

`x: list` outranks the plain `x`, so leaves fall through to the second overload. Both functions follow one recipe: handle a leaf, and for a list combine the answers of its items. The only difference is the combining step, `flatMap` in one and `max` in the other.

When the nested thing has more than one kind of node, give it a type. Then there is one overload per constructor and the function reads like a table.

```sleigh
{{#include ../examples/ch11/trees.slg:expr}}
```

Nothing here says how deep the tree is or which order to visit it in. Each line trusts `value` on the smaller trees. A second function over the same type is another table:

```sleigh
{{#include ../examples/ch11/trees.slg:show}}
```

A constructor can hold a list of children, which is how you model anything that contains a varying number of things.

```sleigh
{{#include ../examples/ch11/trees.slg:parcel}}
```

Often a puzzle asks about every node, not just the root: every box over some weight, every branch under some length. Write one function that lists the nodes, and then the rest is an ordinary pipeline.

```sleigh
{{#include ../examples/ch11/trees.slg:collect}}
```

This weighs inner boxes again for each box that contains them. For puzzle-sized trees that does not matter. When it does, return several answers at once as a tuple; the second puzzle below does that.

## Divide and conquer

Shrinking by one is not the only way down. Halving the problem gets to the base case in about log₂ n steps.

```sleigh
{{#include ../examples/ch11/shapes.slg:power}}
```

An even exponent squares the base and halves the exponent; an odd one peels off a single factor. The guarded overload outranks the unguarded one. The builtin `pow` does the same, and `pow(b, e) mod(m)` does it without the numbers growing.

Merge sort splits in two, solves both halves, and combines:

```sleigh
{{#include ../examples/ch11/shapes.slg:mergesort}}
```

Use `sort`; this is here for the pattern. Split, recurse on both parts, merge. The same skeleton counts inversions, finds the closest pair of points, and evaluates anything defined over a range by its two halves.

## Mutual recursion

Two functions may call each other, and need no forward declaration. It fits anything that alternates. Here two players take turns walking down a tree of choices, one after the highest score and one after the lowest:

```sleigh
{{#include ../examples/ch11/shapes.slg:mutual}}
```

In the first test the first player picks the middle branch, because the opponent would answer the others with 3 and 1. Parsers alternate in the same way, as you will see in the second puzzle.

## memo fn

Here is the textbook slow function, with a counter so you can see the damage.

```sleigh
{{#include ../examples/ch11/memo.slg:slow}}
```

Nearly twenty-two thousand calls to compute the twentieth number, because `slow(18)` is worked out twice, `slow(17)` three times, and so on down. The count grows by a factor of about 1.6 for each step of n. At n = 60 it would outlast the flight.

Put `memo` in front and the function keeps a table of every answer it has given.

```sleigh
{{#include ../examples/ch11/memo.slg:fast}}
```

Twenty-one calls: one for each distinct argument. The work is now the number of distinct argument values times the work in one body, which is the whole theory of memoisation. Before writing a `memo fn`, estimate that product.

The cache key is the argument values, all of them, compared by value. Two consequences shape everything else:

- The arguments must be the *whole* state. Anything the answer depends on that is not an argument is invisible to the cache.
- The arguments should be *small* and should *repeat*. If no two calls ever have equal arguments, the cache fills up and helps nobody.

Write `memo` on every overload of the function. They share one cache.

## Counting without listing

The most common use in puzzles is a question that starts "how many ways". The count is astronomically large, so you cannot list the ways. You can still count them, because the count from a given state is one number however many ways lead to that state.

How many ways can you pave a path of length n with slabs of given lengths?

```sleigh
{{#include ../examples/ch11/memo.slg:tiles}}
```

Choose the first slab, then count the ways to pave what is left. A path of length 0 can be paved in exactly one way: by laying nothing. Getting that base case to be 1 and not 0 is the usual first mistake.

The slab list is an argument, so it is part of the key. It never changes during a run, which means it costs a little in comparisons and nothing in distinct states. The alternative, reading a global from inside a memo function, is the first pitfall below.

For comparison, the version that builds every paving:

```sleigh
{{#include ../examples/ch11/memo.slg:listed}}
```

It has the same shape, with lists where the other had numbers. For a small n, use it to test the counter. For n = 100 it would need to build 91 197 869 007 632 925 819 218 lists.

Any value can be an argument, strings included. Here the state is "the digits not yet read":

```sleigh
{{#include ../examples/ch11/memo.slg:decode}}
```

There are only as many distinct suffixes as characters, so fifty digits means fifty-one cache entries, however many billions of readings there are.

Two arguments give a two-dimensional table without your having to build one:

```sleigh
{{#include ../examples/ch11/memo.slg:split}}
```

A list argument is fine as long as it shrinks in a predictable way. Below, the list is always a suffix of the original, so there are only as many distinct lists as items:

```sleigh
{{#include ../examples/ch11/memo.slg:subset}}
```

The distinct states are at most (target + 1) × (items + 1). The second test has about a thousand possible states standing in for the million subsets of twenty weights.

## Puzzle: proving dough

> Balls of dough sit on a shelf. Every hour each ball changes, by weight. A ball whose weight is a multiple of 3 is cut into three equal balls. Otherwise, a ball of even weight is cut in half, and one half picks up a pinch of flour: the pieces weigh half, and half plus 1. Any other ball just rises, gaining 1. Your input is the weights on the shelf at the start. How many balls are there after 60 hours?

```text
7 12
```

After one hour the shelf holds 8, 4, 4, 4. After two, 4, 5, 2, 3, 2, 3, 2, 3. After ten there are 490 balls, and after sixty, 13 792 494 940 835.

The rule is three overloads with guards.

```sleigh
{{#include ../examples/ch11/dough.slg:rule}}
```

Simulating the shelf directly takes one line and is a good way to check the rule against the example.

```sleigh
{{#include ../examples/ch11/dough.slg:brute}}
```

It cannot reach hour 60: the answer has fourteen digits, and the list would need that many items.

Two observations rescue it. The balls never interact, so the shelf's total is the sum of what each starting ball becomes on its own. And the question asks how many, not which. So ask a smaller question: how many balls does *one* ball of weight w become after h hours? After zero hours, one. Otherwise, apply the rule once and add up the answers for the pieces with one hour fewer.

```sleigh
{{#include ../examples/ch11/dough.slg:count}}
```

The state is (weight, hours left). The weights that ever appear are few:

```sleigh
{{#include ../examples/ch11/dough.slg:distinct}}
```

Nine weights and sixty hours make at most 540 states. The program finishes before you have let go of the key.

Whenever a puzzle expands each item of a list independently, over and over, and asks for a count or a sum at the end, recurse on (item, steps left) and never build the list. Simulation and cycles meets the same kind of puzzle from the other end, stepping a map from kind to count.

## Puzzle: crates in crates

> A shipment is written on one line. A number is a gift of that weight. Square brackets are a crate holding whatever is between them: gifts, other crates, or nothing. The wood of every crate weighs 2. A crate's load is its wood plus everything inside it. Lifting a crate costs its load times its depth, where the outermost crate is at depth 1 and a crate directly inside it at depth 2. What does it cost to lift every crate once?

```text
[4 [2 [7] 1] [] 3]
```

The crate `[7]` has load 9 at depth 3 and costs 27. Its parent has load 14 at depth 2: 28. The empty crate costs 4. The outer crate has load 25. The total is 84.

The input is nested, so the parser must recurse. First cut the text into tokens with a regex; `matches` converts the numbers as it goes.

```sleigh
{{#include ../examples/ch11/crates.slg:tokens}}
```

A recursive parser takes tokens and returns two things: what it parsed, and the tokens it did not use. `item` reads one item. If that item is a crate it calls `items` to read the contents, and `items` calls `item` for each of them.

```sleigh
{{#include ../examples/ch11/crates.slg:parse}}
```

Both `item` overloads are list patterns of equal rank, so they are tried in source order, and the one that insists on a `"["` goes first. This pattern (one function per grammar rule, each returning a result and the rest of the input) parses any bracketed language you will meet in a puzzle.

The load is the parcel example again.

```sleigh
{{#include ../examples/ch11/crates.slg:load}}
```

The cost needs something `load` did not: the depth, which is known by the parent and not by the child. Information that flows down the tree travels as an extra argument.

```sleigh
{{#include ../examples/ch11/crates.slg:cost}}
```

This weighs each crate once for itself and once more for every crate around it. To do the work once, have one function return both numbers. Tuples add component-wise, so `sum` over a list of pairs gives the pair of sums, and the extra `(2, 0)` is the wood.

```sleigh
{{#include ../examples/ch11/crates.slg:onepass}}
```

Answers flow up as return values and context flows down as arguments. Most tree puzzles are some mixture of the two.

## Pitfalls

**A memo function must be pure.** If it reads a `var` that later changes, the cache keeps answering with what was true the first time.

```sleigh
{{#include ../examples/ch11/pitfalls.slg:impure}}
```

Make everything the answer depends on an argument.

```sleigh
{{#include ../examples/ch11/pitfalls.slg:pure}}
```

A global that is set once at load and never changed is safe to read. A grid parsed inside `main` is not a global, so it has to be passed in.

**The cache lasts for the whole run.** Tests run first and share it with each other and with `main`.

```sleigh
{{#include ../examples/ch11/pitfalls.slg:shared}}
```

For a pure function that is a free head start. For an impure one it means a test on the example input can poison the run on the real input. It also means memory: a cache of a million entries stays allocated until the program ends.

**Arguments that never repeat.** It is tempting to carry along the path so far, or a running total, or the set of everything visited. Each makes every call unique.

```sleigh
{{#include ../examples/ch11/pitfalls.slg:explode}}
```

Ask what the *rest* of the computation needs to know. The number of routes from a corner does not depend on how you got to that corner. If you want the count, the path is not state. If you want the path itself, compute it afterwards from the table of values; Dynamic programming shows how.

**Know the order overloads are tried in.** It is not source order. Literals come first, then constructors, then guarded overloads, then list and tuple shapes, then typed parameters, then plain names; source order only breaks ties. So a guarded base case is tried before a list-shaped general case, wherever you write it, but after a literal one.

```sleigh
{{#include ../examples/ch11/pitfalls.slg:order}}
```

**Depth.** Each call that has not yet returned takes space on the interpreter's stack.

```sleigh
{{#include ../examples/ch11/pitfalls.slg:deep}}
```

A hundred thousand levels works, and so does three hundred thousand in under a second. At four hundred thousand the interpreter stops with an error that names the function and asks whether a base case is missing, or is tried after the general case. That is nearly always what has happened. Recursion on trees and on halved problems never gets near the limit. Recursion that steps along a very long input one item per call can, and is better as a `fold` or a loop. A memo function meets the same limit the first time it is called on a large argument, because the whole chain of smaller ones is filled in on the way down.

**Speed.** A cache hit still costs a lookup that compares arguments, and the interpreter manages about a million simple operations a second. A hundred thousand states with a small body is comfortable. Ten million is not; look for a smaller state. An argument that never changes, such as a grid passed straight through, costs nothing extra however large it is: the cache sees that it is the same value without looking inside. An argument that is rebuilt on every call is compared in full.

## Exercises

1. For the `Parcel` type, write `deepest(p)`: how many boxes the most deeply wrapped gift is inside. A box with no gift anywhere inside it must not count.
2. Count the ways to pave a path of length n when two slabs of the same length may not be laid next to each other. What has to join the arguments?
3. In the dough puzzle, what is the total *weight* on the shelf after 60 hours, starting from `7 12`?
4. Write `simplify` for the `Expr` type. It should remove additions of 0, multiplications by 1 and double negations, and collapse multiplications by 0 to `Num(0)`, at any depth.
