# Number theory

Some puzzles cannot be simulated. The answer is the 10^18th state, or the first second at which six independent cycles agree, or a count so large that no loop will reach it before you land. The statement usually tells you so: a small example you can step through by hand, then a real input with numbers fifteen digits long.

These puzzles are solved with arithmetic rather than search. This chapter collects the arithmetic: remainders, gcd and lcm, modular inverses, the Chinese remainder theorem, primes and divisors, bits, closed-form sums, and repeated squaring. Sleigh has builtins for most of it. Each is shown hand-written first, because the puzzle in front of you is often a variation that the builtin does not quite fit.

## Integers do not overflow

There is one integer type and it grows as needed. You never choose a width and you never check for overflow.

```sleigh
{{#include ../examples/ch14/bigints.slg:big}}
```

This changes how you write number theory. In most languages a modular product needs care so that `a * b` fits in a machine word before the `%`. Here it just works, whatever the modulus. The cost is speed: arithmetic on numbers of thousands of digits is slower than on small ones, so you still reduce when you can. You do it to stay fast, though, not to stay correct.

## Remainders that wrap the right way

`//` rounds down and `%` takes the sign of the modulus. For a positive modulus `m`, `a % m` is always in `0..<m`, also for negative `a`, and `(a // m) * m + a % m == a` always holds.

```sleigh
{{#include ../examples/ch14/bigints.slg:floor}}
```

That is exactly what a wrapping dial needs. Stepping backwards past zero comes out on the far side with no special case:

```sleigh
{{#include ../examples/ch14/bigints.slg:dial}}
```

Puzzles like to number things from 1. Shift to 0-based, wrap, shift back:

```sleigh
{{#include ../examples/ch14/bigints.slg:onebased}}
```

Floor division is the other half of the same fact: `//` counts whole turns, and it counts them correctly in both directions.

```sleigh
{{#include ../examples/ch14/bigints.slg:laps}}
```

## gcd, lcm and cycles that line up

Euclid's algorithm rests on one observation: anything that divides both `a` and `b` also divides `a % b`. So replace the pair `(a, b)` by `(b, a % b)` until the remainder is zero. The number of steps is proportional to the number of digits.

```sleigh
{{#include ../examples/ch14/cycles.slg:euclid}}
```

`gcd` and `lcm` are builtins. The pattern to recognise is several things that each repeat with their own period and all start together. They next coincide at the lcm of the periods, and `reduce(lcm)` folds a whole list:

```sleigh
{{#include ../examples/ch14/cycles.slg:align}}
```

The same pattern hides in graph puzzles: several walkers each go round a loop of their own. Find each loop length by simulation (the chapter Simulation and cycles has `cycle`), then take the lcm. Check first that every walker really is at its target at time zero of its loop. If they have different offsets, you need the Chinese remainder theorem below.

gcd also turns up in geometry. A step of `(dx, dy)` passes through `gcd(dx, dy) - 1` lattice points on the way, and dividing by the gcd gives the smallest step in that direction, which is how you test whether two points lie on the same line of sight.

```sleigh
{{#include ../examples/ch14/cycles.slg:slope}}
```

## Working modulo m

Addition, subtraction and multiplication all commute with `%`: you may reduce before, after, or at every step, and the final remainder is the same. Everything in this section follows from that.

Suppose a puzzle only ever asks whether a growing number is divisible by 7, 11 or 13. Then you only need the number modulo something that all three divide: their lcm, 1001. Reducing modulo 1001 after each step changes none of the divisibility tests.

```sleigh
{{#include ../examples/ch14/modular.slg:gates}}
```

The exact version squares the tally every round, so its length doubles: twelve rounds give a number of a few thousand digits, forty would exhaust your memory. The reduced version never holds anything above a million. The signs to look for are a value that grows without bound and a question that only tests it against a fixed set of divisors. Note what does not survive reduction: comparisons (`<`), floor division, and tests against a divisor that does not divide your modulus.

### Powers

`pow(b, e)`, also written `b ** e`, is exact and therefore only usable for modest exponents. `pow(b, e) mod(m)` reduces as it goes and takes an exponent of any size. The method is square-and-multiply: `b` to the power `e` is the square of `b` to the power `e // 2`, times one more `b` if `e` is odd, so the work is one step per bit of the exponent.

```sleigh
{{#include ../examples/ch14/modular.slg:powmod}}
```

### Division

There is no division modulo `m`, but there is often the next best thing. The inverse of `a` modulo `m` is the number `x` with `a * x % m == 1`. Multiplying by `x` undoes multiplying by `a`, so it plays the part of `1 / a`.

```sleigh
{{#include ../examples/ch14/modular.slg:inverse}}
```

An inverse exists exactly when `gcd(a, m) == 1`. With a prime modulus that covers everything except multiples of the prime, which is why puzzle authors pick primes. `inverse(a) mod(m)` raises an error when there is none.

Where the inverse comes from is worth seeing once. Euclid's algorithm, run backwards, expresses the gcd as a combination of its inputs: `a * x + b * y == gcd(a, b)`. If the gcd of `a` and `m` is 1, that reads `a * x + m * y == 1`, and modulo `m` the second term vanishes.

```sleigh
{{#include ../examples/ch14/modular.slg:egcd}}
```

A note on syntax: `inverse(a) mod(m)` is a single call with a labelled second argument, so `x * inverse(a) mod(m) % m` parses the way you would hope.

## The Chinese remainder theorem

You know `t % 3 == 2`, `t % 5 == 3` and `t % 7 == 2`. What is `t`? The theorem says that when the moduli share no factors there is exactly one answer below their product, here 105, and the answers repeat with that period.

The first way to find it is a search with a growing stride. Satisfy the first condition. Then step by the first modulus, which keeps it satisfied, until the second holds too. Then step by the lcm of both, and so on.

```sleigh
{{#include ../examples/ch14/crt.slg:sieve}}
```

Each condition costs at most `m` steps, so this is fast as long as every modulus is small, however large the product becomes. It also copes with moduli that share factors. Its weakness is that it loops forever when no answer exists, and that it crawls when a single modulus is in the millions.

The second way replaces the inner loop by a formula. Every number satisfying the first condition is `r1 + m1 * k`. Substitute that into the second, `r1 + m1 * k == r2` modulo `m2`, and solve for `k` by dividing by `m1`, which is to say multiplying by its inverse:

```sleigh
{{#include ../examples/ch14/crt.slg:formula}}
```

That is the builtin, `crt`, almost line for line. It returns the smallest non-negative solution and the combined modulus.

```sleigh
{{#include ../examples/ch14/crt.slg:builtin}}
```

`crt` also accepts moduli that share factors. Then an answer need not exist: `t % 4 == 1` makes `t` odd and `t % 6 == 4` makes it even. In that case `crt` returns `()`, and otherwise the combined modulus is the lcm rather than the product. `merge2` above cannot do this, because `m1` has no inverse modulo `m2` when they share a factor; the exercises ask for the general merge.

If the puzzle wants the first solution at or after some moment rather than the first of all, wrap once more:

```sleigh
{{#include ../examples/ch14/crt.slg:after}}
```

## Puzzle: The Lap Counter

> Each reindeer trains on a circular track of its own. A track has `n` marker posts, numbered from 0, and post 0 is the gate. A reindeer starts at post `start` and runs forward `speed` posts every second.
>
> Part 1: the trainer's notes on speed are unreliable. Assume every reindeer moves one post per second. After how many whole seconds are all of them at their gates at once for the first time?
>
> Part 2: use the speeds.

```text
track 5 start 2 speed 3
track 7 start 3 speed 2
track 11 start 9 speed 4
track 13 start 1 speed 6
```

The answers for this example are 1663 and 4461.

Parsing is one pattern:

```sleigh
{{#include ../examples/ch14/laps.slg:parse}}
```

The statement translates directly into a search over seconds. Write it, because it is one line and it will check the clever version:

```sleigh
{{#include ../examples/ch14/laps.slg:slow}}
```

For part 1 a reindeer is at its gate when `(start + t) % n == 0`, that is when `t % n == -start % n`. Floor `%` gives the non-negative remainder at once. One congruence per reindeer, and the tracks have coprime lengths, so `crt` finishes the job:

```sleigh
{{#include ../examples/ch14/laps.slg:part1}}
```

Part 2 asks for `(start + speed * t) % n == 0`. Move `start` across and divide by `speed`: `t` is `-start / speed` modulo `n`, where dividing means multiplying by the inverse.

```sleigh
{{#include ../examples/ch14/laps.slg:part2}}
```

```sleigh
{{#include ../examples/ch14/laps.slg:tests}}
```

The simulation needs 4461 iterations here. On five tracks of about a million posts each, the answer has thirty digits. No loop gets there, and the arithmetic version takes the same few microseconds as before:

```sleigh
{{#include ../examples/ch14/laps.slg:big}}
```

## Primes and divisors

Trial division is the method to know by heart: a composite `n` has a divisor no larger than its square root, so that is as far as you need to look.

```sleigh
{{#include ../examples/ch14/primes.slg:trial}}
```

In an interpreter running about a million operations a second, that is comfortable up to around 10^10 for a single number and painful beyond. The builtins are native and go much further: `primes(n)` is a sieve returning every prime up to `n`, `isPrime` is exact for any size you will meet, `factorize` gives `(prime, exponent)` pairs, and `divisors` lists every divisor in order.

```sleigh
{{#include ../examples/ch14/primes.slg:builtins}}
```

`factorize` is still trial division underneath. It is quick when all but the largest prime factor are small, and it will hang on a product of two fifteen-digit primes. No puzzle expects you to factor one of those.

Two functions fall straight out of the factorisation. A divisor of `n` picks, for each prime `p` with exponent `e`, a power from `0` to `e`: that is `e + 1` choices per prime, so the number of divisors is the product of the `e + 1`. The sum of all divisors factors the same way, into a product of geometric series `1 + p + ... + p^e`.

```sleigh
{{#include ../examples/ch14/primes.slg:sigma}}
```

```sleigh
{{#include ../examples/ch14/primes.slg:perfect}}
```

## Puzzle: The Tile Orders

> The workshop lays rectangular floors. An order is a number of square tiles, and all of them must be used, in a rectangle `w` wide and `h` long with `w <= h`. The input lists one order per line.
>
> Part 1: how many different floor shapes are possible, summed over all orders?
>
> Part 2: the apprentice lays out every possible shape of every order and runs edging strip around each. A `w` by `h` floor takes `2 * (w + h)` of strip. How much strip in total?

```text
12
36
97
5040
```

The answers are 39 and 39134.

A shape is a divisor `w` together with its partner `n // w`, and `w <= h` means `w * w <= n`.

```sleigh
{{#include ../examples/ch14/tiles.slg:shapes}}
```

```sleigh
{{#include ../examples/ch14/tiles.slg:part1}}
```

Part 2 can be done by listing too:

```sleigh
{{#include ../examples/ch14/tiles.slg:listed}}
```

But look at what is being added. Across all shapes of one order, every divisor appears exactly once as a `w` or an `h`, so the total of `w + h` is the sum of the divisors, and the strip is twice that. The one exception is a square floor: its side is a single divisor used as both width and height, so it must be counted once more. The same pairing says the number of shapes is half the number of divisors, rounded up.

```sleigh
{{#include ../examples/ch14/tiles.slg:formula}}
```

```sleigh
{{#include ../examples/ch14/tiles.slg:tests}}
```

The last two tests are an order of 25! tiles. It has 340,032 divisors; the formulas need only its nine prime factors.

## Digits, bases and bits

`digits(n)` gives the decimal digits, `base(n, b)` writes a number in base 2 to 36 as a string, and `int(s) base(b)` reads one back.

```sleigh
{{#include ../examples/ch14/digits.slg:digits}}
```

Bases above 36, or mixed units, need the loop that the builtins hide: the last digit is `n % b`, and the rest is `n // b`.

```sleigh
{{#include ../examples/ch14/digits.slg:tobase}}
```

The bit operators are `&`, `|`, `^` (exclusive or), `<<` and `>>`. They work on integers of any size, and `0b1010` and `0xff` are literals. As in C, `&` and `|` bind more loosely than `==`, so a comparison needs brackets around them.

```sleigh
{{#include ../examples/ch14/digits.slg:ops}}
```

The most useful view of a binary number in puzzles is as a set of small integers: bit `i` is set when `i` is in the set. Union, intersection and symmetric difference are then single operations, and the whole set is one number, which makes it a compact part of a search state.

```sleigh
{{#include ../examples/ch14/digits.slg:bitset}}
```

Do not overdo it. Sleigh has real sets, `#[0, 2, 5]`, with `+`, `-` and `&`, and they are values too. Reach for bitmasks when you want to enumerate: counting from `0` up to `(1 << n) - 1` visits every subset of `n` things exactly once.

```sleigh
{{#include ../examples/ch14/digits.slg:subsets}}
```

Exclusive or has one more trick, because `x ^ x == 0` and the order does not matter:

```sleigh
{{#include ../examples/ch14/digits.slg:xor}}
```

## Sums without loops

When part 2 multiplies a count by a billion, a loop that adds one term at a time is over. A handful of closed forms covers most cases.

```sleigh
{{#include ../examples/ch14/series.slg:tri}}
```

```sleigh
{{#include ../examples/ch14/series.slg:arith}}
```

Use `//` in these, not `/`: the product is always even, so nothing is lost, and the result stays an integer.

A geometric series multiplies by a fixed ratio each term. Its sum has a division in it, which under a modulus becomes an inverse:

```sleigh
{{#include ../examples/ch14/series.slg:geo}}
```

```sleigh
{{#include ../examples/ch14/series.slg:squares}}
```

Counting multiples in a range is a subtraction of two floor divisions, and floor semantics make it right for negative bounds as well:

```sleigh
{{#include ../examples/ch14/series.slg:between}}
```

## Puzzle: The Stamping Line

> A serial number passes down a line of stamping machines. All arithmetic is modulo `m`, the number of serials the counter can show. `add n` adds `n`, `mul n` multiplies by `n`, and `neg` replaces `x` by `-x`.
>
> Part 1: serial 2026 goes down the whole line 10^18 times. What comes out?
>
> Part 2: which serial must go in for 2026 to come out after 10^18 passes?

```text
mul 3
add 4
neg
add 10
mul 5
```

With `m = 1000000000039`, part 1 is 578986289698. The tests check part 2 by feeding that number back in and expecting 2026.

Every machine is a function of the form `x -> a * x + b`. Feed one such function into another and you get `c * (a * x + b) + d`, which is `(a * c) * x + (b * c + d)`: the same form again. So any chain of machines, however long, collapses into a single pair `(a, b)`.

```sleigh
{{#include ../examples/ch14/stamps.slg:parse}}
```

```sleigh
{{#include ../examples/ch14/stamps.slg:compose}}
```

That handles one pass. For 10^18 passes, use the idea behind `pow mod`, applied to functions instead of numbers. Running `f` for `n` passes is running it for `n // 2` passes twice, and once more if `n` is odd. All it needs is a way to combine two things and a do-nothing element, here `(1, 0)`.

```sleigh
{{#include ../examples/ch14/stamps.slg:power}}
```

Part 2 runs the line backwards. Solving `y = a * x + b` for `x` gives `x = (y - b) / a`, which is another pair, and needs the inverse of `a`. The modulus is prime, so it exists.

```sleigh
{{#include ../examples/ch14/stamps.slg:undo}}
```

```sleigh
{{#include ../examples/ch14/stamps.slg:parts}}
```

Test against the plain simulation on a small modulus, where a mistake in `then` shows at once:

```sleigh
{{#include ../examples/ch14/stamps.slg:tests}}
```

Keep `times` in mind as a shape. Anything with an associative "do this, then that" can be raised to a huge power the same way: permutations, and the matrices of the next chapter.

## The smallest n such that

When a condition is false for small `n` and true for every `n` from some point on, the turning point can be found in about `log2` of the range evaluations. `bisect(lo, hi) { ok(it) }` returns the smallest `n` in `lo..hi` for which the block holds.

```sleigh
{{#include ../examples/ch14/search.slg:bisect}}
```

With no upper bound to hand, double a guess until the condition holds:

```sleigh
{{#include ../examples/ch14/search.slg:bound}}
```

Bisecting for the last `n` where something still holds is the same search with the condition negated, minus one:

```sleigh
{{#include ../examples/ch14/search.slg:isqrt}}
```

`bisect` trusts you about monotonicity. Give it a condition that flickers and it returns some turning point, quietly, and not necessarily the first.

A hash is the opposite case. "Find the first number whose MD5, appended to a key, starts with zeros" has no structure to exploit, by design. You try every candidate.

```sleigh
{{#include ../examples/ch14/search.slg:mine}}
```

`md5` is native, but the loop around it is interpreted: expect roughly a million hashes a second. Each extra zero multiplies the work by sixteen, so five zeros take about a second and six take about a quarter of a minute. Seven is a job for another language.

## Pitfalls

- `&` and `|` need brackets next to a comparison: `(mask & 1) == 1`.
- `pow(b, e)` or `b ** e` with a large `e` tries to build the whole number. Add `mod(m)` whenever you only need a remainder.
- `/` gives an exact fraction. For whole-number formulas such as `n * (n + 1) // 2`, use `//`.
- Reducing modulo `m` preserves `+`, `-` and `*`, and divisibility by factors of `m`. It does not preserve `<`, `//`, or bit operations.
- `inverse(a) mod(m)` is an error unless `gcd(a, m) == 1`. `crt` returns `()` when the conditions contradict each other, which can only happen when moduli share a factor: check for it before taking the result apart.
- Taking the lcm of cycle lengths is only right when all cycles are in phase at time zero. With offsets it is a CRT problem.
- `digits` ignores the sign, and `base` gives lower-case letters.

## Exercises

1. On a ring of `n` positions, write `forward(a, b, n)`, the number of steps forward from `a` to `b`, and `shortest(a, b, n)`, the fewest steps in either direction. They should work when `a` or `b` is far outside `0..<n`.
2. `crt` copes with moduli that share factors. Write your own `crtAny(pairs)` that does the same. It should return `(x, lcm of the moduli)`, or `()` when the conditions contradict each other. Hint: two conditions are compatible exactly when their remainders agree modulo the gcd of their moduli.
3. A row of plants is numbered from 1. One sprinkler reaches every 4th plant, another every 6th, a third every 10th. How many of the first 10^18 plants get wet? Write it for any list of sprinklers.
4. In The Tile Orders, what is the smallest order that can be laid in at least 50 different shapes?
5. A culture triples every minute and then loses 5 cells. It starts with 4. How many cells, modulo 1000000007, are there after 10^15 minutes?

Answers are in the appendix.
