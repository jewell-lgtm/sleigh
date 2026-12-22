# From puzzle to program

The chapters so far each taught one tool. A puzzle does not tell you which tool it wants. It tells you a story about ovens or lanterns, and the work is in turning the story into something a computer can chew.

That turning is a skill, and it can be done by procedure. This chapter gives the procedure and then runs it, in full, on three puzzles of different shapes. The next chapter is the companion: once you know what you are computing, which technique computes it.

## The procedure

1. Read the puzzle twice. Say the question in one sentence.
2. Name the output: its kind and its size.
3. Turn the nouns into data and the verbs into functions.
4. Solve the example by hand, writing down each step. Turn the steps into tests.
5. Find the state: the least you need to know to carry on.
6. Read the limits as a budget.
7. Build it in pieces, slow and obviously right first.
8. Before leaving part one, guess part two.

None of this is typing. Most failed attempts at a puzzle fail before the first line of code, at steps 1 and 5.

## Read twice, then say the question

The first reading is for the story. The second is for the rules, and you should do it slowly, because puzzle text is written with care and every odd phrase is there for a reason: "at the same time", "in the order given", "at least", "exactly", "the first", "distinct".

Then say the question in one plain sentence with the story taken out. "How many stretches of the list add up to 7." "The fewest steps from here to there." If you cannot, you do not yet understand the puzzle, and code will not help.

Now name the output. This is the best single clue to the method.

| The answer is | So you are probably |
|---|---|
| a count ("how many") | counting without listing, or listing if there are few |
| a smallest or largest value | searching, optimising, or binary-searching a yes/no question |
| a position or state after some time | simulating, perhaps with a shortcut |
| the first time something happens | simulating until, or solving for it |
| a name, a path, a picture | finding the value first, then recovering how you got it |
| yes or no | usually a search that may stop early |

Look at the size of the expected answer too. An example answer of 4 says you might enumerate. A note that the real answer "will be very large", or an example answer of fifteen digits, says that nothing can be listed and you must count.

## Nouns are data, verbs are functions

Underline the nouns. Each is a value you will hold: a person, a day's takings, an oven, a cell. Underline the verbs. Each is a function: tells, bakes, moves, opens.

Then choose a shape for each noun, and choose it by asking what you will *do* to it, not what it looks like in the input.

| You will | Use | Because |
|---|---|---|
| walk it in order, index it | a list | order and position are the point |
| ask "is x in it?", avoid repeats | a set | membership is one step, not a scan |
| look things up by name or position | a map | so is lookup by key |
| look at neighbours in two dimensions | a grid, which is a map from `(row, col)` | `neighbors4`, vector arithmetic |
| hold a few different things at once | a tuple | it is a value: it can be a key, a state, a search node |
| distinguish cases with different contents | a sum type | one overload per case |
| count how many of each | a map from kind to count | `counts` |
| take the smallest next | a heap | `pop` gives the least |

The choice decides the difficulty. A sparse set of lit cells makes "count the lit ones" trivial and "print the picture" awkward; a grid does the reverse. A list of pairs makes "who are Dee's friends?" a search through everything; a map from name to friends makes it one lookup. If a solution is turning out to be fiddly, the representation is the first thing to suspect.

## The hand trace is the algorithm

Take the worked example from the puzzle and solve it on paper. Do not skip this because the example looks easy. Write down what you actually did at each step, in words: "I looked for everyone who knew, and added all their friends." That sentence is your algorithm, and it is usually a better one than you would have designed in the abstract, because your brain refuses to do pointless work by hand.

Each line of the trace is also a test. The puzzle gave you the state after step one; write `test step(start) == ...`. When the final answer is wrong, these tests tell you which step broke. A single test on the final answer tells you nothing except that you are sad.

## The state is the least you must know

Imagine stopping halfway and handing the job to someone else. What must you tell them? Not how you got here; only what they need to carry on. That is the state, and the size of it decides whether your program finishes.

One search, three states. In this yard you start at `S` and want the exit `E`. The gate `G` opens only if you have picked up the token at `T`.

```sleigh
{{#include ../examples/ch18/state.slg:yard}}
```

**Too small.** If the state is just your position, the search cannot know whether the gate is open. It must assume one or the other, and both are wrong.

```sleigh
{{#include ../examples/ch18/state.slg:small}}
```

There is no error in either case. A state that is too small gives confident wrong answers, because two situations with different futures have been treated as the same.

**Just right.** The future depends on where you are and whether you hold the token. Nothing else.

```sleigh
{{#include ../examples/ch18/state.slg:right}}
```

There are 48 reachable states: at most two for each open cell.

**Too big.** You might instead remember every cell you have visited, reasoning that then you certainly know about the token.

```sleigh
{{#include ../examples/ch18/state.slg:big}}
```

It is correct, and it is hopeless. Two routes to the same cell are now different states, so the search shares nothing. After twelve steps it has made 15 833 states and has only just arrived, in a yard of 35 cells. A state that is too big gives the right answer, eventually.

The test for a state, then: two situations must be given the same state exactly when everything that can happen next is the same for both. Too small breaks "only when". Too big breaks "whenever". The usual passengers that should be thrown out are the history, the step count and any running score; the usual things forgotten are a direction, a flag such as "has the token", and a position in a repeating list of instructions.

## The limits are a budget

Sleigh does about a million simple steps a second (Appendix C has the measured rates). So you have a budget of a few million steps for an answer that feels instant, and perhaps a hundred million if you are willing to make tea. The sizes in the puzzle, and above all in your real input, tell you what you can afford.

```sleigh
{{#include ../examples/ch18/budget.slg:budget}}
```

| Size of n | What fits | Which means |
|---|---|---|
| up to 10 | n! | try every order |
| up to 20 | 2ⁿ, perhaps n × 2ⁿ | try every subset; a set as part of the state |
| up to 40 | 2^(n/2) | split in half and join (Combinatorics and brute force) |
| up to 1000 | n² | every pair; a two-dimensional table |
| up to 100 000 | n log n | sort, a map, a heap, one pass; never every pair |
| up to 10⁹ | √n, log n | walk up to the square root; binary search; arithmetic |
| up to 10¹⁸ | log n, or nothing at all | a formula, a cycle, repeated squaring |

Read it backwards as well. The puzzle setter chose the limits. If there are 12 things, you are being invited to try every arrangement. If a number is 10¹², you are being told that anything which counts up to it is wrong, and that the puzzle is really about finding what repeats or what formula applies. Open your real input and look: how many lines, how big are the numbers, how wide is the grid. That takes ten seconds and often decides the method outright.

## Build it in pieces

Give the program four parts, each a function with its own tests.

- **Parse**: text to data. Test it on the example and look at what comes out.
- **Model**: the verbs. One step, one move, the neighbours of a node.
- **Solve**: the search, the loop, the count.
- **Answer**: the final sum, product or formatting the puzzle asks for.

When the answer is wrong you can then ask which part is lying, and the tests will say.

Two habits make hard puzzles tractable.

Solve an easier puzzle first. Ignore the gate, use one oven, pretend the ring is a line, take the first ten lines of input. A working answer to a smaller question is something to stand on. A half-written answer to the full question is not.

Write the slow version first and keep it. A brute force that follows the puzzle text word for word is easy to get right. When you then write the clever version, you do not have to wonder whether it is correct: run both on many small inputs and compare. The slow version is an *oracle*. Two of the puzzles below are solved this way, and the comparison is one line each time.

## Guess part two

Puzzles in this style come in two parts, and the second is seldom a new puzzle. It is the first with something turned up:

- the numbers get bigger: more steps, a longer input, the input repeated many times;
- "is there" becomes "how many", or "one" becomes "all" or "the best";
- a rule gains an exception, or a second kind of thing appears;
- you are asked for the route or the arrangement, not just its cost.

You cannot know which. You can write part one so that it bends. Keep the step function separate from the count of steps. Pass limits as parameters and never write them into the code. Return the whole table of distances where you could have returned one of them. Keep the parsed data, not a summary of it. This costs nothing and regularly makes part two a one-line change.

The commonest change of all is scale, and it deserves a chapter of its own: When part 2 will not finish takes five first solutions, measures where each one falls over, and rebuilds it.

## Puzzle: the rumour

> Everyone in the village has friends, listed in the input. Ada hears a rumour at noon. Every evening, each person who knows the rumour tells all of their friends. After how many evenings does the whole village know?

```text
ada: bo cy
bo: ada dee
cy: ada dee
dee: bo cy eve
eve: dee fay
fay: eve
```

**The question.** How long until the person furthest from Ada hears. The output is a small number, a largest value.

**Nouns and verbs.** People, friendships; tells. I will ask "who are this person's friends?" over and over, so friendships are a map from name to list of names.

```sleigh
{{#include ../examples/ch18/rumour.slg:parse}}
```

The example lists every friendship from both sides. Is that true of the real input? It is cheaper to check than to assume.

```sleigh
{{#include ../examples/ch18/rumour.slg:check}}
```

**By hand.** At noon: Ada. After evening 1: Ada, Bo, Cy. After evening 2: Dee as well. Then Eve, then Fay: 4 evenings. What I did each time was "take everyone who knows, add all their friends". The people who know are a set, since nobody hears twice and I only ever ask who is in it.

```sleigh
{{#include ../examples/ch18/rumour.slg:hand}}
```

The tests are the lines of the trace. Replaying it until the set is full answers the puzzle:

```sleigh
{{#include ../examples/ch18/rumour.slg:slow}}
```

**The state** is the set of people who know. It is the right size: who told whom does not matter.

**Recognise it.** People joined by friendships, with news travelling one link per evening, is a graph, and "evenings until Fay hears" is the number of links on the shortest chain from Ada to Fay. That is exactly what Breadth-first search and flood fill computes, and the answer is the largest distance.

```sleigh
{{#include ../examples/ch18/rumour.slg:bfs}}
```

The last test compares the two versions from every starting person. This is where most story puzzles end up: the story has things and connections between them, the things are nodes, the connections are edges, and the question is about distance, reachability or order. The hand trace told us so, because it *was* a breadth-first search, one level per evening.

**Budget.** With n people and m friendships, `bfs` looks at each friendship twice. Tens of thousands of villagers are fine.

**Part two**, as it turned out: *whom should the rumour be told to first, so that everyone knows soonest?* "One start" became "the best of all starts". Because `spread` takes the starting person as a parameter, this is a loop round it.

```sleigh
{{#include ../examples/ch18/rumour.slg:part2}}
```

Putting the count first in the tuple makes `min` choose by evenings and then by name. That is n searches: fine for a thousand people, slow for a hundred thousand, and the point at which you would have to think again.

One more reading of the text: what if someone has no friends? The replaying version would loop for ever and `spread` would quietly ignore them. Decide what the answer should be and make the code say it.

```sleigh
{{#include ../examples/ch18/rumour.slg:guard}}
```

## Puzzle: the collection tin

> The input is the amount put into a collection tin on each day of the season. Some days are negative, when change was given out. How many stretches of one or more consecutive days took exactly 7 in total? The real input has a hundred thousand days.

```text
3 4 -2 5 1 -1 6
```

**The question.** Count the pairs (first day, last day) whose total is 7. The output is a count.

**By hand.** 3 + 4. Then 4 − 2 + 5, and that same stretch extended by 1 − 1. Nothing else: 3 stretches. What I did was try each starting day and add forwards.

**Slow first.** The text, word for word:

```sleigh
{{#include ../examples/ch18/tin.slg:slow}}
```

**Budget.** Every start, every end, and a sum over each stretch: n³ steps. On 400 days this took 0.7 seconds. A hundred thousand days is 250 times longer, and 250³ times 0.7 seconds is about four months. Even without the re-summing it would be n², ten thousand million steps. The limit in the puzzle says: one pass, or a sort.

**Change the representation.** Keep the slow version as the oracle and look for what is recomputed. Sums of stretches overlap enormously. A running total removes the summing: if `totals[k]` is the takings of the first k days, then any stretch is one subtraction.

```sleigh
{{#include ../examples/ch18/tin.slg:prefix}}
```

Now the question reads differently. A stretch totals 7 when two running totals differ by 7. So: how many pairs of entries in this list, earlier and later, differ by exactly 7?

**The state.** Walk the running totals from left to right. At each one, the stretches ending here are the earlier totals equal to this one minus 7. To carry on I do not need the earlier totals in order. I need to know how many times each value has occurred. That is a map from total to count, and it is the whole state.

```sleigh
{{#include ../examples/ch18/tin.slg:fast}}
```

One pass with a map lookup at each step: a hundred thousand days took 0.23 seconds.

**Check against the oracle.** There is no random number generator in Sleigh, but a few lines of arithmetic make plenty of varied small inputs.

```sleigh
{{#include ../examples/ch18/tin.slg:oracle}}
```

Eighty inputs, including a target of 0, which is the classic place for this kind of code to be off by one. Note the order of the two lines in the loop: look up first, then record. Reversed, a target of 0 would count every empty stretch.

**Part two**: *how long is the longest such stretch?* A count became a best. The walk is the same and the state changes a little: for the longest stretch ending here I want the *earliest* place each total was seen.

```sleigh
{{#include ../examples/ch18/tin.slg:longest}}
```

The pattern to remember is not the prefix sum. It is the route: slow and literal, then find what is recomputed, then ask what the walk must remember.

## Puzzle: the ovens

> A bakery has several ovens. Each bakes one loaf at a time and takes its own fixed number of minutes per loaf. All start at minute 0 and never rest. The input gives the number of loaves wanted, then each oven's minutes per loaf. At what minute does the last of the loaves come out?

```text
4 3 5
```

With ovens of 3 and 5 minutes, loaves come out at 3, 5, 6 and 9. The answer is 9.

**The question.** The smallest minute by which the ovens have produced enough. A smallest value.

**Slow first.** The hand trace was "which oven finishes next?", again and again. That is a heap of finishing times, from Simulation and cycles.

```sleigh
{{#include ../examples/ch18/ovens.slg:slow}}
```

**Budget.** One heap operation per loaf. If the real input asks for a few thousand loaves, you are done. Suppose it asks for 10¹⁵. Then no loop over loaves can work, and the table says to look for arithmetic or a binary search.

**Turn it round.** "When is the nth loaf done?" is hard to compute directly. The opposite question is easy: how many loaves are done by minute m? Each oven has finished `m // t`.

```sleigh
{{#include ../examples/ch18/ovens.slg:ask}}
```

And that count never goes down as m grows. So the answer is the first minute at which the count reaches the target, and `bisect` finds the first point where a condition turns true, in about 50 probes for numbers this size.

```sleigh
{{#include ../examples/ch18/ovens.slg:fast}}
```

The slow version was not wasted. It is the reason to believe the fast one.

Whenever the puzzle asks for the least something that is enough, ask whether "is m enough?" is easy and stays true once true. If so, do not construct the answer. Search for it. Intervals and sweeps has more on this.

## When you are stuck

Everyone gets stuck. Work down this list.

- **Change the representation.** List to set, grid to set of points, positions to differences between positions, values to counts of values, the thing to its running total.
- **Work backwards.** Start from the goal and ask what could come before it. Ask the opposite question, as with the ovens.
- **Look for what repeats.** A repeated state means a cycle. A repeated subproblem means memoisation. A repeated computation means a table or a running total.
- **Look for what never changes.** A sum that is conserved, a count that is always even, a position whose colour on a chessboard alternates with each step. An invariant can prove that something is impossible without any search.
- **Sort it.** Many problems about pairs and overlaps become a single pass once the data is in order.
- **Binary-search the answer.** If "is x enough?" is easy and monotone.
- **Split it in half.** Solve two halves and combine them, when the whole is too many cases and half is not.
- **Make it smaller.** A 3 by 3 grid, three items, ten steps. Print everything. Patterns show up small.
- **Read the puzzle again.** The misread sentence is the commonest bug of all.

And when the example passes and the real input does not: look at how the real input differs from the example. It is bigger, it has negative numbers, repeated values, a line of a kind the example lacked, or a case at the very edge.

## Exercises

1. In the rumour puzzle, how many people know after exactly two evenings, starting from Ada? Write a function for any person and any number of evenings.
2. A cave has walls, a start `S`, an exit `E` and barrels of lamp oil `L`. Each step burns one unit of oil, you cannot step with an empty lantern, and stepping onto a barrel refills the lantern to full. What is the state? Find the fewest steps to the exit for a given lantern size.
3. In the collection tin puzzle, count the stretches whose total is a multiple of k. Check your answer against a slow version.
4. Each oven now needs a warm-up before it starts its first loaf. Change the fast solution, and test it against a simulation.
5. Without running anything, say whether each of these is fine, a wait, or out of the question: trying every order of 9 parcels; every subset of 30 parcels; every pair among 3000 points; sorting 200 000 numbers; stepping a simulation 10¹² times.
