#!/bin/sh
# Build, then run every example's tests. The .slg files are the test suite.
set -e
cd "$(dirname "$0")/.."
cargo build --release --quiet
fail=0
for f in examples/*.slg $(find book/examples -name '*.slg' 2>/dev/null | sort); do
  if out=$(./target/release/sleigh "$f" --test 2>&1); then
    printf '\033[32mok\033[0m   %s\n' "$f"
  else
    printf '\033[31mFAIL\033[0m %s\n%s\n' "$f" "$out"
    fail=1
  fi
done
exit $fail
