# More graphs

Three earlier chapters each took one graph algorithm and worked it through: "Breadth-first search
and flood fill", "Depth-first search and backtracking" and "Dijkstra and A*". This chapter is
about the step before the algorithm: noticing that a puzzle is a graph at all, and working out
which graph question it is asking. Then it fills in the questions those chapters left out.

## Is it a graph?

A graph is a set of things and a set of relations between pairs of them. Puzzles seldom use the
word. They say:

- the input is a list of pairs: `a-b`, `a -> b`, `a: b c d`;
- "is connected to", "is next to", "trades with", "has met", "shares a wall with";
- "depends on", "must come before", "feeds into", "is made from";
- "can reach", "leads to", "can be turned into".

Any of these means nodes and edges. Sometimes neither is written down. In a maze the nodes are
the open squares and the edges join neighbours. In a sliding puzzle the nodes are whole
arrangements and the edges are moves. When what you may do next depends on something you carry
or on the time, the node is the position together with that thing, as "Dijkstra and A*"
showed. If you can say "from this situation I can get to these situations", you have a graph.

Then ask three things about it.

**Directed or not?** "Trades with" works both ways. "Depends on" does not. If the relation has a
direction, store only that direction.

**Weighted or not?** If every step counts the same, edges are bare. If steps have lengths, costs
or times, each edge carries a number.

**What is the question?** This matters most, because the same graph supports a dozen different
questions and each has its own method.

| The puzzle asks | It is called | Use |
|---|---|---|
| Can I get from here to there? How many separate groups? | connectivity, components | `floodfill`, `components`; union-find when links arrive over time |
| Fewest steps | shortest path, unweighted | `bfs` |
| Cheapest, quickest, least total | shortest path, weighted | `dijkstra` |
| An order that respects the dependencies | topological order | `toposort`, or Kahn's algorithm for tie-breaks |
| Cheapest way to join everything up | minimum spanning tree | Kruskal with union-find |
| Distance between every pair | all-pairs shortest paths | `bfs` or `dijkstra` from each node; Floyd-Warshall if small and dense |
| How many different routes | path counting | `memo fn` on a graph with no cycles |
| Longest route | longest path | no cycles: `memo fn`; with cycles: backtracking, small inputs only |
| Largest group where everyone is linked to everyone | maximum clique | Bron-Kerbosch |
| Can they be split into two camps with no link inside a camp? | bipartite, 2-colouring | colour by `bfs` parity |
| Which few links hold it together? | bridges, minimum cut | remove and recount; max-flow |
| Shortest tour through every stop | travelling salesman | permutations to 9 or 10 stops, bitmask DP to about 16 |

Read the table from the left. The story changes every time. The question in the left column is
what you are looking for in the last paragraph of the puzzle.

## Building the graph

Almost everything in this chapter wants the same data structure: a map from each node to the set
of its neighbours. Here is a ledger of which trades deal with which:

```sleigh
{{#include ../examples/ch22/build.slg:input}}
```

```sleigh
{{#include ../examples/ch22/build.slg:undirected}}
```

Each line is added in both directions, because trading is mutual. Forgetting the second
direction is the most common mistake in graph puzzles, and it does not fail loudly: searches
just reach fewer nodes than they should.

That loop is the built-in `graph`, which takes a list of pairs:

```sleigh
{{#include ../examples/ch22/build.slg:builtin}}
```

For a directed relation use `digraph`. It adds one direction, but still gives the target a key.
Without that, a node with nothing leading out of it would be missing from the map, and `g[n]` on
it would be an error:

```sleigh
{{#include ../examples/ch22/build.slg:directed}}
```

The neighbours are sets rather than lists because several things later in the chapter intersect
them, and because a pair listed twice in the input then does no harm.

With the map built, the first questions from the table are one line each:

```sleigh
{{#include ../examples/ch22/build.slg:questions}}
```

A grid becomes the same structure with one comprehension. Every open square maps to its open
neighbours:

```sleigh
{{#include ../examples/ch22/build.slg:grid}}
```

You rarely need to do this, since a search block can compute neighbours on the fly. You need it
when you are about to transform the graph, which is the next section.

### Compressing corridors

A maze is mostly corridor: squares with exactly two neighbours, where there is nothing to decide.
The decisions happen at junctions. If a search is expensive, do it on a graph whose nodes are
only the junctions and dead ends, and whose edges are corridors labelled with their lengths.

```sleigh
{{#include ../examples/ch22/corridors.slg:input}}
```

Call a square a hub if it does not have exactly two neighbours. From each hub, walk along each
exit until the next hub, counting steps. The `extra` argument names squares that must be hubs
even though they sit in a corridor, such as a start in a corner. `open` is the map that `cells`
built above.

```sleigh
{{#include ../examples/ch22/corridors.slg:compress}}
```

The result has the weighted shape that `dijkstra` expects: a map from hub to `(hub, length)`
pairs. 133 squares have become 20 nodes.

Whether that is worth it depends on the search. A single `bfs` over 133 squares is instant, and
compressing would be wasted effort. The case that needs it is exhaustive search. Take the longest
walk from `S` to `E` that enters no square twice, the backtracking search from "Depth-first
search and backtracking". Square by square:

```sleigh
{{#include ../examples/ch22/corridors.slg:slow}}
```

And hub by hub, where the only change is that an edge adds its length instead of 1:

```sleigh
{{#include ../examples/ch22/corridors.slg:fast}}
```

Both find 88. The first makes 93,453 calls and takes 0.36 seconds here. The second makes 11,641
and takes 0.05. The saving is roughly the average corridor length, and it applies to every one of
the exponentially many routes. On an input with corridors dozens of squares long, that is the
difference between finishing and not.

The same idea pays when you will run many searches over one maze, which the lamplighter puzzle
below does in a different way.

## Union-find

`components` answers "what are the groups?" for a finished graph. Some puzzles hand you the links
one at a time and ask something after each: how many groups are there now, or which link was the
one that finally joined everything. Recomputing the components after every link repeats nearly
all the work every time.

Union-find keeps the groups up to date as links arrive. Every node has a parent, and following
parents leads to the group's representative, its root. Two nodes are in the same group exactly
when they have the same root. To join two groups, make one root the parent of the other.

```sleigh
{{#include ../examples/ch22/unionfind.slg:uf}}
```

`unionFind` returns two blocks that share the `var parent` they close over, and you take them
apart with a tuple pattern. `find` does one extra thing on its way back: it re-points every node
it passed straight at the root, so the next lookup is short. That is path compression, and it is
what makes long chains harmless. `union` reports whether it actually joined two groups, which
turns out to be the most useful thing it could return.

That is all there is to it, and it is built in. `disjoint(nodes)` makes the structure, which must
be held in a `var`. `unite(d, a, b)` joins two groups in place and returns true if they were
apart, `group(d, x)` is the representative, `groupSize(d, x)` is how many nodes share it, and
`groups(d)` lists the groups as sets. A node that `unite` has not seen before is added on the
spot, so `disjoint([])` is a fine way to start. The built-in also attaches the smaller group
under the larger, which keeps the chains short from the outset.

```sleigh
{{#include ../examples/ch22/unionfind.slg:builtin}}
```

The rest of the chapter uses the built-in.

## Puzzle: The last ferry

> A council licenses one new ferry route each week, in the order listed. Each line names the two
> islands joined and the yearly cost of running the route. Ferries run both ways. In which week
> does it first become possible to travel between any two islands?

```text
skerry-holm: 7
ness-voe: 3
holm-ness: 9
skerry-ness: 4
stack-geo: 2
voe-holm: 6
wick-stack: 5
geo-wick: 8
voe-stack: 10
skerry-wick: 12
```

The expected answer is 9.

The tells: pairs in the input, "joined", and a question about everything being connected. The
order of arrival matters, so it is union-find.

```sleigh
{{#include ../examples/ch22/unionfind.slg:parse}}
```

Start with every island its own group. Each `unite` that returns true merges two groups into one,
so the count drops by one. A route between islands that are already connected changes nothing:

```sleigh
{{#include ../examples/ch22/unionfind.slg:counting}}
```

The answer is the week in which the count reaches 1. Put another way, it is the week in which
the group just joined holds every island, which `groupSize` says directly:

```sleigh
{{#include ../examples/ch22/unionfind.slg:last}}
```

### The cheapest network: Kruskal

> The council now regrets its generosity. Which routes should it keep so that every island can
> still reach every other, at the lowest total yearly cost?

That is a minimum spanning tree, and with union-find in hand the algorithm is three lines. Sort
the routes by cost. Take each in turn, and keep it if it joins two groups that were separate.

```sleigh
{{#include ../examples/ch22/unionfind.slg:kruskal}}
```

Seven islands need six routes, and the cheapest six that connect them cost 30. The greedy choice
is safe because a route that is skipped joins two islands already connected by cheaper routes, so
it could never improve the network.

Recognise this one by "connect everything" together with "cheapest" or "shortest total". It is
not a shortest path: there is no start and no goal, and the answer is a set of edges.

### Union-find or `components`?

This function gets the same counts with the prelude, rebuilding from scratch for each prefix of
the list:

```sleigh
{{#include ../examples/ch22/unionfind.slg:compare}}
```

On ten routes nobody can tell the difference. On 20,000 nodes and 40,000 links, one pass with
`disjoint` and `unite` takes 0.07 seconds here (the hand-written version above takes 0.2), and a
single call of `components` on the finished graph takes 0.14. So for a complete graph, asked
once, either will do: `components` when you already have the adjacency map or need it for a
search anyway, `disjoint` when all you have is the list of links. When the question is asked
after every link there is no contest. Union-find answers all 40,000 in that fraction of a second,
and rebuilding each time would take an hour or two.

Union-find cannot remove a link. If links are deleted over time, process the list backwards so
that deletions become additions.

## All-pairs distances

Some puzzles need the distance between every pair of nodes: to find the most central node, the
two that are furthest apart, or as raw material for a later search.

The direct way is one search per node, which you already know how to write. The Floyd-Warshall
algorithm is the alternative, and its core is five lines. Keep a table of the best known
distance for every pair. Then, for each node `mid` in turn, ask of every pair whether going
through `mid` is shorter than what the table holds.

```sleigh
{{#include ../examples/ch22/allpairs.slg:input}}
```

```sleigh
{{#include ../examples/ch22/allpairs.slg:floyd}}
```

It works because after the outer loop has handled some set of nodes, the table holds the best
distances that use only those nodes as intermediate stops. Each pass allows one more.

The `mid` loop must be the outermost. Nest the loops in any other order and the result is
quietly wrong.

A search from each node gives the same table:

```sleigh
{{#include ../examples/ch22/allpairs.slg:each}}
```

Which to use? Floyd-Warshall does n cubed steps whatever the graph looks like: 0.06 seconds for
30 nodes here, 0.45 for 60, 2.1 for 100, and so about 17 for 200. A search from each node costs n
times one search, and one search is proportional to the number of edges. On a grid, where each
node has four neighbours, searching from every node is far cheaper. So use Floyd-Warshall for a
small graph given as a table of distances, where nearly everything is joined to everything, and
repeated `bfs` or `dijkstra` otherwise.

With the table built, questions about pairs are lookups:

```sleigh
{{#include ../examples/ch22/allpairs.slg:use}}
```

## Puzzle: The lamplighter's round

> A lamplighter enters a walled garden at the gate `G`, must light every lamp (`*`), and must
> leave by the gate again. Moving one square up, down, left or right takes one step, and hedges
> (`#`) block the way. What is the fewest steps for the whole round?

```text
###########
#G..#....*#
#.#.#.###.#
#.#*..#*..#
#.###.#.#.#
#..*#...#*#
###########
```

The expected answer is 44.

"Visit every one of these" is the tell for a tour. There are two graphs here, and seeing that is
the whole trick. The garden is a graph of dozens of squares, in which shortest paths are easy.
The tour is a question about a graph of six nodes, the gate and five lamps, in which every pair
is joined by an edge whose length is the walking distance. The squares in between do not matter
once those distances are known.

So first shrink the big graph to its interesting nodes with one `bfs` from each:

```sleigh
{{#include ../examples/ch22/tour.slg:table}}
```

`d[a][b]` is the distance from stop `a` to stop `b`, with the gate as stop 0. The garden is not
needed again.

### By permutations

With five lamps there are 120 orders in which to light them. Try them all:

```sleigh
{{#include ../examples/ch22/tour.slg:perms}}
```

The number of orders is the factorial of the number of lamps. Measured here: 8 lamps take a
quarter of a second, 9 take 2.2 seconds, 10 would take about 25 seconds and 11 about five
minutes. The chapter "Combinatorics and brute force" has more on where that wall stands.

### By bitmask

Many of those orders share work. Having lit lamps 1, 2 and 3 and standing at 3, the best way to
finish does not depend on whether you lit 1 before 2. All that matters is the *set* of lamps
lit and where you stand. That is a state, and there are only 2 to the n sets times n positions
of them.

A set of small numbers fits in one int: bit `i` is 1 when `i` is in the set. `1 << i` is the set
holding just `i`, `|` adds, and `&` tests. Both bind more loosely than `==`, so bracket them.

```sleigh
{{#include ../examples/ch22/tour.slg:bits}}
```

`best[(seen, at)]` is the fewest steps to have visited exactly the stops in `seen`, ending at
`at`. Start with only the gate visited. Every extension adds a bit, so `seen` only ever grows,
and running through the sets in increasing numeric order handles each one after everything that
leads to it.

```sleigh
{{#include ../examples/ch22/tour.slg:dp}}
```

The last line closes the round by walking home from wherever the final lamp was.

Measured with the gate counted as a stop: 12 stops take 0.2 seconds, 14 take 1.1, 15 take 2.5 and
16 take 5.6. Each extra stop slightly more than doubles it, so 20 would be about two and a half
minutes. Permutations are simpler and fine up to 9 or 10 stops. Beyond that it must be the
bitmask, and beyond 20 or so the puzzle has some other structure you are meant to find.

An int rather than a Sleigh set for `seen` is not just habit. Ints are cheap to build, hash and
compare, and looping over `1..full` visits every set in a workable order for free. The chapter
"Dynamic programming" develops the idea of a table indexed by state.

## Counting routes without cycles

A workshop's conveyor belts only run forwards:

```sleigh
{{#include ../examples/ch22/routes.slg:graph}}
```

"Depth-first search and backtracking" counted routes with a `memo fn`: the routes from a node
are the sum of the routes from its successors.

```sleigh
{{#include ../examples/ch22/routes.slg:memo}}
```

The same sum can be pushed forwards instead of pulled backwards. Put the nodes in topological
order, give the start a count of 1, and let each node hand its count to its successors. By the
time a node's turn comes, everything that feeds it has already done so.

```sleigh
{{#include ../examples/ch22/routes.slg:order}}
```

`toposort` lists dependencies first. Asked for each node's successors it puts the end of the line
first, so reverse it.

The two are equivalent. The `memo` version is shorter. The ordered version is a loop with a map,
which is easier to extend when each node needs more than a number, and it makes plain why a cycle
breaks everything: there would be no order to process the nodes in. `toposort` stops with an
error on a cycle, which is the warning you want.

Routes that must pass through given waypoints, in order, are a product of legs. If the waypoints
cannot occur in that order, some leg has zero routes and so does the whole:

```sleigh
{{#include ../examples/ch22/routes.slg:via}}
```

When the puzzle does not fix the order of two waypoints, add the counts for both orders. In a
graph without cycles at most one of them is non-zero.

The longest route has the same shape with `max` for `sum`, and only on a graph with no cycles:

```sleigh
{{#include ../examples/ch22/routes.slg:longest}}
```

## Cliques

Eight bell-ringers, and a record of which pairs have rung together:

```sleigh
{{#include ../examples/ch22/cliques.slg:graph}}
```

A clique is a set of nodes in which every pair is linked. The smallest interesting one is a
triangle, and neighbour sets find triangles directly: `a`, `b` and `c` form one when `b` is a
neighbour of `a` and `c` is a neighbour of both. The `&` of two sets is their intersection. The
`a < b` and `b < c` conditions report each triangle once instead of six times.

```sleigh
{{#include ../examples/ch22/cliques.slg:triangles}}
```

The largest clique needs a search, and the standard one is the Bron-Kerbosch algorithm. It grows
a clique one member at a time while tracking two sets. `maybe` holds the nodes linked to every
member so far, which could still be added. `ruledOut` holds nodes also linked to every member,
but already fully explored in an earlier branch. Adding `v` shrinks both to the neighbours of
`v`. When `maybe` is empty the clique cannot grow, and it is a new maximal clique only if
`ruledOut` is empty too. Otherwise it is part of a bigger one that was found earlier.

```sleigh
{{#include ../examples/ch22/cliques.slg:bk}}
```

Twenty-eight calls for this graph. The worst case is exponential, and a dense graph of a hundred
nodes can be hopeless. Puzzle graphs are usually sparse, and then it is quick: a made-up graph of
500 nodes with 14 neighbours each took 5,000 calls and 0.04 seconds here. Count the calls on your
input before worrying.

## Puzzle: Two sittings

> Some pairs of guests at a feast have quarrelled, as listed. The hall will serve two sittings,
> and no two guests who have quarrelled may share one. Every guest is linked to every other
> through some chain of quarrels. If the guests can be seated, what is the size of the first
> sitting multiplied by the size of the second? If they cannot, say so.

```text
holly-ivy
ivy-yew
yew-fir
fir-holly
fir-larch
larch-rowan
rowan-elder
```

The expected answer is 12.

"Split into two groups with no link inside either" asks whether the graph is bipartite. There is
no need to search over ways of splitting. Put one guest in the first sitting. Everyone who
quarrelled with them is forced into the second, everyone who quarrelled with those is forced
back into the first, and so on outward. The seating is determined, and all that is left is to
check it.

"Outward, alternating" is breadth-first distance: a guest's sitting is whether their distance
from the first guest is even or odd. `bfs` gives the distances.

```sleigh
{{#include ../examples/ch22/bipartite.slg:graph}}
```

```sleigh
{{#include ../examples/ch22/bipartite.slg:colour}}
```

The outer loop in `camps` starts a fresh search for each group not yet coloured, so it also works
when the graph is in several pieces. The puzzle promised one piece for a different reason: with
several, each piece can be flipped independently and the product would not be unique.

The check fails exactly when some link joins two guests at the same parity. Follow each of them
back to the start and you have a closed loop with an odd number of quarrels, and a loop of odd
length cannot be alternated. One more quarrel is enough to make a triangle out of ivy, yew and
fir:

```sleigh
{{#include ../examples/ch22/bipartite.slg:odd}}
```

A graph is bipartite exactly when it has no odd cycle. Grids are always bipartite, like the
squares of a chessboard, which is why a walk on a grid that returns to its start takes an even
number of steps.

## The links that hold it together

"Which single road, if blocked, cuts the valley in two?" Such a link is called a bridge. "What is
the smallest number of roads to block so that the mill cannot reach the quay?" That is a minimum
cut.

```sleigh
{{#include ../examples/ch22/cuts.slg:input}}
```

### Remove and recount

For small graphs, do what the question says. Take each link out in turn and count the groups:

```sleigh
{{#include ../examples/ch22/cuts.slg:bridges}}
```

The valley has no bridge until a pier is added on a single road. Pairs of links that cut it are
the same idea with `pairs`:

```sleigh
{{#include ../examples/ch22/cuts.slg:pairs}}
```

Be clear about the cost. One link at a time means one `components` call per link. Pairs means one
per pair of links, and triples one per triple. For a graph of a thousand links that is a thousand
calls, then half a million, then 166 million. Singles are fine, pairs are a long wait and triples
are out of reach.

### Minimum cut by counting routes

The general tool comes from a fact that sounds like a coincidence: the smallest number of links
you must cut to separate two nodes equals the largest number of routes between them that share no
link. If three such routes exist you must cut each of them, and it can be shown that three
well-chosen cuts are then enough.

So count link-disjoint routes. Find any route from source to sink with `path` and mark its links
as used in that direction. Repeat until no route is left. The one subtlety is that a later route
may need to undo part of an earlier one. The bookkeeping for that is to give each link room for
one route in each direction, and to hand a unit of room *back* to the opposite direction
whenever a route crosses.

```sleigh
{{#include ../examples/ch22/cuts.slg:flow}}
```

When no route remains, flood from the source through links that still have room. The links with
one end inside that flood and one outside are a smallest cut. Two roads isolate the mill, and
three are needed between the barn and the kirk.

This is the Ford-Fulkerson method with every capacity equal to 1, the simplest case of maximum
flow. Each round is one breadth-first search and there is one round per route found, so when the
answer is "three roads" it costs four searches and a flood fill, however large the graph.

If the puzzle does not name the two nodes and asks only for the fewest links whose removal
splits the graph at all, fix any node as the source and try every other node as the sink. The
smallest result is the answer.

## Pitfalls

- **Adding an undirected link in one direction only.** Nothing fails. Groups come out too small
  and distances too long.
- **A node with no outgoing links missing from the map.** Give every node mentioned a key, even
  if its set is empty.
- **Holding a `disjoint` in a plain name.** `unite` changes it in place, so it must be a `var`, and
  it must be passed by that name.
- **A trailing block in the head of a `for` or `if`.** `for x in sortBy(xs) { ... } {` does not
  parse, because the first `{` is taken as the body. Bind the sorted list to a name first.
- **Floyd-Warshall with the loops in the wrong order.** The intermediate node is the outer loop.
- **`&` and `|` without brackets.** `seen & bit == 0` means `seen & (bit == 0)`. Write
  `(seen & bit) == 0`.
- **Using a Sleigh set where a bitmask would do.** In a table with tens of thousands of entries,
  keys built from sets cost far more to hash and compare than ints.
- **Asking for the longest route in a graph with cycles and hoping for `memo`.** There is no
  shortcut. Compress the graph and backtrack, and check that the compressed graph is small.
- **Reaching for a spanning tree when the question is a shortest path, or the reverse.** A
  spanning tree minimises the total of the edges kept. It does not give shortest routes between
  particular nodes.
- **Brute force over sets of links.** Count the combinations before you start.

## Exercises

1. In "The last ferry", two routes are already running and cost the council nothing: voe to
   stack and holm to skerry. What is the cheapest total for the extra routes needed to connect
   every island?
2. Still with the ferries in their weekly order: after each week, how many islands are in the
   largest connected group?
3. A map says who owes money to whom:
   `["ash": ["birch"], "birch": ["cedar", "elm"], "cedar": ["ash"], "elm": ["fir"], "fir": [], "gorse": ["fir"]]`.
   Debts can be passed along a chain. For how many ordered pairs of different people does a chain
   lead from the first to the second?
4. The lamplighter no longer has to return to the gate and may finish at any lamp. What is the
   fewest steps now? Change as little of `roundByMask` as you can.
5. Write `cliqueWith(g, who)`: the largest group of ringers that includes a given person and in
   which every pair has rung together.
6. Each job in a workshop takes some days and cannot start until the jobs it needs are finished.
   Any number of jobs can run at once. With frame (4 days), runners (3, needs frame), seat (2,
   needs frame), paint (5, needs runners and seat), bells (1, needs seat) and polish (2, needs
   paint and bells), on which day is everything finished?

Answers are in the appendix "Answers to the exercises".
