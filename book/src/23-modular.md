# Remainders, cycles and the Chinese remainder theorem

Number theory introduced `%`, `gcd`, `lcm`, modular powers, inverses and `crt`, each in a page. This chapter assumes you have read it and goes further in one direction: puzzles that are modular arithmetic in disguise. The arithmetic is rarely the hard part. Seeing that a story about bells, coats or clockwork birds *is* arithmetic modulo something is the hard part, so that comes first.

## The tells

| The puzzle says | What it usually means |
|---|---|
| "wraps around", a ring, a circle, a clock, a wheel, a dial | positions are numbers modulo the size of the ring |
| "every k-th", "every k minutes" | a condition on `t % k` |
| "repeats every", "the pattern cycles" | a period: only `t % period` matters |
| "at the same time", "lines up", "the first time that all of them..." | several conditions on `t` at once: lcm or the Chinese remainder theorem |
| "position after N rounds", with N a number of fifteen digits | you are not meant to do N rounds: find the period, or compose the round into one function |
| a row, ring or queue rearranged by a few fixed rules, over and over | follow one position: each rule is `x -> a * x + b` modulo the size |
| "give the answer modulo 1,000,000,007" | the true answer is astronomically large: reduce at every step, and division becomes an inverse |
| a number that grows without limit, tested only for divisibility | keep it modulo the lcm of the divisors |
| "how many times was it applied?", "after how many steps does it show..." | undo a power: a cycle length, or a discrete logarithm |

The second column has one thing in common: a quantity that could be enormous is replaced by a small remainder, and nothing the puzzle asks about is lost. The rest of the chapter is about when that replacement is allowed and what to do after it.

## Clock arithmetic, properly

Two numbers are *congruent* modulo `m` when they differ by a multiple of `m`: on a 12-hour clock, 38 and 2 are the same hour. The whole subject rests on one fact. If you replace a number by any other number congruent to it, then sums, differences and products come out congruent too. So you may reduce whenever you like: the inputs, the result, or every intermediate value.

```sleigh
{{#include ../examples/ch23/clock.slg:reduce}}
```

`polyMod` never holds a number larger than `m * m`, while `poly(a)` runs to twenty-six digits. Sleigh's integers do not overflow, so reducing is never needed for correctness. It is needed for speed, and sometimes to finish at all.

Note the last three tests. The base of a power may be reduced. The exponent may not: an exponent counts how many times you multiply, and it is not a number on this clock. Use `pow(b, e) mod(m)`, which handles an exponent of any size.

Negative numbers need no care in Sleigh, because `%` with a positive modulus always lands in `0..<m`:

```sleigh
{{#include ../examples/ch23/clock.slg:negative}}
```

To test whether two things are at the same place on the ring, compare `(x - y) % m` with 0, as `same` does. Comparing `x % m == y % m` works too, but the first form is what the algebra later in this chapter uses.

Things numbered from 1 are the commonest source of error. Shift down to 0-based, wrap, shift back:

```sleigh
{{#include ../examples/ch23/clock.slg:onebased}}
```

### What does not survive

```sleigh
{{#include ../examples/ch23/clock.slg:cannot}}
```

Once a number has been reduced you have thrown away its size. Anything that depends on size is gone: comparison, `max`, floor division, the number of digits. Division is gone too, since 6 and 14 are the same number modulo 8 and their halves are not. And you may not cancel a common factor from both sides unless that factor shares nothing with the modulus.

One thing about the original number does survive, and it is the most useful:

```sleigh
{{#include ../examples/ch23/clock.slg:divisibility}}
```

Reducing modulo `m` keeps the remainder modulo every divisor of `m`. That is why "tested only for divisibility by 3, 7, 11 and 13" lets you work modulo 3003, and why a test against 5 is ruined by the same reduction.

## Numbers you cannot keep

Here is that idea at work.

> A brewer tracks a yeast count. On odd hours the count squares. On even hours it is multiplied by 17 and 3 is added. Three sieves catch the hours at which the count divides by 6, by 10, or by 15. How many catches are there in the first 100,000 hours?

```sleigh
{{#include ../examples/ch23/remainder.slg:grow}}
```

Squaring doubles the number of digits. After 24 hours the count has 6,311 digits, after 44 hours the exact run takes a second, after 50 hours 14 seconds, and by 56 hours it does not finish in two minutes. A hundred thousand hours is not on the table.

But the count is only ever *tested for divisibility*, and only built with `+` and `*`. So keep it modulo the lcm of the sieves:

```sleigh
{{#include ../examples/ch23/remainder.slg:tests}}
```

The reduced run does 100,000 hours in about 0.3 seconds. Any common multiple of the sieves works as the modulus, and the lcm is the smallest. A modulus that one of the sieves does not divide gives wrong answers without complaint.

The trick has a precondition that is easy to miss: every operation in the process must be one that survives reduction. Add a single rule that is not `+`, `-` or `*` and it fails:

```sleigh
{{#include ../examples/ch23/remainder.slg:breaks}}
```

Before reducing, read every rule in the puzzle and check for a division, a comparison or a "largest of". If there is one, you need a different idea, such as tracking the count's factors instead.

## Cycles that line up

Several things repeat, each with its own period, and the puzzle asks when they coincide. If they all start together at time 0, they next coincide at the lcm of the periods:

```sleigh
{{#include ../examples/ch23/align.slg:together}}
```

Not the product: 4, 6 and 10 share factors, and 240 is four times too late.

When each has its own starting offset, each gives a condition of the form `t % m == r`, and the question is which `t` satisfies them all. Take two: `t % 4 == 1` and `t % 9 == 5`. The numbers satisfying the first are 1, 5, 9, 13 and so on, in steps of 4. Walk along them until one satisfies the second.

```sleigh
{{#include ../examples/ch23/align.slg:byhand}}
```

Two things to notice. The walk takes at most `m2` steps, because the remainders modulo `m2` must repeat by then. And the answer is itself a single condition of the same form, `t % 36 == 5`: one congruence in, one congruence out. That is the Chinese remainder theorem, and it is why any number of conditions can be folded into one.

The walk can be replaced by algebra. Every `t` satisfying the first condition is `r1 + m1 * k` for some `k`. Put that into the second condition and you have an equation in `k` alone, `m1 * k == r2 - r1` modulo `m2`. This is a *linear congruence*, and it is worth solving once in general.

## Linear congruences and inverses

To solve `a * x == b` modulo `m` you want to divide by `a`. The inverse of `a` is the number that does it: `a * inverse == 1` modulo `m`.

```sleigh
{{#include ../examples/ch23/linear.slg:inverse}}
```

An inverse exists exactly when `a` and `m` share no factor. With a prime modulus every non-zero residue has one, which is why puzzle authors like primes. For a prime there is also a formula, from Fermat's little theorem: `a ** (p - 1)` is 1 modulo `p`, so `a ** (p - 2)` is the inverse of `a`.

```sleigh
{{#include ../examples/ch23/linear.slg:fermat}}
```

The built-in `inverse(a) mod(m)` uses Euclid's algorithm and works for any modulus where an inverse exists. Use it. The Fermat form is worth recognising because you will see it in other people's solutions, and worth distrusting because it is silently wrong for a composite modulus.

When `a` and `m` do share a factor `g`, the equation `a * x == b` is not hopeless. If `g` does not divide `b` there is no answer. If it does, divide all three of `a`, `b` and `m` by `g`. Now `a` is invertible, and you get one answer modulo `m // g`, which is `g` answers modulo `m`.

```sleigh
{{#include ../examples/ch23/linear.slg:solve}}
```

With that, merging two congruences is a few lines, and it copes with moduli that share factors:

```sleigh
{{#include ../examples/ch23/align.slg:merge}}
```

Moduli 4 and 6 give a combined period of 12, their lcm. And two conditions can contradict each other: `t % 4 == 1` makes `t` odd, `t % 6 == 4` makes it even. With coprime moduli that cannot happen, and there is always exactly one answer per period.

```sleigh
{{#include ../examples/ch23/align.slg:fold}}
```

`crt` is the built-in fold. It takes `(remainder, modulus)` pairs and returns the combined pair, or `()` when the conditions clash. It gives the smallest non-negative answer. For the first answer at or after some moment, step forward:

```sleigh
{{#include ../examples/ch23/align.slg:after}}
```

## Puzzle: the bell towers

> Every tower in the valley has one bell. A line `bell every P first F` means the bell first rings at minute F and then every P minutes. The towers are listed in groups separated by blank lines, and each group is a peal.
>
> 1. At which minute do all the bells of the first peal first ring together?
> 2. Some peals never ring together at all. For each peal that does, find the first minute. Add those minutes up.

```text
bell every 4 first 1
bell every 6 first 3
bell every 5 first 2

bell every 4 first 1
bell every 6 first 2

bell every 2520 first 1829
bell every 3003 first 2774
bell every 3211 first 2046
bell every 4199 first 2787
bell every 65537 first 17920
```

The first peal rings together at minute 57. The second never does. The third does at minute 61,803,398,874,989, so the second answer is 61,803,398,875,046.

Part 1 is a direct translation, and you should write it, because it will check part 2:

```sleigh
{{#include ../examples/ch23/bells.slg:parse}}
```

```sleigh
{{#include ../examples/ch23/bells.slg:slow}}
```

The tells for part 2 are "every", "first minute that all of them", and periods in the thousands. The third peal's periods have an lcm of 99,167,419,030,680, about 10¹⁴. The minute-by-minute search checks about 800,000 minutes a second here, so reaching the answer would take two and a half years. And on the second peal it would never stop, since `find` on an endless range has no way to say "never".

Each bell is one congruence, `t == first` modulo `period`:

```sleigh
{{#include ../examples/ch23/bells.slg:fast}}
```

The last two lines of `together` matter. `crt` returns the smallest non-negative solution, which may be earlier than some bell's first ring. A bell does not ring before it starts, so step forward to the first solution that is not before the latest start.

```sleigh
{{#include ../examples/ch23/bells.slg:tests}}
```

The whole of part 2 runs in well under a millisecond. The last test compares the two versions on 240 small peals, which is how the late-start rule above was found to be necessary.

## When the puzzle hides the period

The bells announce their periods. More often you are given a machine and must discover that it cycles.

> Each clockwork bird has a dial. Every second a dial showing `x` moves to `(x * x + add) % wheel`. A bird sings while its dial shows a multiple of 40. At which second do all the birds first sing together?

```sleigh
{{#include ../examples/ch23/cycles.slg:bird}}
```

A dial has finitely many values and its next value depends only on the current one, so it must eventually revisit a value, and from then on it repeats exactly. To find where, remember when each value was first seen:

```sleigh
{{#include ../examples/ch23/cycles.slg:byhand}}
```

`cycle(iterate(start, step))` is the builtin for this and returns the same pair, `(tail, length)`. It uses a method that stores no states, which matters when the state is large (see Simulation and cycles).

The pair has two numbers, and forgetting the first is the classic mistake. The dial does not loop back to its starting value. It runs through `tail` values that never recur and then enters a loop of `length`. The first bird below has a tail of 10 seconds before its loop of 38.

So a bird's singing seconds come in two kinds. Those in the tail happen once. Those in the loop recur every `length` seconds. And there may be several of each: a bird can sing at more than one point of its loop.

```sleigh
{{#include ../examples/ch23/cycles.slg:summary}}
```

One simulation of `tail + length` seconds per bird has captured its entire future. `singsAt` answers for any second, however distant.

Now combine. Up to the moment the last bird enters its loop there are few seconds, so check each. After that every bird is periodic, and each choice of one loop position per bird is a system of congruences for `crt`. Try every choice and keep the earliest.

```sleigh
{{#include ../examples/ch23/cycles.slg:chorus}}
```

```sleigh
{{#include ../examples/ch23/cycles.slg:slow}}
```

```sleigh
{{#include ../examples/ch23/cycles.slg:tests}}
```

The first test is the trap in miniature: the first two birds sing together at second 7, while both are still in their tails. A solution that goes straight to `crt` reports 382, which is a real coincidence but not the first.

For the five birds the loops are 38, 29, 49, 25 and 73 seconds, and the answer is second 2,845,746. The simulation takes 21 seconds to find it. The summary version takes 0.16. With loops in the thousands the simulation would be out of reach and the other would hardly change.

The number of choices is the product of the birds' loop positions, six here. If every bird sang at fifty points of its loop this would blow up, and you would need to merge birds two at a time, keeping sets of residues.

## Follow one item

A different disguise. Something is rearranged by a fixed list of rules, the list is applied an absurd number of times, and you are asked about one position.

Moving everything is hopeless when the ring has 10¹⁴ places. But you were asked about one item, and one item can be followed if you can say where a single rule sends position `x`. Very often the answer has the form `a * x + b` modulo the size:

| The rule | Where the item at `x` goes | `(a, b)` |
|---|---|---|
| rotate everything `k` places on | `x + k` | `(1, k)` |
| reverse the whole ring | `-x - 1` | `(-1, -1)` |
| reflect about place `h` | `2h - x` | `(-1, 2h)` |
| the item at `x` moves to `k * x` | `k * x` | `(k, 0)` |

A map of this form is called affine. Number theory used such maps on a value passing through machines. Here the value is a *position*, which is the step people miss: the rules talk about moving a million things, and the arithmetic talks about one number.

## Puzzle: the cloakroom carousel

> A cloakroom has a ring of `n` hooks, numbered from 0, and at opening time coat `i` hangs on hook `i`. Each evening the attendants work through the same list of instructions:
>
> - `turn k`: the ring turns, and every coat ends up `k` hooks further on (back, if `k` is negative).
> - `mirror h`: the ring is reflected about hook `h`. The coat on hook `h + d` goes to hook `h - d`.
> - `stretch k`: the coat on hook `x` is moved to hook `k * x`, wrapping round the ring. `k` never shares a factor with `n`, so no two coats collide.
>
> 1. With 10,007 hooks, on which hook does coat 2026 hang after one evening?
> 2. The grand cloakroom has 100,000,000,000,031 hooks, and the list is worked through on 10¹⁵ evenings in a row. Which coat is then on hook 2026?

```text
turn 3
stretch 7
mirror 4
turn -2
stretch 5
mirror 0
```

The answers are 936 and 43,799,293,280,828.

Every instruction is an affine map, so parsing produces pairs:

```sleigh
{{#include ../examples/ch23/carousel.slg:parse}}
```

The honest simulation moves every coat. It is the reference to test against, on a ring small enough to print:

```sleigh
{{#include ../examples/ch23/carousel.slg:slow}}
```

Part 1 needs only one coat:

```sleigh
{{#include ../examples/ch23/carousel.slg:follow}}
```

Part 2 has two obstacles. The first is 10¹⁵ evenings. Doing one map after another gives a map of the same form:

```sleigh
{{#include ../examples/ch23/carousel.slg:compose}}
```

So a whole evening collapses into one pair, and then the evening can be repeated by squaring. This is the method of `pow(b, e) mod(m)`, applied to the map and not to a number: `f` applied `k` times is `f` applied `k // 2` times, twice, and once more if `k` is odd. Fifty squarings cover 10¹⁵.

```sleigh
{{#include ../examples/ch23/carousel.slg:power}}
```

The second obstacle is the direction of the question. `follow` answers "where does coat c end up?". Part 2 asks "which coat ends up on hook h?", which is the inverse map. Solve `y = a * x + b` for `x`:

```sleigh
{{#include ../examples/ch23/carousel.slg:undo}}
```

It needs the inverse of `a`, which exists because every `stretch` is coprime to `n`. Here `n` is prime, so that is guaranteed.

```sleigh
{{#include ../examples/ch23/carousel.slg:parts}}
```

```sleigh
{{#include ../examples/ch23/carousel.slg:tests}}
```

Look at the three tests on eleven hooks. Coat 3 ends on hook 4, and hook 3 holds coat 8. Those are different questions with different answers, and mixing them up is the most common wrong submission for this kind of puzzle. Decide which one you are asked, and test both on the small ring.

On timing: moving all the coats costs 8 ms per instruction on 10,007 hooks and cannot be started on 10¹⁴. Following one coat evening by evening manages about 800,000 evenings a second, so 10¹⁵ evenings would take 38 years. The composed and squared map takes under a millisecond.

If a rule is not affine (say, "swap each pair of neighbours"), this method does not apply as it stands. Track the one position through each rule anyway, and look for a period in where it goes.

## Recurrences for a huge N

The same squaring works on anything that composes. A sequence in which each term is a fixed combination of the previous few is a *linear recurrence*:

> Each season, every pair of rabbits has three litters and every pair that was young last season has two more: `r(n) = 3 * r(n - 1) + 2 * r(n - 2)`. How many pairs after 10¹⁸ seasons, modulo 1,000,000,007?

```sleigh
{{#include ../examples/ch23/recurrence.slg:slow}}
```

One season turns the pair `(r(n), r(n - 1))` into `(3 * r(n) + 2 * r(n - 1), r(n))`. That is a 2 × 2 matrix acting on a column, and running `n` seasons is the matrix to the power `n`:

```sleigh
{{#include ../examples/ch23/recurrence.slg:matrix}}
```

```sleigh
{{#include ../examples/ch23/recurrence.slg:fast}}
```

```sleigh
{{#include ../examples/ch23/recurrence.slg:tests}}
```

The loop does a million seasons in 0.8 seconds, so 10¹⁸ would take 25,000 years. The matrix version takes a few milliseconds. For a recurrence reaching back `k` terms the matrix is `k` × `k` and each multiplication costs `k³`, which stays cheap up to `k` of fifty or so.

The tell is "after N steps" with a huge N and an update rule that only adds and scales earlier values. Counts of paths of length N in a small graph are the same thing, with the adjacency matrix.

## Counting modulo a prime

"Give the answer modulo 1,000,000,007" signals a count too large to print. Sums and products reduce as you go. The trouble is division, and counting formulas are full of it: `n choose k` is `n! / (k! (n - k)!)`. Modulo a prime, division by `k!` becomes multiplication by its inverse.

When there are many binomials to compute, tabulate the factorials and their inverses once:

```sleigh
{{#include ../examples/ch23/counting.slg:tables}}
```

Only one inverse is computed. The rest follow by walking down, since `1 / (i - 1)!` is `i / i!`. After that every binomial is two multiplications.

```sleigh
{{#include ../examples/ch23/counting.slg:tests}}
```

Is this needed in Sleigh, where the exact binomial cannot overflow? For one binomial, hardly: the exact `200,000 choose 100,000`, a number of 60,000 digits, takes 1.4 seconds, and the table for it 0.23. But a dynamic programme that needs a binomial in every cell would pay that 1.4 seconds a thousand times over, against a microsecond per lookup. And if the count comes from a long recurrence instead of a formula, exact values grow until every addition is slow. Reduce as you go.

This only works while `n` is below the prime, so that no factorial in the table is a multiple of it.

## How many times was it applied?

Powers are easy to compute modulo `m` and hard to undo. Given `base`, `target` and `m`, the *discrete logarithm* is the `n` with `base ** n == target`. A puzzle reaches it by asking how many times a multiplying step was applied.

The direct way multiplies until the target appears:

```sleigh
{{#include ../examples/ch23/dlog.slg:slow}}
```

That is a million multiplications in 0.7 seconds, fine for a modulus up to 10⁷ or so. Baby-step giant-step takes the square root of that work, by a meet in the middle (see Combinatorics and brute force). Write `n` as `i * s - j` with `s` near the square root of `m`. Then `base ** (i * s)` must equal `target * base ** j`. Tabulate the right side for every `j`, then try each `i` on the left.

```sleigh
{{#include ../examples/ch23/dlog.slg:bsgs}}
```

```sleigh
{{#include ../examples/ch23/dlog.slg:tests}}
```

| Modulus near | Table entries | Time |
|---|---|---|
| 10⁹ | 32,000 | 0.16 s |
| 10¹⁰ | 100,000 | 0.29 s |
| 10¹² | 1,000,000 | 2.4 s |
| 10¹⁴ | 10,000,000 | too much memory to be comfortable |

So the method tops out around 10¹² to 10¹³ in Sleigh. Beyond that no general fast method exists, which is the fact a good deal of cryptography stands on. A puzzle with a larger modulus has some other structure for you to find. This version also requires `base` and `m` to share no factor.

## Pitfalls

- **Reducing the exponent.** `2 ** 100 % 7` is not `2 ** (100 % 7) % 7`.
- **Reducing, then comparing or dividing.** Size is gone after `%`.
- **The wrong modulus.** It must be a multiple of everything you will test divisibility by.
- **lcm against product.** Periods that share factors line up at the lcm.
- **Forgetting the tail.** `cycle` gives `(tail, length)`. Events in the tail happen once and never join a congruence.
- **Forgetting the late start.** The smallest solution of the congruences may come before one of the things has begun.
- **Assuming one event per loop.** A machine may hit its target at several points of its loop.
- **Position of item against item at position.** They are inverse maps.
- **Composing in the wrong order.** "f then g" is `g(f(x))`. Test `then` against the step-by-step version.
- **Counting from 1.** Shift to 0, wrap, shift back.
- **Fermat's inverse with a composite modulus.** Use `inverse`, and check `gcd(a, m) == 1` if the modulus is not prime.
- **No check.** Every fast version in this chapter sits beside a slow one that agrees with it on small inputs. Without that you cannot tell a correct answer from an off-by-one a trillion steps out.

## Is this modular?

Ask, in this order:

1. Is anything arranged in a ring, or does anything repeat on a schedule? Name the modulus.
2. Is a number in the input or the question far too large to loop over? Then the loop is not the solution.
3. Does the question ask only for a remainder, a divisibility test, or a position on the ring? Then you may reduce. Check every rule for division and comparison first.
4. Are several periodic things asked to coincide? Together from the start: lcm. Each with an offset: one congruence each, then `crt`.
5. Are the periods not given? Simulate each part alone until it repeats, and record the tail, the length, and when the event happens in each.
6. Is a rearrangement repeated? Follow one position, write each rule as `a * x + b`, compose, and raise to the power by squaring. Invert if the question runs backwards.
7. Does each step only add and scale earlier values? It is a linear recurrence: matrix power.
8. Is the count asked for modulo a prime? Reduce throughout and turn division into multiplication by an inverse.

## Exercises

1. Children sit in a circle on seats numbered 1 to n. A parcel starts at seat s and each round moves on k seats (k may be negative). Write `seatAfter(start, k, rounds, n)` for a number of rounds too large to simulate, and check it against a simulation.
2. Three ferries leave a harbour: every 12 minutes from minute 5, every 18 from minute 11, every 30 from minute 17. When are all three first in together? When is the next time after that? Change one starting minute so that they never meet, and have your function report it.
3. One clockwork bird from this chapter sings many times. Write `kthSong(start, add, wheel, k)`: the second at which it sings for the k-th time, for k up to 10¹². Mind the songs in the tail.
4. In the cloakroom you do not have the instruction list. You only saw that after one evening coat 0 hung on hook 9 and coat 1 on hook 0, on a ring of 11 hooks. Recover the evening's map and say where coat 3 went, and which coat ended on hook 4.
5. Using factorial tables modulo 1,000,000,007, count the ways to share n identical sweets among k children, and the ways in which every child gets at least one.
6. A counter shows a seed. Each press multiplies it by 7 modulo 1,000,003. Given the seed and what the counter shows now, find the number of presses.
