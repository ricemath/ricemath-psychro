#!/usr/bin/env bash
# Takes the uncertain example program, the build command and the output block out of
# docs/ada.md (or the file named as the first argument), checks that the program is the file
# ada/examples/uncertain_example.adb, builds it with the page's gnatmake command as main.adb,
# runs it, and compares its output with the output block. Fails on a build error or any
# different output. Skips with one printed line when gnatmake is not installed.
set -euo pipefail
page="$(realpath "${1:-$(dirname "$0")/../docs/ada.md}")"
cd "$(dirname "$0")/.."
root="$PWD"
out="$root/target/ada-uncertain"
lib="$root/target/release/libricemath_psychro_capi.a"

if ! command -v gnatmake >/dev/null 2>&1; then
  printf 'SKIPPED: %s\n' "gnatmake"
  exit 0
fi
if [ ! -f "$lib" ]; then
  echo "missing $lib: run cargo build --release -p ricemath-psychro-capi first" >&2
  exit 1
fi

rm -rf "$out"
mkdir -p "$out"
cd "$out"
ln -s "$root/ada" ada
ln -s "$root/target" target

# The ada block after the marker line "uncertain example", the first sh block with gnatmake,
# and the first text block after the "## Numbers with uncertainty" heading.
awk '/^<!-- uncertain example: ada\/examples\/uncertain_example.adb -->$/ {s = 1; next}
     s && /^```ada$/ {m = 1; next} m == 1 && /^```$/ {exit} m == 1 {print}' \
  "$page" > "$out/main.adb"
awk '/^## Numbers with uncertainty$/ {s = 1; next} s && /^## / {exit}
     s && /^```sh$/ {m = 1; next} m == 1 && /^```$/ {exit} m == 1 && /^gnatmake / {print}' \
  "$page" > "$out/build.sh"
awk '/^## Numbers with uncertainty$/ {s = 1; next} s && /^## / {exit}
     s && /^```text$/ {m = 1; next} m == 1 && /^```$/ {exit} m == 1 {print}' \
  "$page" > "$out/expected.txt"
if [ ! -s "$out/main.adb" ] || [ ! -s "$out/build.sh" ] || [ ! -s "$out/expected.txt" ]; then
  echo "$page has no uncertain program, build command or output block" >&2
  exit 1
fi

# The page program must be the program file of the examples folder.
if ! diff -u "$root/ada/examples/uncertain_example.adb" "$out/main.adb"; then
  echo "docs/ada.md program differs from ada/examples/uncertain_example.adb" >&2
  exit 1
fi

# The page's gnatmake command, run here with main.adb in this folder.
bash "$out/build.sh"
./main > "$out/actual.txt"
if ! diff -u "$out/expected.txt" "$out/actual.txt"; then
  echo "ada uncertain example: output differs from the page" >&2
  exit 1
fi
echo "ada uncertain example: builds with the command of the page, and prints the output of the page"
