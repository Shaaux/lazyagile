#!/usr/bin/env bash
# Prints which checks a change needs, compared with the commit it started from.
# Without such a commit, such as in a weekly run, it needs all of them.
#
# Usage: tools/changes.sh <commit>
set -euo pipefail

# Only what surely doesn't matter is listed, so that a new folder is always checked.
not_code='^(docs/|tools/[^/]*\.(py|txt)$|LICENSE$|\.gitignore$|\.github/dependabot\.yml$|[^/]*\.md$)'
workflows='^(\.github/|tools/requirements\.txt$)'

if ! git cat-file -e "${1:-none}^{commit}" 2> /dev/null; then
  printf 'code=true\nworkflows=true\n'
  exit
fi
files=$(git diff --name-only --no-renames "$1...HEAD")
code=$(grep -qvE "$not_code" <<< "$files" && echo true || echo false)
# An empty change still has one empty line.
[ -n "$files" ] || code=false
echo "code=$code"
echo "workflows=$(grep -qE "$workflows" <<< "$files" && echo true || echo false)"
