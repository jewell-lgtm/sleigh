# Values and collections

Most of a puzzle solution is data: numbers read from a file, put into lists, sets and maps, then counted, sorted and compared. This chapter is a tour of the values Sleigh has and the functions that work on them. It is the longest chapter in Part I because it is the one you will use most.

Two ideas run through all of it. Every value is immutable: a function that "changes" a list gives you a new list. And every value can be tested for equality with, and sorted against, every other, so anything can go in a set or be a map key.

## Numbers

```sleigh
{{#include ../examples/ch02/numbers.slg:ints}}
```

Integers have no size limit. A product that would overflow 64 bits just keeps growing, so you never need to ask whether an answer fits. Big numbers are slower than small ones, but not by enough to notice in a puzzle.

Division comes in two forms, and you nearly always want `//`.

```sleigh
{{#include ../examples/ch02/numbers.slg:division}}
```

`//` rounds down, towards negative infinity, and `%` matches it: for a positive modulus the result is never negative. That is the behaviour you want for wrapping round a ring of positions, and it saves the `((n % m) + m) % m` dance other languages need.

`/` does not round at all. It gives an exact fraction:

```sleigh
{{#include ../examples/ch02/numbers.slg:fractions}}
```

There are no floating-point numbers in Sleigh, so there is no rounding error. Fractions earn their keep when a puzzle needs simultaneous equations or intersecting lines; the chapter Linear algebra with exact fractions is about that. The everyday risk is typing `/` when you meant `//` and finding `7/2` in your output.

Booleans are `true` and `false`, combined with `&&`, `||` and `!`. There are no words `and`, `or`, `not`.

```sleigh
{{#include ../examples/ch02/numbers.slg:bools}}
```

`if` is an expression with a value. The braces are required, and so is a real boolean: `if 1 { ... }` is an error, not a truthy test.

## Characters and strings

A string is written in double quotes, a single character in single quotes. They are different kinds of value.

```sleigh
{{#include ../examples/ch02/text.slg:chars}}
```

This matters in practice. Index a string, or loop over it, and you get chars, so compare against `'#'`, not `"#"`. The two are never equal, and the comparison quietly gives `false`.

```sleigh
{{#include ../examples/ch02/text.slg:strings}}
```

There is no string interpolation. Backslashes are kept as they are, apart from `\n`, `\t` and `\"`, which keeps regular expressions readable.

Chars are not numbers, so `'a' + 1` is an error. Convert with `ord` and `chr`:

```sleigh
{{#include ../examples/ch02/text.slg:charcodes}}
```

## Tuples

A tuple is a fixed group of values in round brackets. Use one whenever two or three things travel together: a position, a name with a score, a state in a search.

```sleigh
{{#include ../examples/ch02/collections.slg:tuples}}
```

Taking a tuple apart with a pattern on the left of `=` is more readable than indexing, and patterns work in most places a name does. Tuples of numbers add, subtract and scale like vectors, which the chapter Grids and vectors puts to work.

## Lists

```sleigh
{{#include ../examples/ch02/collections.slg:lists}}
```

A list is an ordered sequence of anything. Indexes start at 0; a negative index counts back from the end. An index out of range is an error, not a silent nothing.

Index with a range to take a slice. Strings and tuples index and slice the same way.

```sleigh
{{#include ../examples/ch02/collections.slg:slices}}
```

A slice that runs past the end is clipped, not an error. `put(xs, i, v)` gives a copy with one item replaced, and works on tuples and maps too.

## Sets

A set is written like a list with a `#` in front. It holds each value at most once.

```sleigh
{{#include ../examples/ch02/collections.slg:sets}}
```

Sets are kept in sorted order, not insertion order. That makes `first` and `last` of a set its smallest and largest members, and it means two sets with the same members print identically. Membership tests are fast however big the set is; on a list, `in` has to look at every item.

Reach for a set when the question is "have I seen this before?" or "how many different ones are there?"

## Maps

A map is written in square brackets with `key: value` pairs.

```sleigh
{{#include ../examples/ch02/collections.slg:maps}}
```

Maps are sorted by key as well. Any value can be a key: a tuple, a list, another map. A map from `(row, col)` to a char is how Sleigh represents a grid.

Remember that `{ }` is never data. In Sleigh, braces always hold code.

Looking up a key that is not there is an error. When absence is expected, say what you want instead:

```sleigh
{{#include ../examples/ch02/collections.slg:missing}}
```

`get(m, k) or(d)` is one function with a two-part name; the chapter Functions explains how those work. On a list or string it accepts the same indexes as `xs[i]`, negative ones included, and gives the default for the rest.

## Membership

`in` asks whether a collection holds a value, and `!in` asks the opposite.

```sleigh
{{#include ../examples/ch02/collections.slg:in}}
```

## Ranges

```sleigh
{{#include ../examples/ch02/ranges.slg:ranges}}
```

This is the rule to burn in: `a..b` includes `b`. `a..<b` does not. Use `..` when the puzzle says "from 1 to 5" and `..<` when you are counting indexes. Getting it wrong gives an off-by-one error or an index out of bounds, and it is the most common mistake people bring from other languages.

A range is a sequence, so it goes wherever a list goes:

```sleigh
{{#include ../examples/ch02/ranges.slg:use}}
```

Leave off the end and the range goes on for ever. You cannot turn an endless range into a list, but `take`, `takeWhile` and `find` consume only as much of it as they need.

```sleigh
{{#include ../examples/ch02/ranges.slg:endless}}
```

`find` returns the first item that passes a test. On a finite sequence with no such item it returns `()`, the empty value; on an endless one it never returns.

## Operators on collections

```sleigh
{{#include ../examples/ch02/operators.slg:sets}}
```

`&` and `|` bind more loosely than `==`, as they do in C. `a & b == c` means `a & (b == c)`, which fails with a confusing message, so bracket the set expression whenever a comparison follows.

```sleigh
{{#include ../examples/ch02/operators.slg:lists}}
```

There is no `-` for lists, because it is not clear what it should do with duplicates.

```sleigh
{{#include ../examples/ch02/operators.slg:maps}}
```

Adding two maps keeps every key, with the right-hand map winning where both have one. Subtracting a set removes those keys and ignores any that were not there. When clashing values should be combined instead of replaced, `merge(a, b) with { ... }` takes a function to do it.

## Comprehensions

A comprehension builds a collection by describing its members. You will write a great many.

```sleigh
{{#include ../examples/ch02/comprehensions.slg:basic}}
```

The same form builds a set or a map: put `#` in front, or give `key: value`.

```sleigh
{{#include ../examples/ch02/comprehensions.slg:kinds}}
```

Several `for` clauses nest like loops, and `if` clauses filter. They can be mixed in any number.

```sleigh
{{#include ../examples/ch02/comprehensions.slg:nested}}
```

The variable of a `for` can be a pattern, which takes each item apart as it arrives. Looping over a map gives `(key, value)` tuples, so this is the usual way to walk one.

```sleigh
{{#include ../examples/ch02/comprehensions.slg:destructure}}
```

`enumerate` pairs each item with its index, index first.

When should you use a comprehension and when a pipeline of `map` and `filter`? They do the same work. A comprehension is better with two or more `for` clauses, or when you are building a map or a set. A pipeline is better when there are several stages after one another.

## The functions you will use every day

All of these take the sequence as their first argument, so all of them pipe. A block in braces after the call is a function passed as the last argument, with `it` as its parameter; a block that names its parameters starts `{ a, b => ...`. The next chapter covers that syntax properly.

Transforming and testing:

```sleigh
{{#include ../examples/ch02/sequences.slg:transform}}
```

Boiling a sequence down to one value:

```sleigh
{{#include ../examples/ch02/sequences.slg:fold}}
```

`fold` is the general tool: any loop that updates one running value can be written as a fold. `sum`, `count`, `max` and the rest are the common folds with names, and when one of them fits it is clearer.

Ordering:

```sleigh
{{#include ../examples/ch02/sequences.slg:order}}
```

`sortBy`, `minBy` and `maxBy` take a function that gives the key to compare by. There is no descending sort: reverse the result, or sort by a negated key.

Taking pieces:

```sleigh
{{#include ../examples/ch02/sequences.slg:slice}}
```

`windows(xs, n)` gives every run of `n` neighbours, overlapping. `chunks(xs, n)` cuts the sequence into pieces of `n`, the last one possibly short. Windows of 2 are how you compare each item with the next.

Combining and reshaping:

```sleigh
{{#include ../examples/ch02/sequences.slg:combine}}
```

`zip` stops at the shorter input. `transpose` turns rows into columns, which is exactly what you need when an input lists things across but the puzzle asks about them down.

Tallying:

```sleigh
{{#include ../examples/ch02/sequences.slg:tally}}
```

`counts` gives a map from each distinct item to how often it appears. `groupBy` gives a map from a key to the list of items with that key. Between them they answer most "how many of each" questions in one call.

The functions compose. Two small examples:

```sleigh
{{#include ../examples/ch02/sequences.slg:together}}
```

They also take any sequence, not only lists:

```sleigh
{{#include ../examples/ch02/sequences.slg:kinds}}
```

The result is a list in nearly every case. The exception is `map` and `filter` on a set, which give a set back, so mapping a set can shrink it.

On cost: each of these walks its whole input, and `sort` does a little more. With lists of a few thousand items you can chain them freely. With a million items, each stage with a block takes a few tenths of a second, and a long pipeline of them starts to be felt.

## Values do not alias

Binding a collection to a second name never links the two. Later chapters introduce `var`, which lets a name be updated in place; even then, nobody else's copy changes.

```sleigh
{{#include ../examples/ch02/semantics.slg:copy}}
```

The same holds across function calls. A function cannot alter a list you pass it; it can only return a new one.

```sleigh
{{#include ../examples/ch02/semantics.slg:args}}
```

So a whole family of bugs is absent: no defensive copying, no grid that changes behind your back because two states shared it. The copy is not made eagerly either. The data is shared until one side changes it, so passing a big map around costs nothing. The chapter State and loops has the details.

## Equality and ordering

`==` compares by content, all the way down.

```sleigh
{{#include ../examples/ch02/semantics.slg:equal}}
```

Nothing is ever converted to make a comparison work. A char is not a string, a list is not a set, a range is not a list. When a test fails with `got [1, 2, 3], expected #[1, 2, 3]` the values are right and the kinds differ: convert one side with `list` or `set`.

Ordering is by content too, left to right, which is what makes tuples such useful sort keys.

```sleigh
{{#include ../examples/ch02/semantics.slg:order}}
```

To find the item with the largest score, build `(score, item)` tuples and take `max`. To sort by one thing and break ties by another, sort by a tuple of both.

`<`, `>`, `<=` and `>=` work only between values of the same kind. Comparing a number with a string is an error, `cannot order a int against a str`, which usually means you forgot to convert some text with `int`. For the same reason `1 < 2 < 3` is an error: write `1 < 2 && 2 < 3`.

Sorting is more forgiving. `sort`, `min`, `max`, sets and map keys accept any mixture, and put the kinds in a fixed, arbitrary order:

```sleigh
{{#include ../examples/ch02/semantics.slg:mixed}}
```

That is what lets any value live in a set or be a map key. If a sort comes out strangely, check whether the list mixes numbers with numbers still held as text.

## A puzzle: the skating rota

> The pond has a rota. Each line is one skating session and lists the skaters who signed up for it. Nobody is listed twice in a session.
>
> Part one: how many skaters signed up for more than one session?
>
> Part two: two sessions *clash* by the number of skaters they have in common. Find the two sessions that clash most, and give the names they share, in alphabetical order, separated by commas.

```text
ada bo cy
bo dee
ada cy dee eli
fay
```

Ada, Bo, Cy and Dee each appear twice, so part one is 4. Sessions one and three share Ada and Cy; no other two sessions share more than one skater. Part two is `ada,cy`.

Parsing is two calls: split into lines, split each line into words.

```sleigh
{{#include ../examples/ch02/rota.slg:parse}}
```

Part one is a tally. Flatten the sessions into one list of names, count each, and keep the names seen more than once.

```sleigh
{{#include ../examples/ch02/rota.slg:part1}}
```

The function returns the set of names, not its size, because a set is easier to check against the example by eye. `main` can take the length.

Part two is about what sessions have in common, which means sets and `&`. Make each session a set, intersect every pair, and take the largest result.

```sleigh
{{#include ../examples/ch02/rota.slg:part2}}
```

The two `for` clauses visit each pair once: `j` starts above `i`. This is where `..<` is right and `..` would run off the end of the list. A set is sorted, so `join` gives the names in alphabetical order with no extra step.

With 4 sessions there are 6 pairs. With 1,000 there would be half a million intersections, which still takes well under a second. Trying every pair is often good enough, and you can tell in advance by squaring the input size.

```sleigh
{{#include ../examples/ch02/rota.slg:main}}
```

When a puzzle has two parts, returning both as a tuple from `main` is a simple way to see both answers.

## Pitfalls

- **`1..5` includes 5.** Use `0..<len(xs)` for indexes.
- **`'a'` is not `"a"`.** Indexing or looping over a string gives chars.
- **`/` gives a fraction.** `//` is integer division.
- **`a & b == c` needs brackets** round `a & b`. The same goes for `|`.
- **`m[k]` on a missing key is an error.** Use `get(m, k) or(d)`, or test with `in` first.
- **Sets and maps are sorted, not in insertion order.** If the order of arrival matters, keep a list.
- **`in` on a map looks at keys**, and looping over a map gives `(key, value)` tuples.
- **A range is not a list.** `(1..3) == [1, 2, 3]` is false. Wrap the range in `list`.
- **`<` needs two values of the same kind.** `==` does not, and is simply false across kinds.
- **`flatten` removes one level only.**
- **`first`, `last`, `min`, `max` and `reduce` fail on an empty sequence.** `sum` of nothing is 0, and `find` with no match gives `()`.

## Exercises

The first two use the skating rota.

1. How many skaters signed up for exactly one session? The example should give 2.
2. In which sessions is every skater a regular, that is, someone signed up for more than one session? Number the sessions from 1. The example should give `[1, 2]`.
3. A row of handbells is a *round* when it uses each of the numbers from 1 up to its length exactly once, in any order. Write `isRound`. `[3, 1, 2, 4]` is a round; `[1, 2, 2, 4]` and `[1, 2, 5]` are not.
4. How many different numbers appear in a multiplication table that runs from 1 × 1 to 9 × 9?
5. Write `tidy`, which sorts a list of names by length, shortest first, and alphabetically among names of the same length. `["wren", "owl", "robin", "kite", "jay"]` should become `["jay", "owl", "kite", "wren", "robin"]`.
