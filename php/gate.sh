#!/usr/bin/env bash
# PHP package: generator check, syntax check, tests and the page example over the C library.
set -euo pipefail
here="${BASH_SOURCE[0]}"
[[ "$here" == */* ]] || here="./$here"
cd "${here%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: extension_loaded(\"ffi\") is false" >&2; exit 1; }

python3 -I tools/gen_php.py --check

J="${J:--j 4}"
cargo build --release --offline --locked $J -p ricemath-psychro-capi
lib="$PWD/target/release/libricemath_psychro_capi.so"
[ -f "$lib" ] || { echo "PHP: $lib was not built" >&2; exit 1; }

out=target/php
mkdir -p "$out/example"

# The replay data: the commands of the Java step, with the output here.
cargo run --offline $J --quiet --example validation_report -- "$out/validation-report.json" "$out/replay-config.json"
cargo run --offline $J --quiet -p ricemath-psychro-capi --example fixture_table -- \
  "$out/replay-config.json" "$out/capi-replay-table.txt"

for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done

run() {
  RICEMATH_PSYCHRO_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "$@"
}
run php/tests/coverage.php .
run php/tests/replay.php "$out/capi-replay-table.txt"
run php/tests/errors.php
run php/tests/loader.php "$lib"
run php/tests/page.php .

# The example of the page: run it and compare with the output of the page.
python3 -I tools/gen_php.py --extract-example "$out/example"
run "$out/example/example.php" > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt"
echo "PHP: tests and the page example passed"
