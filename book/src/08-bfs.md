# Breadth-first search and flood fill

"What is the fewest steps from here to there?" "Can you get there at all?" "How many separate areas are there?" When every step costs the same, all three are the same algorithm: start somewhere, and spread outward one step at a time, never visiting anything twice.

You need two things to run it: a starting point, and a function that says where you can go from any given place. In Sleigh that function is a block, and the search is one line. Most of this chapter is about what to put in the block.

## Why spreading outward finds the shortest way

Breadth-first search works in rounds. Round 0 is the start. Round 1 is everything one step from the start. Round 2 is everything one step from round 1 that has not been seen already, and so on.

The claim is that the round in which a node first turns up is its distance from the start. A node first seen in round 3 cannot be two steps away, because then it would be a neighbour of something in round 1 and would have turned up in round 2. And it is no more than three steps away, because you have just reached it in three. The same argument holds for every round, so every first sighting is a shortest distance.

Two conditions are buried in that. Every step must cost the same: if some steps cost more than others, the first sighting is no longer the cheapest, and you need the methods in Dijkstra and A\*. And you must never process a node twice, which is what keeps the cost down to one visit per node and one look along each link.

## By hand

Here is a small network to search. Each line of the input is a tunnel between two huts, usable both ways:

```text
gate-forge
gate-stable
forge-mill
stable-mill
stable-pond
mill-loft
loft-tower
cellar-vault
```

The search wants to ask "what is next to this hut?", so turn the list of links into a map from each hut to its neighbours. A tunnel runs both ways and must be recorded under both ends:

```sleigh
{{#include ../examples/ch08/byhand.slg:edges}}
```

This is an *adjacency map*, and forgetting the second assignment is the usual mistake: the search then quietly treats every tunnel as one-way.

Now the search itself. `dist` holds every hut seen so far with its distance, and doubles as the record of what has been visited. `frontier` is the current round.

```sleigh
{{#include ../examples/ch08/byhand.slg:byhand}}
```

That is the whole algorithm. The `if m !in dist` line carries all the weight: it stops the search going round in circles, and it guarantees that the distance written is the first, and so the shortest. The cellar is missing from the result because no tunnel leads to it from the gate.

Textbooks write breadth-first search with a queue. Building a fresh list for each round does the same job, makes the rounds visible, and avoids `shift`, which takes time proportional to the length of the list.

## The builtins

You will rarely type that out, because the prelude has it. `bfs(start) { ... }` takes the start and a block giving the neighbours of `it`, and returns the same distance map:

```sleigh
{{#include ../examples/ch08/byhand.slg:same}}
```

The other forms are variations on it:

```sleigh
{{#include ../examples/ch08/byhand.slg:forms}}
```

- `bfs(start) to(goal) { }` gives the number of steps to the goal and stops searching as soon as it gets there.
- The goal can be a predicate, a block that is true for any node you would be content to reach. Use it when you know what the goal looks like but not which node it is.
- `path(start) to(goal) { }` gives the nodes along one shortest route, both ends included, so it is one longer than the step count. When several routes tie you get one of them.
- `floodfill(start) { }` is the set of everything reachable, for when the distances do not matter.
- `bfsFrom(starts) { }` starts from several nodes at once, all at distance 0. Each node's distance is then its distance from the *nearest* start.
- `components(nodes) { }` sorts the nodes into groups that are connected to each other, as a list of sets.

A search that does not reach its goal gives `()`, the unit value. It is not an error, and a puzzle that asks "is it possible?" depends on that. Test for it with `== ()`.

The full distance map answers more than one question. Turn it inside out with `counts` to see how many nodes sit at each distance, take its `max` for the node furthest away, or filter it:

```sleigh
{{#include ../examples/ch08/byhand.slg:levels}}
```

The prelude's version is in `src/prelude.slg` under the name `_bfs`, and it is the hand-written loop above plus a map of where each node was reached from, which is how `path` walks back from the goal.

### Explicit and implicit graphs

The huts are an *explicit* graph: the links are data, the block is `{ adj[it] }`. If a link can lead to a node that has no entry of its own, as with one-way links, `adj[it]` fails on it, so read with a default:

```sleigh
{{#include ../examples/ch08/byhand.slg:oneway}}
```

Most puzzle graphs are *implicit*. Nobody lists the links: a rule produces them on demand. A grid is the familiar case, where the neighbours of a cell are the open cells beside it, and the block computes them. Nothing about the search changes, and the graph never has to be built. It need not even be finite, so long as the search can stop.

## Puzzle: the lever in the cellar

> A cellar is drawn as a map: `#` is wall, `S` is where you start, `E` is the way out, and you move one cell at a time north, east, south or west.
>
> **Part 1.** `G` is an open gateway and `L` is just floor. What is the fewest steps from `S` to `E`?
>
> **Part 2.** The gate at `G` is in fact shut, and stays shut until you have stood on the lever at `L`. Now what is the fewest?

```text
###########
#S..#....E#
#.#.#G#####
#.#...#...#
#.###.#.#.#
#L..#...#.#
###########
```

The answers are 12 and 20.

For part 1 the nodes are positions and the neighbours are the cells beside you that are not wall, the `open` function from Grids and vectors:

```sleigh
{{#include ../examples/ch08/maze.slg:open}}
```

```sleigh
{{#include ../examples/ch08/maze.slg:part1}}
```

To see the route, ask for `path` and draw it over the grid:

```sleigh
{{#include ../examples/ch08/maze.slg:route}}
```

### The node is a state

Part 2 breaks the assumption that position is all that matters. Standing next to the gate, whether you may step through depends on something you did earlier. A search over positions cannot express that: it would visit the lever, mark the cells on the way as seen, and be unable to walk back over them.

The fix is the most useful idea in this chapter. **A node is not a place. It is everything that decides what can happen next.** Here that is the position and whether the lever has been pulled, so make the node the pair of them:

```sleigh
{{#include ../examples/ch08/maze.slg:part2}}
```

`moves` takes a state and returns the states one step away. The gate is passable only when `pulled` is true, and stepping onto the lever turns `pulled` on for good. The search now explores two copies of the cellar, one for each value of the flag, joined at the lever. Walking back over old ground after pulling the lever is no longer a revisit, because `((2, 1), true)` and `((2, 1), false)` are different nodes.

The goal has to change too. You do not know the full state you will finish in, only that its position is the exit, which is exactly what a predicate goal is for. The block `{ p, pulled => p == exit }` takes the state apart and looks at the position.

Nothing else was needed. The search never knew it was working on a grid in part 1, and it does not know it is working on pairs now. If the lever is removed, the same code reports that there is no way out:

```sleigh
{{#include ../examples/ch08/maze.slg:nolever}}
```

Learn to ask "what is the state?" of every puzzle that mentions fewest steps. Position and heading, when turning costs a move. Position and the set of keys picked up. Position and time modulo some period, when the obstacles move in a cycle. The question is always what you would need to be told in order to carry on from here without knowing how you got here.

## Puzzle: measuring the cordial

Sometimes there is no map at all and the state is the whole of the puzzle.

> You have a barrel of cordial, a drain, and some jugs with no markings, whose capacities are listed. In one action you may fill a jug to the brim from the barrel, empty a jug down the drain, or pour one jug into another until the first is empty or the second is full. Starting with every jug empty, what is the fewest actions after which some jug holds exactly the wanted amount?

```text
jugs: 7 4
want: 5
```

The answer is 8.

The state is the amount in each jug, a list such as `[3, 4]`. Parsing is two calls to `ints`:

```sleigh
{{#include ../examples/ch08/jugs.slg:parse}}
```

The block must produce every state one action away. Lists are values, so "the same but with jug `i` changed" is a changed copy, which is what `put(xs, i, v)` returns:

```sleigh
{{#include ../examples/ch08/jugs.slg:moves}}
```

Notice that `moves` makes no attempt to be clever. From the empty state, four of its six results are the empty state again. That is harmless: the search discards anything it has already seen, so the block can list every action without checking whether it achieves anything. Correct and wasteful beats subtle here.

The search is then one line, with a predicate goal because any jug will do:

```sleigh
{{#include ../examples/ch08/jugs.slg:solve}}
```

The second test shows `()` earning its keep, and the third shows that the code never assumed two jugs. `path` gives the recipe:

```sleigh
{{#include ../examples/ch08/jugs.slg:recipe}}
```

How big can such a search get? A state is one amount per jug, so there are at most (7 + 1) × (4 + 1) = 40 of them, and only 22 can actually arise:

```sleigh
{{#include ../examples/ch08/jugs.slg:size}}
```

Make that estimate before you run anything. Sleigh gets through roughly a hundred thousand states a second when the block is simple. Three jugs of a few hundred each would be tens of millions of states, which is too many, and a sign that the puzzle wants arithmetic, not search.

## Puzzle: the frozen ponds

> A map of a park shows water as `~`. Water cells that touch along an edge belong to the same pond; touching only at a corner does not count.
>
> **Part 1.** How many ponds are there?
>
> **Part 2.** How long is the shoreline of the pond with the most cells? Each side of a water cell that does not face another water cell is one unit of shore, the edge of the map included.

```text
..~~....H.
.~~~..~...
..~...~~..
H.....~...
...~~.....
J..~~~..~.
```

The answers are 4 and 12. (`H` and `J` are for later.)

A flood fill from one water cell, stepping only onto water, gives one whole pond:

```sleigh
{{#include ../examples/ch08/ponds.slg:fill}}
```

To count the ponds, fill from a water cell, set that pond aside, then fill again from a water cell that has not been reached yet, until none are left. `components` does exactly that: give it all the nodes and the neighbour block, and it returns the groups.

```sleigh
{{#include ../examples/ch08/ponds.slg:ponds}}
```

Written out it is short enough to adapt, for when you want to stop early or number the regions as you go:

```sleigh
{{#include ../examples/ch08/ponds.slg:byhand}}
```

A region is a set of positions, so its area is `len`. Its perimeter comes from the neighbours: each cell has four sides, and a side is shore when the cell across it is not in the region.

```sleigh
{{#include ../examples/ch08/ponds.slg:shore}}
```

`neighbors4` is used here without `within`, on purpose, so that sides facing off the map count.

### Many sources, and searching backwards

The park has two huts, `H`. Walkers keep to dry land. How far is each cell from its nearest hut?

Running one search per hut and taking minimums would work and would be slow. Start the search from all the huts at once instead. Round 0 is every hut, and the first sighting of a cell is from whichever hut is nearest:

```sleigh
{{#include ../examples/ch08/ponds.slg:huts}}
```

Anything that spreads from several places at once, be it heat, water or rumour, is a multi-source search.

The mirror image is many starts and one goal: "how far is each hut from the jetty `J`?" Do not search from each hut. Search once from the jetty and read the answers out of the distance map:

```sleigh
{{#include ../examples/ch08/ponds.slg:jetty}}
```

The same search on the cellar gives the distance to the exit from every cell at once:

```sleigh
{{#include ../examples/ch08/maze.slg:reverse}}
```

This works because the links run both ways. If they do not, the backward search must follow each link in reverse, which means writing a block that answers "from where can you arrive here?".

## Pitfalls

**A trailing block in the head of an `if`.** In `if bfs(a) to(b) { ... } == () {`, the first `{` is read as the body of the `if`. This applies to `while`, `for` and `match` as well. Bind the result to a name first:

```sleigh
{{#include ../examples/ch08/pitfalls.slg:head}}
```

Or pass the block inside the brackets as an ordinary last argument:

```sleigh
{{#include ../examples/ch08/pitfalls.slg:headarg}}
```

**Not found is `()`, not an error and not -1.** Adding 1 to it, or indexing it, is where the error will appear. In the distance map an unreachable node is simply absent, so `dist[node]` fails and `node in dist` is the test.

```sleigh
{{#include ../examples/ch08/pitfalls.slg:unit}}
```

**Visited is handled for you.** You do not keep a `seen` set, and your block may return nodes already visited, including the one it was given.

**Any value can be a node.** Tuples, lists, strings, sets, maps, your own types and any nesting of them all work, because every Sleigh value can be compared and used as a key. There is nothing to hash and nothing to freeze. Here a node is the set of lamps that are lit:

```sleigh
{{#include ../examples/ch08/pitfalls.slg:values}}
```

The one requirement is that equal situations produce equal values. Keep the keys you hold as a set, not as a list in order of collection, or the same situation reached by two routes counts as two states.

**State explosion.** Everything you add to the state multiplies the number of nodes:

```sleigh
{{#include ../examples/ch08/pitfalls.slg:explode}}
```

A flag doubles the space, a set of ten keys multiplies it by 1024, and a step counter makes it endless. Put in the state only what changes the future, and leave out anything you can work out from the rest.

**"Exactly n steps" is not a distance.** If the puzzle allows walking back and forth, where you can be after exactly n steps is not the set of nodes at distance n. Step a whole set forward instead, with no visited check:

```sleigh
{{#include ../examples/ch08/pitfalls.slg:exact}}
```

**Unequal costs.** If one kind of move costs more than another, `bfs` gives the fewest moves, not the cheapest. That is Dijkstra and A\*.

**When to write it yourself.** The builtins cover distances, paths, fills and regions. Write the loop when you need something they do not keep: a depth limit on a graph with no end, the number of shortest routes and not just their length, or some work done between one round and the next. The dozen lines at the top of this chapter are the place to start, and two of the exercises do so.

## Exercises

1. A lock has three wheels numbered 0 to 9, all showing 0. One move turns one wheel one click either way, and 9 is next to 0. Some combinations are jammed and must never be shown. The first line of the input is the target and the remaining lines are the jammed combinations. Find the fewest moves. With target `372` and `100`, `900`, `010`, `090`, `001` jammed, the answer is 10.
2. A vault has keys in lower case and doors in upper case. A door opens only if you hold its key, and keys are kept once picked up. Find the fewest steps from `S` to `E`. Decide what the state is first.

   ```text
   #########
   #S.A...b#
   #.#####.#
   #a..B..E#
   #########
   ```

   The answer is 12.
3. On a map of `#` and `.`, a courtyard is a region of `.` cells that does not touch the edge of the map. Write `courtyards(text)` to return them.
4. On a field with no edges and a few rocks, how many cells can you reach in at most `n` steps? `bfs` would never stop. Write a search with a depth limit. With no rocks and `n` = 3 the answer is 25.
5. Change the hand-written search to count how many different shortest routes lead to each node. In an open 4 by 4 box there are 20 from one corner to the opposite one.

Answers are in [Chapter 8](answers/ch08.md).
