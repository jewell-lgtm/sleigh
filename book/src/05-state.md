# State and loops

Everything so far has been values flowing through functions. Many puzzles read more naturally the other way: a position that moves, a tally that grows, a queue of work that drains. Sleigh has ordinary mutable variables and loops for that, with two properties worth learning early. Mutation is opt-in, one name at a time. And collections stay values even when you change them in place, so two names never share a list behind your back.

## var

A plain `x = e` binds a name. To get a name you can change, declare it with `var`.

```sleigh
{{#include ../examples/ch05/vars.slg:var}}
```

After `var left = ...`, a later `left = ...` assigns to it, and `hours += 1` updates in place. The last expression of the function body is its value, as always.

The rule for a plain `x = e` is: if there is a `var x` in an enclosing block of the same function, assign to the nearest one. Otherwise bind a new name in the current block. The second half of that rule is the one that bites:

```sleigh
{{#include ../examples/ch05/vars.slg:novar}}
```

No error, no warning. Without `var`, the `found = x` inside the loop makes a new `found` that lives for one pass of the loop body, and the outer one never changes. If a loop seems to have no effect, look for a missing `var` first.

"Nearest" means what it says. An inner `var` of the same name hides the outer one until its block ends:

```sleigh
{{#include ../examples/ch05/vars.slg:nearest}}
```

### The += family

Every binary operator has an assigning form: `+=`, `-=`, `*=`, `/=`, `//=`, `%=` and the bit operators. They work on whatever the operator works on, so `+=` appends to a list or string and unions into a set, and `-=` removes from a set.

```sleigh
{{#include ../examples/ch05/vars.slg:ops}}
```

On a `var`, writing the update out in full is the same operation: `xs = xs + [x]` appends in place and does not copy the list.

```sleigh
{{#include ../examples/ch05/vars.slg:longway}}
```

The short forms require a `var`. Using one on a plain binding is an error that tells you what to do: "cannot update 'x': declare it with `var x = ...` first". That makes `+=` safer than `=`, which would have quietly bound a new name.

### Global vars

A `var` at the top level is visible in every function, with one protection: a plain `=` inside a function never assigns to it. It binds a local instead.

```sleigh
{{#include ../examples/ch05/vars.slg:global}}
```

`quiet` made its own `calls`. `counted` changed the global, because `+=`, indexed assignment and `push` do reach global vars. The asymmetry is deliberate: an accidental `total = 0` in some helper cannot wipe a global, while a counter or a cache that you update on purpose works without ceremony. Global state is still global state. Tests in the same file share it and run in order, so prefer a `var` inside the function unless you really are counting across calls.

### Indexed assignment

A `var` holding a list or map can be updated at an index or key, and the path can go as deep as the structure does.

```sleigh
{{#include ../examples/ch05/vars.slg:index}}
```

Assigning to a map key that does not exist adds it. Everything else must already be there: a list index past the end is an error, and so is `+=` on a missing key, because it has to read the old value first. The usual way to count is therefore `get` with a default:

```sleigh
{{#include ../examples/ch05/vars.slg:count}}
```

As the second test says, `counts` already does this particular job. Strings and tuples cannot be assigned into; build a new one.

## Loops

`while` repeats a block as long as a condition holds. `for` walks a sequence, and its loop variable can be any pattern, as described in the chapter "Types and match".

```sleigh
{{#include ../examples/ch05/loops.slg:for}}
```

A map is walked in key order, as `(key, value)` pairs. Both loops are statements, not expressions: they have no value, so the result of a loop is whatever it left in a `var`.

A `for` over an endless range such as `1..` runs until something stops it. `break` leaves the nearest loop; `continue` skips to its next pass.

```sleigh
{{#include ../examples/ch05/loops.slg:endless}}
```

```sleigh
{{#include ../examples/ch05/loops.slg:continue}}
```

A `for` loop walks the sequence as it was when the loop started. Appending to the list inside the body does not extend the loop:

```sleigh
{{#include ../examples/ch05/loops.slg:snapshot}}
```

When the work list really must grow while you process it, use `while` with `pop` or `shift`, shown below.

### return

`return e` leaves the enclosing `fn` at once with that value. It is the natural way to stop a search.

```sleigh
{{#include ../examples/ch05/loops.slg:return}}
```

The final `()` is the "nothing found" value, the same one the built-in searches use.

`return` belongs to the `fn`, not to the block it is written in. Inside a block handed to `map`, `any`, `filter` or any other function, it still leaves the surrounding `fn`:

```sleigh
{{#include ../examples/ch05/loops.slg:blockreturn}}
```

That works, though a `for` loop says the same thing more plainly. Where it earns its place is deep inside nested calls, when the answer turns up and there is nothing left to do.

One syntax trap matters more now that you are writing loop heads: in the head of `if`, `while`, `for` or `match`, a `{` starts the body. A call there cannot take a trailing block, so pass the function in brackets.

```sleigh
{{#include ../examples/ch05/loops.slg:head}}
```

## Stacks and queues

`push(xs, v)` adds to the end of a list held in a `var`, `pop(xs)` removes and returns the last element, and `shift(xs)` removes and returns the first. `push` takes several values at once.

```sleigh
{{#include ../examples/ch05/queues.slg:stack}}
```

A stack is the tool whenever the most recent unfinished thing is the one to deal with next. Here it holds the positions of crates that have been opened and not yet closed:

```sleigh
{{#include ../examples/ch05/queues.slg:nesting}}
```

`pop` and `shift` on an empty list are errors, so check `len` first, as the loop does.

`push` at one end and `shift` at the other makes a queue:

```sleigh
{{#include ../examples/ch05/queues.slg:queue}}
```

Be honest about the cost. `push` and `pop` take constant time. `shift` moves every remaining element down by one, so it takes time proportional to the length of the list. For a queue of a few thousand items you will not notice. For a queue that holds a hundred thousand, each `shift` is a hundred thousand moves and the loop crawls. The breadth-first search in the prelude avoids `shift` altogether by processing one whole frontier list and building the next; the chapter "Breadth-first search and flood fill" shows the shape.

### Priority queues

Sometimes the next item to handle is not the oldest or the newest but the *smallest*: the earliest event, the cheapest route so far. Sets are ordered, so `pop` on a set removes and returns its smallest element, and `first` peeks at it. A set of `(priority, item)` tuples is a small priority queue:

```sleigh
{{#include ../examples/ch05/queues.slg:set}}
```

Tuples compare element by element, which is why the priority goes first.

A set drops duplicates, which is wrong if two identical entries should both be served. `heap()` builds a real priority queue: `push` adds, `pop` always removes the smallest, `first` peeks, and equal entries are all kept. `heap(xs)` starts one from a collection.

```sleigh
{{#include ../examples/ch05/queues.slg:heap}}
```

Both cost about log n per operation. A heap cannot answer `x in q`; if you need membership, keep a set alongside or use a set as the queue.

Merging several sorted piles shows the usual rhythm: pop the smallest, then push whatever it makes available.

```sleigh
{{#include ../examples/ch05/queues.slg:merge}}
```

Dijkstra's algorithm is this loop with distances as priorities; see the chapter "Dijkstra and A*".

## Values do not alias

In most languages with mutable lists, `ys = xs` gives two names for one list, and a change through either shows through both. In Sleigh it does not. Binding, passing to a function and returning all behave as copies.

```sleigh
{{#include ../examples/ch05/vars.slg:alias}}
```

A function cannot `push` onto its parameter at all, since a parameter is not a `var`. To work on a private copy, bind it to a `var` of your own, as `withExtra` does, and return the result.

For puzzles this removes a whole class of bug. Keeping the previous generation of a grid while you build the next is `prev = grid`. Pushing a state into a queue stores that state, not a reference to something you are about to change.

The cost model is simple. A copy is free until one side is modified. An in-place update is fast when nothing else holds the collection, and copies the whole thing once when something does. So a loop that does `seen += #[x]` is cheap, and a loop that saves a snapshot of a large map on *every* pass and then modifies it pays for a full copy each time. Take snapshots when you need them, not by habit. The same goes for `fold`: an accumulator built with `acc + [x]` in the block is a new list each time, so collecting a long list that way is quadratic where a `var` and `push` are linear.

## Closures over vars

Bindings are copies, with one exception that you opt into: a block that mentions a `var` from the scope around it shares that variable. It can read it and update it, and it keeps it alive after the enclosing function has returned.

```sleigh
{{#include ../examples/ch05/closures.slg:counter}}
```

Each call to `counter` makes a fresh `n`, so the two counters are independent.

The everyday use is smaller than that: a helper block inside a function that updates the function's own vars, so the bookkeeping is written once.

```sleigh
{{#include ../examples/ch05/closures.slg:local}}
```

Put several closures over the same vars into a map and you have an object: private state, and the only way to it is through the functions you handed out.

```sleigh
{{#include ../examples/ch05/closures.slg:object}}
```

What comes *out* of a closure is still a value. A list returned by `history` is a snapshot, not a window onto the ledger:

```sleigh
{{#include ../examples/ch05/closures.slg:snapshot}}
```

You will rarely want this much machinery in a puzzle. A tuple of state and a `step` function is usually clearer, and it can be handed to `iterate`. Reach for the closure-object when several pieces of state must stay consistent and are touched from many places.

## Loop or no loop?

Sleigh gives you both styles, and neither is the virtuous one. Here is how the choice usually falls.

**Building a collection from a collection: no loop.** A comprehension or a pipeline says what the result is; the loop says how to accumulate it.

```sleigh
{{#include ../examples/ch05/choose.slg:collect}}
```

**A fixed number of steps of one state: `iterate`.** Write the step as a function from state to state and ask for the nth. You also get cycle detection for nothing, which the chapter "Simulation and cycles" depends on.

```sleigh
{{#include ../examples/ch05/choose.slg:steps}}
```

**Running until a condition: a loop.** It can be done lazily by carrying the counter in the state and using `find`, and the result is harder to read than the `while` it replaces.

```sleigh
{{#include ../examples/ch05/choose.slg:until}}
```

**Tree-shaped data: recursion.** The recursive version follows the shape of the type. The loop version needs an explicit stack and care about order. Keep the loop for when the nesting is deep enough to exhaust the call stack, which in puzzle inputs is rare.

```sleigh
{{#include ../examples/ch05/choose.slg:tree}}
```

**Several things changing at once, early exit, a work list that grows: a loop.** Searches, simulations with a grid and a few counters, anything with `break` in its description. Folding a five-element tuple through a block is not an improvement on five vars.

## Worked puzzle: loading the sleds

> Parcels come down the chute one at a time. The input gives their weights in order, one per line. Each sled carries at most 20. Parcels are loaded strictly in order; when the next parcel would take the sled over its limit, that sled leaves and the parcel goes onto a new one.
>
> **Part 1.** How many sleds are used?
>
> **Part 2.** Before loading, every parcel is wrapped. There are 3 benches. Parcels are taken in order, each going to the bench that becomes free soonest, and a parcel of weight w takes w minutes to wrap. At what minute is the last parcel finished?

```text
8
5
9
4
12
7
3
10
6
```

The sleds carry 8+5, then 9+4, then 12+7, then 3+10+6: four sleds. With three benches the last parcel is finished at minute 22.

### Part 1 as a loop

Two things change as parcels arrive: the number of sleds and the load on the current one.

```sleigh
{{#include ../examples/ch05/sleds.slg:loop}}
```

### Part 1 as a fold

The same two things become a tuple, and each parcel maps the old tuple to a new one. The block takes its accumulator apart with a tuple pattern.

```sleigh
{{#include ../examples/ch05/sleds.slg:fold}}
```

It is the same algorithm at the same cost. The fold has no variable that could be updated in the wrong place, and it makes the state explicit, which helps when you later need to return it or memoise on it. The loop puts each change on its own line, lets you drop a `print` anywhere, and would accept a `break` if part 2 asked for one. With two pieces of state it is a matter of taste; choose the one you can check by eye.

Having both is useful in one more way. Two independent versions that agree are strong evidence that both are right:

```sleigh
{{#include ../examples/ch05/sleds.slg:agree}}
```

### Part 2 wants a heap

"The bench that becomes free soonest" is a smallest-first question, asked once per parcel. Keep the time at which each bench becomes free in a heap. For each parcel, pop the earliest, add the wrapping time, and push it back.

```sleigh
{{#include ../examples/ch05/sleds.slg:benches}}
```

The heap starts as three zeros, which a set could not hold: it would keep one. The second test is a sanity check you can make up yourself whenever a puzzle has a parameter: with one bench, the answer must be the total.

This one is a loop and should stay one. The heap is changed in place on every pass, and threading it through a fold would add noise and nothing else.

```sleigh
{{#include ../examples/ch05/sleds.slg:main}}
```

```text
$ sleigh sleds.slg sleds.txt
(4, 22)
```

## Pitfalls

- **Forgetting `var`.** `x = e` in a loop body with no `var x` above it binds a throwaway local. Nothing warns you.
- **Plain `=` on a global var inside a `fn` makes a local.** `+=`, `m[k] = v` and `push` do update it.
- **`push`, `pop` and `shift` need a `var`**, not a parameter or a plain binding.
- **`m[k] += 1` needs the key to exist.** Use `get(m, k) or(0)`, or `counts` when you are only counting.
- **`pop` on a list takes the last element; on a set or heap, the smallest.**
- **`shift` is linear in the length of the list.** Fine for short queues only.
- **A set used as a queue silently merges equal entries.** Use `heap()` when duplicates matter.
- **Loops have no value.** `x = for ...` does not parse; collect into a `var` or use a comprehension.
- **A trailing block cannot follow a call in a loop or `if` head.** Write `while any(xs, pred) {`.

## Exercises

1. Write `longestClimb(xs)`: the length of the longest run of consecutive elements in which each is greater than the one before. Do it with a loop, then with `fold`.
2. A text editor receives one command per line: `add WORD` appends a word, `undo` removes the most recent word, and `redo` puts back the most recently undone word. Any `add` clears what could be redone. `undo` and `redo` with nothing to act on do nothing. Write `edit(commands)`, the final words joined by spaces.
3. Wrapping jobs are given as `(start, minutes)` tuples. A bench is busy from `start` until `start + minutes` and can take a new job at the very minute it finishes one. Write `benchesNeeded(jobs)`: the largest number of benches busy at once.
4. Write `limiter(n)`, which returns a function of no arguments that answers `true` the first `n` times it is called and `false` ever after.
5. Rewrite `lastElf` from this chapter without `var`, using `iterate` and `find`. Which version would you rather debug?

Answers are in the appendix "Answers to the exercises".
