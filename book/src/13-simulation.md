# Simulation and cycles

Some puzzles tell you exactly what to do. There are rules, there is a starting position, and the question is what things look like after some number of steps, or when something first happens. Nothing needs to be discovered. You only have to do what the text says, carefully.

The first part is usually an honest simulation. The second part usually asks for a number of steps no computer could carry out, and the skill is in seeing which shortcut the puzzle wants: the states repeat, or they grow in a regular way, or you never needed to track individuals at all.

## A state and a step

Write the simulation as a value that describes everything at one moment, and a pure function that takes that value to the next. Keep the step free of outside variables. Everything in this chapter depends on the state being the whole story.

```sleigh
{{#include ../examples/ch13/steps.slg:step}}
```

The state is a tuple, and the parameter pattern takes it apart. `iterate(start, step)` is the endless sequence start, step(start), step(step(start)) and so on. Nothing is computed until you ask.

```sleigh
{{#include ../examples/ch13/steps.slg:iterate}}
```

`take(n)` gives the first n states, starting with the start itself. `nth(n)` gives the state after n steps, so `nth(0)` is the start. `find` steps until a state passes the test and returns that state; if none ever does, it runs for ever. The step can be a function name or a trailing block.

`find` gives you the state but not how many steps it took. If you want the count, either write a loop:

```sleigh
{{#include ../examples/ch13/steps.slg:loop}}
```

or carry a clock in the state:

```sleigh
{{#include ../examples/ch13/steps.slg:clock}}
```

The clock is convenient, and it ruins cycle detection, as you will see below. Use it for runs that end, not for runs you intend to skip through.

## Until nothing changes

"Repeat until it settles" means: find a state that the step maps to itself.

```sleigh
{{#include ../examples/ch13/steps.slg:stable}}
```

`settle` works for any state and step. It calls the step twice per state, once inside `iterate` and once in the test. When the step is expensive, use a loop that holds on to the next state, as the third puzzle does.

Be sure that the thing settles. A system that ends up flipping between two states never passes this test. If you are not certain, `cycle`, below, tells you what it really does.

## Running totals

When the state is just an accumulator fed from a list, you do not need `iterate`. `scan` is `fold` that keeps every intermediate value.

```sleigh
{{#include ../examples/ch13/steps.slg:scan}}
```

The result has one more item than the input, because it begins with the starting value. That makes the index of an entry the number of moves made so far. `find` on a list is an error if nothing matches, so test with `any` first when a match is not guaranteed.

## The billion-step trick

A step function is deterministic. So if the state at one moment equals the state at some earlier moment, everything between the two will happen again, identically, for ever. The sequence is a lead-in followed by a loop. Once you know where the loop starts and how long it is, you can answer for any step number with a remainder.

```sleigh
{{#include ../examples/ch13/cycles.slg:churn}}
```

`cycle(seq)` runs an `iterate` sequence until a state repeats and returns (lead, period): the index at which the loop is first entered, and the loop's length. State 5 is the same as states 33, 61 and so on.

`nth` does this for you. It remembers every state on the way, and when one comes round again it jumps straight to the answer.

```sleigh
{{#include ../examples/ch13/cycles.slg:nth}}
```

So for "what is the state after a quadrillion steps", write the step, write `|> nth(1e15)`, and you are done, provided the states do repeat. `1e15` is an exact integer in Sleigh, not a float.

There is no magic in it. This is the whole method:

```sleigh
{{#include ../examples/ch13/cycles.slg:by_hand}}
```

It costs one map entry per distinct state. That is the price of `nth` and `cycle` too: they are only as cheap as the lead-in and loop are short.

## More than the nth state

`nth` answers one question. When the puzzle asks for something accumulated over all the steps, use `cycle` to get the shape and do the arithmetic yourself. A total over n states is the lead-in, plus a number of whole loops, plus a part of a loop:

```sleigh
{{#include ../examples/ch13/cycles.slg:total}}
```

Test such a function against plain simulation for a few hundred steps. The off-by-one errors live in whether "the first n" includes the start and whether n falls inside the lead-in.

The same shape answers "when does X first happen". If it has not happened by the end of the first trip round the loop, it never will.

```sleigh
{{#include ../examples/ch13/cycles.slg:first}}
```

## What belongs in the state

Cycle detection is sound exactly when the state holds everything that influences the future, and useful only when it holds nothing else.

Too much: anything that merely counts. A clock, a score, a total distance, a history. None of these affects what happens next, and any one of them makes every state different from all the others.

```sleigh
{{#include ../examples/ch13/cycles.slg:counter}}
```

Asking that sequence for `nth(1e15)` would simply never return. Keep counters out of the state, and compute them afterwards from the cycle, as `total` did.

Too little: anything the step consults that you left out. Then two "equal" states have different futures, and a skip based on them gives a wrong answer with no warning.

```sleigh
{{#include ../examples/ch13/cycles.slg:shuttle}}
```

The positions alone revisit 1 after two steps, but that is not a period of anything. With the direction included the true loop of 8 appears. The usual things forgotten are a direction, a position in a list of instructions that is being cycled through, and a pending value such as a carry or a timer.

## When nothing repeats but something grows steadily

Sometimes the full state can never repeat, because part of it only ever increases, and yet the behaviour is plainly periodic.

> A skier goes down an endless slope whose surface repeats every 13 metres. Each second the skier looks at the surface underfoot: ice adds 1 to the speed, up to 3; powder takes 1 off, down to 1; anything else leaves it alone. Then the skier moves forward by the speed. How far down is the skier after a trillion seconds?

```sleigh
{{#include ../examples/ch13/drift.slg:ski}}
```

The distance never repeats. Look at how much it changes each second:

```sleigh
{{#include ../examples/ch13/drift.slg:diffs}}
```

After three seconds of getting going, the same ten gains come round again and again, adding 26 metres each time. Printing the differences and looking for a pattern by eye is a perfectly good way to find such a period, and often the quickest.

To find it mechanically, ask what the future really depends on. Here it is the position within the repeating pattern and the speed, not the distance itself. Reduce the state to that and `cycle` works again.

```sleigh
{{#include ../examples/ch13/drift.slg:reduced}}
```

Then extrapolate: simulate the lead-in and a partial loop, and add the gain of one loop for each whole loop skipped.

```sleigh
{{#include ../examples/ch13/drift.slg:jump}}
```

Note that one loop is 26 metres, two laps of the pattern, not one. Never assume the period from the input's size; measure it. And check the reduction is honest: the step must give the same reduced result for any two states that reduce to the same thing.

## Count kinds, not individuals

When a population grows exponentially, a list with one item per individual is doomed. But if individuals of the same kind behave identically and do not interact, all you need is how many there are of each kind.

```sleigh
{{#include ../examples/ch13/population.slg:one}}
```

That list grows by more than half every month. Replace it with a map from kind to count. One step moves each whole group at once, and groups that arrive at the same kind are added together.

```sleigh
{{#include ../examples/ch13/population.slg:tally}}
```

```sleigh
{{#include ../examples/ch13/population.slg:many}}
```

The map has two entries after 120 months, as it had after two. The total is a 25-digit number, which Sleigh's integers hold exactly. `counts` builds the starting map from a list of individuals:

```sleigh
{{#include ../examples/ch13/population.slg:counts}}
```

"Kind" means whatever the rules look at: an age, a timer, a value, a position, or a tuple of several. This is the same idea as the dough puzzle in Recursion and memoisation, run forwards: there, a memo function asked what one item becomes; here, a map carries the whole population along. Use whichever is easier to write. The map is the better choice when you need the make-up of the population at the end and not just its size.

## Events

If things happen at scattered times, do not tick a clock through all the moments when nothing happens. Keep the future events in a heap ordered by time, and repeatedly take the earliest. Handling an event may schedule more.

> Several bells each ring first at a given minute and then again after a gap. Ringing is tiring: every time a bell rings, its gap grows by one minute. Which bell rings the thousandth ring, and when?

```sleigh
{{#include ../examples/ch13/events.slg:bells}}
```

Each entry is (time, bell, gap). Tuples compare from the left, so the heap pops the earliest time, and ties go to the lower bell number. If the puzzle states a different tie-break, put it second in the tuple.

The ticking version gives the same answers, and for those thousand rings it would visit all 56 289 minutes:

```sleigh
{{#include ../examples/ch13/events.slg:ticking}}
```

With a few bells that hardly matters. With gaps in the millions it is the difference between an answer and none.

## A small machine

A puzzle may hand you a program for a made-up machine. This is a simulation like any other: the state is the program counter and the registers, the instructions are a sum type, and executing one is an overload per constructor.

```text
set a 1
set n 10
add a a
dec n
jumpif n -2
```

```sleigh
{{#include ../examples/ch13/vm.slg:parse}}
```

```sleigh
{{#include ../examples/ch13/vm.slg:exec}}
```

`regs + [r: n]` is the map with one entry replaced. The program is not part of the state, since it never changes; it is passed alongside.

```sleigh
{{#include ../examples/ch13/vm.slg:run}}
```

Because the state is complete, `cycle` can also answer "does this program loop for ever", which no amount of waiting can:

```sleigh
{{#include ../examples/ch13/vm.slg:forever}}
```

When the real input runs for billions of instructions, simulation is not the answer. Read the program, work out what its inner loop computes, and compute that directly.

## Puzzle: the lantern ring

> Thirteen lanterns hang in a ring; the input shows which are lit (`#`). Every minute all of them change at once. A lit lantern stays lit only if exactly one of its two neighbours is lit. An unlit lantern lights if at least one neighbour is lit. Part one: how many lanterns are lit after a trillion minutes? Part two: a lit lantern burns one measure of oil a minute. How much oil is burned during the first trillion minutes?

```text
##.#...#.....
```

After one minute the ring is `###.#.#.#...#`. The answers for the example are 3 and 6 571 428 571 436.

The state is the string. Index −1 is the last character, so the left-hand neighbour wraps by itself, and only the right-hand one needs `%`.

```sleigh
{{#include ../examples/ch13/lanterns.slg:step}}
```

A ring of thirteen lanterns has only 8192 possible states, so it must repeat within that many minutes, and part one is the billion-step trick as it comes.

```sleigh
{{#include ../examples/ch13/lanterns.slg:part1}}
```

In fact it repeats almost at once:

```sleigh
{{#include ../examples/ch13/lanterns.slg:cycle}}
```

Part two needs every minute's count, not just the last, so it is lead-in plus whole loops plus a partial loop. "During the first n minutes" means states 0 to n − 1.

```sleigh
{{#include ../examples/ch13/lanterns.slg:part2}}
```

The middle test is the one that earns its keep: a hundred minutes is past the lead-in and several loops in, and small enough to add up directly.

## Puzzle: lichen

> Patches of lichen cover a wall. Each day every patch is replaced according to its colour, as the rules say. Given the patches at the start and the rules, how many patches are there after 200 days?

```text
start: grey grey gold
grey -> green gold
green -> grey
gold -> green green
```

After one day there are 6 patches, after ten there are 236, and after two hundred the count has 37 digits.

```sleigh
{{#include ../examples/ch13/lichen.slg:parse}}
```

Write the obvious version first. It is the specification, and it gives you numbers to test against.

```sleigh
{{#include ../examples/ch13/lichen.slg:slow}}
```

Patches do not affect each other and the question is how many, so count by colour.

```sleigh
{{#include ../examples/ch13/lichen.slg:fast}}
```

Three colours, two hundred steps, a few map operations each.

## Puzzle: settling snow

> Snow lies in columns along a wall; the input gives the heights from left to right. The wind blows to the right. Each round, every column that stands at least 2 higher than its right-hand neighbour sheds one unit onto that neighbour, all columns acting at once. Eventually nothing moves. Multiply the number of rounds in which snow moved by the height of the tallest column at the end.

```text
9 0 0 4 0 0
```

The snow moves for 5 rounds and settles as 4 3 2 2 1 1, so the answer is 20.

"All at once" is the phrase to watch. Decide every move from the old heights, then apply them. If you update the list as you go, a unit shed by one column can be passed on by the next in the same round.

```sleigh
{{#include ../examples/ch13/snow.slg:step}}
```

Building a new list from the old one gives simultaneity for free. Then find the fixed point, with a clock in the state to count the rounds:

```sleigh
{{#include ../examples/ch13/snow.slg:settle}}
```

The clock is harmless here because nothing is detecting cycles. The loop form does half the work, since it steps each state once:

```sleigh
{{#include ../examples/ch13/snow.slg:loop}}
```

It must stop: snow only ever moves to the right, and there is a finite amount of it.

## Pitfalls

**Speed.** The interpreter does roughly a million simple steps a second, and fewer when each step builds a list or a string. Ten million steps is a wait. A hundred million is a sign that you have missed the trick. Estimate before you run.

**Memory.** `nth` and `cycle` keep every state they pass, so that they can recognise a repeat. A few hundred thousand small states is fine. If you know the run is short of repeating and merely long, use a loop with one `var`.

**Never repeating.** `cycle` on a sequence that never repeats does not return, and neither does `nth` with a huge index. If a run seems stuck, `take(50)` and look at the states. Usually a counter has crept in.

**Off by one.** `nth(n)` is the state after n steps; `take(n)` stops one short of it. "After the 10th round" and "during the 10th round" are different states. Check against the worked example in the puzzle text before trusting a large answer.

**Order of updates.** Simultaneous rules need the old state for every decision. Rules that say "in order, each one sees the changes made by those before it" need a loop over a `var`. Read which one the puzzle means.

## Exercises

1. Write `firstRepeat(start, step)`: the step number at which some state is seen for the second time, and that state. Use `cycle`.
2. Change the snow hares so that adults do not live for ever: an adult has a leveret in each of its first five months as an adult, and in its sixth it has one last leveret and dies. What has to change about the kinds? How many hares are there after 120 months, starting from one leveret?
3. For the lantern ring, find the earliest minute at which the ring looks exactly as it will after a trillion minutes.
4. Parcels arrive in order, each with a wrapping time, and a number of elves wrap them. A free elf takes the next parcel immediately. Using a heap, find when the last parcel is finished.
