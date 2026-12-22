# Depth-first search and backtracking

Breadth-first search answers "how few steps?". Depth-first search answers a different family of
questions: is there a way at all, how many ways are there, what is the longest way, in what order
must things happen, and which assignment satisfies all the rules. It goes as far as it can down
one branch, then comes back and tries the next.

You recognise a depth-first puzzle by what it asks for. "Fewest" means breadth-first. "How many
different routes", "the longest route that never repeats", "an order that respects these
dependencies" and "fill in the grid so that no rule is broken" all belong to this chapter.

## Depth-first order is recursion

Here is a small directed graph, a map from each room to the rooms you can crawl to from it.

```sleigh
{{#include ../examples/ch09/order.slg:graph}}
```

Depth-first search is the function that visits a node and then calls itself on each neighbour. The
only extra thing it needs is a record of where it has been, so that a node reachable two ways is
visited once. Values never alias in Sleigh, so the record goes in as an argument and comes back as
the result:

```sleigh
{{#include ../examples/ch09/order.slg:walk}}
```

Read the order: `hall`, then all the way down through `attic` to `roof`, and only then back up to
`cellar`. `loft` is not visited again from `cellar` because it is already in the list.

Threading the list through every call is clumsy, and `n in seen` on a list is a linear scan. A
closure over two `var`s is tidier. A block can call itself by the name it is bound to:

```sleigh
{{#include ../examples/ch09/order.slg:closure}}
```

That is, line for line, the `dfs` builtin from the prelude:

```sleigh
{{#include ../examples/ch09/order.slg:builtin}}
```

The second test shows that the order depends on the order in which the block lists the neighbours.
If a puzzle's answer depends on visit order, check which neighbour it wants first.

Moving one line gives a different and equally useful order. Record a node *after* its neighbours,
and every node appears after everything reachable from it:

```sleigh
{{#include ../examples/ch09/order.slg:finish}}
```

The section on topological order uses this.

### Depth is not a problem

In many languages a recursive search dies on a long corridor because the call stack runs out.
Sleigh's interpreter runs on a very large stack, so recursion fifty thousand calls deep is fine:

```sleigh
{{#include ../examples/ch09/order.slg:deep}}
```

You can still write the search with an explicit stack. A list with `push` and `pop` is a stack.
Push the neighbours in reverse so that the first one is popped first:

```sleigh
{{#include ../examples/ch09/order.slg:stack}}
```

There is rarely a reason to. The recursive form is shorter, and it extends to everything else in
this chapter, where the recursion returns something.

### When the builtin is enough

`dfs` gives you the visit order and nothing else. That covers "which nodes can I reach" (though
`floodfill` says it better) and "in what order does a depth-first walk see them". For anything
that needs a value back from each branch, such as a count, a maximum or a solution, write the
recursion yourself. It is five lines.

## Counting every path

A ski area, with each run leading only downhill:

```sleigh
{{#include ../examples/ch09/paths.slg:graph}}
```

How many different ways are there from the summit to the lodge? The number of routes from a node
is the sum of the numbers of routes from each node below it, and there is exactly one route from
the lodge to the lodge.

```sleigh
{{#include ../examples/ch09/paths.slg:count}}
```

There is no `seen` set, and that is deliberate. Counting paths means walking through `glade` once
for every way of arriving at it. It is safe only because the runs go downhill: the graph has no
cycles, so the recursion must end. On a graph with cycles the question itself changes to "paths
that never repeat a node", which the first puzzle below deals with.

The same shape lists the routes instead of counting them. The base case is one route containing
only the goal, and each step puts the current node on the front of every route below it:

```sleigh
{{#include ../examples/ch09/paths.slg:list}}
```

### The blowup, and how to see it

Recursion depth costs nothing, but the *number* of calls can cost a great deal. Take a staircase
where each stride goes down one step or two, and count the ways to the bottom. To see how much
work that is, count the calls in a global `var`. A function can update a global with `+=`, though
not with plain `=`:

```sleigh
{{#include ../examples/ch09/paths.slg:blowup}}
```

Over four thousand calls for sixteen steps, and the count grows by about 1.6 times with each extra
step. At forty steps it is hundreds of millions of calls, and the interpreter manages about a
million simple operations a second. The waste is in the repetition: the search arrives at step 5
by more than a hundred different routes and recomputes `hops(5)` every time.

The number of routes from a node to the goal does not depend on how you got there. So compute it
once per node and remember it. In Sleigh that is one word:

```sleigh
{{#include ../examples/ch09/paths.slg:memo}}
```

Sixteen calls instead of four thousand, and two hundred steps is instant. `memo fn` caches by
argument, so the work is now one call per node plus one addition per edge. The chapter
"Recursion and memoisation" covers this properly. The rule to take from here is that counting
paths on a graph without cycles is plain recursion plus `memo`.

A counter like `calls` is the cheapest profiler you have. When a search is slow, add one, run it
on the example and look at the number before you think about anything else.

### Paths through a waypoint

Counts multiply. The routes from the summit to the lodge that pass through the bowl are the routes
to the bowl times the routes onward from it:

```sleigh
{{#include ../examples/ch09/paths.slg:via}}
```

The goal is an argument here, so the cache is keyed on both ends.

## Puzzle: The long way round

> A map lists the trails between mountain huts and the length of each in kilometres. Trails can be
> walked in either direction. You set out from the lodge and want the longest possible walk that
> never visits any hut twice. You may stop at any hut. How long is the walk?

```text
lodge-pine: 4
lodge-tarn: 7
pine-tarn: 2
pine-crag: 6
tarn-crag: 3
tarn-ford: 5
crag-ford: 8
ford-mill: 1
```

The expected answer is 26: lodge, tarn, ford, crag, pine.

Parsing builds a map from each hut to its `(neighbour, km)` pairs, adding each trail in both
directions:

```sleigh
{{#include ../examples/ch09/longest.slg:parse}}
```

This graph has cycles and the question is about the longest route, so nothing from breadth-first
search helps. Shortest paths have a useful property: the best way to a node is built from best
ways to earlier nodes. Longest paths that may not repeat a node lack it, because what you may
still do from a hut depends on every hut you have already used. No general method is known that
is fundamentally better than trying every route.

So the state passed down the recursion is the current hut *and the set of huts already visited*:

```sleigh
{{#include ../examples/ch09/longest.slg:longest}}
```

Look at `seen + #[next]`. It builds a new set for the call below, and the caller's `seen` is
untouched. When the call returns, the loop carries on with the next trail and the original set.
In a language with mutable sets you would add `next`, recurse, then remove it again, and
forgetting the removal is the classic backtracking bug. Here there is nothing to undo.

To get the route as well as its length, return a tuple. Tuples compare left to right, so `max`
picks the longer walk:

```sleigh
{{#include ../examples/ch09/longest.slg:route}}
```

Putting `memo` on `longest` would not help. The arguments include the visited set, and almost
every call has a different one. Exhaustive search is the method, and it is feasible only because
the graph is small: with a dozen well-connected huts there are already millions of routes. When a
puzzle asks for a longest path without repeats, look at the size of the input first. If it has
more than a handful of junctions, look for structure that shrinks it, such as long corridors that
can each be collapsed into a single weighted edge.

## Cycles

A depth-first walk has found a cycle when it meets a node that is on its own current trail, the
chain of calls from the start down to where it stands. That is different from a node it has merely
seen before: reaching `loft` a second time by another route is not a cycle.

So keep two records. The trail is passed down and extended at each call. The set of finished nodes
is shared, and saves exploring anything twice.

```sleigh
{{#include ../examples/ch09/cycles.slg:graph}}
```

```sleigh
{{#include ../examples/ch09/cycles.slg:cycle}}
```

`return` inside a block leaves the enclosing `fn`, not just the block. So the `return` in `visit`
abandons the whole search, however deep it is, and makes `findCycle` return the cycle. That is the
"find the first one and stop" idiom, and it comes up again under backtracking.

## Topological order

`needs` says what must be built before what. A topological order lists every part after all the
parts it needs. That is the finish order from the first section, with the block listing a node's
dependencies: a part is recorded only after everything it needs has been. `toposort` is that
function.

```sleigh
{{#include ../examples/ch09/cycles.slg:topo}}
```

Pass it the nodes you want built. It follows the dependencies itself, so the final product alone
is enough.

No such order exists if the dependencies contain a cycle, and `toposort` refuses one. On `loopy`
from the previous section the program stops with:

```text
toposort: there is a cycle through paint
```

The message names one node on the cycle. To get the whole cycle, or to carry on instead of
stopping, call `findCycle` first:

```sleigh
{{#include ../examples/ch09/cycles.slg:guard}}
```

### Smallest available first

A graph usually has many valid orders, and puzzles like to pin one down: "when several steps are
ready, take the one that comes first alphabetically". Depth-first order cannot promise that.
Kahn's algorithm can.

Count, for each node, how many of its dependencies are still unmet. Anything with a count of zero
is ready. Take a ready node, append it to the order, and decrement the count of everything that
was waiting on it. Whatever drops to zero becomes ready. Keeping the ready nodes in a `heap()`
means `pop` always hands over the smallest.

```sleigh
{{#include ../examples/ch09/cycles.slg:kahn}}
```

Both this and the `toposort` result are valid orders, but only this one is guaranteed to start
with `cushion`.

The last test shows a bonus. Nodes on a cycle never reach a count of zero, so they never enter the
order. If the result is shorter than the input, there was a cycle. When a cycle means the input is
broken, say so at that point with `fail("cycle in dependencies")`, which stops the program with
your message.

## Backtracking

Backtracking is depth-first search over a graph that you never write down. A node is a partial
solution. Its neighbours are the partial solutions with one more decision made. You extend, and
when you reach a dead end you go back to the last decision and choose differently.

The standard small example is to place n queens on an n by n chessboard so that no two share a
row, column or diagonal. One queen per row is forced, so a partial solution is the list of columns
chosen for the rows so far. A new column is safe if no earlier queen is in that column or on a
diagonal with the new square:

```sleigh
{{#include ../examples/ch09/queens.slg:safe}}
```

### Find the first solution

```sleigh
{{#include ../examples/ch09/queens.slg:first}}
```

The three steps of backtracking are all there. Choose: the `for` loop over columns. Recurse:
`place(n, cols + [c])`. Undo: nothing, because `cols + [c]` is a new list and `cols` never
changed.

A failed branch returns `()`. A successful one returns the finished list, which each caller passes
straight up with `return`, so the first solution found ends the search.

### Count them all

Drop the early return and add up:

```sleigh
{{#include ../examples/ch09/queens.slg:count}}
```

### Pruning

The `if safe(cols, c)` is what makes this practical. It is called pruning: refusing to extend a
partial solution that already breaks a rule, which discards every completion of it at once. To
see what it buys, compare with a version that fills in all the rows first and checks at the end,
counting the nodes each one visits:

```sleigh
{{#include ../examples/ch09/queens.slg:nodes}}
```

Both find the ten solutions on a five by five board. One visits 54 partial boards, the other 3906,
and the gap widens fast as the board grows.

Check each rule as early as it can be checked, and order your decisions so that rules bite soon.
A constraint tested only on complete solutions prunes nothing.

## Puzzle: The glazier's window

> A glazier is leading a window of six rows and six columns of small panes, in six colours
> numbered 1 to 6. The window is divided into six blocks, each two rows high and three columns
> wide. Every row, every column and every block must contain each colour exactly once. Some panes
> are already fitted, and a `.` marks an empty one. Complete the window. What six-digit number
> does the bottom row spell?

```text
.5124.
3.....
..4.6.
.....2
.1...4
...61.
```

The expected answer is 423615.

The window is a grid, so it is a map from `(row, col)` to a char, and a partial solution is that
map with fewer dots. Two cells constrain each other if they share a row, a column or a block. The
options for an empty cell are the colours that no cell it sees already has:

```sleigh
{{#include ../examples/ch09/window.slg:rules}}
```

Then the same choose and recurse loop as the queens. `g + [p: ch]` is the grid with one more pane
fitted, and the grid in the caller is unchanged.

```sleigh
{{#include ../examples/ch09/window.slg:solve}}
```

`options` is the pruning: a colour that clashes is never tried. A cell with no options makes the
`for` loop run zero times, and the function falls through to `()`, which is the backtrack.

It solves the example in 42 calls for 24 empty cells, so it guessed wrong a few times. Which empty
cell you fill next is a free choice, and it matters. Fill the cell with the fewest options and you
make the forced moves first, and those in turn remove options elsewhere:

```sleigh
{{#include ../examples/ch09/window.slg:tight}}
```

Twenty-five calls: one per empty cell plus the final one that finds no blanks. It never guessed
wrong. On this small window the saving is trivial, and `minBy` costs something on each call, since
it computes the options for every blank. On a harder puzzle, choosing the most constrained cell
can turn hours into seconds. Measure with the counter rather than guessing.

## Pitfalls

- **A `seen` set when counting paths.** Marking nodes visited makes each node count once, and you
  get something closer to the number of reachable nodes than the number of paths. Count with plain
  recursion and `memo`.
- **`memo` on a search that carries a visited set.** The cache key includes the set, so almost
  nothing is ever found in it, and it fills memory. Memoise only when the answer depends on a
  small state.
- **Plain `=` on a global counter.** Inside a `fn`, `calls = calls + 1` binds a new local and the
  global stays at zero. Write `calls += 1`.
- **Counting paths on a graph with a cycle.** The plain recursion never returns. If you are not
  sure the input is acyclic, test it with `findCycle`.
- **`toposort` on cyclic input.** It stops with an error. If a cycle is a legitimate input, look
  for it with `findCycle` before sorting.
- **Expecting a particular order from `dfs` or `toposort`.** Both follow the order in which your
  block lists neighbours. When the puzzle specifies a tie-break, use Kahn's algorithm with a heap.
- **`return` in a block.** It leaves the whole enclosing `fn`. That is what you want for "stop at
  the first solution", and a surprise if you only meant to leave the block.
- **Pruning late.** If the search is slow, ask what could have been rejected one decision earlier.

## Exercises

1. Using the ski runs, write `avoiding(from, to, skip)`: the number of routes from `from` to `to`
   that do *not* pass through `skip`. Do it without listing any routes.
2. In "The long way round", find the longest round trip instead: a walk that starts and ends at
   the lodge, visits no other hut twice and takes in at least three huts. What should the function
   return for a start that lies on no loop, such as the mill?
3. Change `buildOrder` so that it returns `()` when the dependencies contain a cycle.
4. A sleigh has exactly `room` kilograms of capacity left. Given a list of parcel weights, write
   `load(weights, room)` that returns one selection of parcels weighing exactly `room`, or `()`
   if there is none. Prune any branch whose remaining parcels cannot reach the target, and count
   the calls.

Answers are in the appendix "Answers to the exercises".
