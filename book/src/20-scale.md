# When part 2 will not finish

You solve part one in ten minutes. Part two changes a single number in the puzzle text. You change the same number in your program, press return, and nothing comes back. After a minute you start to wonder whether it is slow or broken. It is neither. It is going to finish some time after the sun goes out.

This chapter is five such puzzles. Each has an honest first solution that is correct and quick, a part two that makes it useless, and a second solution. The fixes all come from earlier chapters. What is new here is the habit of doing the arithmetic *before* you run anything: measure the first solution at a few small sizes, see how the time grows, and work out what the new size would cost. That takes a minute and saves the hour you would have spent watching a cursor.

A year is about 3 × 10⁷ seconds. Keep that number to hand.

## Puzzle: the night watchman

> A wall has 1013 towers in a ring, numbered from 0. The watchman starts at tower 0 with his lamp lit. Each minute he walks on. From tower t, if the lamp is lit he goes to tower t + 3; if it is dark he goes to tower 2t + 1. Both count round the ring. Whenever he arrives at an even-numbered tower he changes the lamp from lit to dark or back. **Part one:** which tower is he at after 1000 minutes? **Part two:** after 10¹⁵ minutes?

```sleigh
{{#include ../examples/ch20/watchman.slg:step}}
```

Part one is a loop.

```sleigh
{{#include ../examples/ch20/watchman.slg:naive}}
```

**Part two, by arithmetic first.** The loop does one step per minute, so the time is proportional to the minutes.

| Minutes | Time |
|---|---|
| 100 000 | 0.15 s |
| 1 000 000 | 1.5 s |
| 4 000 000 | 6.1 s |

That is 1.5 microseconds a step. 10¹⁵ steps is 1.5 × 10⁹ seconds, which is 48 years.

**What explodes** is the number of steps. **What does not** is the number of different situations: a tower and a lamp, 1013 × 2 = 2026 of them at most. After 2027 minutes the watchman must be somewhere he has been before, in the same state, and from then on he is repeating himself.

```sleigh
{{#include ../examples/ch20/watchman.slg:fast}}
```

He is in a loop of 1883 minutes from the very start. `nth` finds that out and skips the other 10¹⁵ minutes: 7 milliseconds. The third test is the one that lets you believe it: the two versions agree at every size where both can run.

When the step count is astronomical, count the possible states. If there are few, the future is a loop. Simulation and cycles has the variations.

## Puzzle: the paper chain

> A paper chain is a row of links, each with a colour numbered 0 to 9. Every evening each link is cut out and replaced by two: one of colour c + 1 and one of colour 3c, both taken modulo 10. The chain starts as the colours in the input. **Part one:** what is the sum of the colours after 12 evenings? **Part two:** after 90?

```text
4 7
```

After one evening the chain is 5 2 8 1. After two it is 6 5 3 6 9 4 2 3, which sums to 38.

```sleigh
{{#include ../examples/ch20/chain.slg:naive}}
```

**Part two, by arithmetic first.** The chain doubles every evening, so the time should too.

| Evenings | Links | Time |
|---|---|---|
| 14 | 32 768 | 22 ms |
| 16 | 131 072 | 82 ms |
| 18 | 524 288 | 0.33 s |
| 20 | 2 097 152 | 1.4 s |

Four times as long for every two evenings: it doubles, as predicted. Ninety evenings is seventy more doublings after the last row. 2¹⁰ is about a thousand, so 2⁷⁰ is about 10²¹, and the time is about 10²¹ seconds, or fifty million million years. Before that, the list would need 2⁹¹ items of memory.

Notice how innocent it looked. Twenty evenings ran in a second and a half. Exponential growth always looks fine until just before it does not, which is why you extrapolate with arithmetic and not with hope.

**What explodes** is the number of items. **What does not** is the number of *kinds* of item: there are ten colours. Two links of the same colour have the same future, the order of the chain does not affect the sum, and so all you need is how many links there are of each colour.

```sleigh
{{#include ../examples/ch20/chain.slg:fast}}
```

Ninety evenings take 4 milliseconds, and the answer has 29 digits.

When a collection multiplies and the question is a count or a sum, hold a map from kind to count. Check two things first: that items do not affect one another, and that the question does not depend on their order.

## Puzzle: the sweet jar

> Two players take turns removing 2, 5 or 6 sweets from a jar. A player who cannot move, because fewer than 2 sweets are left, loses. Both play perfectly. **Part one:** for how many starting sizes from 1 to 40 does the first player win? **Part two:** from 1 to 5000?

You win from a jar if some move leaves your opponent in a jar they lose from. That sentence is the program.

```sleigh
{{#include ../examples/ch20/sweets.slg:naive}}
```

**Part two, by arithmetic first.**

| Sizes up to | Time |
|---|---|
| 40 | 0.05 s |
| 50 | 0.39 s |
| 60 | 3.3 s |
| 70 | 27 s |

Eight times as long for every ten more sweets. From 70 to 5000 is 493 more tens, so the time is multiplied by 8⁴⁹³. That number has about 445 digits. There is no unit of time that helps.

**What explodes** is the number of branches: each call makes up to three more, and they make three more. **What does not** is the number of different questions. `wins` takes one argument, and for part two it is a number from 0 to 5000. Five thousand and one possible questions are being asked 8⁴⁹³ times between them.

```sleigh
{{#include ../examples/ch20/sweets.slg:memo}}
```

One word, and 12 milliseconds. Counting upwards from 1 also means each new size finds the smaller ones already cached, so the recursion is never more than a few calls deep.

Had part two said 10¹⁸ instead of 5000, even this would not do: a cache of 10¹⁸ entries is not a plan. Then you would print the first few answers and look at them:

```sleigh
{{#include ../examples/ch20/sweets.slg:period}}
```

The pattern `LLWWLWWWLWW` repeats every 11, and must go on doing so, because each answer depends only on a fixed window of the answers just before it. Seven wins in every eleven, and the rest is division. That is the watchman's argument again, applied to the answers themselves.

When a recursion over choices is slow, count the distinct arguments. If there are few, `memo fn`. Recursion and memoisation and Dynamic programming are about nothing else.

## Puzzle: the fence painters

> A fence is a row of numbered planks. Each line of the input is one painter's job: paint every plank from a to b, both included. Jobs may overlap. **Part one:** on a fence of ten thousand planks, how many planks get painted at least once? **Part two:** the same, on the town wall, whose planks are numbered up to a thousand million.

```text
3-9
14-20
7-12
30-30
```

Here 3 to 12, 14 to 20 and 30 are painted: 18 planks.

```sleigh
{{#include ../examples/ch20/fence.slg:parse}}
```

The direct solution paints: put every painted plank in a set and count the set.

```sleigh
{{#include ../examples/ch20/fence.slg:naive}}
```

**Part two, by arithmetic first.** Fifty jobs each time, on longer and longer fences:

| Planks numbered up to | Time |
|---|---|
| 10 000 | 14 ms |
| 100 000 | 0.17 s |
| 1 000 000 | 1.7 s |

Ten times the fence, ten times the time. The number of *jobs* has not changed at all. A thousand million planks is a thousand times the last row: 1700 seconds, about half an hour. That is not an eternity. But the set would hold over a thousand million entries, and at even fifty bytes each that is more memory than your laptop has. It will not take half an hour. It will crash in two minutes.

**What explodes** is the size of the coordinates. **What does not** is the amount of input: fifty lines. A solution should cost in proportion to what you were given, not to the numbers written in it. So never touch a plank. Sort the jobs by where they start, walk along them keeping track of how far the paint reaches, and add only the part of each job that lies beyond it.

```sleigh
{{#include ../examples/ch20/fence.slg:fast}}
```

```sleigh
{{#include ../examples/ch20/fence.slg:check}}
```

Under a millisecond at any scale, because the scale no longer appears anywhere in the work.

Whenever coordinates are huge and the things described are few, a grid or a set of cells is the wrong model. Work with the ranges themselves. Intervals and sweeps is the chapter.

## Puzzle: the porters

> In a warehouse yard, porters `a`, `b` and `c` must each walk to the door marked with their own letter in capitals. Only one porter takes a step at a time. The yard is roomy: porters may pass through the same cell. **Part one:** how many steps does porter `a` need? **Part two:** what is the fewest total steps to get every porter home? The real yard has eight porters.

```sleigh
{{#include ../examples/ch20/porters.slg:yard}}
```

```sleigh
{{#include ../examples/ch20/porters.slg:one}}
```

Part two asks for the fewest steps in a system where several things move, and the obvious generalisation is to make the state everybody's position.

```sleigh
{{#include ../examples/ch20/porters.slg:naive}}
```

It is correct. It is `bfs` over a perfectly good state.

**Part two, by arithmetic first.**

| Porters | Possible states | Time |
|---|---|---|
| 1 | 36 | 0.8 ms |
| 2 | 1 296 | 26 ms |
| 3 | 46 656 | 1.4 s |

The yard has 36 open cells, so each extra porter multiplies the states by 36, and the time by about fifty, since each state also has more moves out of it. Five more porters: 50⁵ is about 3 × 10⁸, times 1.4 seconds is 4 × 10⁸ seconds. Fourteen years, with 36⁸ states (nearly three million million) to remember along the way.

**What explodes** is the state space, as a product: positions *times* positions *times* positions. **What removes it** is a sentence in the puzzle that the naive solution ignored: porters may pass through each other. Nobody's route depends on anybody else's. The best plan for everyone together is each porter's own best plan, in any order, and a product of state spaces becomes a sum.

```sleigh
{{#include ../examples/ch20/porters.slg:fast}}
```

Eight porters is eight small searches.

When the pieces really do interact, there is no such escape, and you must look for something weaker: pieces that interact only at a few places, a state that can forget which piece is which, or a search from both ends that meets in the middle (Combinatorics and brute force). But always ask first whether the parts of the state are truly coupled. Puzzle text that says things "do not collide", "pass freely" or "act independently" is telling you they are not.

## The smell test

You can run this over part one before part two arrives. It takes a minute.

**What grows with the input?** Name it. It is nearly always one of three things.

- **Steps**: a loop that runs once per minute, per round, per number up to n. Fine until n becomes 10¹².
- **Items**: a list, set or map with an entry per thing. Fine until the things double each round, or until there is one per coordinate.
- **States**: the nodes of a search, the arguments of a recursion. Fine until a second mover or another flag multiplies them.

**What is the exponent?** Double the size in your head and ask what happens to the work.

| Doubling the size | The growth is | Seen in |
|---|---|---|
| doubles the time | linear | the watchman, the fence |
| quadruples it | quadratic | every pair of something |
| squares it, or worse | exponential | the chain, the sweets, the porters |

Linear solutions die only when the number becomes astronomical. Quadratic ones die at around a hundred thousand. Exponential ones die somewhere between 25 and 60, and adding one more to the size is enough to do it.

**Which number would the setter turn up?** The steps, the rounds, the size of the grid, the count of movers, the range of the coordinates. For each, ask what your code would do if it had six more zeros.

**What stays small?** This is where the fix is. In every puzzle above, something exploded and something else stayed small, and the second solution was built on the small thing.

| What exploded | What stayed small | So |
|---|---|---|
| steps | distinct states | find the cycle |
| items | kinds of item | count by kind |
| branches | distinct arguments | `memo fn` |
| coordinates | lines of input | work on ranges |
| joint states | each part's own states | solve the parts separately |

And measure. Three sizes and a division tell you the growth more reliably than reasoning does, and the extrapolation is one multiplication.

## Exercises

Each gives a naive solution and a new scale. First estimate how long the naive solution would take, from the timing given. Then write one that finishes, and test it against the naive one at small sizes.

1. The sum of the differences |a − b| over every pair in a list. `sum([abs(a - b) for (a, b) in pairs(xs)])` took 1.9 seconds for 2000 numbers. The real list has 200 000.
2. A marker starts on post 0 of a ring of 360 posts and moves 48 posts each step. Counting how often it lands on post 0, by stepping, took 0.36 seconds for a million steps. Part two asks about 10¹⁸ steps.
3. Each round, a token of value v is replaced by a token of value 2v mod 7, and if v is odd a new token of value 1 appears as well. Starting from tokens 3 and 4, building the list took 0.38 seconds for 30 rounds and 1.7 seconds for 34. How many tokens are there after 200 rounds?
4. Count the strings of n letters from `a`, `b`, `c` in which no letter appears twice running and `ab` never appears. Generating all 3ⁿ strings and filtering took 0.5 seconds for n = 11 and 5.1 seconds for n = 13. Part two wants n = 100.
5. Each bell rings first at its own minute and then every p minutes, for its own p. Find the first minute at which all the bells ring together. Trying each minute in turn took 9.9 seconds to reach an answer near ten million. The real bells have periods 100 003, 100 019 and 100 043.
