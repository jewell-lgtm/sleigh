# Grids and vectors

A great many puzzles hand you a rectangle of characters: a floor plan, a field, a board. Then they ask you to walk around it, look along it, or change every cell according to its neighbours. The work is nearly always the same three things: a position, a direction, and a lookup of what is at a position.

Sleigh has no grid type. It has tuples that add like vectors and a map from position to character, and the grid functions in the prelude are a few lines of Sleigh each. This chapter shows how far those two ideas go.

## Tuples are vectors

Arithmetic on tuples works element by element, and a tuple times a number scales it.

```sleigh
{{#include ../examples/ch07/vectors.slg:arith}}
```

That is the whole vector library. A position is a tuple, a direction is a tuple, and "three steps that way" is `p + d * 3`. A tuple also divides by a number, and `%` and `//` work by a number or by another tuple, which the section on wrap-around uses. `abs` and `sign` apply to each component, so `sign(q - p)` is the unit step that heads from `p` towards `q` along a row, column or diagonal. There is no tuple times tuple: take the tuples apart when you need that.

`manhattan` is the distance along grid lines, the number of 4-way steps between two cells when nothing is in the way. It takes tuples of any length.

## Row first, and rows grow downward

A position on a grid is `(row, col)`, in that order, with row 0 at the top. That is the reverse of the `(x, y)` habit from school, and it is chosen deliberately. Text arrives as lines, so the first index you ever have is the line number, and `lines(text)[r][c]` is the natural way to reach a character. Sorting positions puts them in reading order, which is also the order `findAll` and a `for` loop over a grid give you. And the grid prints the way you index it.

The cost is that north is *minus* one row. The prelude names the directions so that you never write the signs yourself:

```sleigh
{{#include ../examples/ch07/vectors.slg:compass}}
```

`turnRight` is clockwise as you look at the printed grid, and it works on any vector, not only the four named ones. Two right turns negate a direction. `dirs8` adds the diagonals.

If a puzzle states its coordinates as `x,y`, either swap them once while parsing or keep them as `(x, y)` throughout and do not use the compass names. Mixing the two conventions in one program is the commonest grid bug there is.

Tuples compare left to right, so the smallest position in a set is the topmost, and the leftmost within that row:

```sleigh
{{#include ../examples/ch07/vectors.slg:order}}
```

Vectors already make short work of route puzzles that have no grid at all. Here a route is a list of legs such as `N3`, and the end of the route is the sum of the legs:

```sleigh
{{#include ../examples/ch07/vectors.slg:route}}
```

When you need the places in between, `scan` keeps every partial sum:

```sleigh
{{#include ../examples/ch07/vectors.slg:stops}}
```

## A grid is a map

`grid(text)` turns a block of text into a map from `(row, col)` to the character there.

```sleigh
{{#include ../examples/ch07/grids.slg:make}}
```

Because it is an ordinary map, everything from Values and collections applies: index it, ask its `len`, loop over its `(position, char)` pairs, build a new one with a comprehension. `dims` gives `(rows, cols)` and `showGrid` turns the map back into text, which is what you want when a simulation misbehaves and you need to look at it.

Finding things is a matter of filtering the pairs. `locate` gives the first position holding a character and `findAll` gives all of them in reading order.

```sleigh
{{#include ../examples/ch07/grids.slg:find}}
```

Note `count(values(g))`. Looping over a map yields pairs, so a block that tests `it == '#'` directly against the grid would compare a pair with a char and count nothing.

### Bounds checks are `in`

A position is on the grid exactly when it is a key of the map. There is no width and height to compare against, and no off-by-one to get wrong.

```sleigh
{{#include ../examples/ch07/grids.slg:bounds}}
```

`g[p]` on a position outside the grid is an error, which is usually what you want while debugging. When "outside" should simply behave like a wall or like empty space, `get(g, p) or('#')` says so in one place.

### Neighbours

`neighbors4(p)` is the four positions around `p`, on the grid or not. Add `within(g)` to keep only real cells. `neighbors8` does the same with diagonals.

```sleigh
{{#include ../examples/ch07/grids.slg:nbrs}}
```

A function like `open` there, "the cells you can step to from here", is the piece nearly every grid puzzle wants. The next chapter hands exactly that function to a search.

Use the plain form when the grid has no edge, or when you test membership yourself. Use `within` when the grid is the world.

### Changing a grid

Maps are values. Assigning a grid to another name copies it as far as you can tell, and changing a cell needs a `var`:

```sleigh
{{#include ../examples/ch07/grids.slg:update}}
```

`g + [p: ch]` gives a new grid with some cells replaced and leaves `g` alone, which suits questions of the form "what if this one cell were a wall?".

### Store only what matters

Often the characters are noise and the puzzle is about one kind of cell. Then throw the map away and keep a set of positions:

```sleigh
{{#include ../examples/ch07/grids.slg:sparse}}
```

Membership is `p in walls`, sets combine with `+`, `-` and `&`, and nothing says the positions have to fit in any rectangle. A set is also much smaller than the grid, and that matters here: Sleigh is a tree-walking interpreter and every cell you touch costs a map lookup. Ten rounds of an 8-neighbour rule over a 100 by 100 grid take about a second and a half. That is fine, but a 1000 by 1000 grid rebuilt a hundred times is not. Keep grids modest, and when most cells are empty, store the ones that are not.

## Puzzle: the yard plough

> A plough stands in a snowy yard at `P`, facing north. `*` is a snowdrift, `#` is a post, `.` is clear ground. Below the map is the plough's program: `F` moves it one cell forward, `L` and `R` turn it a quarter-turn on the spot. If the cell ahead is a post or lies outside the yard, `F` does nothing. Any drift the plough drives onto is cleared.
>
> **Part 1.** How many drifts are cleared when the program runs once?
>
> **Part 2.** The plough repeats the program until it begins a run in a position and heading it has begun a run in before. How many drifts are still standing?

```text
..*....
.*#..*.
..P.*..
.*...#.
....*..

LFRFFRFF
```

For this yard the answers are 2 and 2.

The input has two paragraphs. A list pattern takes them apart:

```sleigh
{{#include ../examples/ch07/plough.slg:parse}}
```

The thing that changes over time is the pair `(position, heading)`. Write down what one command does to that pair and the puzzle is nearly done. Overloading on the command character makes it three one-liners:

```sleigh
{{#include ../examples/ch07/plough.slg:step}}
```

The `F` case reads "what is ahead, treating outside as a post". One `get ... or` covers both ways of being blocked.

Running the program is a fold of `step` over its characters. Part 1 wants every cell visited along the way, not only the last, so use `scan`, which keeps each intermediate state:

```sleigh
{{#include ../examples/ch07/plough.slg:pass}}
```

Then part 1 is set arithmetic: the positions on the trail, and how many drifts are among them. The block `{ p, d => p }` takes each `(position, heading)` state apart and keeps the position.

```sleigh
{{#include ../examples/ch07/plough.slg:part1}}
```

Part 2 repeats whole runs. The state at the start of a run decides everything that follows, so once a starting state recurs the plough is in a loop and will clear nothing new. Remember the starting states in a set and stop when one comes round again:

```sleigh
{{#include ../examples/ch07/plough.slg:part2}}
```

The heading is part of the state. A plough back on the same cell but facing another way has not looped, and a `seen` set of positions alone would stop too early. Here the program amounts to a net right turn, so the plough is back where it began after four runs.

Testing the pieces separately costs a few lines and finds mistakes in `step` before they are buried in a wrong total:

```sleigh
{{#include ../examples/ch07/plough.slg:checks}}
```

For walkers with a fixed rule rather than a program, `iterate(state, step)` gives the endless sequence of states and `nth` picks one out. Simulation and cycles takes that further.

## Rays and lines of sight

A ray is the cells you pass going one way until you leave the grid. `iterate(p + d) { it + d }` is the endless line of cells in that direction, and `takeWhile`, which is lazy on endless sequences, cuts it off at the edge:

```sleigh
{{#include ../examples/ch07/rays.slg:ray}}
```

Any vector serves as the direction, diagonals included. With `ray` in hand, "what can you see from here?" is the first cell along it that is not empty floor. In this hall `o` is a lantern and `#` a pillar:

```text
.....o...
.o.#.....
...o.#..o
.#.......
.o...o...
```

```sleigh
{{#include ../examples/ch07/rays.slg:sight}}
```

The `return` inside the `for` leaves `sight` as soon as something is found. From the lantern at `(2, 3)`, pillars block the view north and east, and three lanterns are visible along the other six directions.

When you only want the stopping point, `find` on the endless sequence gives it directly. This is the cell where something sliding from `p` comes to rest:

```sleigh
{{#include ../examples/ch07/rays.slg:slide}}
```

## Puzzle: frost on the pane

> Frost is spreading across a window pane. `*` is a frosted cell, `.` is clear. Every minute, all cells change at once according to how many of their eight neighbours are frosted. A frosted cell stays frosted with one, two or three frosted neighbours and otherwise thaws. A clear cell frosts over with exactly two.
>
> **Part 1.** Cells beyond the edge of the pane never frost. How many cells are frosted after four minutes?
>
> **Part 2.** The pane turns out to be one small part of a window with no edges. How many now?

```text
......
..**..
.*..*.
..*...
......
```

The answers are 12 and 30.

The rule depends on two things, so write it as a function of two things and keep it apart from the grid:

```sleigh
{{#include ../examples/ch07/frost.slg:rule}}
```

"All cells change at once" means the new grid must be computed entirely from the old one. A comprehension does that without effort, because it builds a fresh map while `g` stays as it was:

```sleigh
{{#include ../examples/ch07/frost.slg:dense}}
```

`tick` is one line: for every cell, the rule applied to what it is and what surrounds it. `iterate(grid(text), tick) |> nth(4)` is the pane four minutes on. If you update a `var` grid in place inside a loop instead, cells later in the loop see their neighbours' new values and the answer is wrong in a way that is hard to spot.

Part 2 removes the edges, and with them the option of visiting every cell. Store only the frosted cells, as a set. The cells that might be frosted next minute are those with at least one frosted neighbour, and there is a neat way to find them and count for them at once: let every frosted cell cast a vote for each of its eight neighbours, then count the votes.

```sleigh
{{#include ../examples/ch07/frost.slg:sparse}}
```

`flatMap(cells, neighbors8)` is every vote, and `counts` turns that into a map from cell to its number of frosted neighbours. A cell absent from `votes` has none, and by the rule it is clear next minute whatever it was, so it is rightly left out. The work is proportional to the frost, not to the area, and the window can grow in any direction, negative rows included.

The first minute's growth stays inside the original pane, which gives a free cross-check of one version against the other:

```sleigh
{{#include ../examples/ch07/frost.slg:agree}}
```

`showGrid` assumes rows and columns start at 0. For a set that has wandered into negative coordinates, find its bounding box and print that:

```sleigh
{{#include ../examples/ch07/frost.slg:box}}
```

## Turning, flipping, rows and columns

Some puzzles are about the lines of a grid, not its cells: is any row full, what is in each column, does this tile match that one turned round. For those a list of strings is simpler than a map. `lines(text)` already is one, and `rows[r][c]` indexes it.

```sleigh
{{#include ../examples/ch07/transform.slg:rows}}
```

`transpose` swaps rows and columns, and every turn and flip is `transpose` and `reverse` in some order:

```sleigh
{{#include ../examples/ch07/transform.slg:turn}}
```

To turn clockwise, read each column from the bottom up: reverse the rows, then transpose. When you cannot remember which composition is which, write the test with a three-line tile and let it tell you.

A rectangle has eight orientations, four turns of itself and four of its mirror image:

```sleigh
{{#include ../examples/ch07/transform.slg:all}}
```

Row and column questions become ordinary list work:

```sleigh
{{#include ../examples/ch07/transform.slg:lines}}
```

The same turn on a map grid is a comprehension that moves every key. It is worth knowing, though the list version is easier to get right:

```sleigh
{{#include ../examples/ch07/transform.slg:map}}
```

Going between the two forms is cheap in code: `grid(join(rows, "\n"))` one way, `lines(showGrid(g))` the other.

## Beyond the rectangle

**No edges.** A set of positions, or a map read with `get ... or`, is already an infinite grid. Nothing has to be allocated or resized.

```sleigh
{{#include ../examples/ch07/beyond.slg:infinite}}
```

```sleigh
{{#include ../examples/ch07/beyond.slg:default}}
```

**Three dimensions.** Tuples of three add and subtract just the same. Only the direction lists are missing, and a comprehension writes them:

```sleigh
{{#include ../examples/ch07/beyond.slg:three}}
```

**Hexagons.** A hexagonal grid needs two coordinates, not three, if you let one axis slant. Each of the six directions is then a plain 2-tuple and a walk is a sum, as before. The distance formula is the one thing to look up:

```sleigh
{{#include ../examples/ch07/beyond.slg:hex}}
```

**Wrap-around.** When walking off one edge brings you back on the opposite one, reduce each coordinate modulo the size. `%` takes a tuple on both sides, so that is `p % dims(g)`, and it never gives a negative result for a positive modulus, so a step west from column 0 lands on the last column with no special case.

```sleigh
{{#include ../examples/ch07/beyond.slg:wrap}}
```

The last test moves a million steps in one multiplication. When motion is steady and the only complication is wrapping, do not simulate it: multiply, then wrap.

## Pitfalls

- **`(row, col)`, not `(x, y)`.** North is `(-1, 0)`. Use the names.
- **Indexing off the grid is an error.** Check `p in g`, use `within`, or use `get(g, p) or(...)`.
- **Looping over a grid gives pairs.** Write `for (p, ch) in g`, and `values(g)` when you want only the characters.
- **Updating in place during a simultaneous step.** Build the next grid from the old one with a comprehension.
- **Leaving the heading out of a walker's state.** Position alone does not tell you what happens next.
- **`dims` and `showGrid` assume the grid starts at `(0, 0)`.** For sparse sets with negative coordinates, compute the bounding box.
- **Size.** Every cell access is a map lookup. A dense pass over 10,000 cells is quick; a hundred passes over a million cells will not finish while you wait.

## Exercises

1. A route is a list of legs such as `E4 S2 W2 N5 E9`, walked one cell at a time from `(0, 0)`. Write `firstCrossing(route)`, the first cell the walker enters that it has stood on before, or `()` if there is none. For the route above the answer is `(0, 2)`.
2. Solve part 1 of the frost puzzle again for a pane that wraps: the left edge touches the right and the top touches the bottom. The example gives 14.
3. In the lantern hall, each lantern lights its own cell and every cell north, east, south and west of it up to, but not including, the first pillar. Light passes over other lanterns. How many cells are lit? (34.)
4. A shape is a set of positions. Write `sameShape(a, b)`, true when `b` is `a` moved, turned or mirrored in any combination. An L of four cells has eight orientations and a 2 by 2 square has one.

Answers are in [Chapter 7](answers/ch07.md).
