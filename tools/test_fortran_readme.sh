#!/usr/bin/env bash
# Takes the example program and its output block out of fortran/README.md (or the file
# named as the first argument), compiles the program with gfortran against the C library,
# runs it, and compares its output with the output block. Fails on a compile error, a
# stop, or any different output.
set -euo pipefail
readme="$(realpath "${1:-$(dirname "$0")/../fortran/README.md}")"
cd "$(dirname "$0")/.."
out="$PWD/target/fortran-readme"
src="$PWD/fortran/src"
lib="$PWD/target/release/libricemath_psychro_capi.a"
rm -rf "$out"
mkdir -p "$out/build"

if [ ! -f "$lib" ]; then
  echo "missing $lib: run cargo build --release -p ricemath-psychro-capi first" >&2
  exit 1
fi

# The first fortran block and the first text block after the "## Example" heading.
awk '/^## Example$/ {s = 1; next} s && /^## / {exit}
     s && /^```fortran$/ {m = 1; next} m == 1 && /^```$/ {exit} m == 1 {print}' \
  "$readme" > "$out/example.f90"
awk '/^## Example$/ {s = 1; next} s && /^## / {exit}
     s && /^```text$/ {m = 1; next} m == 1 && /^```$/ {exit} m == 1 {print}' \
  "$readme" > "$out/expected.txt"
if [ ! -s "$out/example.f90" ] || [ ! -s "$out/expected.txt" ]; then
  echo "$readme has no Example program or no output block" >&2
  exit 1
fi

cd "$out/build"
gfortran -c -std=f2008 "$src/ricemath_psychro.f90"
gfortran -c -std=f2008 "$src/ricemath_psychro_comfort.f90"
gfortran -std=f2008 -o example ../example.f90 ricemath_psychro.o ricemath_psychro_comfort.o \
  "$lib" -ldl -lpthread -lm
./example > "$out/actual.txt"
if ! diff -u "$out/expected.txt" "$out/actual.txt"; then
  echo "fortran readme example: output differs from the page" >&2
  exit 1
fi
echo "fortran readme example: compiles, runs, and prints the output of the page"
