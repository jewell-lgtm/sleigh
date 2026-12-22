# Dijkstra and A*

Breadth-first search finds the route with the fewest steps. As soon as steps have different
costs, fewest steps and cheapest are different questions, and breadth-first search answers the
wrong one.

```sleigh
{{#include ../examples/ch10/wrong.slg:roads}}
```

Each road is a `(destination, minutes)` pair. Throw the minutes away and ask for a shortest path,
and you get the one direct road, which takes nine minutes. The cheapest route uses three roads
and takes six:

```sleigh
{{#include ../examples/ch10/wrong.slg:bfs}}
```

You need this chapter whenever a puzzle says moves cost different amounts: terrain that is slow
to cross, a penalty for turning, a tool that takes time to change. "Fewest minutes", "lowest
total risk" and "least fuel" are the usual wording.

## The idea

Breadth-first search works because it handles nodes in order of distance: everything one step
away, then everything two steps away. When it first reaches a node, no shorter way can exist.

Dijkstra's algorithm keeps that guarantee with unequal costs by always handling next the
unfinished node with the lowest known cost. Call that node settled. Its cost is final, because
any other route to it would have to pass through some unsettled node that already costs at least
as much, and then add more on top. The argument needs "add more" to mean "not less": costs must
not be negative.

So the algorithm needs one data structure: something that hands back the cheapest pending item.
That is `heap()`. Push `(cost, node)` tuples, and since tuples compare left to right, `pop` gives
the lowest cost. Ties fall through to comparing the nodes themselves, which is harmless.

```sleigh
{{#include ../examples/ch10/byhand.slg:heap}}
```

## Dijkstra by hand

```sleigh
{{#include ../examples/ch10/byhand.slg:dijkstra}}
```

`dist` holds the best cost found so far for every node seen. The loop pops the cheapest entry,
settles that node, and offers each neighbour the cost of going through it. A neighbour takes the
offer if it is new or an improvement, and a fresh entry goes on the heap.

Ignore the `stale` counter and look at the check it sits in. When a node's cost improves, its old
entry is still in the heap, because a heap cannot find and update an item. So a node can be
popped more than once. The first pop is the one with the lowest cost, and it settles the node.
Any later pop is a stale entry and must be skipped. In the example the mill is first offered 9
minutes and later 6, so its 9-minute entry is stale when it surfaces. Leave the check out and the
answer is still right, but the stale entries are expanded again, and on a large graph that is
most of the running time.

You can drop the `done` set and compare against `dist` instead. An entry is stale exactly when a
better cost has been recorded since it was pushed:

```sleigh
{{#include ../examples/ch10/byhand.slg:nodone}}
```

The prelude's `_dijkstra` in `src/prelude.slg` is the first version, plus a goal test, a map of
parents for rebuilding the route, and an estimate that the A* section explains.

## The builtins

The block gives a node's edges as a list of `(next, cost)` pairs. Everything else matches the
breadth-first family from the chapter "Breadth-first search and flood fill".

```sleigh
{{#include ../examples/ch10/byhand.slg:builtin}}
```

- `dijkstra(start) { ... }` explores everything and returns the map from node to cheapest cost.
- `dijkstra(start) to(goal) { ... }` stops when the goal is settled and returns its cost, or `()`
  if it cannot be reached. The goal is a node or a predicate.
- `cheapestPath(start) to(goal) { ... }` returns `(cost, nodes)`.

Stopping at the goal is correct only because the test happens when the goal is *popped*, not when
it is first seen. The mill was first seen at a cost of 9.

## Puzzle: Crossing the common

> You must cross the village common from `S` to `E`, moving up, down, left or right. Entering a
> square of trodden path (`.`) takes 1 minute, loose snow (`:`) takes 3, and a drift (`~`) takes
> 6. Hedges (`#`) cannot be crossed. `S` and `E` are trodden path. What is the fewest minutes in
> which you can reach `E`?

```text
S..~~.....
.#.~~.###.
.#.:~.#...
.#.#~.#.#.
...#~~:.#~
.#.#.#..#E
.#.....#..
```

The expected answer is 27.

The grid is a map of `(row, col)` to char, as always. The only new thing is that the neighbour
block returns pairs: the cell, and the cost of entering it.

```sleigh
{{#include ../examples/ch10/terrain.slg:moves}}
```

```sleigh
{{#include ../examples/ch10/terrain.slg:solve}}
```

The cost belongs to the square you step *into*. That is the usual convention and it means the
start square's own cost is never paid.

Breadth-first search on the same grid gives 14, the number of steps straight along the top and
down the right-hand side. That walk wades through three drifts and takes 29 minutes:

```sleigh
{{#include ../examples/ch10/terrain.slg:bfs}}
```

`cheapestPath` shows where the 27-minute route goes. Overlaying it on the grid is one map
addition:

```sleigh
{{#include ../examples/ch10/terrain.slg:route}}
```

```text
ooo~~.....
.#o~~.###.
.#o:~.#ooo
.#o#~.#o#o
..o#~~:o#o
.#o#.#oo#o
.#ooooo#..
```

Twenty-two steps, all the way round by the bottom, crossing a single drift at the end.

## The node is a state

In the common, where you stand is all that matters for what happens next. Often it is not. The
moment the cost or legality of a move depends on something besides position, that something
must become part of the node. Getting this right is most of the work in a weighted search puzzle;
the search itself is one line.

## Puzzle: The milk float

> A milk float drives through streets (`.`) between buildings (`#`). It starts at the depot `D`
> facing north. Driving one square forward takes 1 second. Turning a quarter turn to the right on
> the spot takes 2 seconds. Turning a quarter turn to the left takes 5, because it must wait for
> the oncoming traffic. What is the fewest seconds in which it can reach the doorstep `E`, facing
> any way?

```text
#########
#.....#.#
#.###.#.#
#.#E..#.#
#.###.#.#
#D......#
#########
```

The expected answer is 18.

What a move costs depends on which way the float faces, so a node is `(position, direction)`.
From each state there are three edges: turn right, turn left, or drive forward if the square
ahead is open. The parameter pattern `(p, d)` takes the state apart.

```sleigh
{{#include ../examples/ch10/float.slg:moves}}
```

The goal is now a set of states, the doorstep facing any of four ways, so it is a predicate. A
block with two parameters receives the tuple spread over them:

```sleigh
{{#include ../examples/ch10/float.slg:solve}}
```

Drawing the positions from `cheapestPath` shows what the turn costs did:

```sleigh
{{#include ../examples/ch10/float.slg:route}}
```

The float goes round three sides of the block, twelve squares with three right turns, for 18
seconds. The obvious route along the bottom street is only eight squares, but it needs a right
turn and two left turns and takes 20.

If you run the search without a goal, the cost map is keyed by state. To ask about a position,
collect over the directions:

```sleigh
{{#include ../examples/ch10/float.slg:all}}
```

Twenty-four street squares, four directions, 96 states. That multiplication is the thing to
watch, and the section on performance comes back to it.

### More state designs

The same move turns up in many disguises. Ask: what do I need to know, besides where I am, to
list my legal moves and their costs?

**A limit on consecutive moves.** "At most three squares in a straight line before you must
turn." The state is `(position, direction, squares so far in this direction)`. Going straight
increments the count and is allowed only below the limit. Turning resets it to 1. One of the
exercises asks you to write it.

**Something you carry.** Here paths (`.`) may be walked in boots or skates, snow (`:`) needs
boots and ice (`=`) needs skates. Changing takes 2 minutes and can only be done on a square where
both are allowed. The state is `(position, gear)`, and changing gear is an edge that stays put:

```sleigh
{{#include ../examples/ch10/states.slg:gear}}
```

When the puzzle says how you must arrive, the goal is a single state. When it does not, it is a
predicate.

**The time.** A gate that opens and shuts on a timetable makes a square passable at some moments
and not others. The clock must be in the state, but an ever-increasing clock means no state
ever repeats and the search never ends. If the timetable repeats every 6 minutes, the world at
minute 13 is the same as at minute 1, so the state is `(position, time mod 6)`. Waiting is an
edge to the same position.

Below, gate `a` is open during minutes 0 and 1 of every six and gate `b` during minutes 3 to 5.
You may not stand in a gateway while it is shut.

```sleigh
{{#include ../examples/ch10/states.slg:gates}}
```

The walk is six squares but takes ten minutes: gate `a` has just shut when you reach it, and you
wait for it to come round again. Every edge here costs 1, so `bfs` would do as well. The state design is the point, and it does
not change when costs are added.

With several timetables, the period is the least common multiple of them all. Check that it is
small before you rely on it.

## A*

Dijkstra spreads out from the start in every direction, cheapest first, with no idea where the
goal is. A* gives it a sense of direction. You supply an estimate of the cost from any node to the
goal, and the heap is ordered by cost so far *plus* the estimate. Nodes that lead away from the
goal look expensive and wait.

```sleigh
{{#include ../examples/ch10/astar.slg:field}}
```

On an open field with every step costing 1, Dijkstra settles 463 squares before it reaches a goal
15 steps away. A* with the Manhattan distance as its estimate settles 69. The answer is the same.

The answer is the same because the estimate is **admissible**: it never overestimates the true
remaining cost. On a grid with four-way movement where every step costs at least 1, the Manhattan
distance cannot be too high. If the cheapest step costs k, multiply by k. With an estimate of zero
everywhere, A* is exactly Dijkstra:

```sleigh
{{#include ../examples/ch10/astar.slg:zero}}
```

An estimate that is too high makes the search dismiss a good route as hopeless and return a
worse one, with no warning:

```sleigh
{{#include ../examples/ch10/astar.slg:over}}
```

The gloomy estimate says the farm is 12 minutes from the mill when it is really 4. The route
through the farm therefore looks like it will cost 14, the direct road costs 9, and the search
settles for 9.

Two further cautions. The builtin settles each node once, so the estimate should also be
*consistent*: it should not drop by more than an edge's cost when you cross that edge. Manhattan
distance is. And the estimate is a function of the whole state, so in the milk float puzzle it
would be written `{ p, d => manhattan(p, goal) }`.

### When A* is not worth it

Often. Run both on the common:

```sleigh
{{#include ../examples/ch10/terrain.slg:astar}}
```

Forty-nine expansions each. The map is small, hedged in, and the best route starts by heading
away from the goal, so the estimate has nothing to prune. That is typical of mazes.

A* pays when the space is open and the goal is one point in it. It cannot help when you need the
whole cost map, and it rarely helps when the goal is a predicate with no position. It also calls
your estimate once per push, which costs interpreter time. Write Dijkstra first. Reach for
`astar` only when a counter tells you too many states are being expanded and you can see a cheap
estimate.

## Variations

### Every square on any cheapest route

"How many squares lie on at least one best route?" A single search finds one route. Run two: the
cost map from the start, and the cost map from the goal *backwards*. A node is on some cheapest
route exactly when its two costs add up to the best total.

```sleigh
{{#include ../examples/ch10/terrain.slg:both}}
```

The backward search needs reversed edges with the same costs. On the common, stepping from `q`
into `p` costs `p`'s ground, so the reversed edge out of `p` is charged at `p`. That is what
`back` does, and it is easy to get wrong: reusing `moves` for the backward search would charge
for the wrong square. Here 28 squares qualify, because the left-hand column is an equally good
way down to the third row.

When the nodes are states, the backward search must undo each kind of edge. One of the exercises
does this for the milk float.

### Costs of 0 and 1

"What is the smallest number of hedges you must cut through?" Moving costs nothing, and entering a
hedge costs 1. There is a specialised algorithm for costs of 0 and 1 that uses a double-ended
queue, but taking from the front of a list with `shift` is O(n) in Sleigh, so it gains nothing.
`dijkstra` handles zero costs as it stands. In this garden one cut is enough:

```sleigh
{{#include ../examples/ch10/variations.slg:zeroone}}
```

### The worst edge instead of the sum

Sometimes a route is judged by its single worst edge: the highest pass you must climb, the
narrowest gap you must squeeze through. Dijkstra's argument still holds if "cost of a route"
means the maximum edge on it, since extending a route never makes that smaller. The builtin
always adds, so this is a case for writing it by hand. One line changes: `d + w` becomes
`max(worst, height)`.

```sleigh
{{#include ../examples/ch10/variations.slg:minimax}}
```

The route with the lowest ceiling goes by the tarn and never climbs above 500. The route with the
smallest total goes over the 900 col. The mirror-image problem, the route whose narrowest point
is as wide as possible, is one of the exercises.

### Negative costs

Not allowed. The proof that a settled node is final assumed that going further never makes a
route cheaper. With a negative edge the search settles a node too early and returns a wrong
answer without complaint:

```sleigh
{{#include ../examples/ch10/variations.slg:negative}}
```

If a puzzle has rewards as well as costs, Dijkstra is the wrong tool. Such puzzles usually have
some other structure, such as moving only forwards in time, and yield to the methods in the
chapter "Dynamic programming".

## Performance

Every `push`, every `pop` and every call of your block is interpreted. On the laptop this was
written on, the builtin gets through roughly 50,000 grid states a second: a 100 by 100 grid in a
fifth of a second, 300 by 300 in two seconds. Richer states and busier blocks are slower.

So count the states before you run anything. The number is the product of everything in the
state: 140 by 140 squares, times 4 directions, times 3 run lengths, is 235,000 states and several
seconds. Add a second tool and it doubles. If the product reaches the millions, redesign the
state before you optimise the code. Common savings:

- Leave out what does not affect future moves. If turning is free, direction does not belong in
  the state.
- Compress corridors. If most squares are passageways with no choices, search over the junctions
  only, with the corridor lengths as edge costs.
- Stop at the goal with `to(goal)` instead of building the whole map.

To see what a search actually did, count. A block may hold several statements, so a global
counter goes straight into it:

```sleigh
{{#include ../examples/ch10/float.slg:count}}
```

Eighty of the 96 states were expanded before the doorstep was settled. In the hand-written
version you can count heap traffic as well:

```sleigh
{{#include ../examples/ch10/perf.slg}}
```

On this 60 by 60 field with uneven costs there were 4,780 pushes for 3,600 nodes, so about a
quarter of all pops were stale. That ratio is normal. If yours is much worse, look for a block
that returns the same neighbour several times.

## Pitfalls

- **Using `bfs` when costs differ.** It returns an answer, and the answer is wrong. If any two
  moves cost different amounts, use `dijkstra`.
- **Returning bare nodes from the block.** `dijkstra` wants `(next, cost)` pairs. A list of plain
  positions stops with `for pattern did not match`.
- **Testing for the goal when it is first seen.** In hand-written code, test when the node is
  popped. On first sight its cost may not be final.
- **Forgetting the stale check.** Still correct, much slower.
- **State too small.** If the legal moves depend on something that is not in the node, the search
  silently merges situations that differ, and the answer is too low or simply wrong. Symptom: the
  example passes with the direction ignored but the real input does not.
- **State too large.** A step counter or a clock that only grows makes every state unique. Reduce
  it modulo the period, or leave it out and let the cost carry it.
- **Charging for the wrong square.** Decide whether a move pays for the square entered or the
  square left, and reverse it correctly in a backward search.
- **An estimate that overestimates.** `astar` returns a plausible wrong answer. When in doubt,
  compare with `dijkstra` on the example.
- **Negative costs.** Not supported, not detected.

## Exercises

1. On the common, also allow diagonal steps, at one and a half times the cost of the square
   entered. A diagonal step may pass between two hedges. What is the fewest minutes now? Costs in
   Sleigh are exact fractions, so `3 / 2` needs no special care.
2. On the common, you tire of walking straight: you may take at most three steps in a row in one
   direction, then you must turn left or right. You may never reverse. What is the fewest minutes
   now?
3. In the milk float puzzle, how many street squares lie on at least one cheapest route? You will
   need the reverse of each kind of edge, and a way to start the backward search from all four
   goal states at once.
4. A lake is crossed by hopping between marker posts. Each hop has an ice thickness in
   centimetres, and a crossing is only as safe as its thinnest hop. Write
   `thickest(start, goal) { edges }` to find the largest thickness you can guarantee. Try it on:
   shore to buoy 12, shore to reeds 30, buoy to island 25, reeds to jetty 18, reeds to island 9,
   jetty to island 20, each one-way.

Answers are in the appendix "Answers to the exercises".
