#!/usr/bin/env bash
# Build the R package from a copy of r/ and run its tests. Run from the repository root:
#   bash r/tools/test.sh [replay-table.txt]
# It needs target/release/libricemath_psychro_capi.a (cargo build --release -p ricemath-psychro-capi).
# The optional argument is the fixture table of the C library (see tools/gate.sh).
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root=$(pwd)
work="$root/target/r"
rm -rf "$work/build" "$work/lib"
mkdir -p "$work/build" "$work/lib"
cp -R r "$work/build/r"
export RICEMATH_PSYCHRO_INCLUDE="$root/capi/generated"
export RICEMATH_PSYCHRO_LIBDIR="$root/target/release"
R CMD INSTALL --library="$work/lib" "$work/build/r"
if [ -n "${1:-}" ]; then
  RICEMATH_PSYCHRO_REPLAY=$(realpath "$1")
  export RICEMATH_PSYCHRO_REPLAY
fi
RICEMATH_PSYCHRO_UNCERTAIN_REFERENCE="$root/tests/data/uncertain_reference.tsv" R_LIBS="$work/lib" Rscript -e 'library(testthat); library(ricemathpsychro); res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE, package = "ricemathpsychro", load_package = "installed")'
