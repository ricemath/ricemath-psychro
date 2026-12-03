#!/usr/bin/env bash
# Check repository text; specs and their immutable generators retain author notes.
# Optional root lets the Rust regression tests check isolated examples.
set -euo pipefail
cd "${1:-$(dirname "$0")/../..}"

# Whitespace classes also catch repeated spaces and tabs, ignoring letter case.
# Build outputs, dependency caches, and Git metadata are not repository text.
status=0
grep -rIinE \
    --exclude-dir=.git --exclude-dir=target --exclude-dir=.venv \
    --exclude-dir=node_modules --exclude-dir=__pycache__ \
    --exclude-dir=spec --exclude-dir=oracle \
    'may[[:space:]]+use[[:space:]]+any[[:space:]]+method|the[[:space:]]+implementation[[:space:]]+must' \
    . || status=$?
case "$status" in
    0) echo "Rewrite the reported text to describe results, accuracy, units, or errors." >&2; exit 1 ;;
    1) echo "public text: ok" ;;
    *) exit "$status" ;;
esac
