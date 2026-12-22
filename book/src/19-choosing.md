# Choosing the technique

From puzzle to program ended with a question said plainly: a count, a minimum, a state after some time. This chapter is about the next decision. Given that question, which of the tools in this book answers it, and in which of its forms?

Most of the chapter is rules of thumb with their reasons. The reasons matter more. Rules of thumb collide, and when they do you need to know what each was protecting you from.

## Signals

Puzzle text gives its method away, if you know the phrases. This table is the one to keep open.

| The puzzle says | Think of | Chapter |
|---|---|---|
| fewest steps, moves, presses; every move costs the same | `bfs` | Breadth-first search and flood fill |
| cheapest, quickest; moves have different costs | `dijkstra`, `astar` | Dijkstra and A* |
| which cells can be reached, how many regions, enclosed areas | `floodfill`, `components` | Breadth-first search and flood fill |
| must come before, depends on, in a valid order | `toposort` | Depth-first search and backtracking |
| longest route without revisiting; place things so that no rule is broken | backtracking | Depth-first search and backtracking |
| how many ways, how many arrangements, how many routes | recursion with `memo fn`, or DP | Recursion and memoisation, Dynamic programming |
| the best total from a sequence of choices | DP | Dynamic programming |
| nested brackets, a tree, things inside things | plain recursion | Recursion and memoisation |
| after a billion rounds, after 10¹² steps | `nth` on `iterate`, `cycle`, or a formula | Simulation and cycles |
| until nothing changes, until it settles | iterate to a fixed point | Simulation and cycles |
| each one becomes several, and they never interact | a map from kind to count | Simulation and cycles |
| things happen at scattered times | a heap of events | Simulation and cycles |
| in any order, with about 8 to 10 things | `permutations` | Combinatorics and brute force |
| which subset, with about 20 things | every subset; a set in the state | Combinatorics and brute force, Dynamic programming |
| which subset, with about 40 things | meet in the middle | Combinatorics and brute force |
| ranges with enormous bounds, overlaps, covered or not | intervals, merging, a sweep | Intervals and sweeps |
| the smallest value that is enough | `bisect` on a yes/no question | Intervals and sweeps |
| every 7th and every 13th, line up, at the same time, remainders | `lcm`, `crt`, modular arithmetic | Number theory |
| the answer modulo some large prime | `pow ... mod`, `inverse ... mod` | Number theory |
| two unknowns and two conditions; exact meeting points | equations with fractions | Linear algebra with exact fractions |
| area or cells inside an outline given by its corners | area formulas for lattice polygons | Linear algebra with exact fractions |

Two warnings. A signal is a first guess, not a proof; "fewest presses" with fifty buttons and a target of 10⁹ is not a search. And the sizes outrank the phrases. "How many ways" with six things means list them and count. The budget table in the previous chapter decides between brute force and cleverness before any of these rows applies.

## When to recurse

Use recursion when the problem is *made of smaller copies of itself*.

- The data is nested: an expression contains expressions, a crate contains crates. The function follows the data.
- The answer is built from choices: the first slab, then the rest of the path; this toy in or out, then the rest of the toys. Each choice leaves a smaller problem of the same kind.
- The problem halves: sort each half and merge; the power is the square of half the power.

Do not use it merely to walk along a list. `fold`, `scan`, a comprehension or a `for` loop says the same thing with no depth to worry about. Sleigh allows a few hundred thousand nested calls and then stops with an error, so recursion one item at a time down a very long input is a loop written the hard way.

A good check: can you state what the function returns in one sentence, with no mention of how? "The number of ways to pave a path of length n." If you can, the recursive case is usually one line of thought: assume the function already works on anything smaller.

## Puzzle: the log piles

One puzzle, solved four ways, to see exactly what each form buys.

> Logs are stacked in piles along a wall. No pile may be taller than the pile on its left. In how many ways can 60 logs be stacked?

Four logs can be stacked five ways: 4, 3+1, 2+2, 2+1+1, 1+1+1+1.

**The state.** Build from the left. What limits the next pile is how many logs are left and how tall the previous pile was. So ask a slightly more general question: in how many ways can n logs be stacked if no pile may be taller than `cap`? Every arrangement either has no pile of height exactly `cap`, or it has one, at the left. Take the pile away in the second case and the rest is the same question with fewer logs.

### One: plain recursion

```sleigh
{{#include ../examples/ch19/piles.slg:naive}}
```

It is the definition, and it is right. It is also slow: 40 logs took 0.26 seconds, 50 took 1.5, and 60 took 7.8. Ten more logs cost about five times as long, so 100 logs would take over an hour.

The reason is in the shape of the calls. Here is every call made for four logs:

```text
piles(4, 4)
  piles(0, 4)
  piles(4, 3)
    piles(1, 3)
      piles(1, 1)            <- first time
        piles(0, 1)
        piles(1, 0)
    piles(4, 2)
      piles(2, 2)
        piles(0, 2)
        piles(2, 1)          <- first time
          piles(1, 1)        <- again
            piles(0, 1)
            piles(1, 0)
          piles(2, 0)
      piles(4, 1)
        piles(3, 1)
          piles(2, 1)        <- again, with everything below it
            piles(1, 1)      <- and again
              piles(0, 1)
              piles(1, 0)
            piles(2, 0)
          piles(3, 0)
        piles(4, 0)
```

The same question is asked several times, and each time the whole subtree beneath it is worked out afresh. These are *overlapping subproblems*, and they are what separates a recursion that needs a cache from one that does not.

You can measure the overlap. Count the calls, and count the distinct argument tuples among them.

```sleigh
{{#include ../examples/ch19/piles.slg:tree}}
```

```sleigh
{{#include ../examples/ch19/piles.slg:overlap}}
```

For 20 logs: 5591 calls, 187 distinct questions. The first number grows exponentially with n. The second cannot exceed (n + 1)², because that is how many pairs (n, cap) exist. Whenever calls far outnumber distinct arguments, a cache will turn the first number into the second. When they are about equal, as in a walk over a tree where no node is visited twice, a cache does nothing but use memory.

You rarely need to run this experiment. Count the possible argument values in your head: two numbers up to 60 is a few thousand states. If that is small and the plain recursion is slow, the subproblems overlap.

### Two: `memo fn`

```sleigh
{{#include ../examples/ch19/piles.slg:memo}}
```

One word per line. Sixty logs took 2 milliseconds. Three hundred took 49, and a thousand took 0.6 seconds, which is half a million states.

### Three: your own map

The cache is not magic. Here it is written out, as a `var` map inside the function and a recursive block that consults it.

```sleigh
{{#include ../examples/ch19/piles.slg:map}}
```

It does exactly what `memo fn` did, in more lines, and takes about twice as long: 91 milliseconds for 300 logs. For this puzzle there is no reason to prefer it. The few reasons you might are in the next section.

Note the chain of `else if`. A `return` inside a block leaves the function the block was written in, here `pilesMap` itself, so a recursive block cannot use `return` to finish early.

### Four: a table, bottom-up

Top-down, the recursion decides the order in which states are computed: whichever it reaches first. Bottom-up, you choose the order, and you choose it so that everything a state needs is already there.

Here, `piles(n, cap)` needs `piles(n, cap - 1)`, the same n with a lower cap, and `piles(n - cap, cap)`, the same cap with a smaller n. So go through the caps in increasing order, and within each cap through n in increasing order.

```sleigh
{{#include ../examples/ch19/piles.slg:table}}
```

Before the pass for a given `cap`, `ways[m]` holds the answer for caps below it. The single line `ways[m] += ways[m - cap]` is the recurrence: the old value is "no pile of this height", and `ways[m - cap]`, already updated in this pass, is "one such pile, then the rest". Because the old row is only needed at the position being overwritten, one list serves for the whole table.

Three hundred logs took 26 milliseconds and a thousand took 0.28 seconds: about twice as fast as `memo fn`, with a thousand numbers in memory where the cache held half a million.

| Version | 60 logs | 300 logs | 1000 logs |
|---|---|---|---|
| plain recursion | 7.8 s | never | never |
| `memo fn` | 2 ms | 49 ms | 0.61 s |
| own map in a block | 4 ms | 91 ms | 1.1 s |
| bottom-up list | 1.5 ms | 26 ms | 0.28 s |

So the step that matters is the first one, from exponential to polynomial. After that the forms differ by small factors, and you choose among them for other reasons. Dynamic programming is this and nothing more: recursion with a memory, where you may also choose the order.

## `memo fn` or your own map?

Reach for `memo fn` first. It is the shortest to write, it cannot be filled in the wrong order, and Appendix C measures it as no slower than a table held in a map. It is right whenever the arguments between them determine the answer.

That includes large arguments that do not change. A memo function must depend only on its arguments, so the grid, the word list or the table of distances has to be one of them, and you might fear that the cache compares the whole grid on every lookup. It does not: a collection that is the very same value as the one in the key is recognised at once, however big it is. Pass the grid along and think no more about it.

> A hillside is a grid of heights. A sledge may start anywhere and slides from cell to neighbouring cell, always to a strictly lower one. How many cells are in the longest run?

```sleigh
{{#include ../examples/ch19/run.slg:hill}}
```

The longest run from a cell is one more than the longest run from the best of its lower neighbours. As a memo function, with the grid riding along:

```sleigh
{{#include ../examples/ch19/run.slg:memo}}
```

The longest run does not start at the highest cell. It starts at an 8 and goes 8 7 6 5 4 2 1.

Here is the same recursion with the cache kept by hand: a recursive block inside a function, which can see the grid, and a `var` map keyed by position alone.

```sleigh
{{#include ../examples/ch19/run.slg:closure}}
```

And bottom-up. A run only ever goes downhill, so if cells are filled in from the lowest upwards, every cell's lower neighbours are done before it. This is an order you can see directly, and it is not the order the recursion would have used.

```sleigh
{{#include ../examples/ch19/run.slg:sorted}}
```

```sleigh
{{#include ../examples/ch19/run.slg:big}}
```

| Version | 40 × 40 | 80 × 80 | 200 × 200 |
|---|---|---|---|
| `memo fn run(g, p)` | 20 ms | 78 ms | 0.53 s |
| block with a `var` map | 21 ms | 82 ms | 0.62 s |
| sorted, bottom-up | 19 ms | 73 ms | 0.51 s |

There is nothing to choose between them for speed, so the shortest wins, and that is the memo function.

The one way to make a big argument expensive is to hand the function a *freshly built* copy on each call: `run(g + [:], p)`, or a state that the recursion itself rebuilds as it goes, such as a list of everything visited. An equal but separately built collection has to be compared item by item. A constant passed straight through never is.

Keep the table yourself when one of these holds.

**You want only the last row or two.** A cache keeps every state it has ever seen. When the table goes prefix by prefix or row by row, a loop over a list holds only the rows it still needs. The log piles kept one row of a thousand numbers where the cache held half a million entries. A comparison of two long strings needs two rows where a cache would keep the whole rectangle.

**The fill order is natural.** If you can see the order at a glance (left to right, row by row, lowest first) the loop is as easy to write as the recursion, and for a list indexed by position it is two or three times quicker per state.

**The recursion would go too deep.** A memoised function called on a large argument recurses all the way down before anything is cached. Past a few hundred thousand levels that fails. Bottom-up has no depth.

**You need the table afterwards.** To recover the best route and not just its length, you walk the finished table from the answer backwards, choosing at each step the neighbour that explains the value. With your own map the table is in your hands. With `memo fn` you can still do it, by calling the function again for each neighbour, which is cheap because everything is cached; but an explicit table is clearer.

**The key should be less than the arguments.** Sometimes the recursion needs to carry something that does not affect the answer, or two different-looking states are really the same: a list whose order does not matter, a position that only matters modulo the size of a pattern. With your own map you choose the key, so you can store under the reduced form (the sorted list, the remainder) while the block works with the full one. Often you can get the same effect by reducing the state before calling a memo function, and that is worth trying first.

One more form you will see is a top-level name holding the grid, and `memo fn run(p)` reading it. That is safe only if the name never changes after the file loads, and since passing the grid costs nothing there is no longer a reason to risk it. Exercise 6 shows what goes wrong.

In short: `memo fn`, with everything it needs as arguments, first. A loop over a list or map when you know the order and want the speed, the memory or the depth. A block with a `var` map when you want the recursion and also the table, or a key of your own choosing.

## Top-down or bottom-up?

| | Top-down (`memo fn`, or a map in a block) | Bottom-up (loop, `fold`, `scan`) |
|---|---|---|
| Writing it | the recurrence, as it stands | you must find a valid order first |
| States computed | only those actually reached | all of them, unless you take care |
| Depth | limited to a few hundred thousand calls | none |
| Memory | every state ever reached | often one or two rows |
| Speed per state | a lookup and a call | an index; two or three times faster |
| Recovering the choices | call again, or keep a second map | walk the table |

"Only those reached" can matter a great deal. If the state is (position, money left) and prices are all multiples of 50, top-down touches one fiftieth of the table that bottom-up would fill.

Write it top-down first. It is closest to the sentence you said when you defined the function, and so the most likely to be correct. Convert when one of the rows above forces you.

## Greedy, DP or search?

A greedy method makes each choice by a simple local rule and never reconsiders: take the largest, the nearest, the earliest. When it is correct it is the best possible program, a sort and a pass. When it is not, it gives plausible wrong answers.

You do not need a proof to find out. You need a brute force and a lot of small cases, and you already have the habit of writing both.

> A hall takes bookings, each from a start time to an end time. Two bookings clash if they overlap. Accept as many bookings as possible.

```sleigh
{{#include ../examples/ch19/greedy.slg:model}}
```

Two rules suggest themselves: prefer short bookings, since they block the least; or prefer bookings that finish early, since they leave the most room afterwards.

```sleigh
{{#include ../examples/ch19/greedy.slg:greedy}}
```

The truth, by trying everything:

```sleigh
{{#include ../examples/ch19/greedy.slg:brute}}
```

Now hunt. Generate every small case and look for one where a rule and the truth disagree.

```sleigh
{{#include ../examples/ch19/greedy.slg:hunt}}
```

Shortest-first is broken, and the search hands you the reason: a short booking in the middle, (2, 4), knocks out two longer ones on either side that would both have fitted. Earliest-end survives all 3375 cases. That is evidence and not proof, but it is strong evidence, because greedy rules that are wrong are nearly always wrong on something tiny. (This rule happens to be provably right: whatever the best answer does first, swapping in the booking that ends earliest cannot hurt.)

The order to try things in:

1. If a greedy rule suggests itself, write it and try to break it. If it survives, use it.
2. If it breaks, ask whether the choices leave behind a small state. If so, it is DP.
3. If the state is the whole history, it is search: backtracking over the choices, with pruning, and only feasible when the sizes are small.

Change the hall puzzle to "maximise the total hours booked" and earliest-end breaks at once. The state that rescues it is small (which bookings are still to be considered, in order of end time, and when the hall is next free), so that version is a DP.

## Which search?

| Situation | Use | Why |
|---|---|---|
| every move costs the same | `bfs` | the first time a node is reached is the shortest |
| moves cost different amounts, none negative | `dijkstra` | cheapest node first |
| as above, and you can estimate the distance left without overestimating | `astar` | the same answer, visiting less |
| you need all reachable nodes, not distances | `floodfill`, `components` | no order needed |
| you must try arrangements and undo them | depth-first backtracking | memory is one path, not a frontier |
| the graph has no cycles | DP, not search | each node's answer depends only on nodes "after" it |

The last row is worth a second look. The hillside was a graph: cells are nodes, and there is an edge from each cell to each lower neighbour. But an edge always goes downhill, so you can never come back to where you were. In a graph with no cycles, "longest path from here" is a perfectly good recursive definition, and a memoised function computes it. In a graph with cycles the same definition goes round for ever, and longest path becomes a backtracking problem that is feasible only when small. So before searching, ask: can I ever return to a state? If not (time only moves forward, the remaining items only shrink, you only move right and down) then it is DP, and usually easier.

The reverse also holds. If your recurrence can reach a state it is already in the middle of computing, it is not a DP. Shortest paths on a grid where you may walk in all four directions is the usual example, and the answer is `bfs` or `dijkstra`.

And the node of a search is a state, in the sense of the previous chapter. "Fewest steps while holding a token" is `bfs` over (position, token), not a new algorithm.

## When it is maths, not code

A limit of 10¹² or 10¹⁸ is the puzzle saying that the answer is arithmetic. Before simulating anything, check these.

- **Is there a formula?** Sums of ranges, counts of pairs, positions after n equal moves.
- **Does it wrap?** Anything on a ring, a clock or a repeating pattern is a remainder.
- **Do several periods have to coincide?** `lcm` when they all start together, `crt` when they have different offsets.
- **Is it a power?** `pow(b, e) mod(m)` takes a number of steps equal to the number of bits of e.
- **Is it linear?** If the puzzle gives conditions that are equations, solve them exactly. Sleigh's `/` gives fractions, so nothing is lost to rounding.
- **Does the simulated sequence have a pattern?** Compute the first twenty values, print them, and look at the differences between neighbours, and the differences of those.

```sleigh
{{#include ../examples/ch19/maths.slg:maths}}
```

Number theory and Linear algebra with exact fractions cover these properly. The habit to take from here is the order of suspicion: when the numbers are huge, suspect a formula first, a cycle second, and your ability to wait third.

## Complexity killers

Most programs that are too slow are slow for one of a handful of reasons, and each has a standard cure.

| The slow thing | Why it is slow | The cure |
|---|---|---|
| `x in someList` inside a loop | each test scans the list | make it a set once: `set(xs)` |
| `sum(xs[i..j])` for many i and j | each sum walks the stretch | running totals with `scan`, then subtract |
| a loop over every pair | n² | sort and walk; or a map of what you are looking for |
| looking for "the nearest", "the smallest" repeatedly | each search scans | sort once; or a heap |
| re-simulating from the start for each query | repeated work | simulate once and record; or find the cycle |
| recursion recomputing the same arguments | exponential | `memo fn` |
| a `memo fn` argument rebuilt on every call | never the same value twice, so compared in full or never matched | pass constants straight through; shrink the state |
| growing a collection that something else also holds | each update copies it | update one `var` in place (Appendix C) |
| one list item per individual in a growing population | exponential | a map from kind to count |
| trying every value up to a huge bound | the bound | `bisect`, or solve for it |
| a search state that includes the history | nothing is shared | shrink the state |

Two of them, measured. First, membership: how many of n wanted numbers are in a stock of n?

```sleigh
{{#include ../examples/ch19/killers.slg:member}}
```

With n = 20 000, the list version took 2.0 seconds and the set version 20 milliseconds. The only difference is one call to `set`.

Second, pairs: how many pairs of numbers in a list add up to a target?

```sleigh
{{#include ../examples/ch19/killers.slg:pairs}}
```

With 3000 numbers, the loop over pairs took 4.0 seconds and the map 6 milliseconds. For each number, the partner it needs is known exactly, so there is nothing to search for; you look it up. This is the same move as the collection tin in the previous chapter, and it turns up constantly: *when looking for two things that fit together, walk one and look up the other.*

The pattern behind the whole table is the same. Find the work that is done more than once, and arrange to do it once.

## A flowchart

```text
What is asked for?
|
+- A state or position after N steps, or the first time something happens
|    N small (up to ~1e6 steps) ............ simulate: iterate, a loop
|    N huge, states can repeat .............. iterate |> nth, cycle
|    N huge, something grows steadily ....... reduce the state, find the period, extrapolate
|    individuals multiply ................... map from kind to count
|    events at scattered times .............. heap of (time, event)
|    still too big .......................... it is arithmetic: formula, mod, lcm, crt
|
+- A shortest or cheapest way from A to B
|    moves all cost the same ................ bfs
|    costs differ ........................... dijkstra, astar
|    can never return to a state ............ DP over the states
|    (the node is the STATE: position plus whatever else matters)
|
+- A count: how many ways / arrangements / routes
|    few enough to list (see the budget) .... generate them and count
|    choices leave a small state ............ memo fn; then a table if needed
|    a formula exists ....................... combinatorics, modular arithmetic
|
+- A best value over choices
|    a greedy rule survives brute force ..... greedy
|    choices leave a small state ............ DP (memo fn first)
|    n <= 10: orders; n <= 20: subsets ...... brute force
|    n about 40 ............................. meet in the middle
|    "smallest x that is enough" ............ bisect on a yes/no question
|    otherwise .............................. backtracking with pruning
|
+- Which things are connected / reachable / enclosed
|    ........................................ floodfill, components
|
+- An order that respects "before" rules
|    ........................................ toposort
|
+- Something about ranges or overlaps with huge bounds
|    ........................................ sort, merge intervals, sweep
|
+- A value satisfying equations or remainders
     ........................................ fractions and elimination; crt

Then, for any memoised recursion:
  arguments determine the answer ............ memo fn (pass the grid along too)
  order is obvious, or depth/memory hurts ... bottom-up loop
  you want the table, or your own key ....... recursive block + var map
```

When two branches seem to fit, write the simpler one, test it on the example, and let the real input's size tell you whether it is enough.

## Exercises

1. Stepping stones cross a stream. You may hop forward 1, 3 or 4 stones. Write the plain recursion for the number of ways to cross n stones, and instrument it to count the calls made and the distinct arguments seen for n = 25. What do the two numbers tell you?
2. Rewrite the stepping stones bottom-up so that it keeps only the last four answers. How many ways are there for 300 stones?
3. For the hillside, return the cells of a longest run, in order, by walking the finished table.
4. Coins have values 1, 4 and 6. The greedy rule "take the largest coin that fits" does not always use the fewest coins. Find the smallest amount where it fails, by comparing it with a correct version.
5. Name the technique you would try first for each: (a) the fewest button presses to turn one four-digit code into another, where each press changes one digit by one; (b) the number of different routes water can take from the reservoir to the mill through a network of one-way channels that never loop back; (c) a ring of 9 dancers who change places by a fixed rule, after 10¹⁵ rounds; (d) the largest total weight of parcels, from 38, that does not exceed a limit of 10¹²; (e) whether a set of 500 timed bookings can share three rooms.
6. Put a grid in a top-level `var`, write `memo fn run(p)` that reads it, and show in a test that changing the grid leaves the function giving stale answers.
