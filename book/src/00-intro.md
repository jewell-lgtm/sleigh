# Before you start

Sleigh is a small language built for one job: getting from a puzzle statement to a correct answer with as little ceremony as possible. Parsing is a line, tests sit next to the code, numbers never overflow, and the standard library knows about grids and shortest paths.

This book has three parts.

- **Part I** is the language. Five short chapters, in order. If you have written any modern language you will be through them quickly.
- **Part II** is technique: one chapter per family of puzzle, from parsing to linear algebra. Each stands alone, so read them in whatever order your current puzzle demands.
- **Part III** is method: how to break an unfamiliar puzzle into parts a computer can do, and how to tell which technique it is asking for. Read it after Part II, or dip into it earlier when a puzzle leaves you with no idea where to start.
- **Part IV** goes further into two areas that come up again and again: the rest of graph theory, and modular arithmetic.
- **Part V** is reference: the whole standard library, the things that trip people up, what is fast and what is slow, and the answers to the exercises.

## The puzzles are invented

Every puzzle in this book was made up for it. None is taken from, or modelled on, a real Advent of Code day, so nothing here can spoil one. The techniques are the ones real puzzles ask for. The inputs are small enough to check by hand.

## Every listing runs

No code in these pages was typed into the prose. Each listing is pulled from a file under `book/examples/`, and each of those files carries its own tests. To run the examples for a chapter:

```text
sleigh book/examples/ch08/maze.slg --test        # just the tests
sleigh book/examples/ch08/maze.slg               # tests, then main, if the file has one
./scripts/check.sh                               # every example in the repository
```

Change them. Break them. The quickest way to learn what a line does is to edit it and watch a test fail.

## Working without a network

Nothing here needs one. The `sleigh` binary is a single file, the book is static HTML, and the examples are plain text. To rebuild either after a change:

```text
cargo build --release --offline      # the interpreter
mdbook build book                    # the book, into book/book/
```

## What Sleigh is not

It is a proof of concept: a tree-walking interpreter of a few thousand lines. It is slow next to a compiled language, roughly a million simple operations a second, and the chapters say so where it matters. Most puzzles are not about speed. For the few that are, Appendix C explains what to do, including when to pick another language.

Error messages are short and sometimes blunt. Appendix B lists the ones you will meet first.

## Conventions

- Code is in `this font`. Listings show Sleigh unless marked otherwise.
- Positions on a grid are `(row, col)`, with rows growing downward, as text is read.
- `1..5` includes 5. `1..<5` does not. This is worth remembering now.
- Each chapter ends with exercises. Try them before looking at Appendix D.

## Keeping track

[Your progress](progress.md) lists every chapter, puzzle and exercise with a box to tick, and five milestones that say what you should be able to do by then. Each exercise has the same box beside it in its chapter, and each chapter ends with one for the reading. The ticks are kept by your browser and need no network. Keep to one way of opening the book, since a browser keeps them per address.

