# Parsing input

Every puzzle starts with a file of text and a paragraph describing what it means. Until that text is a value you can compute with, nothing else can start, and a parser that is subtly wrong produces answers that are subtly wrong with no error to point at.

The good news is that puzzle inputs come in a small number of shapes. This chapter is a catalogue: for each shape, the shortest way to read it that you can also trust. It then builds a parser by hand for a format that nests, and finishes with a puzzle whose input mixes three shapes.

One rule runs through all of it. Parse once, at the top, into values with a clear shape, and test that step on the example before writing any logic.

## What main receives

`fn main(input)` gets the whole input file as one string, with trailing newlines removed and Windows line endings turned into plain `\n`. Leading whitespace and everything in the middle is left as it is. If you read text yourself with `read(path)` or `stdin()`, nothing is trimmed.

The functions below are forgiving about a final newline. Your own `split` calls are not, as you will see.

## Numbers

When the input is numbers and the rest is decoration, `ints` takes every integer out of a string, in order, and ignores everything else.

```sleigh
{{#include ../examples/ch06/shapes.slg:ints}}
```

Applied to the whole input it gives one flat list. When each line is its own record, split into lines first:

```sleigh
{{#include ../examples/ch06/shapes.slg:rows}}
```

When every line holds a known number of values, turn the list into a tuple and bind the parts by name. A tuple pattern does not match a list, which is what `tuple` is for:

```sleigh
{{#include ../examples/ch06/shapes.slg:tuple}}
```

A line with a third number would fail the binding, which is what you want.

`ints` is the most useful parsing function in the language and has exactly one trap. A minus sign directly before a digit is read as a sign, whatever the author of the input meant by it:

```sleigh
{{#include ../examples/ch06/shapes.slg:dash}}
```

When a format uses a dash as a separator, in ranges or dates or identifiers, do not use `ints`. Use `matches` with `\d+`, which has no notion of sign, or a string pattern that names the dash.

`ints` reads integers only. A decimal such as `7.5` comes back as 7 and 5.

## Columns

Whitespace-separated fields are `words`, which splits on any run of spaces, tabs or newlines and never returns an empty string. A row of words is a list, so a function with a list pattern gives the fields names and converts the numeric ones:

```sleigh
{{#include ../examples/ch06/shapes.slg:words}}
```

`words` does not convert anything. `int(s)` does, and it is strict: surrounding spaces are allowed, any other stray character is an error. That strictness is useful, since it tells you when a column is not what you thought.

Sometimes the columns are the records and the rows are incidental. `transpose` turns a list of rows into a list of columns:

```sleigh
{{#include ../examples/ch06/shapes.slg:transpose}}
```

It works on strings too, which reads text written downwards:

```sleigh
{{#include ../examples/ch06/shapes.slg:vertical}}
```

`transpose` stops at the shortest row, so ragged input loses its tail silently. If rows may differ in length, check before you transpose.

## Blank-line blocks

A blank line in the input is nearly always a boundary between groups or sections. `paragraphs` splits there, treating several blank lines in a row as one gap, and each block is still a string, ready for `lines`, `ints` or `words`.

```sleigh
{{#include ../examples/ch06/shapes.slg:paragraphs}}
```

### A header and a body

Many inputs are two different things separated by a blank line: some settings, then the data; a starting state, then the moves. Destructure the result of `paragraphs` and parse each part with whatever suits it.

```sleigh
{{#include ../examples/ch06/shapes.slg:header}}
```

The list pattern `[head, body]` does a second job. If the input turns out to have three blocks, the binding fails with "pattern did not match" instead of ignoring one.

## Key and value records

Records made of `key=value` or `key: value` fields, in any order and with some missing, become maps. `matches` with two groups returns one tuple per field, and a map comprehension collects them.

```sleigh
{{#include ../examples/ch06/shapes.slg:records}}
```

Values that look like numbers arrive as ints, as with bare captures in string patterns. Fields can be absent, so read them with `get(m, k) or(d)` or test with `in`; `m[k]` on a missing key is an error.

Because `matches` scans the whole string and does not care about line breaks, the same function reads records that sprawl over several lines and are separated by blank ones:

```sleigh
{{#include ../examples/ch06/shapes.slg:multiline}}
```

## Instruction lines

A line that follows one of a few fixed templates is a job for string patterns in a `match`, covered in the chapter "Types and match". Give the result a sum type when the lines are of different kinds:

```sleigh
{{#include ../examples/ch06/shapes.slg:instr}}
```

Three habits make these parsers dependable. Use `{n:int}` and `{w:word}` where you know the kind of field, so that a line of the wrong form fails to match instead of matching strangely. Leave out the `case _`, so an unexpected line is an error that shows the line. And keep the patterns aligned in the source: a missing space is easier to see in a column.

Braces in a string pattern mark captures, so a literal brace in the input is written `\{` or `\}`:

```sleigh
{{#include ../examples/ch06/shapes.slg:braces}}
```

### Lists inside lines

A field that holds a list is captured whole with `{name:str}` and then split.

```sleigh
{{#include ../examples/ch06/shapes.slg:split}}
```

`split` is literal. It cuts at exactly the separator you give and trims nothing, as the last test shows, so match the separator including its space. It returns a list, not a tuple, and that matters in comprehensions: `for (a, b) in ...` over lists matches nothing and yields an empty result, where `for [a, b] in ...` is what you meant.

When the pieces are all numbers, skip `split` and call `ints` on the captured text.

## Scattered tokens

Some inputs bury the useful parts in noise, or repeat a small pattern an unknown number of times per line. `matches(text, regex)` returns every match, left to right. What you get for each match depends on the groups in the regex: none, the matched text; one group, that group; several, a tuple of them. Text that reads as a number becomes an int in every case.

```sleigh
{{#include ../examples/ch06/shapes.slg:matches}}
```

Strings keep their backslashes, so `"\d+"` is the regex `\d+` with no doubling. Literal brackets, dots and plus signs in a regex still need their own backslash: `"\("`.

`matches` finds what fits and says nothing about what did not. That is its purpose, and also the reason not to use it for a strict format: malformed lines vanish instead of failing.

## Grids, digits and bases

A picture made of characters is a grid, and reading one is a single call:

```sleigh
{{#include ../examples/ch06/shapes.slg:grid}}
```

The result is a map from `(row, col)` to the char there. Everything else about grids is in the chapter "Grids and vectors".

A line of digits with no separators is `digits`, which accepts a number or a string and gives a list of ints. A single digit char converts with `int`.

```sleigh
{{#include ../examples/ch06/shapes.slg:digits}}
```

`ints("301")` would give `[301]`; `digits` is the one that takes the number apart.

For other bases, `int(s) base(b)` reads a string in base 2 to 36, and `base(n, b)` writes a number as a string. Rows of two symbols are often binary numbers in disguise:

```sleigh
{{#include ../examples/ch06/shapes.slg:base}}
```

## Nested formats

Everything so far has been flat: a line can be understood without knowing what came before it. Formats that nest are different. Brackets inside brackets cannot be matched by a regular expression or a string pattern, because the pattern would have to count.

The technique is recursive descent, and it is less work than its name suggests. Write one function for each kind of thing in the format. Each function is told where to start reading, reads one complete thing, calling the other functions for the parts inside it, and reports what it read and where it stopped.

Here is an invented format. A consignment is either a toy, written as its weight, or a crate, written as a pair of round brackets around any number of consignments separated by spaces:

```text
(3 (1 2) () 4)
```

A crate can be empty, and crates nest to any depth. The natural shape for the parsed result is a type that nests the same way:

```sleigh
{{#include ../examples/ch06/nested.slg:type}}
```

### Tokens first

Parsing character by character means handling spaces and multi-digit numbers inside the parser. It is simpler to cut the text into tokens first, and `matches` with alternatives does that in one line: an opening bracket, or a closing bracket, or a run of digits.

```sleigh
{{#include ../examples/ch06/nested.slg:tokens}}
```

The numbers arrive as ints and the brackets as strings. Spaces are gone.

### One function per kind of thing

```sleigh
{{#include ../examples/ch06/nested.slg:parser}}
```

`item` decides by looking at one token. An opening bracket means a crate, so it hands over to `crate`, starting after the bracket. Anything else is a toy, one token long.

`crate` collects items until it sees the closing bracket, and each of those items is read by `item`, which may call `crate` again. That mutual recursion is the whole trick: the nesting of the calls mirrors the nesting of the text. The position is threaded through by hand. Every function returns the place it stopped, and the caller carries on from there.

Positions are passed as an index into the token list. A version that passed "the remaining tokens" as a list would be prettier and would copy the list at every step.

`parse` checks that the whole input was consumed. Without that check, `"(1) 2"` would parse as a crate and the 2 would be dropped without a word.

```sleigh
{{#include ../examples/ch06/nested.slg:tests}}
```

A crate that is never closed runs off the end of the tokens and stops with an index error. For puzzle input, which is well formed, that is enough.

With a real tree in hand, questions about the structure are short recursive functions:

```sleigh
{{#include ../examples/ch06/nested.slg:use}}
```

The same plan handles arithmetic expressions, nested lists with commas, and directory-like listings. Identify the kinds of thing, give each a function that returns `(value, next position)`, and let them call each other.

## Give the data a shape

Before solving, decide what the parsed value looks like. The choice is usually between three things.

- **A tuple** when every record has the same fields: `("elm", 12, 4)`. Tuples destructure in block parameters, compare and sort field by field, and work as map keys.
- **A map** when the natural question is a lookup: stock by name, neighbours by node.
- **A sum type** when records come in kinds with different fields, or when a tuple would need a tag in its first position to say what the rest means. Constructors name the kinds, patterns take them apart, and an unhandled kind is an error.

Avoid carrying raw strings past the parser. A solver that calls `split` in its inner loop is slower, and it hides the format in the place you will look last.

## Worked puzzle: the paint shop

> The paint shop's day is described in three blocks separated by blank lines.
>
> The first block is the stock: one colour per line with the number of tins on the shelf.
>
> The second block is the recipes: for each toy, the tins of each colour needed to paint one.
>
> The third block is the day's orders, in sequence. `make N TOY` paints N of that toy, using the tins its recipe needs N times over. An order is all or nothing: if any colour would run short, the whole order is skipped and no paint is used. `restock COLOUR N` adds N tins.
>
> **Part 1.** How many toys are painted in total?
>
> **Part 2.** At the end of the day, consider each toy separately: how many more of it could be painted from what is left? Report the toy with the largest number, and the number.

```text
red: 40
green: 25
gold: 8

drum = red 3, gold 1
kite = green 2, red 2
star = gold 2

make 5 drum
make 4 kite
restock gold 6
make 3 star
make 20 kite
```

Five drums, four kites and three stars are painted. The last order needs 40 green and is skipped, so the answer to part 1 is 12. That leaves 17 red, 17 green and 3 gold, enough for 3 drums, 8 kites or 1 star: part 2 is kite, 8.

### Three blocks, three shapes

The stock is a lookup by colour, so it is a map. The lines are regular enough for `matches`:

```sleigh
{{#include ../examples/ch06/paint.slg:stock}}
```

A recipe is a name and a list of `(colour, tins)` pairs. Each line is a string pattern with a list inside, and each list element is a smaller string pattern:

```sleigh
{{#include ../examples/ch06/paint.slg:recipes}}
```

Orders come in two kinds with different fields, which is what a sum type is for:

```sleigh
{{#include ../examples/ch06/paint.slg:orders}}
```

Each of those was tested on one line before going further. Now the top level, which only splits and delegates:

```sleigh
{{#include ../examples/ch06/paint.slg:parse}}
```

That test is worth its five lines. It runs the parser over the whole example and checks counts and a couple of spot values. Counting is the cheapest strong check there is: an off-by-one in block splitting, or a line that silently failed to parse, shows up as a wrong length. A comprehension whose pattern does not fit its data, such as a tuple pattern over the lists that `split` returns, would show up here as a length of 0, long before a wrong answer.

### Solving

With the data in shape, the solution is a direct reading of the rules. The stock changes as orders are processed, so it is a `var`, and the orders are matched by kind.

```sleigh
{{#include ../examples/ch06/paint.slg:solve}}
```

The guard on the first `Make` case carries the all-or-nothing rule, and the second `Make` case is the skipped order, written out so that it is visibly deliberate. `stock[colour]` is used without a default on purpose: a recipe naming a colour that is not stocked is a mistake in the parser or the input, and an error is the right response.

Part 2 reuses both the parser and the simulation:

```sleigh
{{#include ../examples/ch06/paint.slg:part2}}
```

Putting the count first in each tuple lets `max` choose by count.

```sleigh
{{#include ../examples/ch06/paint.slg:main}}
```

```text
$ sleigh paint.slg paint.txt
(12, ("kite", 8))
```

Count the lines: the parser is about as long as the solver. That is normal for this kind of puzzle, and it is why the parsing deserves its tests.

## Pitfalls

- **`ints` treats `-` before a digit as a sign.** `"3-5"` is `[3, -5]`. Use `matches(s, "\d+")` or a string pattern for ranges.
- **`split` trims nothing and returns lists.** Split on `", "` when there is a space, and destructure with `[a, b]`, not `(a, b)`.
- **A trailing newline survives `read` and `stdin`.** `split(text, "\n")` then ends with an empty string. `lines` does not have this problem; `main(input)` is trimmed for you.
- **Bare captures and `matches` convert numeric text to ints.** An identifier such as `"0042"` becomes 42. Use `{id:word}` in a pattern, or keep the text another way, when it must stay a string.
- **`matches` skips what it does not recognise.** Good for noisy text, wrong for validation.
- **`transpose` cuts to the shortest row.**
- **A tuple pattern does not match a list.** `words`, `ints` and `split` give lists: use `[a, b]`, or convert with `tuple`.
- **Line endings.** `main(input)` is normalised. Text from `read` or `stdin` on a Windows file keeps its `\r` characters: `lines` and `paragraphs` cope with them, `split(text, "\n")` does not.

## Exercises

1. A score card has lines such as `Holly: 7, 9, 4`, with any number of marks. Write `scores(text)`, a map from name to list of marks, and `winner(text)`, the name with the highest total.
2. An arrivals board has lines `08:15 Sprucewood +3` (three minutes late) or `09:40 Tarn on time`. Write `arrival(line)` giving `(minutes after midnight of the actual arrival, place)`, and `lastIn(text)`, the place whose sled actually arrives last.
3. A panel of lamps is drawn with `#` for lit and `.` for dark. Reading each *column* from top to bottom as a binary number, write `columnCodes(text)`, the list of those numbers from left to right.
4. Extend the crate parser so that a consignment may also be a named item, a word such as `bell`: `(3 bell (2 star))`. Add a constructor for it, and write `names(item)`, every name in the consignment in order.
5. A line lists bays as `4-9,12,15-20`: ranges with both ends included, and single bays. Write `spans(line)`, a list of `(lo, hi)` pairs with a single bay as `(n, n)`, and `covered(line)`, the number of bays listed. Assume no overlaps.

Answers are in the appendix "Answers to the exercises".
