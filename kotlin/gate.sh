#!/usr/bin/env bash
# Kotlin package: generator check, compile over the Java package, tests and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not beside kotlinc: $stdlib" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check

J="${J:--j 4}"
cargo build --release --offline --locked $J -p ricemath-psychro-capi
lib="$PWD/target/release/libricemath_psychro_capi.so"
[ -f "$lib" ] || { echo "Kotlin: $lib was not built" >&2; exit 1; }

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"

# The replay data: the commands of the Java step, with the output here.
cargo run --offline $J --quiet --example validation_report -- "$out/validation-report.json" "$out/replay-config.json"
cargo run --offline $J --quiet -p ricemath-psychro-capi --example fixture_table -- \
  "$out/replay-config.json" "$out/capi-replay-table.txt"

javac --release 22 -d "$out/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  $(find kotlin/src/main/kotlin kotlin/src/test/kotlin -name '*.kt' | sort)

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.psychro.lib="$lib" \
    -cp "$out/java:$out/classes:$stdlib" "$@"
}
run com.ricemath.psychro.kotlin.TestMainKt coverage .
run com.ricemath.psychro.kotlin.TestMainKt replay "$out/capi-replay-table.txt"
run com.ricemath.psychro.kotlin.TestMainKt errors
run com.ricemath.psychro.kotlin.TestMainKt page .

# The example of the page: compile, run, compare with the output of the page.
python3 -I tools/gen_kotlin.py --extract-example "$out/example"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.psychro.lib="$lib" \
  -cp "$out/java:$out/classes:$out/example/classes:$stdlib" ExampleKt > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt"
echo "Kotlin: tests and the page example passed"
