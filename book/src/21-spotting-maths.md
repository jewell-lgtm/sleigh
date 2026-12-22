# It was maths all along

You solve part 1 with a search. It works, it is correct, and you are pleased with it. Then part 2 changes one number, and the search that took a tenth of a second would now take longer than the Sun has left.

The usual cause is that the puzzle was never a search problem. It was a small system of equations wearing a story, and part 1 was small enough to let you get away with not noticing. The chapters Number theory and Linear algebra with exact fractions have the tools. This chapter is about the moment before the tools: how to notice, while reading about crates and wagons, that you are looking at `a * x + b * y == e`.

## The one test

Ask two questions about the actions in the story.

1. Does the **order** of the actions matter?
2. Does doing an action **twice** do exactly twice as much?

If the answers are no and yes, the puzzle is linear. Only the *count* of each action matters, so the unknowns are those counts, and every total the story tracks gives you one equation. Stop searching and solve.

A search explores sequences of actions. When order does not matter, almost all of those sequences are the same answer reached by different routes, and the search spends its life rediscovering that.

You can run the test in your head, or you can run it for real. Write the actions as functions on the state and try them on a few states:

```sleigh
{{#include ../examples/ch21/lineartest.slg:test}}
```

```sleigh
{{#include ../examples/ch21/lineartest.slg:use}}
```

Passing on a handful of samples proves nothing, but failing is conclusive, and the failures are instructive: a cap, and a doubling. Keep them in mind for the decoy later.

## The tells

| The puzzle says | It is | Do this |
|---|---|---|
| Each action adds fixed amounts to several totals; reach exact targets | A linear system | One unknown per action, one equation per total |
| "How many times must each be used?", as many actions as totals | A system with one solution | Solve it. There is nothing to minimise |
| "Cheapest" or "fewest", more actions than totals | A line (or plane) of solutions | Solve for the rest in terms of the free unknowns; walk those |
| Things move at constant speed; "when do they meet?" | Positions are linear in `t` | Set the positions equal, solve for `t` |
| Things repeat with fixed periods; "when do they line up?" | Congruences | `crt` |
| Some quantity is the same before and after every move | An invariant | Compute it for start and goal. Different means impossible |
| "Is it possible at all?", moves that change things by 2, or by a multiple of `k` | Parity, or a remainder | Work modulo 2 or `k` |
| A rule applied N times; each new value is a sum of fixed multiples of old values | A linear recurrence | Matrix power, or a closed form |
| The answers for sizes 1, 2, 3, ... have constant differences after a few rounds | A polynomial | Fit it and evaluate |
| A shape given by its corners; "how many cells inside?" | Area | Shoelace formula, Pick's theorem |

The words that should make you stop are *exactly*, *each time*, *every*, *fixed*, *constant*, and any target number with more digits than a loop can count to.

The words that should make you doubt are *at most*, *until full*, *cannot go below*, *wraps round*, *doubles*, *the larger of*, and *in order*. Each of them breaks one of the two questions above.

## Puzzle: The Crate Packer

> The pottery ships mugs and plates in sealed crates. A crate of kind A holds a fixed number of mugs and plates; so does a crate of kind B. Each line gives the two kinds and an order. An order must be met exactly: no mug or plate over.
>
> Part 1: for each order that can be met, how many crates does it take? Give the total.
>
> Part 2: the orders are for the whole coming decade. Multiply every order figure by 10^13.

```text
A 4 3, B 1 5, send 23 30
A 2 7, B 6 3, send 40 51
A 5 2, B 3 4, send 31 18
A 3 1, B 1 2, send 5 15
```

The answers are 15 and 150000000000000.

The first thing most of us write is two nested loops:

```sleigh
{{#include ../examples/ch21/crates.slg:naive}}
```

It is correct. Measured on this interpreter it makes about 1.8 million tries a second, so an order of 2300 mugs takes three seconds. An order of 2.3 * 10^14 mugs needs 5 * 10^28 tries: about 10^15 years. A cleverer loop that tries each `x` and computes `y` still needs four years per order.

No optimisation closes a gap like that. It is the signal to go back and read the story again, this time asking the two questions. Does it matter whether you pack an A crate before a B crate? No. Do two A crates hold exactly twice what one does? Yes. So:

1. **Name the unknowns.** `x` crates of kind A, `y` of kind B.
2. **Write one equation per total.** Mugs: `4 * x + 1 * y == 23`. Plates: `3 * x + 5 * y == 30`.
3. **Count.** Two unknowns, two equations. Unless the equations are copies of each other, there is exactly one solution. There was never anything to search for.

```sleigh
{{#include ../examples/ch21/crates.slg:solve}}
```

Solving is the easy half. The solution of the equations is not yet an answer to the puzzle, and the checks are where most wrong answers come from:

- **Is it whole?** The second order solves to `x == 31/6`. You cannot ship a sixth of a crate. `den(x) == 1` is an exact test, and with fifteen-digit numbers it is the only kind you can trust.
- **Is it non-negative?** The fourth order solves to `x == -1`, `y == 8`. The algebra is happy to un-pack a crate.
- **Is it the only one?** If the determinant is zero the two kinds of crate are in proportion, and there are no solutions or infinitely many. Here that would be a different puzzle, so the code stops loudly instead of guessing.

```sleigh
{{#include ../examples/ch21/crates.slg:tests}}
```

Keep the naive version. It is the test for the fast one.

### One more kind of crate

Suppose saucers are added, and a third kind of crate. Three unknowns, three totals, three equations: still exactly one solution, and three nested loops would be worse than two. Count again before you do anything else. The mechanics are Gaussian elimination, from Linear algebra with exact fractions; `rref` here is that chapter's function unchanged.

```sleigh
{{#include ../examples/ch21/crates.slg:three}}
```

The last two tests are the case to watch for. A third kind of crate that holds one A plus one B adds an unknown without adding information. Elimination notices, because a column is left without a pivot, where three nested loops would simply have returned the first of many answers they came across.

## Puzzle: The Wagon Train

> Logs and barrels go down the valley on wagons of three kinds. Each kind carries a fixed load of logs and barrels and costs a fixed fee. A haul must be carried exactly.
>
> Part 1: what is the cheapest way to carry each haul? Add up the fees of the hauls that can be carried.
>
> Part 2: multiply every haul by 10^13.

```text
A 3 1 cost 5, B 1 2 cost 4, C 2 2 cost 6, haul 40 35
A 3 1 cost 5, B 1 2 cost 4, C 2 2 cost 5, haul 40 35
A 2 5 cost 3, B 4 1 cost 3, C 3 3 cost 7, haul 30 30
A 2 0 cost 1, B 0 2 cost 1, C 2 2 cost 9, haul 7 8
```

The answers are 221 and 2282500000000000.

Naively, loop over two of the counts and work out the third:

```sleigh
{{#include ../examples/ch21/wagons.slg:naive}}
```

That runs at about 700,000 tries a second: a haul of 1600 logs takes 3.5 seconds, and the time grows with the square of the haul.

Run the test. Order does not matter, and two wagons carry twice what one does. Linear. Name the unknowns `x`, `y`, `z`, and write the equations for the first line:

```text
logs:     3 * x + 1 * y + 2 * z == 40
barrels:  1 * x + 2 * y + 2 * z == 35
```

Now count: **three unknowns, two equations**. That is the difference from the crates, and the word "cheapest" in the statement was announcing it. One unknown is free. Choose any `z`, and the two equations pin down `x` and `y`. The solutions form a line, and because everything is linear, the line is "a starting point plus `z` times a fixed step":

```sleigh
{{#include ../examples/ch21/wagons.slg:line}}
```

For the first haul the family is `(9, 13, 0) + z * (-2/5, -4/5, 1)`. Read the step as an exchange rate: each extra C wagon replaces two fifths of an A and four fifths of a B.

Next, the same three checks as before, applied to a family rather than a point.

Non-negative: each count gives a bound on `z`. Counts that fall as `z` grows give upper bounds, counts that rise give lower bounds.

```sleigh
{{#include ../examples/ch21/wagons.slg:range}}
```

Whole: the step has fifths in it, so the counts are whole only for every fifth `z`. In general they come round with a period that is the lcm of the step's denominators. Find the first whole solution by trying one period's worth of `z`.

Cheapest: the cost is linear in `z` too. A straight line over an interval has its minimum at one end. So there are only two candidates, the first whole solution and the last, however many billions lie between.

```sleigh
{{#include ../examples/ch21/wagons.slg:cheapest}}
```

```sleigh
{{#include ../examples/ch21/wagons.slg:tests}}
```

The first two lines of the example differ only in the fee for C, 6 against 5. At 6 a C wagon costs more than the A and B it replaces, and the best answer uses none. At 5 it costs less, and the best answer uses as many as possible. A search would have found both without your ever knowing why. The fourth haul has no answer at all: every wagon carries an even number of logs and the haul is 7. That is the parity row of the table, and here the search for a whole `z` reports it by finding nothing.

With two free unknowns the family is a plane and the best point is at a corner of a polygon; with more, see the small search over free unknowns in Linear algebra with exact fractions. One free unknown is by far the most common.

## Puzzle: The Lantern Boats

> Paper boats with lanterns drift on a wide lake. Each has a starting position and drifts by a fixed amount every minute. Two boats bump if they are at the same point at the end of the same minute. (They pass through each other at other moments.)
>
> Part 1: how many pairs of boats bump within the first 100 minutes?
>
> Part 2: the positions were noted in kilometres, but the drifts are in millimetres. Multiply every starting coordinate by 1,000,000. Over all time, add up the minutes at which pairs bump.

```text
at 0,0 drift 3,1
at 20,10 drift -1,-1
at 12,0 drift 0,2
at 9,-9 drift 1,5
at 2,2 drift 3,1
at 15,5 drift 1,1
at 14,2 drift 1,3
```

The answers are 2 and 10500000.

The naive way is to watch:

```sleigh
{{#include ../examples/ch21/boats.slg:parse}}
```

```sleigh
{{#include ../examples/ch21/boats.slg:naive}}
```

It checks about a million minutes a second for one pair. That is slow, but the real trouble is that "over all time" gives it no place to stop. When a pair has not bumped after a billion minutes, you have learned nothing.

The tell is *drifts by a fixed amount every minute*. Position is start plus drift times `t`: linear in `t`. Two boats are together when

```text
p + v * t == q + w * t
```

which rearranges to `(v - w) * t == q - p`. Count: **one unknown, two equations**, one for each axis. That is the opposite situation to the wagons. With more equations than unknowns there is usually no solution, and the question becomes whether the equations happen to agree.

```sleigh
{{#include ../examples/ch21/boats.slg:solve}}
```

Each axis gives its own opinion of `t`. An axis on which the boats keep their distance has no opinion if the distance is zero and a veto otherwise. Then the checks: is `t` in the future, and (because the story says "at the end of a minute") is it whole?

```sleigh
{{#include ../examples/ch21/boats.slg:tests}}
```

One pair crosses at minute 5/2, between two observations. Part 1 does not count it. In part 2 the same pair meets at minute 2,500,000 and does count. A solution that worked in floating point, or that only ever looked at whole minutes, would have no way to tell these apart.

If the boats went round a circular lake, or blinked with fixed periods, the same question would be a congruence, and `crt` answers it, including the case where no answer exists. See Number theory.

## Puzzle: The Three Ledgers

> The counting house keeps a red, a blue and a green ledger, each holding one total. Every night the clerks rewrite all three at once: the new red total is blue plus green, the new blue is red plus twice green, and the new green is red plus blue. Totals are kept modulo 1000000007.
>
> Part 1: the ledgers start at 3, 1 and 4. What is the sum of the three after 10 nights?
>
> Part 2: after 10^15 nights?

The answers are 35372 and 475322391.

```sleigh
{{#include ../examples/ch21/ledgers.slg:naive}}
```

A million nights take 1.3 seconds, so 10^15 nights take 41 years. Cycle detection will not rescue you either: the state is three numbers below a billion, and nothing says it repeats soon.

The two questions need rephrasing here, because there is only one action. Ask instead: is each new value a **sum of fixed multiples of the old values**? No products of two totals, no "whichever is larger", no caps? Then one night is a linear map, and a linear map on three numbers is a 3 by 3 table. Write it down by reading the rule aloud, one row per new total.

Two nights are the table multiplied by itself, and `n` nights are its `n`th power. Powers come cheap by repeated squaring: 10^15 has 50 binary digits, so about 50 squarings and at most 50 further multiplications. This is what `**` does for numbers, written out for tables:

```sleigh
{{#include ../examples/ch21/ledgers.slg:matrix}}
```

```sleigh
{{#include ../examples/ch21/ledgers.slg:tests}}
```

The modulus in the statement is itself a tell. Nobody asks for a remainder unless the true number is too large to print, and it only gets that large when something multiplies night after night.

## Puzzle: The Rain Barrels

A decoy.

> Two barrels start empty and hold at most `cap` litres each. One pipe adds 3 litres to the first barrel and 5 to the second. Another adds 7 and 2. Anything over the brim is lost. A tap lets 4 litres out of each barrel, or all of it if there is less. What is the fewest moves that leaves exactly the target amounts?

It has every surface feature of the crate packer: actions that add fixed amounts to two totals, and exact targets. You could write `3 * x + 7 * y - 4 * z == 12` and its partner within a minute.

Read it again for the doubting words. *At most*. *Lost*. *Or all of it if there is less*. Then run the test:

```sleigh
{{#include ../examples/ch21/barrels.slg:moves}}
```

```sleigh
{{#include ../examples/ch21/barrels.slg:order}}
```

Order matters, and the second pour did less than the first. Both questions fail. The equations describe a different puzzle, one without brims:

```sleigh
{{#include ../examples/ch21/barrels.slg:wrong}}
```

For a target of 12 and 12 with a 12-litre cap, the smallest whole solution of the equations is 54 moves, and in most orders those moves would meet a brim or an empty barrel and end somewhere else. The true answer is 3: pour until both barrels overflow.

```sleigh
{{#include ../examples/ch21/barrels.slg:bfs}}
```

The same feature that breaks the algebra rescues the search. Caps bound the state: with 200-litre barrels there are at most 201 * 201 states, whatever the targets. A puzzle like this cannot scale to 10^13, because then the cap would never be reached and it would be linear after all. So the size of the numbers is itself evidence. Small bounded numbers and awkward rules: search. Huge numbers and plain rules: solve.

## From the output backwards

Sometimes you cannot see the structure in the story. You can still see it in the answers. Before part 2 arrives, run your part 1 for sizes 1 to 10 and look at the numbers. Take differences; take ratios.

```sleigh
{{#include ../examples/ch21/backwards.slg:helpers}}
```

```sleigh
{{#include ../examples/ch21/backwards.slg:shape}}
```

```sleigh
{{#include ../examples/ch21/backwards.slg:tests}}
```

What each result is telling you:

- **Degree 1.** The answer is `a * n + b`. Two samples give you part 2.
- **Degree 2 or 3.** Something grows like an area or a volume. Fit a polynomial through `degree + 1` samples and evaluate it (Lagrange interpolation, in Linear algebra with exact fractions). Keep one sample back to check.
- **Repeats.** The state cycles. Index into the cycle with `%` (see Simulation and cycles).
- **Geometric.** Each step multiplies. The answer is a power, probably wanted modulo something.
- **No simple shape.** Look at the ratios anyway.

```sleigh
{{#include ../examples/ch21/backwards.slg:settle}}
```

Ratios that wobble and then settle on a constant are the mark of a linear recurrence with more than one term. The ledgers, without their modulus, do exactly that:

```sleigh
{{#include ../examples/ch21/backwards.slg:ledgers}}
```

The helper does not tell you the recurrence, only that one exists. That is enough to send you back to the rules to look for "new is a mix of old".

A warning. Ten numbers fitting a pattern is evidence, not proof. Use the output to find the idea, then find the reason in the story before you trust it at 10^15.

## Before part 2 arrives

Run this list on every part 1, even when your solution is fast. It takes two minutes.

1. Does the order of the actions matter? Does twice do twice as much?
2. If linear: what are the unknowns, what are the equations, and how many of each?
3. Same number: one solution. Check whole, check non-negative, check the determinant.
4. More unknowns: a family. What is being minimised along it?
5. More equations: do they agree?
6. Is anything unchanged by every move? Is there a parity or remainder that the goal violates?
7. Is the rule "new is a fixed mix of old"? Then it is a matrix.
8. What do the first ten answers look like, and their differences?
9. Which number would hurt most if it grew by a factor of 10^12? That is the one part 2 will change.
10. Any cap, wrap, maximum or doubling? Then it is not linear, and the numbers will stay small.

## Exercises

1. A sign painter charges a fixed fee per sign plus a fee per letter. Four invoices read: 12 signs, 340 letters, 1730 crowns; 5 signs, 96 letters, 561 crowns; 8 signs, 100 letters, 710 crowns; 20 signs, 50 letters, 1085 crowns. Is this equations? What are the unknowns, and must they be whole? One invoice has been altered: which?
2. Nine lamps stand in a row and five are lit. A move flips any two lamps at once. Can you make them all dark? Find what never changes, then confirm with a search.
3. One bell first rings at minute 5 and then every 12 minutes. Another first rings at minute 11 and then every 18. When do they first ring together? A third bell starts at minute 4 and rings every 10: do all three ever coincide? What if it starts at minute 9?
4. Your naive solver prints 3, 11, 25, 45, 71, 103 for sizes 1 to 6. What does it print for size 10^9?
5. A counter starts at 1. One button adds 5, another doubles it. Is this linear? What is the fewest presses to reach 101? Why can it never show 100?
6. Every evening a third of the bees in hive A move to hive B, and at the same moment a quarter of the bees in B move to A. Hive A starts with 1400 bees and B with none. What do the numbers settle to? Find it without simulating, then check by simulating with exact fractions.

Answers are in the appendix.
