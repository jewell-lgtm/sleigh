# Combinatorics and brute force

Trying every possibility is a respectable way to solve a puzzle, provided you have counted the possibilities first. This chapter is about that count, about generating candidates in Sleigh, and about what to do when there are too many: prune, split the problem in half, or stop generating and calculate.

## Count before you loop

Three numbers cover most puzzles:

- **Orderings** of n things: n factorial, written n!.
- **Subsets** of n things, or n yes/no choices: 2ⁿ.
- **Choices** of k things out of n, order ignored: "n choose k", n! / (k! (n−k)!).

Sleigh's integers never overflow, so these are short exact functions:

```sleigh
{{#include ../examples/ch17/counting.slg:fact}}
```

`product` of an empty range is 1, which makes `fact(0)` right without a special case.

```sleigh
{{#include ../examples/ch17/counting.slg:choose}}
```

`choose` multiplies the top k factors and divides by k!. The division is always exact, so `//` loses nothing. Do not use `/` here out of habit: it would work, since exact fractions that come out whole are ints, but `//` states the intent.

Now the budget. Sleigh is a tree-walking interpreter. On the machine this book was written on, a comprehension testing a simple condition gets through about three million candidates a second, a `map` with a block over `permutations` about one million, and a hand-written recursion a few hundred thousand. Plan on **a million candidates a second** and you will not be far out.

| Candidates | For example | Expect |
|---|---|---|
| 10⁵ | 8!, 2¹⁷, 40 choose 3 | instant |
| 10⁶ | 9!, 2²⁰, three nested loops to 100 | about a second |
| 10⁷ | 10!, 2²³, 50 choose 5 | ten seconds |
| 10⁸ | 11!, 2²⁷ | minutes, and do not build the list |
| 10⁹ | 12!, 2³⁰ | most of an hour: look for a better idea |
| more | 13!, 2⁴⁰, 20! | no |

```sleigh
{{#include ../examples/ch17/counting.slg:sizes}}
```

The real input tells you which row you are on. Eight places to visit means 40,320 orderings: brute force, and stop thinking. Fifteen means 1.3 trillion, and the puzzle wants dynamic programming or a search (see Dynamic programming, and Dijkstra and A\*). Puzzle authors choose the sizes on purpose, so a suspiciously small n is a hint.

## The builtins

```sleigh
{{#include ../examples/ch17/choosing.slg:builtins}}
```

`combinations(xs, k)` gives every k-item choice as a list, in the order the items appear. `pairs(xs)` is the k = 2 case as tuples, which destructure nicely: `for (a, b) in pairs(xs)`. The lists from `combinations` need a list pattern instead, `for [a, b] in combinations(xs, 2)`, though a block's parameters spread a list as they do a tuple: `combinations(xs, 2) |> map { a, b => a + b }`. `permutations(xs)` gives every ordering. All three accept any sequence, including a string or a range, and all three build the complete list before returning.

Choosing one item from each of several collections, the cartesian product, has no builtin because a comprehension already does it:

```sleigh
{{#include ../examples/ch17/choosing.slg:product}}
```

One `for` per choice, and an `if` to filter. The later `for` varies fastest. A later `for` may also depend on an earlier variable, which is how the last line produces each unordered pair once.

When the number of lists is not known until run time you cannot write that many `for`s. Fold instead, extending every partial choice by every item of the next list:

```sleigh
{{#include ../examples/ch17/choosing.slg:power}}
```

## Subsets

There is no `subsets` builtin either. The classic trick is to count from 0 to 2ⁿ − 1 and read each number's bits as a membership list:

```sleigh
{{#include ../examples/ch17/choosing.slg:masks}}
```

Mind the brackets around `(mask >> i) & 1`. `&` binds looser than `==`, so without them Sleigh computes `1 == 1` first and then complains that there is `no operator 0 & true`.

Masks are also a compact way to *store* a subset: one int as a map key or memo argument instead of a set. That is their main use in Sleigh. For simply listing subsets, recursion is as clear:

```sleigh
{{#include ../examples/ch17/choosing.slg:rec}}
```

The first overload matches the empty list. Otherwise every subset of the rest appears twice, without the first item and with it.

## Puzzle: the carol round

> The carol singers set out from one of the village's buildings, sing at every other building exactly once, and walk back to where they began. The input lists the walking time between every two buildings as `A-B minutes`. How long is the shortest round?

```text
Forge-Mill 4
Forge-Barn 7
Forge-Pond 3
Forge-Inn 8
Mill-Barn 2
Mill-Pond 6
Mill-Inn 5
Barn-Pond 5
Barn-Inn 1
Pond-Inn 9
```

The best round is Forge, Pond, Barn, Inn, Mill and home: 3 + 5 + 1 + 5 + 4 = 18.

Five buildings is 120 orderings, so enumerate. Parse into a map keyed by pairs, storing each distance in both directions so that lookups need no thought:

```sleigh
{{#include ../examples/ch17/round.slg:parse}}
```

```sleigh
{{#include ../examples/ch17/round.slg:length}}
```

`roundTrip` uses a small trick: at `i == 0` the index `i - 1` is `-1`, the last item, so the leg that closes the loop comes for free.

The direct solution is one pipeline:

```sleigh
{{#include ../examples/ch17/round.slg:naive}}
```

It does five times too much work. A loop has no starting point: Forge-Pond-Barn-Inn-Mill and Pond-Barn-Inn-Mill-Forge are the same round. So pin one building as the start and permute only the others, (n−1)! orderings instead of n!:

```sleigh
{{#include ../examples/ch17/round.slg:fixed}}
```

Each loop still appears twice, once clockwise and once anticlockwise. Keep only the orderings whose first free stop sorts before the last:

```sleigh
{{#include ../examples/ch17/round.slg:mirror}}
```

```sleigh
{{#include ../examples/ch17/round.slg:tests}}
```

The filter still looks at every permutation, so it saves the `roundTrip` calls and not the generation. Together the two symmetries turn n! into (n−1)!/2: for ten buildings, 181,440 rounds instead of 3.6 million. That moves you one row up the table, which is often the difference that matters. It does not rescue fifteen buildings. Nothing in this chapter does.

Always ask what makes two candidates equivalent: a rotation, a reflection, swapping two identical items. Each symmetry you remove divides the work.

## Generating without building the list

`permutations(1..10)` is a list of 3.6 million lists. It takes a couple of seconds to build and a good deal of memory, and it is all built before you see the first one. If you are counting, or want only the first ordering that passes a test, most of that is waste.

The alternative is to write the recursion yourself. An ordering is a first item followed by an ordering of the rest:

```sleigh
{{#include ../examples/ch17/lazy.slg:each}}
```

`eachOrder` calls the block once per ordering and keeps nothing. Take six guests, some of whom must not sit side by side:

```sleigh
{{#include ../examples/ch17/lazy.slg:rivals}}
```

```sleigh
{{#include ../examples/ch17/lazy.slg:count}}
```

Be honest about the trade. Per ordering, the hand-written recursion is about five times slower than the native `permutations`: 9! takes two seconds this way against 0.6 with the builtin and a `map`. What it buys is no memory, and the chance to do less.

Doing less means pruning. `eachOrder` builds complete rows and then tests them. But a row that starts with two rivals is already hopeless, whatever follows. Check as you place each guest and whole branches are never visited:

```sleigh
{{#include ../examples/ch17/lazy.slg:pruned}}
```

This version does not build the rows at all. It passes down only what the future depends on (who is left, and who sat last) and returns a count. `left - #[g]` is a new set without `g`, and iterating a set goes in sorted order.

To find one arrangement and stop, have the recursion return what it found, with `()` for "nothing down this branch":

```sleigh
{{#include ../examples/ch17/lazy.slg:first}}
```

The pattern `found = ...` then `if found != () { return found }` carries the answer back up through every level, and it prunes: a row that has already gone wrong is never extended.

When no pruning is needed there is a shorter way, shown in the middle of that listing. A `return` inside a block leaves the function the block was written in, whoever is calling the block, so the block given to `eachOrder` can stop the whole walk at the first row that passes.

This is the same backtracking as in Depth-first search and backtracking, seen from the counting side.

## Puzzle: the brass weights

> The post room has an old pair of scales. A parcel goes in the left pan. Each brass weight in the set may go in the right pan, go in the left pan beside the parcel, or stay in its box. Each line gives a parcel's weight, then the weights available for it. A parcel can be weighed if some arrangement balances exactly.
>
> 1. How many parcels can be weighed?
> 2. Over all parcels, how many different balancing arrangements are there?

```text
5: 1 3 9
13: 1 3 9
6: 4 4 2
7: 2 4 8
20: 1 3 9
```

5 balances as 9 against the parcel with 1 and 3. 13 is 1 + 3 + 9. 6 balances three ways: either 4 with the 2, or both 4s with the 2 beside the parcel. 7 cannot be made from even weights and 20 is too heavy. So 3 parcels, and 1 + 1 + 3 = 5 arrangements.

Each weight has three choices, so n weights give 3ⁿ arrangements: twelve weights are half a million, twenty are 3.5 billion. You could enumerate with the fold from earlier, but the recursion is shorter and can be pruned. Track `need`, the amount the remaining weights must still contribute. A weight in the right pan reduces it, a weight in the left pan increases it.

```sleigh
{{#include ../examples/ch17/weights.slg:parse}}
```

```sleigh
{{#include ../examples/ch17/weights.slg:plain}}
```

`||` stops at the first true branch, so a parcel that can be weighed is usually found quickly. It is the parcels that cannot which cost the full 3ⁿ. Two observations cut that down:

```sleigh
{{#include ../examples/ch17/weights.slg:pruned}}
```

If `need` is already zero, leave the rest in the box. If `need` is further from zero than all the remaining weights together, no arrangement can close the gap. The second test is the prune, and it also handles the empty list: `sum([])` is 0, so any non-zero `need` fails there.

A good prune is cheap to evaluate and cuts high in the tree. The global `calls` counter is only there to measure it.

Counting arrangements has the same shape, with `+` in place of `||`:

```sleigh
{{#include ../examples/ch17/weights.slg:ways}}
```

```sleigh
{{#include ../examples/ch17/weights.slg:solve}}
```

```sleigh
{{#include ../examples/ch17/weights.slg:tests}}
```

The last three tests show what pruning is worth, and its limit. A hopeless parcel is rejected in one call. But making 1 from seven 2s takes 1,660 calls out of a possible 3,280, because the prune knows about size and not about parity. Pruning shrinks the search. It does not change how fast it grows. If `ways` were too slow you would notice that many branches reach the same `(need, remaining weights)` and add `memo` (see Recursion and memoisation).

## Counting instead of generating

When the question is "how many", you often need not produce a single candidate.

Orderings of items where some are identical: n! counts each distinct ordering once for every way of shuffling the identical items among themselves, so divide by the factorial of each group's size. This is the multinomial coefficient.

```sleigh
{{#include ../examples/ch17/counting.slg:multi}}
```

Sharing n identical things among k recipients ("stars and bars"): lay the n things in a row and put k − 1 dividers among them. Every arrangement of things and dividers is one way of sharing, so the count is the number of ways to choose which of the n + k − 1 positions hold dividers.

```sleigh
{{#include ../examples/ch17/counting.slg:bars}}
```

The same argument counts the paths across a grid that only step right or down: a path is a row of steps, and you choose which of them go down.

```sleigh
{{#include ../examples/ch17/counting.slg:paths}}
```

Each formula above is tested against a brute-force count on a small case. Do the same in your own solutions: a formula half-remembered is the commonest wrong answer in this chapter, and the brute force costs one line.

## Meet in the middle

2⁴⁰ is out of reach. 2²⁰ is a second. When a brute force over n items is too slow but one over n/2 would be easy, split the items into two halves, enumerate each half separately, and join the halves with a map lookup.

Take subset sums: how many subsets of these sacks weigh exactly the target? All the subset totals of a list come from a fold that doubles the list for each item:

```sleigh
{{#include ../examples/ch17/middle.slg:sums}}
```

```sleigh
{{#include ../examples/ch17/middle.slg:brute}}
```

For the split version, a subset of the whole is a subset of the left half plus a subset of the right half. Tally the left half's totals with `counts`. Then for each right-half total, the left half must supply exactly `target - it`, and the tally says how many left subsets do.

```sleigh
{{#include ../examples/ch17/middle.slg:middle}}
```

```sleigh
{{#include ../examples/ch17/middle.slg:tests}}
```

Twenty-eight sacks have 268 million subsets. The split version handles two halves of 16,384 and finishes in a few hundredths of a second. The cost is memory for one half's results, and it only works when the two halves combine through something you can look up: a sum, an XOR, a concatenation.

## Searching numbers

"Find the smallest number such that..." is brute force over an endless space. `find` takes an endless range and stops at the first hit:

```sleigh
{{#include ../examples/ch17/numeric.slg:find}}
```

`find` over `1..` tries 1, 2, 3 and so on, so the cost is the answer times the cost of one test. That is fine when the answer is in the thousands. If nothing ever matches it runs for ever, so be sure something will. On a finite list, `find` with no match is an error (`find: nothing matched`), not `()`.

When the test is monotone, false up to some point and true from then on, do not walk. `bisect` halves the range each time:

```sleigh
{{#include ../examples/ch17/numeric.slg:bisect}}
```

That is twenty evaluations instead of 44,722. `bisect` needs an upper bound. If you have none, double a guess until the test passes and bisect below it:

```sleigh
{{#include ../examples/ch17/numeric.slg:bound}}
```

`iterate(1) { it * 2 }` is the endless sequence 1, 2, 4, 8... and `find` works on it as it does on a range.

## Duplicates and canonical forms

Enumeration often reaches the same thing by several routes. A set removes exact duplicates, but only if equal things are equal *values*. `[2, 5, 1]` and `[1, 2, 5]` are different lists. If order does not matter to the puzzle, put each candidate into one agreed form before it goes in the set:

```sleigh
{{#include ../examples/ch17/canon.slg:dice}}
```

The form you pick is called canonical. For an unordered pair, smaller first. For a bag, sorted. For a ring with no starting point, the smallest of its rotations:

```sleigh
{{#include ../examples/ch17/canon.slg:pair}}
```

```sleigh
{{#include ../examples/ch17/canon.slg:ring}}
```

Lists compare item by item, so `min` of a list of lists is the one that comes first in dictionary order.

This matters most in searches. If a state holds several interchangeable items, sort them, and states that differ only by which item is which become one state:

```sleigh
{{#include ../examples/ch17/canon.slg:state}}
```

A search over the canonical states visits 45 where the naive one visits 243, and the gap widens fast as items are added. It is the same idea as pinning the start of the carol round: remove the symmetry before you enumerate, not after.

## No dice

Sleigh has no random numbers. There is no `random`, no shuffle, no clock to seed one with. A program gives the same answer every time, which is what lets the tests next to your code mean something.

So the tools some languages reach for when brute force is too big (random restarts, sampling, simulated annealing) are not available. In practice puzzles do not need them. They have exact answers, and an exact answer comes from an exhaustive search made small enough: by counting first, removing symmetry, pruning, splitting in half, or replacing the enumeration with a formula. If you find yourself wanting randomness, you have usually missed one of those.

## Pitfalls

- **Not counting first.** `permutations` of twelve items is 479 million lists. It will exhaust memory long before it returns, and gives no warning.
- **`combinations` and `permutations` give lists, `pairs` gives tuples.** `for (a, b) in combinations(xs, 2)` stops with `for pattern did not match [1, 2]`, and in a comprehension the same mismatch silently produces nothing. Write the pattern as `[a, b]`, or use `pairs`.
- **`&` without brackets** in bitmask tests.
- **Believing a formula you have not checked** against a brute force on a small case.
- **Sets of unsorted lists** when order is meant not to matter.
- **Pruning on something expensive.** A prune that costs as much as the subtree it removes saves nothing.

## Exercises

1. Without generating hands, count the 5-card hands from a 52-card deck in which no two cards share a rank. Check your formula by brute force on a deck small enough to enumerate.
2. Change the carol round into a one-way walk: start anywhere, visit every building once, do not return. Which symmetry is left to use?
3. Write `fewest(need, ws)` for the brass weights: the smallest number of weights that balances the parcel, or `()` if none does.
4. Given four lists of numbers, count the ways to take one number from each so that the four total a target. With lists of 60 numbers the brute force is 13 million combinations; do it with two lots of 3,600.
5. Split 2n guests between two tables of n. The tables are not labelled, so swapping them gives the same split. Generate the distinct splits and check the count against a formula.
