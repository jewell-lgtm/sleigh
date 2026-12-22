# Linear algebra with exact fractions

A surprising number of puzzles are systems of linear equations in costume. Two buttons that each move a pointer by a fixed amount, and a target to hit. Moving objects whose paths may cross. A fence described by its corners, and a question about the area inside. A population whose next generation is a fixed mix of the current one.

The tell is proportionality: everything that happens is "so many of this, plus so many of that". When you see it, stop searching and solve.

Most languages make this awkward, because solving means dividing, and dividing means floating point, rounding, and an `epsilon` you have to guess. Sleigh divides exactly, which removes the whole problem. That is the theme of this chapter.

## Exact fractions

`/` on two integers gives a fraction in lowest terms. If the result is whole, it is an ordinary integer again. Nothing is ever rounded.

```sleigh
{{#include ../examples/ch15/fractions.slg:exact}}
```

`num` and `den` take a fraction apart; `floor`, `ceil` and `round` turn one into an integer. `//` and `%` work on fractions too.

```sleigh
{{#include ../examples/ch15/fractions.slg:parts}}
```

The question puzzles ask again and again is "did that divide evenly?". With exact fractions it is one comparison, and it is right for numbers of any size:

```sleigh
{{#include ../examples/ch15/fractions.slg:whole}}
```

A double has 53 bits of precision, about sixteen digits. The last test above differs from a whole number in its fortieth digit. Floating point would call it whole; a tolerance check would too.

The cost: numerators and denominators can grow during a long calculation, and each operation takes a gcd to stay in lowest terms. For the small systems in puzzles you will not notice.

## Two equations, two unknowns

The system

```text
a * x + b * y == e
c * x + d * y == f
```

has a closed-form solution, Cramer's rule. The number `a * d - b * c` is the determinant. When it is not zero there is exactly one solution, and each unknown is a ratio of two such determinants.

```sleigh
{{#include ../examples/ch15/pumps.slg:cramer}}
```

When the determinant is zero the two equations describe parallel lines: either the same line, with infinitely many solutions, or two lines that never meet. Cramer's rule cannot tell you which. Elimination, later in this chapter, can.

## Puzzle: The Two Pumps

> Each order has two pumps and two tanks. One stroke of pump A adds fixed whole numbers of litres to the first and second tank; so does one stroke of pump B, with its own numbers. Both tanks must end up holding exactly the amounts ordered. No pump's pair of numbers is a multiple of the other's.
>
> Part 1: for every order that can be filled, find the number of strokes. What is the total number of strokes?
>
> Part 2: the amounts were written in the wrong unit. Every tank amount is 10^12 times larger. What is the total now?

```text
A 3 5, B 7 2, tanks 44 25
A 9 4, B 2 8, tanks 50 60
A 17 61, B 84 23, tanks 7870 4296
A 2 1, B 1 3, tanks 1 8
A 5 1, B 1 4, tanks 3 12
```

The answers are 135 and 144687500000000.

It is tempting to search: try every count for A, see whether B can make up the rest. That works for part 1 and is hopeless for part 2. But there is nothing to search for. With `x` strokes of A and `y` of B, the first line says `3 * x + 7 * y == 44` and `5 * x + 2 * y == 25`. Two equations, two unknowns, one solution. The only question is whether that solution is something a pump can do: a whole number of strokes, and not a negative one.

```sleigh
{{#include ../examples/ch15/pumps.slg:strokes}}
```

Each line holds six numbers and nothing else of interest, so `ints` parses it.

```sleigh
{{#include ../examples/ch15/pumps.slg:parts}}
```

```sleigh
{{#include ../examples/ch15/pumps.slg:tests}}
```

Look at what the example exercises. The second order solves to `35/8` and `85/16`: no whole solution, so it is skipped in part 1. Scaled up by 10^12 it becomes whole, and counts in part 2. The fourth solves to `-1` and `3`, which is whole and still impossible. A solution with floating point and a tolerance would have to get all of these right with fifteen-digit targets, and would have no way of knowing whether it had.

## Vectors

Tuples are vectors: `+` and `-` work element by element, and `*` and `/` scale by a number. Division is exact here too, so the components may come out as fractions. `abs` and `sign` apply to each component.

```sleigh
{{#include ../examples/ch15/vectors.slg:ops}}
```

The two products are not built in, and are one line each. The dot product is zero for perpendicular vectors. The 2D cross product is the determinant again: zero for parallel vectors, and its sign says which way you turn going from the first to the second.

```sleigh
{{#include ../examples/ch15/vectors.slg:products}}
```

### Where two paths cross

A point moving in a straight line is a position `p` and a velocity `v`: at time `t` it is at `p + v * t`. Two such paths cross where `p + v * t == q + w * s`. That is two equations (one per coordinate) in the unknowns `t` and `s`. Taking the cross product of both sides with `w` removes `s`, since `cross(w, w)` is zero, and leaves `t` on its own:

```sleigh
{{#include ../examples/ch15/vectors.slg:meet}}
```

Having `t` and `s` as well as the point is what makes the usual follow-up questions easy. "In the future" is `t > 0`. "On this segment" is `0 <= t && t <= 1`. "At the same moment", a true collision, is `t == s`, which with exact fractions is a test you can trust.

A typical question: skaters glide across a square rink, each in a straight line. Count the pairs whose tracks cross inside the rink, at a point that both of them have yet to reach.

```sleigh
{{#include ../examples/ch15/vectors.slg:skaters}}
```

`crossAhead` is a function of its own because of the `return`: inside a block passed to `count`, `return` would leave the enclosing `fn`, not the block.

## Gaussian elimination

Beyond two unknowns, formulas give way to a procedure. Write the system as rows of coefficients with the right-hand side as an extra last column. Then, column by column: find a row with a non-zero entry there, divide that row by the entry so it becomes 1, and subtract multiples of it from every other row to make the rest of the column 0. What remains is the reduced row echelon form, from which the answer can be read directly.

Numerical libraries choose the largest available pivot to keep rounding errors down. Here there are no rounding errors, so the first non-zero entry will do.

```sleigh
{{#include ../examples/ch15/gauss.slg:rref}}
```

```sleigh
{{#include ../examples/ch15/gauss.slg:rreftest}}
```

The pivot columns tell you everything about the solutions:

- If the last column, the right-hand side, is a pivot, some row reads `0 == 1`. There is no solution.
- Otherwise, if every unknown's column is a pivot, there is exactly one solution, sitting in the last column.
- Otherwise the unknowns without a pivot are free: pick any values for them and the rest follow.

```sleigh
{{#include ../examples/ch15/gauss.slg:solve}}
```

```sleigh
{{#include ../examples/ch15/gauss.slg:solvetest}}
```

The number of pivots is the rank: how many of the equations are really independent.

The work is proportional to rows times columns times rows, each step a fraction operation. A 10 by 10 system is instant; 100 by 100 takes a while in an interpreter. To see what exactness buys, here is a matrix that is notorious for losing most of its digits in floating point, solved without losing any:

```sleigh
{{#include ../examples/ch15/gauss.slg:hilbert}}
```

### Whole-number answers and free unknowns

Puzzles add two conditions that linear algebra knows nothing about: the unknowns are counts, so whole and non-negative, and when several answers exist you want the cheapest. Elimination still does most of the work. It tells you which unknowns are free, and expresses every other unknown in terms of them: row `r` reads "pivot unknown equals right-hand side minus the free unknowns times their entries". So search over the free unknowns only, and compute the rest.

```sleigh
{{#include ../examples/ch15/gauss.slg:fewest}}
```

Three ingredients, five mixes that draw on them, and a stock to use up exactly with the fewest batches:

```sleigh
{{#include ../examples/ch15/gauss.slg:fewesttest}}
```

Five unknowns, rank three, so two free unknowns and a search of a few dozen combinations instead of half a million. Be realistic about the limits: the search is the product of the free unknowns' ranges, so four free unknowns each up to 200 is already more than a billion. That needs a real integer programming method, which is outside this book.

## Matrix powers and linear recurrences

A matrix is a list of rows. Multiplication is three nested comprehensions.

```sleigh
{{#include ../examples/ch15/matrix.slg:matmul}}
```

The reason to care: if each step of a process produces new counts that are fixed combinations of the old counts, one step is a matrix, and `n` steps are that matrix to the power `n`. Powers can be computed by repeated squaring, exactly as for numbers and for the `(a, b)` pairs in Number theory. Written once, for anything that can be combined:

```sleigh
{{#include ../examples/ch15/matrix.slg:power}}
```

Fibonacci is the standard example. The pair `(f(n), f(n - 1))` becomes `(f(n) + f(n - 1), f(n))`, which is multiplication by `[[1, 1], [1, 0]]`.

```sleigh
{{#include ../examples/ch15/matrix.slg:fib}}
```

`fib(10_000)` takes about twenty matrix multiplications rather than ten thousand additions, and big integers carry the 2090-digit result. For truly huge `n` the exact value would not fit in memory, and the puzzle will ask for it modulo something. Reduce after every multiplication:

```sleigh
{{#include ../examples/ch15/matrix.slg:mod}}
```

A `k` by `k` multiplication costs `k * k * k` operations, so this is for small state: a handful of counters, not a grid. When the state is large, look for a cycle instead (see Simulation and cycles).

## Puzzle: The Moth Census

> The archive's moths go through stages. The input says what one individual of each kind turns into after a month. The census starts with a single egg.
>
> Part 1: how many individuals of all kinds are there after 24 months?
>
> Part 2: after 10^18 months? Give the last nine digits.

```text
egg: 1 larva
larva: 1 pupa
pupa: 1 adult
adult: 1 adult, 3 egg
```

The answers are 85168 and 331663568.

Parse each line into a kind and the list of what it becomes. `matches` with two groups returns `(count, kind)` tuples.

```sleigh
{{#include ../examples/ch15/moths.slg:parse}}
```

Part 1 is a simulation over counts per kind, never over individual moths (see Simulation and cycles):

```sleigh
{{#include ../examples/ch15/moths.slg:slow}}
```

For part 2, notice that `month` is linear: each new count is a sum of old counts times fixed numbers. So it is a matrix, with one row and one column per kind. `keys` of a map come back sorted, which gives the kinds a fixed order.

```sleigh
{{#include ../examples/ch15/moths.slg:matrix}}
```

`matmul` and `matpow` are repeated here with the modulus built in, so that the file stands alone. Column `j` of a matrix is what it does to one individual of kind `j`, so the census after `n` months from a single egg is the egg column of the `n`th power.

Check the matrix version against the simulation for every small case, then trust it for the large one:

```sleigh
{{#include ../examples/ch15/moths.slg:tests}}
```

## Areas and lattice points

The shoelace formula gives the area of any polygon from its corners, taken in order. Each edge, together with the origin, makes a triangle of signed area `cross(p, q) / 2`. Going round the polygon, the parts outside it are counted once positive and once negative and cancel.

```sleigh
{{#include ../examples/ch15/area.slg:shoelace}}
```

The `abs` makes the direction of travel irrelevant. The polygon must not cross itself.

Puzzles on a grid often want points rather than area: how many lattice points lie inside? Pick's theorem connects the two for any polygon with corners on lattice points: `area == inside + boundary / 2 - 1`. The boundary count is easy, because an edge of `(dx, dy)` passes through `gcd(|dx|, |dy|)` lattice points, counting one of its ends. So compute the area, count the boundary, and solve for the inside.

```sleigh
{{#include ../examples/ch15/area.slg:pick}}
```

A direct count agrees, on a shape small enough to count:

```sleigh
{{#include ../examples/ch15/area.slg:brute}}
```

### Puzzle: The Fence Walk

> A surveyor walks the fence of a field and notes each straight leg as `dx dy` in metres, ending where she started. A sapling is to be planted at every point with whole-metre coordinates strictly inside the fence.
>
> Part 1: how many saplings?
>
> Part 2: the notes were in units of a thousand kilometres. Every leg is 1,000,000 times longer. How many saplings now?

```text
6 0
0 3
-2 2
-3 0
-1 -2
0 -3
```

The answers are 19 and 26999991000001.

`scan` turns the legs into corners by keeping a running sum, and vectors add as tuples. Its first element is the starting point, which the last leg returns to, so drop it.

```sleigh
{{#include ../examples/ch15/area.slg:walk}}
```

```sleigh
{{#include ../examples/ch15/area.slg:tests}}
```

A flood fill, the obvious approach to part 1, would have to visit 27 million million cells in part 2. The formula uses six corners in both.

A common variant asks for the cells covered by a trench dug along the boundary plus everything inside it. That is `inside + boundary`, which by the same theorem is `area + boundary / 2 + 1`.

## Manhattan geometry

The set of points within manhattan distance `r` of a centre is a diamond. Its size is a closed form:

```sleigh
{{#include ../examples/ch15/manhattan.slg:diamond}}
```

Diamonds are awkward to intersect. Squares are easy. The change of coordinates `(x, y) -> (x + y, x - y)` rotates the plane by 45 degrees and turns every diamond into an axis-aligned square, because manhattan distance in the old coordinates is the larger of the two differences in the new ones.

```sleigh
{{#include ../examples/ch15/manhattan.slg:rotate}}
```

After rotating, "which sensors' ranges overlap" or "where is the one point no diamond covers" becomes a question about intervals on two axes (see Intervals and sweeps).

```sleigh
{{#include ../examples/ch15/manhattan.slg:overlap}}
```

One caution: only points with `u` and `v` both even or both odd come from lattice points. `unrot` gives halves for the others.

## Fitting a polynomial

Sometimes a simulation is too slow to run to the end, but its first few results follow a pattern. If the pattern is a polynomial in the step number, a few samples determine it completely.

The test is finite differences. Subtract each value from the next. For a polynomial of degree `d`, doing this `d` times gives a constant row, and once more gives zeros.

```sleigh
{{#include ../examples/ch15/poly.slg:diffs}}
```

`extend` works because the next value is the last value plus the next difference, and the next difference is found the same way one level down.

```sleigh
{{#include ../examples/ch15/poly.slg:degree}}
```

Differences step forward one value at a time. To jump straight to step 10^9, use Lagrange interpolation. For each sample `(xi, y)`, build the product of `(x - xj) / (xi - xj)` over the other samples: it is 1 at `xi` and 0 at every other sample point. Scale by `y` and add them all up, and the sum passes through every sample.

```sleigh
{{#include ../examples/ch15/poly.slg:lagrange}}
```

The intermediate terms are fractions even when every sample and the final answer are whole. That is why this is hard to do in integer arithmetic and unreliable in floating point, and one line here.

Here it is used on a simulation. Frost spreads from one cell to its four neighbours every minute. Simulate four minutes, see that the counts have degree 2, and three samples give the count after a billion minutes:

```sleigh
{{#include ../examples/ch15/poly.slg:frost}}
```

The answer agrees with `diamondSize` above, as it should. Two warnings. Always hold back one sample to check the fit, as the test with minute 3 does: a polynomial of degree `n - 1` passes through any `n` points, pattern or no pattern. And on a real input the pattern often only holds along a stride, every `k`th step where `k` is the width of the grid or the length of a cycle. Sample at `x`, `x + k`, `x + 2 * k`.

## Pitfalls

- `/` is exact division and `//` is floor division. In this chapter you nearly always want `/`, and a test of `den(x) == 1` afterwards.
- `int(x)` refuses a fraction that is not whole. That is deliberate: choose `floor`, `ceil` or `round`.
- A whole solution is not yet a valid one. Check the sign as well.
- A zero determinant means "parallel", not "no solution". If the input can contain such cases, use elimination and look at the pivots.
- There are no decimal literals. Write `1 / 2`, not `0.5`.
- Tuples add and scale; lists concatenate. `(1, 2) + (3, 4)` is `(4, 6)`, `[1, 2] + [3, 4]` is `[1, 2, 3, 4]`. Matrix rows here are lists, so combine them with a comprehension over `zip`.
- The shoelace formula needs the corners in order around the polygon, and Pick's theorem needs them on lattice points.

## Exercises

1. Extend The Two Pumps to any number of pumps and the same number of tanks. Write `strokesN(pumps, tanks)`, where `pumps[j]` lists what one stroke of pump `j` adds to each tank. Return the list of stroke counts, or `()` if the order cannot be filled in exactly one way with whole, non-negative strokes.
2. Write `collinear(a, b, c)` for three points, and `onSegment(p, a, b)`, true when `p` lies on the segment from `a` to `b`, ends included. Use no division.
3. A staircase has `n` steps and you climb 1, 2 or 3 at a time. In how many ways can you reach the top, modulo 1000000007, for `n` = 10^15?
4. For the field in The Fence Walk, how many lattice points are inside or on the fence? Write `covered(corners)` using only the area and the boundary count.
5. Let `cubes(n)` be `1 + 8 + 27 + ... + n * n * n`. Find its degree as a polynomial in `n` from a few samples, then compute `cubes(1_000_000_000)` without a loop of a billion steps.

Answers are in the appendix.
