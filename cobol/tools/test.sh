#!/usr/bin/env bash
# Build and test the COBOL binding. Run from the repository root after the C library and the
# replay table exist: cobol/tools/test.sh target/release/libricemath_psychro_capi.a table.txt
set -euo pipefail
lib=$(realpath "$1")
table=$(realpath "$2")
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -r "$out"' EXIT
cobc -x -free -fstatic-call -Wall -I copy -o "$out/smoke" test/smoke.cob "$lib" -ldl -lpthread -lm
cobc -x -free -fstatic-call -Wall -I copy -o "$out/replay" test/replay.cob test/callentry.cob \
  "$lib" -ldl -lpthread -lm
cobc -x -free -fstatic-call -Wall -I copy -o "$out/quickstart" examples/quickstart.cob \
  "$lib" -ldl -lpthread -lm
"$out/smoke"
"$out/replay" "$table"
"$out/quickstart"
