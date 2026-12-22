# Hello, Sleigh

A Sleigh solution is one file. The tests sit beside the code and run before anything else. This chapter builds the interpreter, runs a first program, and solves one small puzzle from start to finish.

## Building it

Sleigh is a Rust program. From the root of the repository:

```text
cargo build --release
```

The first build downloads five small crates, so do it before you lose the network. After that nothing needs a connection. The result is a single binary, `target/release/sleigh`, with the standard library compiled into it. Put it on your `PATH`, or type the path each time; the rest of the book writes plain `sleigh`.

The examples live in `book/examples`, one directory per chapter. The commands below assume you are in `book/examples/ch01`.

## A first program

```sleigh
{{#include ../examples/ch01/hello.slg}}
```

```text
$ sleigh hello.slg

Hello, Sleigh
```

There is no print statement here. A program's entry point is a function called `main`, and whatever `main` returns is printed as the answer. Sleigh also reports how long the run took, on standard error, so that the answer stays the last line of standard output.

`fn name(params) = expression` defines a function. Comments start with `#`. A statement ends at the end of its line: there is no semicolon.

## Giving it input

Puzzles come with an input file. Give `main` one parameter and Sleigh reads the file for you and passes it in as a string, with trailing newlines trimmed:

```sleigh
{{#include ../examples/ch01/count.slg}}
```

```text
$ sleigh count.slg count.txt
✓ test main("a\nb\nc") == 3
✓ test main("") == 0

4
```

Three things happened. Both `test` lines ran and passed. Then `main` was called with the contents of `count.txt`, which has four lines. Then the result was printed.

The ways to run a file:

```text
sleigh day.slg              tests, then main with input.txt from the same directory
sleigh day.slg other.txt    tests, then main with other.txt
sleigh day.slg -            tests, then main with standard input
sleigh day.slg --test       tests only
sleigh day.slg --watch      run again every time the file is saved
```

If there is no input file, the tests still run and Sleigh says it is skipping `main`. That is a perfectly good way to work until you have an input.

A `main` with no parameter is handed nothing. It reads what it needs with `stdin()`, or with `read("some/file.txt")`:

```sleigh
{{#include ../examples/ch01/stdin.slg}}
```

```text
$ echo "three small words" | sleigh stdin.slg
✓ test words("to the  loft\nand back") |> len == 5

3
```

Unlike the input handed to `main(input)`, the strings from `stdin()` and `read` keep their trailing newline. Most of the time `fn main(input)` is what you want, and the rest of the book uses it.

## Tests beside the code

A `test` line is an expression that must be true. The most useful form is `test left == right`, because when it fails Sleigh shows both sides.

Tests are how you work in Sleigh. A puzzle statement gives a small example and its answer; you paste the example into the file, write the test, and then write code until the test passes. Only then is the real input worth running, and Sleigh enforces that order: `main` does not run while any test fails.

Leave `--watch` running in one terminal and edit in another. Every save clears the screen and reruns the tests, then `main`. Saving the input file triggers a run too.

## A first puzzle: the stocktake

> The workshop pantry has a ledger with one line per shelf. Each line lists the weights of the jars on that shelf. A shelf is *balanced* when its heaviest jar weighs no more than all the other jars on the shelf put together. Add up the total weight of every balanced shelf.

```text
3 4 5
10 2 3
6 6
1 1 9 2
```

The first shelf is balanced: 5 is no more than 3 + 4. The second is not: 10 outweighs 2 + 3. The third is balanced, just: 6 against 6. The fourth is not. The balanced shelves weigh 12 and 12, so the answer is 24.

Start with the rule, because it is the part you can get wrong. If the heaviest jar is `max(jars)`, the others together weigh the total minus that.

```sleigh
{{#include ../examples/ch01/shelves.slg:balanced}}
```

A test that is just a boolean expression passes when it is true. These three come straight from the worked example in the statement, including the edge case where the two sides are equal.

Now the whole answer:

```sleigh
{{#include ../examples/ch01/shelves.slg:main}}
```

Read it top to bottom. Take the input; split it into lines; turn each line into its list of integers; keep the balanced ones; replace each with its total; add those up. `example` is a name bound at the top of the file to the example text, a string that runs over four lines.

`ints` pulls every integer out of a string and ignores whatever lies between them, so it handles spaces, commas or prose equally well. It is the first thing to reach for on most inputs. The chapter Parsing input covers the rest.

```text
$ sleigh shelves.slg shelves.txt
✓ test balanced([3, 4, 5])
✓ test !balanced([10, 2, 3])
✓ test balanced([6, 6])
✓ test main(example) == 24

24
```

## Pipelines

`x |> f` means `f(x)`. With more arguments, the left side becomes the first: `xs |> take(2)` means `take(xs, 2)`.

```sleigh
{{#include ../examples/ch01/pipes.slg:same}}
```

```sleigh
{{#include ../examples/ch01/pipes.slg:args}}
```

Nearly every library function takes the collection it works on as its first argument, which is what makes pipelines read well.

`|>` binds tighter than a comparison, so `shelf |> ints |> sum == 15` compares the piped result with 15 and needs no brackets. A line that starts with `|>` continues the expression on the line before, so a long pipeline can be laid out one stage per line:

```sleigh
{{#include ../examples/ch01/pipes.slg:lines}}
```

A pipeline is not obligatory. When the stages stop being a straight line, or when you want to look at an intermediate value, give the function a block body and name things. The last expression of the block is the result.

```sleigh
{{#include ../examples/ch01/pipes.slg:steps}}
```

`filter { sum(it) > 12 }` passes a small function written in braces; `it` is its argument. The chapter Functions explains every form of this.

## When a test fails

Suppose you had written `<` instead of `<=` in `balanced`. The run looks like this:

```text
✓ test balanced([3, 4, 5])
✓ test !balanced([10, 2, 3])
✗ test balanced([6, 6])
    line 14: was false
✗ test main(example) == 24
    line 25: got 12, expected 24

2 of 4 tests failed — not running main
```

Each failure names its line. A boolean test can only say `was false`. An `==` test shows the value it got and the value it expected, which is usually enough to see the mistake: 12 instead of 24 means one shelf went missing, and the failing test above it says which.

This is the reason to test small functions as well as `main`. The more specific failure points at the cause.

Errors at run time are reported the same way, against the test that hit them. Forget the `map(ints)` step and try to `sum` a line of text:

```text
✗ test main("3 4 5") == 12
    line 1: no operator '3' + ' '
```

The message says that something tried to add the character `'3'` to the character `' '`. Sleigh checks types as the program runs, not before, so a mistake like this shows up only when a test exercises it. That is another reason to have tests.

A test can also have a name and a block body, for when a check needs a few lines of setup: `test "a name" { ... }`. The block's last expression is the verdict. Later chapters use this form often.

## Looking inside

`print(x)` writes `x` to standard error and returns it. Because it returns its argument, you can drop it into the middle of a pipeline without changing what the pipeline computes:

```sleigh
{{#include ../examples/ch01/debug.slg:print}}
```

```text
[[3, 4, 5]]
✓ test main("3 4 5\n10 2 3") == 12
```

The list of balanced shelves appears before the test's tick, because the test is what ran the code.

`print` with several arguments writes each on its own line and returns the last, which lets you label a value. `trace` is another name for the same function.

```sleigh
{{#include ../examples/ch01/debug.slg:returns}}
```

Since the output goes to standard error, `sleigh day.slg 2>/dev/null` hides it without your having to delete the calls.

## Working offline

Once the interpreter is built, nothing in this book needs a network. For documentation you have the reference appendix, which lists every library function, and the files in `examples/` and `src/prelude.slg`, which are short enough to read.

When you are not sure what something does, ask the interpreter. Write a line or two in a scratch file with a `test` whose expected value is a guess, and read the `got` side of the failure. It is quicker than looking it up.

## Pitfalls

- **`main` did not run.** A test failed, or there is no input file. Sleigh says which.
- **Trailing newlines.** The string handed to `main(input)` has them trimmed. Strings from `stdin()` and `read` are untouched. `lines` copes with both.
- **One statement per line.** There is no `;`. To continue an expression, start the next line with `|>` or another binary operator (any but `-`, which would read as a negative number), or break inside brackets.
- **`{ }` is always code.** Braces never make a map or a set. The chapter Values and collections shows the literals that do.
- **Types are checked as the code runs.** A line that no test reaches has not been checked at all.
- **It is an interpreter, and not a fast one.** Expect about a million simple operations a second. The answers in this book finish in well under a second; a brute-force loop over a hundred million cases will not finish before you land.

## Exercises

Use the stocktake ledger for all four. The example input is in `shelves.txt`.

1. How many shelves are *not* balanced? The example should give 2.
2. What does the heaviest shelf weigh in total? The example should give 15.
3. A shelf is *steady* when its heaviest jar is at most 2 heavier than its lightest. How many jars stand on steady shelves? The example should give 5.
4. Write a program whose `main` takes no parameter, reads the ledger from standard input, and returns the number of jars in the whole pantry. Keep the counting in a function of its own so that you can still test it. Piping `shelves.txt` in should give 12.
