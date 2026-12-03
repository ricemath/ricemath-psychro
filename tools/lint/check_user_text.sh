#!/usr/bin/env bash
# Check repository text; specs and their immutable generators retain author notes.
# Optional root lets the Rust regression tests check isolated examples.
set -euo pipefail
cd "${1:-$(dirname "$0")/../..}"

# Whitespace classes also catch repeated spaces and tabs, ignoring letter case.
# Build outputs, dependency caches, and Git metadata are not repository text.
# Only the actual spec and generator paths are exempt; a public docs/spec folder is checked.
mapfile -d '' files < <(find . \
    \( -type d \( -name .git -o -name target -o -name .venv \
        -o -name node_modules -o -name __pycache__ \) \
        -o -path ./spec -o -path ./tools/oracle \) -prune \
    -o -type f -print0)
# Propagate traversal errors from the process substitution instead of accepting an empty scan.
wait "$!"
if [ "${#files[@]}" -eq 0 ]; then
    echo "public text: ok"
    exit 0
fi
status=0
grep -IinE \
    'may[[:space:]]+use[[:space:]]+any[[:space:]]+method|the[[:space:]]+implementation[[:space:]]+must' \
    "${files[@]}" || status=$?
case "$status" in
    0) echo "Rewrite the reported text to describe results, accuracy, units, or errors." >&2; exit 1 ;;
    1) echo "public text: ok" ;;
    *) exit "$status" ;;
esac
