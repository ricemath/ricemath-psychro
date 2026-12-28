#!/usr/bin/env bash
# Visual Basic: build the example and the tests over the C# assembly, run them, check the page example.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

J="${J:--j 4}"
cargo build --release --offline --locked $J -p ricemath-psychro-capi
lib="$PWD/target/release/libricemath_psychro_capi.so"
[ -f "$lib" ] || { echo "Visual Basic: $lib was not built" >&2; exit 1; }

out=target/vb
mkdir -p "$out"
# The replay data: the commands of the C# step, with the output here.
cargo run --offline $J --quiet --example validation_report -- "$out/validation-report.json" "$out/replay-config.json"
cargo run --offline $J --quiet -p ricemath-psychro-capi --example fixture_table -- \
  "$out/replay-config.json" "$out/capi-replay-table.txt"

rm -rf "$out/nosrc"
mkdir -p "$out/nosrc"
for proj in vb/tests/RiceMath.Psychro.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/$out/nosrc"
  dotnet build "$proj" -c Release --no-restore -warnaserror
done

export RICEMATH_PSYCHRO_LIB="$lib"
dotnet "$out/bin/RiceMath.Psychro.Vb.Tests/Release/net10.0/RiceMath.Psychro.Vb.Tests.dll" \
  "$out/capi-replay-table.txt" tests/data/uncertain_reference.tsv vb/README.md

# The example of the page: take it and its output from the page, run it, compare.
python3 -I tools/vb_page_example.py vb/README.md "$out/example-expected.txt" "$out/example-page.vb"
cmp -s "$out/example-page.vb" vb/example/Program.vb || { echo "Visual Basic: the example of the page is not vb/example/Program.vb" >&2; exit 1; }
dotnet "$out/bin/Example/Release/net10.0/Example.dll" > "$out/example-actual.txt"
diff "$out/example-expected.txt" "$out/example-actual.txt"
echo "Visual Basic: tests and the page example passed"
