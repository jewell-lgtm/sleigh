# Types and match

Puzzle input is text, and the first job is always to turn it into something with a shape: a list of moves, a set of rules, a program for some small machine. Tuples and maps get you a long way. When the things in the input come in several *kinds*, each carrying different data, you want one value type that says "it is exactly one of these". That is a sum type, and `match` is how you take one apart.

This chapter covers both, then the string patterns that make parsing a line a one-liner, and ends with a small machine built from a type and one overloaded operator.

## Sum types

A `type` declaration lists the cases. Each case is a constructor: a capitalised name, with the fields it carries in brackets if it has any.

```sleigh
{{#include ../examples/ch04/types.slg:type}}
```

`Letter` on its own is a value. `Box(2, 3, 4)` builds a value by calling the constructor. That is the whole declaration: no classes, no fields with names, no methods.

Constructed values behave like every other value in Sleigh. They compare by content, print as you wrote them, go into sets and map keys, and sort. A constructor is also a function, so it can be mapped or partially applied.

```sleigh
{{#include ../examples/ch04/types.slg:values}}
```

The sort order is by constructor name first, then by fields. It is rarely what a puzzle asks for, but it is fixed, which is all a set needs.

Two things to know about the field list. The number of fields is checked: `Box(1, 2)` is an error, "Box takes 3 values, got 2". The types are not. `Box("a", "b", "c")` is accepted, and `int` in the declaration is documentation for the reader. Write it accurately anyway.

A type may refer to itself, which gives you trees:

```sleigh
{{#include ../examples/ch04/types.slg:tree}}
```

You have already met overloads chosen by pattern in the chapter "Functions". A constructor is one more kind of pattern, and one overload per case is the most common way to write a function over a sum type:

```sleigh
{{#include ../examples/ch04/types.slg:volume}}
```

## match

`match` is the same choice written as an expression. It takes a subject, tries each `case` from the top, and gives the value of the first one that fits.

```sleigh
{{#include ../examples/ch04/match.slg:literal}}
```

Three pieces of pattern syntax appear there. A literal (a number, string or char) matches only itself. `|` separates alternatives that share a body. `_` matches anything and binds nothing.

A plain name also matches anything, and binds the subject to that name. On its own that is not much use, so it usually comes with a guard: `if` and a condition after the pattern. The case is taken only when the pattern fits and the guard is true.

```sleigh
{{#include ../examples/ch04/match.slg:guard}}
```

Order matters in a `match`: cases are tried top to bottom. This is different from overloaded functions, where the most specific overload wins wherever it was written. Put a catch-all case first in a `match` and nothing below it ever runs.

### Tuples and lists

A tuple pattern matches a tuple of the same size, and each position is itself a pattern.

```sleigh
{{#include ../examples/ch04/match.slg:tuple}}
```

A name used twice in one pattern means "the same value again", so equality needs no guard. This works in any pattern, lists included:

```sleigh
{{#include ../examples/ch04/match.slg:same}}
```

To branch on two things at once, match on a tuple of them: `match (a, b) { ... }`. It reads better than nested `if`s as soon as there are more than three combinations.

A list pattern matches by length. `[x, y]` is a list of exactly two. Add `...rest` as the last element and it matches that many *or more*, with the remainder bound to `rest`.

```sleigh
{{#include ../examples/ch04/match.slg:list}}
```

Head and tail is all you need to write a recursive function over a list:

```sleigh
{{#include ../examples/ch04/match.slg:total}}
```

Treat that as a shape to recognise, not a habit. `[x, ...rest]` copies the tail each time, so walking a list this way costs time proportional to the square of its length. It is fine for a line of twenty tokens and wrong for a list of fifty thousand numbers, where `sum`, `fold` or a loop does the job in one pass.

The rest must come last; anywhere else it is a parse error. There is no pattern for "all but the final element": use `xs[-1]` and a slice such as `xs[0..<len(xs) - 1]`.

### Constructors

Constructor patterns take a sum type apart, and combine with guards and alternatives like the others.

```sleigh
{{#include ../examples/ch04/match.slg:ctor}}
```

Patterns nest to any depth, so a tuple of constructors, or a list whose head is a constructor, is one pattern:

```sleigh
{{#include ../examples/ch04/match.slg:nested}}
```

When a case needs more than one expression, give it a block. The block's last expression is the value of the case.

```sleigh
{{#include ../examples/ch04/match.slg:block}}
```

### When nothing matches

A `match` has no silent default. If no case fits, the program stops and shows you the value:

```text
line 2: no case matches B(2)
```

The same goes for overloads ("no overload of 'volume' matches (3)") and for a destructuring `=` ("pattern did not match (1, 2, 3)"). This is on your side. In a puzzle, an unmatched value nearly always means the input has a form you did not notice, and an error naming it is the fastest way to find out. Add `case _ =>` only when ignoring the rest is what you actually mean.

Sleigh does not check that a `match` covers every constructor of a type. You find a missing case when a value reaches it, so run the tests.

### match as a function

Leave out the subject and `match { ... }` is a function of one argument. It can be named, or passed straight to `map`:

```sleigh
{{#include ../examples/ch04/match.slg:lambda}}
```

This form is what makes parsers short, as the string patterns below show.

## Typed patterns

A pattern can be restricted by type with `name: type`. The type is a built-in name (`int`, `num`, `str`, `char`, `bool`, `list`, `tuple`, `set`, `map`, `fn`) or one of your own sum types.

```sleigh
{{#include ../examples/ch04/types.slg:typed}}
```

`num` accepts whole numbers and fractions; `int` accepts only whole ones.

The same form works in `case`, with guards as usual, and `true` and `false` are literal patterns:

```sleigh
{{#include ../examples/ch04/types.slg:typedcase}}
```

Order matters here as in any `match`: the negative-int case must come before `n: num`, which would also accept it.

## String patterns

In pattern position, a string containing `{...}` is a template. The text outside the braces must match exactly, each pair of braces captures a piece, and the whole string must be consumed.

```sleigh
{{#include ../examples/ch04/strings.slg:first}}
```

The capture type decides both what text is accepted and what value you get:

| Capture | Accepts | Gives |
|---|---|---|
| `{n:int}` | digits with an optional sign | an int |
| `{c:char}` | exactly one character | a char |
| `{w:word}` | letters, digits and `_` | a string |
| `{s:str}` | anything, possibly nothing | a string |
| `{n}` | anything, at least one character | an int if it reads as one, otherwise a string |

```sleigh
{{#include ../examples/ch04/strings.slg:kinds}}
```

The bare `{n}` is the one you will type most, because it is shortest and puzzle fields are usually obvious. Know what it does: it converts when it can.

```sleigh
{{#include ../examples/ch04/strings.slg:bare}}
```

The last test is the cost. An identifier that happens to be all digits, or a code with leading zeros, comes back as a number and `"007"` is gone. When a field must stay text, say `{id:word}` or `{id:str}`.

Bare and `str` captures take as little text as they can while still letting the whole pattern match. With one separator that is exactly right. When the separator text can also appear inside a field, check which split you get:

```sleigh
{{#include ../examples/ch04/strings.slg:order}}
```

For anything the five types do not cover, a capture may hold a regular expression. Write it after a name, as `{name:regex}`, or on its own, in which case the names follow the pattern after a colon, in order. After a string pattern, then, a colon introduces capture names; after a plain name it introduces a type.

```sleigh
{{#include ../examples/ch04/strings.slg:regex}}
```

Regex captures convert like bare ones: numeric text becomes an int.

Alternatives and guards work on string patterns as on any other. Each alternative must bind the same names.

```sleigh
{{#include ../examples/ch04/strings.slg:alts}}
```

String patterns are patterns, so they work as function parameters too. For two or three line formats this is the shortest parser there is:

```sleigh
{{#include ../examples/ch04/strings.slg:params}}
```

To match a brace itself, escape it: `\{` and `\}`.

```sleigh
{{#include ../examples/ch04/strings.slg:braces}}
```

A string with braces is a pattern *only* in pattern position. Anywhere else, `"temp {t:int}"` is an ordinary string with braces in it; there is no interpolation.

## Patterns outside match

The left side of `=` may be any pattern, nested as needed, with `_` for parts you do not want:

```sleigh
{{#include ../examples/ch04/destructure.slg:bind}}
```

If the value does not fit, the binding is an error ("pattern did not match"), so a pattern on the left of `=` doubles as a check on the shape of what you were given.

`for`, in loops and in comprehensions, takes any pattern. Looping over a map gives `(key, value)` pairs, and `enumerate` gives `(index, item)`.

```sleigh
{{#include ../examples/ch04/destructure.slg:loops}}
```

The two differ when an element does not fit the pattern. A `for` loop stops with an error. A comprehension skips the element, so a pattern there is also a filter:

```sleigh
{{#include ../examples/ch04/destructure.slg:skip}}
```

That is handy, and it also means a comprehension over the wrong shape of data gives an empty list without complaint.

Function parameters take any pattern, as you have seen. If no overload's pattern fits, the call is an error, which makes a pattern a cheap assertion about the argument.

```sleigh
{{#include ../examples/ch04/destructure.slg:params}}
```

Block parameters take patterns too. Remember that a tuple argument spreads across several parameters, so a list of pairs can be received as `{ a, b => ... }`, and a pair of pairs as two tuple patterns:

```sleigh
{{#include ../examples/ch04/destructure.slg:lambdas}}
```

## Worked puzzle: the tally engine

> The workshop's tally engine keeps a stack of whole numbers, empty at the start, and reads a program with one instruction per line.
>
> - `push N` puts N on top.
> - `add` and `mul` replace the top two numbers with their sum or product.
> - `neg` negates the top number.
> - `dup` pushes a copy of the top number.
> - `swap` exchanges the top two numbers.
> - `drop` discards the top number.
>
> An instruction that needs more numbers than the stack holds jams: it is skipped and the stack is left alone.
>
> **Part 1.** What number is on top when the program ends? An empty stack counts as 0.
>
> **Part 2.** One instruction is faulty. Remove exactly one instruction so that the final top number is as large as possible. What is that number?

The example program:

```text
push 6
push 2
dup
mul
swap
neg
add
push 3
mul
```

The stack goes `6`, then `2 6`, `2 2 6`, `4 6`, `6 4`, `-6 4`, `-2`, `3 -2` and finally `-6`, so the answer to part 1 is -6. For part 2, removing `neg` gives 30, and no other removal does better.

### The instruction set is a type

Seven kinds of instruction, one of which carries a number:

```sleigh
{{#include ../examples/ch04/machine.slg:type}}
```

You could keep the lines as strings and compare them as you go. Don't. Parsing once into a type means every later function works on values that are known to be valid, the rules can be written as patterns over those values, and part 2 can shuffle instructions around without touching text.

### Parsing

One subject-less `match`, mapped over the lines:

```sleigh
{{#include ../examples/ch04/machine.slg:parse}}
```

There is deliberately no `case _`. A line this parser does not know stops the program and is shown in the error.

Test the parser by itself before writing anything that depends on it:

```sleigh
{{#include ../examples/ch04/machine.slg:parsetest}}
```

### One step is an operator

A step takes a stack and an instruction and gives a new stack. That could be a function `step(stack, op)` with a `match` inside. Sleigh lets you define it as an operator instead, with one overload per instruction, and the result reads like the rules in the puzzle text.

The stack is a list with its top at the front, so that list patterns can see the top elements:

```sleigh
{{#include ../examples/ch04/machine.slg:step}}
```

The patterns do the checking. `[a, b, ...rest] >> Add` applies only to a stack of two or more. A stack of one falls through to the last overload, whose two plain names match anything: the jam rule, in one line. Overloads are ranked by how specific their patterns are, so that line would work at the top of the list just as well. It goes last because that is where a reader looks for the default.

The catch-all has a price: it also swallows mistakes. An instruction you forgot to write a rule for would be treated as a jam for ever. So test each rule in isolation. Chains of `>>` run left to right:

```sleigh
{{#include ../examples/ch04/machine.slg:steptest}}
```

### Running it

A program is a list of instructions; running it is a fold over that list, starting from an empty stack.

```sleigh
{{#include ../examples/ch04/machine.slg:run}}
```

Part 2 is brute force: try every program with one instruction missing. With values instead of text, "the program without instruction i" is two slices.

```sleigh
{{#include ../examples/ch04/machine.slg:part2}}
```

Every candidate re-runs the whole program, so the work grows with the square of the program length. For a few hundred instructions that is tens of thousands of steps and takes a fraction of a second. For a hundred thousand it would not finish, and you would need to think instead.

The file ends with a `main` that returns both answers:

```sleigh
{{#include ../examples/ch04/machine.slg:main}}
```

```text
$ sleigh machine.slg machine.txt
(-6, 30)
```

Match or overloads? Use overloads when each case is a rule that stands alone, as here, and when you want an operator. Use `match` when the cases share setup, when order between them matters, or when the choice is a small part of a longer function.

## Pitfalls

- **A repeated name is an equality test.** `case (a, a)` matches only a pair of equal values. Reusing a name by accident makes a pattern stricter than you meant.
- **A lower-case name in a pattern always binds.** You cannot match against the value of an existing variable by naming it. `case limit =>` matches everything and shadows `limit`. Use a guard: `case n if n == limit`.
- **A misspelt constructor is found late.** `case Dupp =>` is "unknown constructor 'Dupp' in a pattern", but only when a value reaches that case. Test every case at least once.
- **A colon means two things.** After a string pattern it names positional captures; after a name it gives a type.
- **`...rest` goes last.** Anywhere else is a parse error.
- **Bare `{n}` converts.** Leading zeros vanish and numeric names become ints. Use `{n:word}` or `{n:str}` to keep text.
- **A string pattern must match the whole string.** A trailing space in the input makes every case fail; the error shows the line in quotes so you can see it.

## Exercises

1. Using the `Crate` type from this chapter, write `depth(c)`: 0 for a `Toy`, and for a `Pack` one more than its deeper side.
2. A walk is given one step per line, as `north 3` or in short form `N3`, likewise for south, east and west, or as the single word `rest`. Write `walk(text)`, the Manhattan distance from start to finish. Tuples add as vectors, and `manhattan` takes one.
3. Write `squash(xs)`, which collapses each run of equal neighbours to a single element: `[1, 1, 2, 2, 2, 1]` becomes `[1, 2, 1]`. Use list patterns.
4. For the tally engine, count how many instructions of a program jam. A function `needs(op)` giving the stack size each instruction requires is a good start; `scan` gives you the stack before each step.
5. Write `deepSum(x)`, the sum of every int anywhere inside a value built from ints, lists and tuples nested to any depth. Anything else counts as 0.

Answers are in the appendix "Answers to the exercises".
