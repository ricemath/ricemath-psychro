#!/usr/bin/env bash
# Swift package: generator check, build, tests and the page example. Linux only.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

python3 -I tools/gen_swift.py --check
if grep -q "unsafeFlags" swift/Package.swift; then
  echo "Swift: Package.swift must not use unsafeFlags" >&2
  exit 1
fi

J="${J:--j 4}"
cargo build --release --offline --locked $J -p ricemath-psychro-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_psychro_capi.so" ] || { echo "Swift: the C library was not built" >&2; exit 1; }

out="$PWD/target/swift"
mkdir -p "$out"
rm -rf "$out/example" "$out/test.log"

# The replay data: the commands of the Java step, with the output here.
cargo run --offline $J --quiet --example validation_report -- "$out/validation-report.json" "$out/replay-config.json"
cargo run --offline $J --quiet -p ricemath-psychro-capi --example fixture_table -- \
  "$out/replay-config.json" "$out/capi-replay-table.txt"

link=(-Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")
RICEMATH_REPLAY_TABLE="$out/capi-replay-table.txt" \
  swift test --package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors "${link[@]}" 2>&1 | tee "$out/test.log"

executed="$(grep -E 'Executed [0-9]+ tests?' "$out/test.log" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
if [ -z "$executed" ] || [ "$executed" -eq 0 ]; then
  echo "Swift: no test was executed" >&2
  exit 1
fi
if grep -Eiq 'skipped|with [1-9][0-9]* failures?' "$out/test.log"; then
  echo "Swift: a test was skipped or failed" >&2
  exit 1
fi

# The example of the page: build, run, compare with the output of the page.
python3 -I tools/gen_swift.py --extract-example "$out/example"
swift build --package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors "${link[@]}" --product RiceMathPsychroExample
"$out/debug/RiceMathPsychroExample" > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt"
echo "Swift: $executed tests and the page example passed"
