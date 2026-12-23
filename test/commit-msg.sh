#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
file=$(mktemp)
trap 'rm -f "$file"' EXIT
printf '%s\n\n%s\n' 'docs(contributing): require scoped conventional commits' 'Body' > "$file"
hooks/commit-msg "$file"
for bad in 'fix: no scope' 'fix(): empty' 'Fix(api): change' 'fix(API): change' 'fix(api): Change' 'feat(api):  spaces' ''; do
    echo "$bad" > "$file"
    if hooks/commit-msg "$file" 2>/dev/null; then exit 1; fi
done
