#!/usr/bin/env python3
"""Build the progress checklist from the chapters: book/src/progress.md (ticks kept by the
browser) and, given a path, a plain Markdown copy to tick in an editor."""
import glob, html, os, re, sys

root = os.path.join(os.path.dirname(__file__), "..", "book", "src")

MILESTONES = [
    (5, "I can write Sleigh", "Part I done: chapters 1 to 5", [
        "From an empty file I can write `main`, an `example`, and a `test` beside it without looking anything up",
        "I reach for a pipeline first, and know when a `var` and a loop read better",
        "I can read an error message and find the line it means",
        "I can define overloads with literals, guards and list patterns, and a `type` with `match`",
    ]),
    (7, "I can read any input", "Chapters 6 and 7", [
        "Given an unfamiliar input I can say which of `lines`, `paragraphs`, `ints`, a string pattern or `grid` fits",
        "I can turn a text grid into a map and walk it with vectors",
        "I can parse an input in several blocks without a regex in sight",
    ]),
    (10, "I can search", "Chapters 8 to 10", [
        "I can say what the *state* is before writing any code",
        "I know which of `bfs`, `dfs`, `dijkstra` and `astar` a puzzle wants, and why",
        "I can write a breadth-first search by hand when the built-in does not keep what I need",
    ]),
    (13, "I can count without enumerating", "Chapters 11 to 13", [
        "I can turn \"how many ways\" into a recurrence and put `memo` on it",
        "I can write the same count bottom-up when the recursion is too deep or the table too wide",
        "I can spot a simulation that will repeat and skip ahead with `nth`",
    ]),
    (17, "I have the maths", "Chapters 14 to 17", [
        "I know when a huge number means modular arithmetic or `crt`, not waiting",
        "I can solve small linear systems exactly with fractions",
        "I can merge, intersect and sweep ranges instead of listing their members",
        "I can estimate whether brute force will finish before I run it",
    ]),
    (21, "I can attack a puzzle I have not seen", "Chapters 18 to 21", [
        "Before coding I can say the output, the state, and the size of the search in one line each",
        "I can tell from the statement which technique it wants, and name the signal that told me",
        "I know when to use plain recursion, `memo fn`, my own map, or a bottom-up table, and why",
        "When stuck I have a list of things to try instead of staring",
        "I can estimate how long naive code will take at part 2's scale before I run it, and say what to change",
        "I ask \"does order matter, and does twice the action do twice as much?\" and recognise equations when the answer says so",
    ]),
    (23, "I know the deep cuts", "Chapters 22 and 23", [
        "I can tell from the question whether a graph wants components, a spanning tree, all-pairs distances, cliques or a tour",
        "I can write union-find from memory",
        "I recognise independent cycles lining up, and reach for `lcm` or `crt` instead of simulating",
        "I can follow one position through a rearrangement and apply it a quadrillion times",
    ]),
]

def plain(s):
    s = re.sub(r"`([^`]*)`", r"\1", s)
    return re.sub(r"[*_]", "", s)

def short(s, n=90):
    s = plain(s).strip()
    first = re.split(r"(?<=[.?!])\s", s)[0]
    return first if len(first) <= n else first[: n - 1].rstrip() + "…"

chapters = []
for path in sorted(glob.glob(os.path.join(root, "[0-9][0-9]-*.md"))):
    num = int(os.path.basename(path)[:2])
    if num == 0:
        continue
    text = open(path).read()
    title = text.split("\n", 1)[0].lstrip("# ").strip()
    puzzles = [m.strip() for m in re.findall(r"^## (?:A first puzzle|A puzzle|Worked puzzle|Puzzle): (.+)$", text, re.M)]
    ex = text.split("\n## Exercises", 1)[1] if "\n## Exercises" in text else ""
    exercises = [short(m) for m in re.findall(r"^\d+\. (.+)$", ex, re.M)]
    chapters.append((num, os.path.basename(path), title, puzzles, exercises))

def items(ch):
    num, _, _, puzzles, exercises = ch
    k = "ch%02d" % num
    out = [(k + ":read", "Read the chapter"),
           (k + ":run", "Ran the listings in `book/examples/ch%02d/` and changed something to see a test fail" % num)]
    for i, p in enumerate(puzzles, 1):
        out.append((k + ":puzzle:%d" % i, "Puzzle, *%s*: solved again from an empty file, tests green" % p))
    for i, e in enumerate(exercises, 1):
        out.append((k + ":ex:%d" % i, "Exercise %d: %s" % (i, e)))
    out.append((k + ":answers", "Compared mine with the answers in Appendix D"))
    return out

def md_inline(s):
    s = html.escape(s, quote=False)
    s = re.sub(r"`([^`]*)`", r"<code>\1</code>", s)
    return re.sub(r"\*([^*]+)\*", r"<em>\1</em>", s)

def box(key, label):
    return '<li><label><input type="checkbox" data-key="%s"> %s</label></li>' % (key, md_inline(label))

web = ["# Your progress", "",
       "Tick things off as you go. The ticks are kept by this browser, on this machine, and need no network. "
       "Each exercise also has its own box in its chapter; the two stay in step.", "",
       '<p id="progress-total" class="progress-total"></p>', ""]
txt = ["# Sleigh for Puzzles: progress", "",
       "The same list as the book's progress page, to tick off in an editor.", ""]

mi = 0
for ch in chapters:
    num, fname, title, _, _ = ch
    web += ['## <a href="%s">%d. %s</a> <span class="progress-count" data-chapter="ch%02d"></span>' % (fname.replace(".md", ".html"), num, html.escape(title), num), "",
            '<ul class="progress-list">'] + [box(k, l) for k, l in items(ch)] + ["</ul>", ""]
    txt += ["## %d. %s" % (num, title), ""] + ["- [ ] " + l for _, l in items(ch)] + [""]
    if mi < len(MILESTONES) and MILESTONES[mi][0] == num:
        _, name, span, can = MILESTONES[mi]
        mi += 1
        key = "m%d" % mi
        first = min(c[0] for c in chapters if c[0] > (MILESTONES[mi - 2][0] if mi > 1 else 0))
        web += ['<div class="milestone" data-from="%d" data-to="%d">' % (first, num), "",
                "### Milestone %d: %s" % (mi, name), "",
                "%s. You are here when every box above is ticked and each of these is true:" % span, "",
                '<ul class="progress-list">'] + [box("%s:can:%d" % (key, i), c) for i, c in enumerate(can, 1)] + ["</ul>", "",
                '<p class="milestone-state"></p>', "", "</div>", ""]
        txt += ["### Milestone %d: %s" % (mi, name), "", span + ". Every box above ticked, and:", ""] + ["- [ ] " + c for c in can] + [""]

open(os.path.join(root, "progress.md"), "w").write("\n".join(web))
if len(sys.argv) > 1:
    if os.path.exists(sys.argv[1]):
        print("kept existing", sys.argv[1])
    else:
        open(sys.argv[1], "w").write("\n".join(txt))
print(sum(len(items(c)) for c in chapters) + sum(len(m[3]) for m in MILESTONES), "boxes,", len(chapters), "chapters")
