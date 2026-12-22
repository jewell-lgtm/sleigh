# Functions

A puzzle solution is a handful of small functions and one pipeline that joins them. Sleigh's functions are built to be short to write and easy to test one at a time: a rule from the puzzle statement becomes one line, and its test sits on the next.

This chapter covers how to define them, the several ways to pass one to another, and how to give your own types operators.

## Two ways to write a body

```sleigh
{{#include ../examples/ch03/define.slg:forms}}
```

With `=` the body is one expression. With braces it is a block: a statement per line, and the value of the last line is the result. There is a `return` for leaving early, described in the chapter State and loops, but most functions never need it.

Names bound inside a block are local to it. Functions are defined at the top level of the file only; they may be used above the line that defines them.

## One clause per case

A function can be defined several times with different parameter patterns. A call runs the first clause whose patterns fit the arguments.

```sleigh
{{#include ../examples/ch03/define.slg:literals}}
```

A literal in a parameter list, whether a number, a string or a char, matches that value alone. A plain name matches anything. This replaces most `if` chains and reads like the table in the puzzle statement.

Clauses are not tried in the order you wrote them. More specific patterns go first: literals, then constructors of your own types, then clauses with a guard, then list and tuple shapes, then typed parameters, then plain names. Only among clauses of equal rank does the order in the file decide.

```sleigh
{{#include ../examples/ch03/define.slg:order}}
```

A parameter can also be a pattern that takes its argument apart:

```sleigh
{{#include ../examples/ch03/define.slg:patterns}}
```

`[a, b, ...rest]` matches a list of two or more items and binds the remainder to `rest`. `[]` matches only the empty list, and `[a, b]` only a list of exactly two. A name used twice in one pattern must stand for equal values both times.

When no clause fits, the call fails with a message naming the arguments, such as `no overload of 'legs' matches (3, 4)`. A call with the wrong number of arguments gets the same message.

## Guards

A guard adds a condition to a clause.

```sleigh
{{#include ../examples/ch03/define.slg:guards}}
```

The guard comes after the parameters and can use them. A clause whose guard is false is skipped. A guarded clause outranks everything but a literal or a constructor, so the unguarded catch-all can be written anywhere. Guarded clauses rank equally among themselves, and there the order in the file matters: put the narrowest condition first.

## Typed parameters

`name: type` matches only values of that kind.

```sleigh
{{#include ../examples/ch03/define.slg:typed}}
```

The type names are `int`, `frac`, `num` (either of those two), `bool`, `char`, `str`, `tuple`, `list`, `set`, `map`, `fn`, and the name of any type you declare yourself. Types here choose between clauses as the program runs; nothing is checked ahead of time.

You rarely need them. They matter when one function must treat a number and a list differently, as `size` does, and when you define operators.

## Labeled functions

A function name can have more than one part, each with its own brackets.

```sleigh
{{#include ../examples/ch03/labels.slg:define}}
```

`wrap(-3) mod(5)` is one call to one function whose full name is `wrap..mod`. The label says what the later arguments are for, which a bare `wrap(-3, 5)` does not. The standard library uses this wherever an argument would otherwise be a mystery:

```sleigh
{{#include ../examples/ch03/labels.slg:library}}
```

Functions with different labels are different functions, even when the first word is the same.

```sleigh
{{#include ../examples/ch03/labels.slg:distinct}}
```

In a pipeline the piped value fills the first slot, so leave the first brackets empty or write `_` in them:

```sleigh
{{#include ../examples/ch03/labels.slg:pipe}}
```

The first word must be followed by brackets: `x |> wrap mod(5)` does not parse.

## Functions as values

A function is a value like any other. Its name, with no brackets, stands for it.

```sleigh
{{#include ../examples/ch03/values.slg:named}}
```

For a function you only need once, write a block. Inside a block with no named parameters, `it` is the argument.

```sleigh
{{#include ../examples/ch03/values.slg:blocks}}
```

When a block is the last argument of a call it can follow the closing bracket, and if it is the only argument the brackets can go altogether. That is the trailing block, and it is why `xs |> filter { it > 1 }` reads the way it does. Parameters are named before `=>`.

```sleigh
{{#include ../examples/ch03/values.slg:multiline}}
```

In a nested block, `it` belongs to the innermost one. As soon as you nest, give the outer parameter a name.

## Placeholders

For the smallest functions even a block is more than you need. An underscore inside an argument turns that argument into a function of the underscore:

```sleigh
{{#include ../examples/ch03/values.slg:placeholder}}
```

There are two cases, and they differ in how far the function reaches. `_ * 10` is an expression with a hole, so the argument becomes `{ it * 10 }`. A bare `_` as a whole argument of an inner call makes that call the function: `pow(2, _)` is `{ pow(2, it) }`. This second form is partial application, and it works with labeled functions too.

The limits are worth knowing:

- `_` works only inside the arguments of a call. `double = _ * 2` on its own is an error; write `double = { it * 2 }`.
- Each `_` is the next parameter, left to right: `_ + _` takes two arguments, which suits `reduce`, and a pair arriving at it is spread like any tuple. To use one value twice, write a block: `{ it * it }`.
- When in doubt, write the block. It is three characters longer.

## Several parameters, and tuples

Many library functions hand your block a tuple: `zip` and `enumerate` produce pairs, and a map yields `(key, value)`. A block with two or more parameters that receives a single tuple has it spread across them.

```sleigh
{{#include ../examples/ch03/values.slg:spread}}
```

A list spreads in the same way, so `windows(xs, 2) |> map { a, b => b - a }` gives the differences between neighbours. The item must have exactly as many parts as the block has parameters.

## Your own functions take blocks too

Nothing about trailing blocks is special to the library. The block becomes the last argument of whatever is called.

```sleigh
{{#include ../examples/ch03/values.slg:own}}
```

One restriction: in the head of an `if`, `while`, `for` or `match`, an opening brace starts the body, so a call there cannot take a trailing block. Pass the function inside the brackets, as in `if any(xs, _ > 2) { ... }`, or bind the result to a name on the line before.

## Closures

A block can use the names that were in scope where it was written, and it keeps them after that scope has gone.

```sleigh
{{#include ../examples/ch03/values.slg:closures}}
```

`adder(10)` returns a function that remembers `n` is 10. This is how you build a function from data: read a rule from the input, return a block that applies it. The puzzle at the end of the chapter does exactly that.

## Recursion

A function may call itself. With one clause per case, a recursive definition is its own explanation: the clause for the smallest input, and the clause that reduces a bigger input to a smaller one.

```sleigh
{{#include ../examples/ch03/recursion.slg:number}}
```

Lists recurse the same way, through the empty list and the first-and-rest pattern.

```sleigh
{{#include ../examples/ch03/recursion.slg:list}}
```

Be aware of the cost. Each `...rest` builds a new list, so walking a list of *n* items this way does work proportional to *n* squared. That is nothing for fifty items, and it is several seconds for twenty thousand. For long flat lists, `fold` or one of the functions from the previous chapter is both faster and shorter. Keep recursion for data that is itself nested:

```sleigh
{{#include ../examples/ch03/recursion.slg:nested}}
```

`weigh` passes itself to `map`. Typed clauses separate the two shapes a parcel can have.

When the result is built up on the way down, carry it in an extra parameter:

```sleigh
{{#include ../examples/ch03/recursion.slg:accumulate}}
```

Recursion can go deep, though not without limit:

```sleigh
{{#include ../examples/ch03/recursion.slg:deep}}
```

At 400,000 nested calls Sleigh gives up with an error that names the function and asks whether a base case is missing, or is tried after the general case. That is nearly always the real cause. A recursion that truly needs to go a million levels deep should be a loop; see the chapter State and loops.

## `memo fn`

Here is a function that calls itself three times.

```sleigh
{{#include ../examples/ch03/memo.slg:slow}}
```

It is correct and hopeless. `climb(15)` makes more than 20,000 calls, and `climb(30)` would make nearly 200 million, because the same small cases are recomputed over and over. Put `memo` in front and each result is remembered by its arguments:

```sleigh
{{#include ../examples/ch03/memo.slg:memo}}
```

Now each `n` is computed once and `ways(200)` returns at once. Write `memo` on every clause.

`memo` is safe when the result depends on the arguments and nothing else. That one keyword turns many exponential searches into fast ones, and the chapters Recursion and memoisation and Dynamic programming are about using it well.

## Operators for your own types

An operator is a function with its name in the middle. Define it by writing a pattern on each side.

```sleigh
{{#include ../examples/ch03/operators.slg:time}}
```

The `type` line declares a new kind of value, `Time`, holding two ints; the chapter Types and match covers declarations. What matters here is that `Time(h, m)` in a parameter position takes such a value apart, and that the clauses for `+` and `-` are chosen by pattern like any other function's.

Your clauses are tried before the built-in meaning of the operator, and the built-in meaning still applies when none of them fits:

```sleigh
{{#include ../examples/ch03/operators.slg:builtin}}
```

That cuts both ways. `fn a + b = ...` with two plain names matches everything, numbers included, and quietly breaks all addition in the file. Always put a constructor or a type on at least one side.

Unary `-` and `!` can be defined by writing the operator in front of one pattern:

```sleigh
{{#include ../examples/ch03/operators.slg:unary}}
```

You can also invent operators. Any run of symbol characters will do.

```sleigh
{{#include ../examples/ch03/operators.slg:symbols}}
```

### Precedence comes from the first character

You do not declare how tightly a new operator binds. Sleigh reads it off the operator's first character, from loosest to tightest:

```text
|
&
= !
< >
|>            the pipe sits here
..  ..<       and ranges here
+ -
* / %
anything else
```

All of them group from the left. The one exception to the table is the built-in power operator `**`, which binds tighter than `*` and groups from the right; an operator of your own that starts with `*` sits level with `*`.

```sleigh
{{#include ../examples/ch03/operators.slg:precedence}}
```

So choose the first character for the precedence you want. An operator that should behave like addition starts with `+`. One beginning with `<` or `>` sits with the comparisons, which puts it below arithmetic and above `==`. Avoid a leading `|` or `&`: those bind more loosely than `==`, and every use would need brackets.

Operators are worth defining when a type has an obvious arithmetic, and when one symbol used a dozen times makes a solution read like the puzzle. For anything else, a named function is clearer.

## Extending and replacing library functions

Most of the standard library is built into the interpreter. Defining a function with one of those names adds your clauses in front of the built-in, which still handles every call yours do not match.

```sleigh
{{#include ../examples/ch03/override.slg:add}}
```

So give such a clause a typed parameter or a pattern. `fn first(xs) = ...` with a plain name matches every call, and since the library calls `first` itself (the grid function `locate` does), it changes behaviour you did not mean to touch.

The rest of the library, the grid and search functions and a few helpers such as `pairs`, is written in Sleigh in a file called the prelude. Defining one of those names replaces the prelude's definition, every clause of it, for the calls in your own file. The prelude's functions go on calling the original, so nothing inside the library changes.

```sleigh
{{#include ../examples/ch03/override.slg:replace}}
```

The reference appendix says which functions are which. If a call to a library function starts misbehaving, check that you have not given something of your own the same name.

## A puzzle: the dough machine

> The bakery's dough machine follows a card. The first line of the card gives the sizes of the lumps of dough going in. Every other line is a step: `add n` makes a lump `n` bigger, `times n` multiplies its size by `n`, and `cap n` trims any lump bigger than `n` down to `n`. Each lump goes through every step, in order.
>
> Part one: after one run through the card, what is the total size of the lumps?
>
> Part two: the baker feeds the lumps back through the card again and again, until a run leaves every lump as it was. How many runs changed something?

```text
1 5 9
add 3
times 2
cap 20
```

In the first run, 1 becomes 4, then 8, and the cap leaves it alone. 5 becomes 16. 9 becomes 12, then 24, and is trimmed to 20. The total is 44. A second run takes all three lumps to 20, and a third changes nothing, so the answer to part two is 2.

The card is a list of steps, and a step is a function from a size to a size. So turn each line into a function. One clause per kind of step, each returning a closure over `n`:

```sleigh
{{#include ../examples/ch03/dough.slg:step}}
```

`step("add", 3)` is a function; the second pair of brackets calls it. Parsing a line is then a matter of splitting it and handing the pieces over.

```sleigh
{{#include ../examples/ch03/dough.slg:parse}}
```

`[name, n] = words(line)` takes a two-item list apart. `parse` returns a tuple of the lumps and the card. The card is a list of functions, which cannot be compared in any useful way, so the test only counts them.

Running a lump through the card is a fold in which the items being folded are the functions and the running value is the lump:

```sleigh
{{#include ../examples/ch03/dough.slg:run}}
```

`bake(_, card)` is partial application: the function of one lump that `map` needs.

```sleigh
{{#include ../examples/ch03/dough.slg:part1}}
```

Part two repeats `run` until it stops making a difference. That is a recursion with a guard for the stopping case:

```sleigh
{{#include ../examples/ch03/dough.slg:part2}}
```

This computes `run` twice at each level, once in the guard and once in the body. With a card this small it does not matter. If it did, a block body with the result bound to a name would do it once. The puzzle promises that the lumps settle; on a card that never settles, this function would recurse until Sleigh stopped it at 400,000 calls deep.

Adding a new kind of step to this solution is one line, which is the benefit of representing the card as functions.

## Pitfalls

- **Clause order is by specificity first.** A literal clause beats a guarded one, and a guarded one beats a typed or plain one, wherever each is written. Among guarded clauses the first that passes wins.
- **`_` only works inside call arguments,** and each `_` is a separate parameter.
- **No trailing block in the head of `if`, `while`, `for` or `match`.** Put the function inside the brackets.
- **Do not name things with a leading capital.** Capitalised names are types and their constructors.
- **Your function can collide with the library's.** A clause with plain parameters hides a built-in of the same name, inside the library too, and any definition of a prelude name hides the prelude's function from your own code. Check the reference appendix before calling something `count` or `pairs`.
- **An operator clause with plain names on both sides overrides the built-in operator for every value.**
- **`memo` assumes the same arguments always give the same result.** A memoised function that reads something that changes will return stale answers.
- **`[x, ...rest]` recursion is quadratic.** Fine for short lists only.

## Exercises

1. Add a fourth kind of step to the dough machine: `minus n` makes a lump `n` smaller, but never smaller than 0. A lump of 5 put through `minus 7`, `add 2`, `times 3` should come out as 6.
2. Write a labeled function `tally(xs) above(n)` that counts the items of `xs` greater than `n`. Then use it with `map` to get, for the shelves `[[3, 4, 5], [10, 2, 3], [6, 6]]`, how many jars on each weigh more than 3: `[2, 1, 2]`.
3. The *root* of a number is found by adding up its digits, then the digits of that sum, and so on until one digit is left. Write `root` recursively, with a guard. `root(9875)` is 2. What is the root of 2 to the power 100? (`digits(n)` gives the digits of a number as a list.)
4. Define an operator `/^` for division that rounds up, so that `7 /^ 2` is 4 and `8 /^ 2` is 4. Before you run it, predict the value of `1 + 7 /^ 2`.
5. Write `pipeline(fs)`, which takes a list of one-argument functions and returns a single function that applies them all in order. `pipeline([double, { it + 1 }, str])(20)` should be `"41"`.
