#!/usr/bin/env bash
# Build and test the Fortran binding. Run from the repository root after the C library and
# the replay table exist: fortran/tools/test.sh target/release/libricemath_psychro_capi.a table.txt
set -euo pipefail
PATH="$PATH:$HOME/.local/rlang/bin"
lib=$(realpath "$1")
table=$(realpath "$2")
cd "$(dirname "$0")/.."
RICEMATH_PSYCHRO_TABLE="$table" fpm test --link-flag "$lib"
