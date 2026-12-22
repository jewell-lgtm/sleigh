#!/bin/sh
# Re-measure the numbers in appendix C:  sh book/examples/perf/run.sh
# Each line is: file, mode, n, then the time sleigh reports for main.
cd "$(dirname "$0")"
bench() {
  t=$(echo "$2 $3" | sleigh "$1.slg" - 2>&1 >/dev/null | tail -1 | sed 's/\x1b\[[0-9;]*m//g')
  printf '%-12s %-12s %9s  %s\n' "$1" "$2" "$3" "$t"
}
bench loops while 1000000
bench loops for 1000000
bench loops call 1000000
bench loops fib 25
for m in sq-loop sq-fold sq-comp sq-map sum-range sq-formula; do bench loops $m 1000000; done
for m in key-only map-insert map-both map-tuples set-insert set-both set-drain heap-push heap-drain \
         list-append list-push list-pop list-index counts sort; do bench collections $m 200000; done
bench collections list-shift 20000
bench collections list-shift 40000
bench collections list-shift 80000
for n in 50 100 200; do bench search bfs $n; done
for n in 50 100 200; do bench search dijkstra $n; done
for n in 50 100 200; do bench search astar $n; done
for m in memo table rows; do bench search $m 300; done
for m in append rebuild snapshot via-fn via-fold map-set map-plus map-pluseq map-iterate \
         set-pluseq set-plus groups cells; do
  bench copies $m 20000
  bench copies $m 40000
done
