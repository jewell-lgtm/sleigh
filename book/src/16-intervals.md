# Intervals and sweeps

Some puzzles hand you ranges of numbers rather than numbers: opening hours, blocked addresses, stretches of road, boxes in space. The example has ranges ten wide and you can list every value in them. The real input has ranges four billion wide and you cannot. The whole technique is to stop thinking about the values inside a range and work only with its two ends.

You can recognise these puzzles by the size of the numbers. If the input is short but the coordinates run to ten digits, the answer will come from arithmetic on endpoints, never from a loop over the values.

## An interval is a tuple

Sleigh has no interval type and does not need one. Use a tuple `(lo, hi)` of whole numbers.

You must decide once whether `hi` is part of the interval. In this chapter **`hi` is included**: `(3, 7)` holds 3, 4, 5, 6 and 7, five values. That matches how puzzle text usually writes ranges (`3-7`) and how Sleigh's own `3..7` behaves. The price is a `+ 1` in the size and wherever two intervals meet. The other convention, half-open, moves those `+ 1`s elsewhere rather than removing them. Pick one, write it in a comment at the top of the file, and never mix them.

The four basic operations are a few lines:

```sleigh
{{#include ../examples/ch16/basics.slg:basics}}
```

Tuple patterns in the parameters take the intervals apart, so there is no indexing. `overlaps` is the one worth memorising: two intervals overlap when each starts no later than the other ends. Every attempt to write it as a list of cases (this one starts inside that one, or contains it, or...) ends with a missed case.

```sleigh
{{#include ../examples/ch16/basics.slg:tests}}
```

`intersect` gives `()` when there is nothing in common, the same "nothing" the search functions use.

Parse intervals with a string pattern. Do not use `ints` on text like `3-7`: it reads the dash as a minus sign.

```sleigh
{{#include ../examples/ch16/basics.slg:parse}}
```

## Merging

A list of intervals that overlap one another is awkward: you cannot add up their sizes, because shared values would count twice. The fix is to merge them into a list of intervals that are sorted and do not touch. Nearly every interval puzzle starts with this step.

Sort the intervals. Tuples sort by first element, so this orders them by `lo`. Now walk the list, keeping the merged result so far. Each new interval either reaches the last merged one, in which case you stretch that one, or it starts a new one. Because the list is sorted by `lo`, the new interval can never reach back past the last merged one to an earlier one, which is why one pass is enough.

```sleigh
{{#include ../examples/ch16/merge.slg:loop}}
```

Two details carry all the bugs. The test is `lo <= last hi + 1`, not `lo <= last hi`: with whole numbers and an inclusive `hi`, `(3, 7)` and `(8, 9)` leave no gap between them and should become `(3, 9)`. And the new end is `max` of the two ends, not the new interval's `hi`, because the new interval may sit entirely inside the old one.

```sleigh
{{#include ../examples/ch16/merge.slg:mergetests}}
```

The same thing as a `fold`, for comparison:

```sleigh
{{#include ../examples/ch16/merge.slg:fold}}
```

It is correct, but it rebuilds the list to change its last element, and it reads worse. A `var` and a loop are the right tool when the step is "look at the last thing and maybe change it".

The cost is the sort, O(n log n). The values inside the intervals never appear.

## What merging buys you

The total covered is now a sum of sizes:

```sleigh
{{#include ../examples/ch16/merge.slg:covered}}
```

The second test does it the slow way, expanding every interval into a set of values. Keep a slow version like this in your tests whenever the example is small enough: it is the easiest way to catch an off-by-one.

Gaps are what lies between neighbours in the merged list, and the first uncovered value falls out of one walk:

```sleigh
{{#include ../examples/ch16/merge.slg:gaps}}
```

For "is x in any of the ranges", a linear scan with `any` is fine for a few hundred queries. For many queries, the merged list is sorted and its intervals do not overlap, so you can binary search it with `bisect`:

```sleigh
{{#include ../examples/ch16/merge.slg:member}}
```

`bisect` finds the first merged interval whose end is at or past `x`. Either that interval contains `x` or nothing does.

## Puzzle: the lamplighters

> Each lamplighter is given a stretch of house numbers on one very long street and lights every lamp in it. The rota lists one stretch per line as `first-last`, both ends included. The stretches were handed out carelessly and overlap.
>
> 1. How many houses have a lit lamp?
> 2. Find the longest run of dark houses that has lit houses on both sides. Multiply its first house number by its length.

```text
12-18
3-7
20-25
8-9
16-21
30-30
```

The lit stretches merge to 3-9, 12-25 and 30. That is 7 + 14 + 1 = 22 houses. The dark runs between them are 10-11 and 26-29. The longer starts at 26 and has length 4, so the second answer is 104.

```sleigh
{{#include ../examples/ch16/lamps.slg:parse}}
```

```sleigh
{{#include ../examples/ch16/lamps.slg:solve}}
```

`mergeAll` is the function from the previous section, unchanged. The last test below is the point of the chapter: nine billion houses, and the work is two intervals.

```sleigh
{{#include ../examples/ch16/lamps.slg:tests}}
```

## Sending a range through rules

The second common shape: a rule moves every number in some range by a fixed amount, there is a list of such rules, and you are asked what happens to a huge range of starting numbers. For one number it is trivial:

```sleigh
{{#include ../examples/ch16/rules.slg:one}}
```

For a range of ten billion numbers you cannot call that ten billion times. But a rule treats every number inside it the same way, so the only places where anything interesting happens are the rule's two ends. Cut your interval at those ends and each piece moves as a whole.

One interval against one rule gives at most three pieces: the part inside the rule, which shifts, and the parts sticking out to the left and right, which do not. The parts sticking out are not finished, since a later rule may still claim them, so they go back on a to-do list.

```sleigh
{{#include ../examples/ch16/rules.slg:through}}
```

A piece that has moved must not be looked at by the remaining rules of the same stage. That is why `moved` and `todo` are separate lists: mixing them lets a number be shifted twice.

```sleigh
{{#include ../examples/ch16/rules.slg:throughtests}}
```

The last test compares against `moveOne` on every value. The pieces come out unsorted and may overlap after shifting (two different inputs can land on the same output); whether that matters depends on the question.

Several stages are a `fold`: the pieces that come out of one stage go into the next.

```sleigh
{{#include ../examples/ch16/rules.slg:stages}}
```

The number of pieces can grow by up to two per rule per piece, but in practice it stays small: tens or hundreds, against billions of values.

## Puzzle: the raffle clerks

> Raffle tickets are numbered, and the workshop sold several unbroken runs of them. Before the draw the tickets pass along a row of clerks. Each clerk has a list of rules, `first-last change`: a ticket whose number is in `first-last` has `change` added to its number. A clerk applies at most one rule to a ticket, the first that fits, and leaves other tickets alone.
>
> After the last clerk, tickets numbered 40 to 50 win a prize. Two tickets may end up with the same number, and both win. How many tickets win?

```text
tickets: 10-19 40-44

5-14 +100
15-30 -15
40-41 +3

100-120 -60
0-9 +200
```

After the first clerk the runs are 110-114, 0-4, 43-44 and 42-44. After the second they are 50-54, 200-204, 43-44 and 42-44. In the prize window that leaves ticket 50, two tickets from 43-44 and three from 42-44: 6 winners.

The first paragraph of the input is the tickets, and every later paragraph is one clerk:

```sleigh
{{#include ../examples/ch16/rules.slg:parse}}
```

The `{shift:int}` capture accepts the sign, so `+100` and `-15` both convert.

Since tickets with equal numbers are still different tickets, the overlapping pieces are not a problem here: clip each piece to the window and add up what is left. If the question were "how many different numbers", you would merge first.

```sleigh
{{#include ../examples/ch16/rules.slg:solve}}
```

```sleigh
{{#include ../examples/ch16/rules.slg:tests}}
```

`slow` pushes tickets through one at a time and agrees on the example. The `big` input has ten billion tickets and runs just as quickly.

## Sweep line

Merging answers "is this value covered". A sweep answers "by how many". Turn each interval into two events: the count goes up by one where it starts and down by one just after it ends. Sort the events and walk them left to right, keeping a running total.

```sleigh
{{#include ../examples/ch16/sweep.slg:events}}
```

With an inclusive `hi` the closing event belongs at `hi + 1`, the first value that is no longer inside. Sorting tuples puts `(5, -1)` before `(5, 1)`, so at a shared position the closings are applied first. That is exactly right with this convention: an interval ending at 4 (closing event at 5) and one starting at 5 never overlap.

`scan` is `fold` that keeps every intermediate value, so it gives the depth after each event:

```sleigh
{{#include ../examples/ch16/sweep.slg:depth}}
```

Between two neighbouring events the depth is constant, so the number of values at a given depth is the distance between the events. That gives "covered by at least k":

```sleigh
{{#include ../examples/ch16/sweep.slg:atleast}}
```

With `k` of 1 this is the covered length again, without merging. When you need the position as well as the depth, carry both:

```sleigh
{{#include ../examples/ch16/sweep.slg:where}}
```

Events can carry more than +1 and -1. If each interval has a weight (a load, a cost per hour), use `(lo, weight)` and `(hi + 1, -weight)` and the same walk gives the peak load.

## Coordinate compression

Suppose you want a grid, but the coordinates are huge and sparse: a hundred points spread over a billion columns. Only the coordinates that actually occur matter, and there are at most a hundred of them. Sort the distinct values and replace each by its rank.

```sleigh
{{#include ../examples/ch16/compress.slg:compress}}
```

A set iterates in sorted order, so `list(set(values))` both removes duplicates and sorts. After compression you can run any grid technique on a grid of ranks, as long as you remember that a step between neighbouring ranks may stand for a long distance. When distances matter, keep the sorted list and multiply by the real widths, as the next section does.

## Rectangles

A rectangle is two intervals, one per axis, and two rectangles overlap when both pairs of intervals do. The intersection is the intersection on each axis:

```sleigh
{{#include ../examples/ch16/compress.slg:overlap}}
```

The area covered by several rectangles cannot be found by merging, since there is no order to sort them in. Compression does it. Collect every x where a rectangle starts or stops, and every such y. Those lines cut the plane into a coarse grid of blocks, and each block is either wholly inside some rectangle or wholly outside all of them. So test one corner of each block and add the block's true area if it is covered.

```sleigh
{{#include ../examples/ch16/compress.slg:union}}
```

The stop line of a rectangle is at `x2 + 1`, the same `+ 1` as the sweep's closing event. Note that `any` with a trailing block is bound to a name first: in the head of an `if`, the `{` would be taken for the body.

```sleigh
{{#include ../examples/ch16/compress.slg:uniontests}}
```

This costs blocks times rectangles, about n³ for n rectangles. In Sleigh that is fine up to a few dozen rectangles and too slow for hundreds. Past that, sweep across x and keep the active y-intervals, merging them at each step.

## Boxes switched on and off

In three dimensions with on and off instructions, compression gets expensive: n boxes give up to (2n)³ blocks. A neater method keeps a list of *signed* boxes whose volumes, added with their signs, always equal the number of cells that are on.

When a new box arrives, look at every signed box already in the list and add its intersection with the new box, with the sign flipped. That cancels whatever the list was saying about the cells inside the new box, leaving them counted as zero. Then, if the instruction is "on", add the new box itself with sign +1. "Off" adds nothing more.

```sleigh
{{#include ../examples/ch16/boxes.slg:box}}
```

```sleigh
{{#include ../examples/ch16/boxes.slg:signed}}
```

```sleigh
{{#include ../examples/ch16/boxes.slg:tests}}
```

It is inclusion-exclusion carried out one step at a time. The list can grow quickly when many boxes overlap one another, quadratically or worse, but for a few hundred instructions it is workable where a cell set is not.

## Prefix sums

A different kind of range question: given a fixed list of numbers, what is the sum from position i to position j, asked many times? Summing each time costs the length of the range. Instead, compute the running totals once.

```sleigh
{{#include ../examples/ch16/prefix.slg:one}}
```

`scan(xs) from(0)` gives a list one longer than `xs`, starting with the 0: `pre[k]` is the sum of the first k items. The sum of a range is then the total up to its end minus the total before its start. That extra leading zero is what makes the formula work at `i == 0` without a special case.

```sleigh
{{#include ../examples/ch16/prefix.slg:window}}
```

For one fixed window size, `windows` is shorter. Prefix sums earn their keep when the ranges vary, or when you combine them with a binary search ("the shortest run that sums to at least a million").

In two dimensions the same idea gives the sum of any rectangle from four lookups. Build the table with one extra row and column of zeros, each entry from its three neighbours:

```sleigh
{{#include ../examples/ch16/prefix.slg:two}}
```

Add the two strips, subtract the corner that was counted twice. Draw the four rectangles once on paper and the signs are obvious. Without the drawing they are not.

## Binary search over an answer

Many "smallest value such that..." questions have this shape: you cannot compute the answer directly, but given a candidate you can check it, and once a candidate is big enough every bigger one works too. Then you do not try candidates in order. You halve the range.

`bisect(lo, hi) { ok(it) }` returns the smallest `n` from `lo` to `hi` for which the block is true, and assumes the block goes false, false, ..., true, true. If it is never true you get `hi` back, so choose a `hi` that is certain to work, or check the result.

```sleigh
{{#include ../examples/ch16/search.slg:bisect}}
```

Here parcels must go out in order, a sleigh takes parcels until the next would overload it, and you want the smallest capacity that needs no more than a given number of sleighs:

```sleigh
{{#include ../examples/ch16/search.slg:trips}}
```

A bigger sleigh never needs more trips, so the check is monotone. The bounds are chosen with care: below `max(parcels)` some parcel fits no sleigh at all, and at `sum(parcels)` one sleigh takes everything. `bisect` calls the block about log₂(hi − lo) times, so a range of a trillion costs forty checks.

Before reaching for `bisect`, convince yourself the predicate really is monotone. If it flips back and forth, `bisect` still returns something, and it will be wrong without any sign of trouble.

## Sleigh ranges and your own tuples

Sleigh has ranges of its own: `1..5`, `1..<5`, `0..`. They are sequences. You can loop over them, pipe them into `map` or `sum`, and test membership with `in`, which is a pair of comparisons however long the range is. An endless range is allowed.

```sleigh
{{#include ../examples/ch16/basics.slg:ranges}}
```

What a range does not have is any algebra. There is no intersection or union of ranges, and nothing that takes one apart by pattern the way `(lo, hi)` in a parameter list does. So:

- Use a range when you want the values: a loop, a comprehension, a bounds check like `r in 0..<rows`.
- Use a `(lo, hi)` tuple when the interval is data that you will sort, merge, split or intersect.

Converting from tuple to range is one line (`lo..hi`), and with the inclusive convention it needs no adjustment.

## Pitfalls

- **Mixing conventions.** Every off-by-one in this chapter comes from forgetting whether `hi` is included. The `+ 1`s live in `size`, in the merge test, in gaps, and in the closing event of a sweep.
- **Forgetting `max` when merging.** `(1, 10)` followed by `(2, 3)` must stay `(1, 10)`.
- **Summing sizes without merging.** Overlaps count twice.
- **Letting a moved piece meet another rule of the same stage.** Keep moved and unmoved pieces apart.
- **Expanding "just to check" on the real input.** `list(lo..hi)` on a ten-digit range will not finish, and Sleigh will not warn you first. Expand only in tests.
- **`ints` on `3-7`** gives `[3, -7]`.

## Exercises

1. Write `without(ivs, (c, d))`, which removes the interval `(c, d)` from every interval in a list. One interval may be cut into two.
2. A firewall blocks some ranges of addresses out of `0` to `4294967295`. Using `without`, count the addresses that are *not* blocked. Check it on a small range by brute force.
3. With a sweep, find the length of the longest stretch during which exactly one interval is active. Take care with intervals that follow one another directly, such as `(1, 4)` and `(5, 9)`.
4. Using a 2D prefix table, find the top-left corner of the k × k square with the largest sum in a grid of numbers.
5. Beacons stand at given positions on a line. After t minutes each lights every position within t of itself. Find the first minute at which at least `want` positions are lit. The positions run to a billion.
