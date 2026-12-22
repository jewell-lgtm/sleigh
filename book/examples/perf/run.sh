#!/bin/sh
# Re-measure the numbers in appendix C:  sh book/examples/perf/run.sh
# Give a word to run only the lines that contain it:  sh book/examples/perf/run.sh list-
# Each line is: file, mode, n, then the time sleigh reports for main.
cd "$(dirname "$0")"
only="${1:-.}"
esc=$(printf '\033')
bench() {
  case "$1 $2" in *$only*) ;; *) [ "$only" = . ] || return 0 ;; esac
  t=$(echo "$2 $3" | sleigh "$1.slg" - 2>&1 >/dev/null | tail -1 | sed "s/$esc\[[0-9;]*m//g")
  printf '%-12s %-14s %9s  %s\n' "$1" "$2" "$3" "$t"
}
bench loops while 1000000
bench loops for 1000000
bench loops call 1000000
bench loops fib 25
for m in sq-loop sq-fold sq-comp sq-map sum-range sq-formula; do bench loops $m 1000000; done
for m in key-only map-insert map-both map-tuples set-insert set-both set-drain heap-push heap-drain \
         list-append list-push list-pop list-index counts sort; do bench collections $m 200000; done
for n in 20000 40000 80000; do bench collections list-shift $n; done
for n in 50 100 200; do bench search bfs $n; done
for n in 50 100 200; do bench search dijkstra $n; done
for n in 50 100 200; do bench search astar $n; done
for m in memo memo-arg table rows; do bench search $m 300; done
for m in append rebuild snapshot via-fn via-fold map-set map-plus map-pluseq \
         set-pluseq set-plus groups cells; do
  bench copies $m 10000
  bench copies $m 20000
done
bench copies map-iterate 1000
bench copies map-iterate 2000
bench copies map-iterate 20000
for m in tuple list map str; do
  bench states $m-build 100000
  bench states $m 100000
done
for m in rest index fold; do
  bench recursion $m 4000
  bench recursion $m 8000
done
bench recursion index 100000
