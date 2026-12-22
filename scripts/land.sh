#!/bin/sh
# check, commit everything on the current branch, open a PR against main, merge it, return to an updated main
set -e
cd "$(dirname "$0")/.."
./scripts/check.sh >/dev/null 2>&1 || { ./scripts/check.sh 2>&1 | grep -A8 FAIL; exit 1; }
b=$(git branch --show-current)
git add -A && git commit -qm "$1"
git push -qu origin "$b" 2>/dev/null
gh pr create --fill --base main | tail -1
gh pr merge --merge --delete-branch >/dev/null 2>&1
git checkout -q main && git pull -q && git log --oneline | head -1
