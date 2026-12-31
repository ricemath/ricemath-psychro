#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network.
set -euo pipefail
# Include the preinstalled JavaScript tools as well as the language toolchains.
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/.local/rlang/bin"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
# A missing program is an error in the gate, so the tests below cannot skip it silently.
export RICEMATH_REPO_TESTS=1
# Linter caches belong to build output, including when the home cache is read-only.
export STATICCHECK_CACHE="$PWD/target/gate/staticcheck"
export GOLANGCI_LINT_CACHE="$PWD/target/gate/golangci-lint"
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool '$1' is not installed"; }

# Check everything before running builds. Setup belongs outside this offline gate.
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "required tools and Rust targets"
for tool in python3 cargo rustup gcc g++ cc c++ clang-tidy cppcheck node tsc ruff \
            go gofumpt goimports staticcheck golangci-lint maturin nm \
            Rscript R find sort grep awk diff javac java javadoc dotnet; do
  require_tool "$tool"
done
installed_targets=$(rustup target list --installed) || fail "cannot list installed Rust targets"
for target in thumbv7em-none-eabihf wasm32-unknown-unknown aarch64-unknown-linux-gnu; do
  if ! grep -qx "$target" <<< "$installed_targets"; then
    fail "required Rust target '$target' is not installed; install it with rustup target add $target"
  fi
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64) || fail "required tool qemu-aarch64-static or qemu-aarch64 is not installed"
require_tool aarch64-linux-gnu-gcc
[ -d /usr/aarch64-linux-gnu ] || fail "required aarch64 sysroot /usr/aarch64-linux-gnu is missing"
python3 -c 'import yaml, pytest' >/dev/null 2>&1 || fail "required Python modules PyYAML and pytest are missing"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])') || fail "cannot locate Python headers"
[ -f "$PY_INC/Python.h" ] || fail "required Python header $PY_INC/Python.h is missing"
case "${1:-}" in
  --check-prerequisites) exit 0 ;;
  "") ;;
  *) fail "unknown argument: $1" ;;
esac

step "minimum supported Rust version (from Cargo.toml)"
MSRV=$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' Cargo.toml)
[ -n "$MSRV" ] || fail "Cargo.toml does not declare rust-version"
if rustup toolchain list | awk -v version="$MSRV" '$1 == version || index($1, version "-") == 1 { found = 1 } END { exit !found }'; then
  RUSTUP_TOOLCHAIN="$MSRV" CARGO_TARGET_DIR=target/msrv \
    cargo check --offline --locked --release --workspace --lib
else
  if [ "${CI:-}" = true ]; then
    fail "Rust toolchain $MSRV is not installed"
  fi
  printf 'MSRV check not run: Rust toolchain %s is not installed\n' "$MSRV"
fi

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "shared number crate copy matches its SNAPSHOT (self-test first)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "public text describes user-visible behavior"
bash tools/lint/check_user_text.sh
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "user pages: plain words, Languages line, footer, banned text (self-test first)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "bulk data guide: facts file agrees with the code, guide example runs"
python3 -I tools/check_bulk_facts.py --self-test
python3 -I tools/check_bulk_facts.py
cargo test --offline $J --test bulk_statistics_docs --test bulk_statistics_compiled

step "site and generator templates: decision D40 wording check"
cargo run --offline $J --quiet -p docsgen -- check-wording

step "function docs: Usage, Examples, See also (and Errors) on every public function"
python3 -I tools/lint/check_fn_docs.py

step "sources and methods of the public functions (tests first, then the check)"
python3 -I -m unittest discover -s tests/bibliography
python3 -I tools/bibliography.py --check

step "third-party compiled crate licence texts in NOTICE"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/generated"; C_HEADERS="capi/generated/ricemath_psychro.h capi/generated/ricemath_psychro_uncertain.h capi/generated/ricemath_psychro_comfort.h capi/generated/ricemath_psychro_comfort_uncertain.h capi/generated/ricemath_psychro_whole_task.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
[ -n "$C_FILES" ] || fail "C lint: no C files found"
W="-Wall -Wextra -Wpedantic -Werror"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
tsc -p tools/lint/tsconfig.lint.json
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "notebook: first_steps.ipynb is generated from its .md text and runs against the package"
python3 -I tools/gen_notebook.py --check
python3 -I tools/check_notebook.py --self-test
python3 -I tools/check_notebook.py

step "cargo test (library and spec checker)"
cargo test --offline $J --workspace

step "no_std: fixture replay and error contracts without default features"
cargo test --offline $J -p ricemath-psychro --no-default-features
cargo clippy --offline $J -p ricemath-psychro --no-default-features --lib -- -D warnings
cargo clippy --offline $J -p no-std-check -- -D warnings

step "no_std: Cortex-M4F/M7 build (library and f32 usage crate)"
# The gate is offline; target installation belongs to toolchain setup (as in CI).
cargo build --offline $J -p ricemath-psychro --no-default-features --target thumbv7em-none-eabihf
cargo build --offline $J -p no-std-check --target thumbv7em-none-eabihf

step "no_std: C library as a static library for Cortex-M4F/M7 (capi without std)"
cargo rustc --offline $J --release -p ricemath-psychro-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a
echo "built target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a"

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-psychro --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-psychro --features simd
cargo build --offline --locked $J -p ricemath-psychro --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_PSYCHRO_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-psychro --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-psychro --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-psychro --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests and doctests under qemu-user"
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J -p ricemath-psychro --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J -p ricemath-psychro --features simd --target aarch64-unknown-linux-gnu --doc

step "SVERIF: fresh host/ARM output bits and nonfinite error contracts agree"
host_records=$(cargo test --offline --locked $J -p ricemath-psychro --test sverif fresh_architecture_contract -- --nocapture | grep '^ARCH ')
arm_records=$(CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J -p ricemath-psychro --target aarch64-unknown-linux-gnu \
  --test sverif fresh_architecture_contract -- --nocapture | grep '^ARCH ')
[ "$host_records" = "$arm_records" ] || fail "fresh host/ARM status or output bits differ"
printf 'fresh host/ARM: %s matching records\n' "$(wc -l <<< "$host_records")"

step "spec checker on spec/psychro and tests/fixtures (45 specs expected)"
cargo run --offline $J --quiet -p speccheck -- --spec-dir spec/psychro --fixtures tests/fixtures --expect-count 45

step "regenerate STATUS.md and check it is current"
# Generated status is refreshed during validation; task branches do not commit it.
python3 -I tools/status.py
python3 -I tools/status.py --check

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --workspace --no-deps

step "core crate has no pyo3 in its dependency tree (bindings live in python/ and python/pyo3/)"
# The tree is read into a variable first (finding J7 of docs/psy-8-review.md): in a pipe with
# `grep -q`, grep ends at the first match, cargo can die of SIGPIPE, and a failing `cargo tree`
# gave no match either, so the check could pass without having looked.
tree=$(cargo tree --offline -p ricemath-psychro)
case "$tree" in
    ricemath-psychro*) ;;
    *) echo "cargo tree gave no tree for ricemath-psychro" >&2; exit 1 ;;
esac
if printf '%s\n' "$tree" | grep -qi pyo3; then
    echo "pyo3 found in the dependency tree of ricemath-psychro" >&2
    exit 1
fi

step "crate package list holds spec/psychro/sat_vap_pres.yaml and src/si.rs (the Python repository reads them from the crate source)"
# The list is read into a variable first, as for the pyo3 check above: no pipe from cargo into grep -q.
pkg_err=$(mktemp)
if ! pkg=$(cargo package --offline --allow-dirty --list 2>"$pkg_err"); then
    cat "$pkg_err" >&2
    rm -f "$pkg_err"
    fail "cargo package --list failed (error text above)"
fi
rm -f "$pkg_err"
for need in spec/psychro/sat_vap_pres.yaml src/si.rs Cargo.toml README.md LICENSE-MIT LICENSE-APACHE src/lib.rs; do
    if ! printf '%s\n' "$pkg" | grep -qx "$need"; then
        echo "cargo package --list does not hold $need (check the include list in Cargo.toml)" >&2
        exit 1
    fi
done
while IFS= read -r listed; do
    case "$listed" in
        tools/*|site/*|python/*|go/*|perl/*|ada/*|matlab/*|capi/*|java/*|csharp/*|wasm/*)
            echo "cargo package --list holds a path that must stay out of the crate: $listed" >&2
            exit 1 ;;
    esac
done <<< "$pkg"
archive=$(mktemp)
read -r pkg_files pkg_bytes < <(printf '%s\n' "$pkg" | python3 -I -c '
import gzip, os, sys, tarfile
out = sys.argv[1]
files = [l for l in sys.stdin.read().split("\n") if l and os.path.isfile(l)]
with open(out, "wb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as gz:
    with tarfile.open(fileobj=gz, mode="w") as tar:
        for f in files:
            tar.add(f)
print(len(files), os.path.getsize(out))
' "$archive")
rm -f "$archive"
if [ "$pkg_bytes" -gt 5000000 ]; then
    fail "crate archive is $pkg_bytes bytes; the crates.io limit is 5000000 for this gate"
fi
printf 'crate package list: %s files, archive %s bytes\n' "$pkg_files" "$pkg_bytes"

step "crate package as the user gets it: unpack it in a new folder, run cargo test there with no python3, node or git"
pkg_work=$(mktemp -d)
rm -rf target/package-test-crates
# The core crate is not on crates.io yet and cargo ignores [patch.crates-io] of a package, so the
# command line sets the patch; the copy of the core in the unpacked folder is for this test only.
pkg_cfg='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
cargo package --no-verify --allow-dirty --offline --config "$pkg_cfg" --target-dir "$PWD/target/package-test-crates" >/dev/null 2>"$pkg_work/package.err" \
    || { cat "$pkg_work/package.err" >&2; fail "cargo package --no-verify failed"; }
shopt -s nullglob
pkg_crates=(target/package-test-crates/package/ricemath-psychro-*.crate)
shopt -u nullglob
[ "${#pkg_crates[@]}" -eq 1 ] || fail "expected exactly one ricemath-psychro .crate file, found ${#pkg_crates[@]}"
mkdir -p "$pkg_work/unpacked" "$pkg_work/bin"
python3 -I -c '
import sys, tarfile
with tarfile.open(sys.argv[1]) as t:
    t.extractall(sys.argv[2], filter="data")
' "${pkg_crates[0]}" "$pkg_work/unpacked"
for prog in cargo rustc cc gcc ld as ar; do
    prog_path=$(command -v "$prog") || fail "required tool '$prog' is not on PATH"
    ln -s "$prog_path" "$pkg_work/bin/$prog"
done
for prog in python3 node git; do
    printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$prog" > "$pkg_work/bin/$prog"
    chmod +x "$pkg_work/bin/$prog"
done
pkg_dirs=("$pkg_work"/unpacked/ricemath-psychro-*)
[ "${#pkg_dirs[@]}" -eq 1 ] || fail "expected one unpacked folder"
mkdir -p "${pkg_dirs[0]}/vendor/generated"
cp -R vendor/generated/num-core "${pkg_dirs[0]}/vendor/generated/num-core"
pkg_log="$pkg_work/test.log"
if ! (cd "${pkg_dirs[0]}" && env PATH="$pkg_work/bin" HOME="$HOME" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" \
        CARGO_TARGET_DIR="$OLDPWD/target/package-test" cargo test --offline --config "$pkg_cfg") >"$pkg_log" 2>&1; then
    cat "$pkg_log" >&2
    rm -rf "$pkg_work"
    fail "cargo test failed in the unpacked crate package"
fi
pkg_passed=0
while IFS= read -r pkg_line; do
    pkg_n=${pkg_line#*test result: ok. }
    pkg_n=${pkg_n%% passed*}
    pkg_passed=$((pkg_passed + pkg_n))
done < <(grep -E '^test result: ok\. [0-9]+ passed' "$pkg_log" || true)
rm -rf "$pkg_work"
printf 'unpacked crate package: %s tests passed\n' "$pkg_passed"
[ "$pkg_passed" -gt 0 ] || fail "no test ran in the unpacked crate package"

step "validation-report.json and the replay config match a fresh run"
mkdir -p target/gate
cargo run --offline $J --quiet --example validation_report -- target/gate/validation-report.json target/gate/replay-config.json
python3 -I tools/check_report.py target/gate/validation-report.json target/gate/replay-config.json

step "docs pages are current and have no broken internal link (docsgen check)"
cargo run --offline $J --quiet -p docsgen -- check

step "wasm module builds and replays every fixture row under Node"
cargo build --offline $J --release --target wasm32-unknown-unknown -p ricemath-psychro-wasm
node tools/wasm-replay/replay.js target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
node tools/wasm-replay/comfort.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
node tools/wasm-replay/process.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
cargo run --offline $J --quiet -p ricemath-psychro-wasm --example f32_contract |
  node tools/wasm-replay/f32-contract.js target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm

step "wasm: JavaScript module wasm/js/psychro.js, smoke test and types check under Node"
node tools/wasm-replay/check-types.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
node tools/wasm-replay/smoke.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm

step "wasm: every fixture input through wasm/js/psychro.js, same bits as the native build (f64 and f32)"
mkdir -p target/gate
cargo run --offline $J --quiet -p ricemath-psychro-wasm --example fixture_bits > target/gate/wasm-fixture-bits.txt
node tools/wasm-replay/bits.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm < target/gate/wasm-fixture-bits.txt

step "Google Sheets pilot: one script file with the wasm module as text, run under node:vm"
node sheets/build.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm target/sheets/psychro-sheets.js
node --test sheets/tests/sheets.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm

step "wasm: example of docs/wasm.md, output as in the document"
mkdir -p target/gate
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm > target/gate/wasm-example.out
# The block after the marker line of docs/wasm.md is the expected output.
awk '/^<!-- expected output of wasm\/js\/example.mjs/ {m = 1; next}
     m == 1 && /^```text$/ {m = 2; next}
     m == 2 && /^```$/ {exit}
     m == 2' docs/wasm.md > target/gate/wasm-example.expected
if [ ! -s target/gate/wasm-example.expected ]; then
  echo "docs/wasm.md has no expected output block for wasm/js/example.mjs" >&2
  exit 1
fi
diff -u target/gate/wasm-example.expected target/gate/wasm-example.out
echo "example output equals docs/wasm.md"

step "wasm: npm package @ricemath/psychro from an npm pack tarball, load() with no argument"
bash wasm/build-npm.sh --offline $J
node --test wasm/tests/package.mjs
node --test wasm/tests/readme.mjs
node --test wasm/tests/comfort_uncertain.mjs
node --test wasm/tests/air_state.mjs
node --test wasm/tests/bulk_statistics.mjs
node --test wasm/tests/number_forms.mjs

step "native C API generated sources are current"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_comfort.py --check

step "native C API release library"
cargo build --offline $J --release -p ricemath-psychro-capi

step "native C API C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated capi/tests/smoke.c \
  target/release/libricemath_psychro_capi.a -ldl -lpthread -lm -o target/gate/capi-smoke
target/gate/capi-smoke

step "native C comfort and process exports: reference replay and invalid input"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated tests/c/capi_comfort.c \
  target/release/libricemath_psychro_capi.a -ldl -lm -o target/gate/capi-comfort
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated tests/c/capi_comfort_u.c \
  target/release/libricemath_psychro_capi.a -ldl -lm -o target/gate/capi-comfort-u
target/gate/capi-comfort-u
target/gate/capi-comfort

step "native C uncertainty: reference replay, pointer contracts, warnings, threads and shared layouts"
cc -std=c99 -Wall -Wextra -Werror -pedantic -pthread -I capi/generated capi/tests/uncertain.c \
  target/release/libricemath_psychro_capi.a -ldl -lm -o target/gate/capi-uncertain
target/gate/capi-uncertain
cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/generated capi/tests/uncertain_headers.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/generated -x c++ capi/tests/uncertain_headers.c

step "native C API header is valid C++11"
printf '#include "ricemath_psychro.h"\n' | \
  c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/generated -x c++ -

step "LibreOffice Calc extension: sources current, bridge replay, files, two equal builds, headless test when soffice exists"
python3 -I tools/gen_libreoffice.py --check
lo_lib="$PWD/target/release/libricemath_psychro_capi.so"
[ -s "$lo_lib" ] || fail "the C library for the LibreOffice extension is missing: $lo_lib"
RICEMATH_PSYCHRO_LIB="$lo_lib" python3 -I libreoffice/tests/test_bridge.py
mkdir -p target/libreoffice
python3 -I tools/build_oxt.py --lib "linux-x86_64=$lo_lib" --out target/libreoffice/psychro.oxt
python3 -I tools/build_oxt.py --lib "linux-x86_64=$lo_lib" --out target/libreoffice/psychro-again.oxt 2>/dev/null
cmp target/libreoffice/psychro.oxt target/libreoffice/psychro-again.oxt

step "native C API: header compiles freestanding; header names equal the exported symbols (host and Cortex-M libraries)"
  printf '#include "ricemath_psychro.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/generated -x c -
python3 -I tools/check_capi_symbols.py capi/generated/ricemath_psychro.h target/release/libricemath_psychro_capi.a
  python3 -I tools/check_capi_symbols.py capi/generated/ricemath_psychro.h target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a

step "native C API: fixture table, then every f64 and f32 fixture row replayed in C99"
cargo run --offline $J --quiet -p ricemath-psychro-capi --example fixture_table -- \
  target/gate/replay-config.json target/gate/capi-replay-table.txt
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated capi/tests/replay.c \
    target/release/libricemath_psychro_capi.a -ldl -lpthread -lm -o target/gate/capi-replay
  target/gate/capi-replay target/gate/capi-replay-table.txt

step "native C API: every fixture row replayed in C99 at f32 and f64, bits equal to the Rust API"
RICEMATH_SVERIF_C_REPLAY=1 cargo test --offline --locked $J -p ricemath-psychro \
  --test sverif_repo c_replay_compares_every_fixture_row_at_f32 -- --nocapture

step "Ada, Fortran and COBOL: measured calls and unchanged plain programs"
bash tools/test_native_uncertain.sh

step "Fortran: the example of fortran/README.md compiles, runs, and prints the output of the page"
bash tools/test_fortran_readme.sh

step "Ada: the uncertain example of docs/ada.md builds with the page's command and prints the page output"
bash tools/test_ada_readme.sh

step "native C API: thread test (4 threads, 3 functions, results bit-equal to one thread)"
cc -std=c99 -Wall -Wextra -Werror -pedantic -pthread -I capi/generated capi/tests/threads.c \
  target/release/libricemath_psychro_capi.a -ldl -lm -o target/gate/capi-threads
step "native C API: batch statistics (second pass, chunks, four threads with merge, groups, wrong size)"
cc -std=c99 -Wall -Wextra -Werror -pedantic -pthread -I capi/generated capi/tests/stats.c \
  target/release/libricemath_psychro_capi.a -ldl -lm -o target/gate/capi-stats
target/gate/capi-stats
target/gate/capi-threads

step "native C API: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated capi/examples/example.c \
  target/release/libricemath_psychro_capi.a -ldl -lpthread -lm -o target/gate/capi-example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated capi/examples/example.c \
  -L target/release -lricemath_psychro_capi -o target/gate/capi-example-shared
# The block after the marker line of docs/c-api.md is the expected output.
awk '/^<!-- expected output of capi\/examples\/example.c/ {m = 1; next}
     m == 1 && /^```text$/ {m = 2; next}
     m == 2 && /^```$/ {exit}
     m == 2' docs/c-api.md > target/gate/capi-example.expected
if [ ! -s target/gate/capi-example.expected ]; then
  echo "docs/c-api.md has no expected output block for capi/examples/example.c" >&2
  exit 1
fi
target/gate/capi-example > target/gate/capi-example.out
LD_LIBRARY_PATH=target/release target/gate/capi-example-shared > target/gate/capi-example-shared.out
diff -u target/gate/capi-example.expected target/gate/capi-example.out
diff -u target/gate/capi-example.expected target/gate/capi-example-shared.out
echo "example output equals docs/c-api.md (static and shared library)"
node --test capi/tests/doc_examples.mjs

step "sources of the wasm table follow the specs (static text check)"
cargo test --offline $J -p speccheck --test sources

step "release: versions agree, CITATION.cff, .zenodo.json, workflows and cost record are consistent, crate package list is small"
mkdir -p target/gate
cargo package --offline --allow-dirty --list > target/gate/package-list.txt 2>/dev/null
python3 -I tools/check_release_files.py target/gate/package-list.txt

step "workflows: every uses: line is pinned by a 40-hex commit with a tag comment"
python3 -I tools/check_action_pins.py .github/workflows

step "wheels workflow: publish job with trusted publishing on a py-v* tag only, current macOS runners (self-test first)"
python3 -I tools/check_wheels_workflow.py

step "version: python/pyproject.toml equals the root Cargo.toml (self-test first)"
python3 -I tools/check_versions.py --self-test
python3 -I tools/check_versions.py

step "npm workflow: publish only from tag npm-v<version> in environment npm; manual run is a dry run (self-test, then the file)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "platform table: .github/workflows/cross.yml and docs/platforms.md name the same targets"
python3 -I tools/check_platforms.py

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

# A sandboxed run can have a Go build cache that it cannot write. Use one under target/ then.
go_cache=$(go env GOCACHE)
if mkdir -p "$go_cache" 2>/dev/null && go_probe=$(mktemp -d "$go_cache/gate-probe.XXXXXX" 2>/dev/null); then
    rmdir "$go_probe"
else
    export GOCACHE="$PWD/target/go-build"
    mkdir -p "$GOCACHE"
    printf 'Go build cache %s is not writable; using %s\n' "$go_cache" "$GOCACHE"
fi

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
# Each fixture copy in go/testdata/fixtures/ must equal the file in tests/fixtures/.
while IFS= read -r copy; do
    orig="tests/fixtures/${copy#go/testdata/fixtures/}"
    if ! cmp -s "$copy" "$orig"; then
        echo "fixture copy differs: $copy and $orig" >&2
        exit 1
    fi
done < <(find go/testdata/fixtures -type f | sort)
(cd go
 go build ./...
 go vet -tags ricemath_capi ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
    out=$("$tool" -l go)
    if [ -n "$out" ]; then printf '%s\n' "$out" >&2; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
for tool in staticcheck golangci-lint; do
    if [ "$tool" = staticcheck ]; then (cd go && staticcheck -tags ricemath_capi ./...);
    else (cd go && golangci-lint run --build-tags ricemath_capi ./...); fi
done

step "Go: tests with the race detector, benchmarks once"
(cd go
 CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./...
 CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os=${pair%/*}; arch=${pair#*/}
  (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go"
 unset RICEMATH_REPO_TESTS
 export CGO_ENABLED=0
 test "$(go list -m)" = ricemath.com/psychro
 go build ./...
 go vet ./...
 go test -count=1 ./...
 go mod tidy -diff)
rm -r "$tmp"

step "Python: generated function table and PsychroLib names are current"
python3 -I tools/gen_pytable.py --check
python3 -I tools/gen_psychrolib.py --check
python3 -I tools/gen_help.py --check
python3 -I tools/gen_comfort_bindings.py --check
python3 -I tools/gen_perl_uncertain.py --check
python3 -I tools/gen_comfort_pages.py --check

step "Python: ruff check and ruff format --check (python/)"
# psychrolib.py has the names of PsychroLib; the lint standard (ruff.toml) ignores N802 too.
ruff check --config tools/lint/ruff.toml --select ALL --extend-per-file-ignores 'python/pyrmathpsychro/psychrolib.py:N802' \
  --extend-per-file-ignores 'python/pyrmathpsychro/generated/help.py:E501' \
  --extend-per-file-ignores 'python/pyrmathpsychro/generated/help.py:INP001' \
  --extend-per-file-ignores 'python/pyrmathpsychro/psychrolib.pyi:E501' \
  --extend-per-file-ignores 'python/pyrmathpsychro/psychrolib.pyi:N802' \
  --extend-per-file-ignores 'python/pyrmathpsychro/psychrolib.pyi:D413' \
  --extend-per-file-ignores 'python/pyrmathpsychro/psychrolib.pyi:PYI021' python
# The two generated files are checked byte for byte by tools/gen_help.py --check.
ruff format --config tools/lint/ruff.toml --check --extend-exclude 'python/pyrmathpsychro/generated,python/pyrmathpsychro/psychrolib.pyi' python

step "Python: pyright --verifytypes reports 100 percent for pyrmathpsychro (every public name has a complete type)"
require_tool pyright
pyright_out=$(PYTHONPATH=python pyright --verifytypes pyrmathpsychro --ignoreexternal 2>&1) || {
  printf '%s\n' "$pyright_out" >&2
  fail "pyright --verifytypes failed for pyrmathpsychro"
}
printf '%s\n' "$pyright_out" | grep -q 'Type completeness score: 100%' || {
  printf '%s\n' "$pyright_out" >&2
  fail "pyright --verifytypes reports less than 100 percent for pyrmathpsychro"
}

step "Python: package tests under pytest (ctypes over the C library)"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" python3 -I tools/document_examples.py
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-psychro-wasm --example fixture_bits > target/python/fixture_bits.txt
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" RICEMATH_PSYCHRO_FIXTURE_BITS="$PWD/target/python/fixture_bits.txt" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyrmathpsychro wheel (compiled module and ctypes layer): fmt, clippy, tests, build, install, replay"

  (
    export CARGO_TARGET_DIR="$PWD/target/pyo3"
    cmp LICENSE-MIT python/licenses/LICENSE-MIT
    cmp LICENSE-APACHE python/licenses/LICENSE-APACHE
    cmp NOTICE python/licenses/NOTICE
    cargo fmt --manifest-path python/pyo3/Cargo.toml --check
    cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
    cargo test --offline --locked $J --quiet --manifest-path python/pyo3/Cargo.toml
    rm -rf target/pyo3/wheels target/pyo3/site python/pyrmathpsychro/_lib
    # The wheel holds the C library in _lib/; the folder exists only for the build.
    trap 'rm -rf python/pyrmathpsychro/_lib' EXIT
    mkdir -p python/pyrmathpsychro/_lib
    cp target/release/libricemath_psychro_capi.so python/pyrmathpsychro/_lib/
    (cd python && maturin build --quiet --offline --locked --release $J -i python3 -o ../target/pyo3/wheels)
    rm -rf python/pyrmathpsychro/_lib
    wheels=(target/pyo3/wheels/pyrmathpsychro-*-cp311-abi3-*.whl)
    [ "${#wheels[@]}" -eq 1 ] && [ -f "${wheels[0]}" ] || fail "expected one pyrmathpsychro wheel"
    python3 -m pip install -q --no-deps --no-index --target target/pyo3/site "${wheels[0]}"
    unset RICEMATH_PSYCHRO_LIB
    export PYTHONPATH="$PWD/target/pyo3/site" PYTHONDONTWRITEBYTECODE=1
    export RICEMATH_PSYCHRO_FIXTURE_BITS="$PWD/target/python/fixture_bits.txt" RICEMATH_PSYCHRO_WHEEL="$PWD/${wheels[0]}"
    python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
    python3 -m pytest -q -p no:cacheprovider python/tests
  )

step "Python: source package holds the Rust sources and no built library; installs with no C library"
python3 -I tools/gen_keep.py --check
python3 -I -c 'import sys; sys.path.insert(0, "tools/python"); import check_sdist as c; assert c.problems(["t/LICENSE-MIT"]) and c.problems(["t/a.so"])'
python3 -I tools/python/check_build_sdist.py
rm -rf target/sdist-check
bash tools/python/build_sdist.sh target/sdist-check
python3 -I tools/python/check_sdist.py target/sdist-check/pyrmathpsychro-*.tar.gz
bash tools/python/sdist_install_check.sh target/sdist-check target/python/fixture_bits.txt
(cd python/pyo3 && CARGO_TARGET_DIR="$PWD/../../target/pyo3" cargo check --offline --locked $J --no-default-features --features free-threaded)

step "site examples: every run block of docs/examples gives its output block (and the checker self test)"
mkdir -p target/examples-check/tmp
TMPDIR="$PWD/target/examples-check/tmp" python3 -I tools/check_examples.py --self-test
TMPDIR="$PWD/target/examples-check/tmp" python3 -I tools/check_examples.py

step "SVERIF: independent fresh O/X values and reachable errors through every binding"
RICEMATH_SVERIF_BINDINGS=1 cargo test --offline --locked $J -p ricemath-psychro \
  --test sverif fresh_binding_consumers -- --nocapture

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export PATH
perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
perl_pms=$(find perl -type f -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
require_tool perl
require_tool podchecker
for f in $perl_files; do
  perl -Iperl/lib -c "$f" || fail "perl -c failed: $f"
done
for f in $perl_pms; do
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || fail "podchecker failed: $f"
  if printf '%s\n' "$pod_out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then
    printf '%s\n' "$pod_out" >&2
    fail "podchecker reported a problem: $f"
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
require_tool perlcritic
for f in $perl_files; do
  perlcritic --profile perl/.perlcriticrc "$f" || fail "perlcritic: $f"
done
# shellcheck disable=SC2086
if grep -nE '##[[:space:]]*no[[:space:]]+critic' $perl_files \
   | grep -vE '## *no critic \([A-Za-z:]+\) -- .+'; then
  fail "a no critic line needs a named policy and a reason after ' -- '"
fi

step "Perl: perltidy -st shows no change"
require_tool perltidy
for f in $perl_files; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" - || fail "perltidy changes: $f"
done

step "Perl: tests under prove"
require_tool prove
perl -MFFI::Platypus -e 'FFI::Platypus->VERSION(2.00)' || fail "required Perl module FFI::Platypus 2.00 is not installed"
perl -MTest2::V0 -e1 || fail "required Perl module Test2::V0 is not installed"
cargo build --offline --locked $J --release -p ricemath-psychro-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-psychro-wasm --example fixture_bits \
  > target/perl/fixture_results.tsv
RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" \
RICEMATH_PSYCHRO_RESULTS="$PWD/target/perl/fixture_results.tsv" \
  prove -I perl/lib -r perl/t

step "Perl: the CPAN tarball alone (make dist, then make test outside the repository)"
perl_lib="$PWD/target/release/libricemath_psychro_capi.so"
perl_tmp=$(mktemp -d)
cp -R perl "$perl_tmp/src"
mkdir "$perl_tmp/out"
(cd "$perl_tmp/src"
 perl Makefile.PL
 make distcheck
 make dist)
tar -xzf "$perl_tmp/src/Math-RiceMath-Psychro-v0.1.2.tar.gz" -C "$perl_tmp/out"
(cd "$perl_tmp/out/Math-RiceMath-Psychro-v0.1.2"
 unset RICEMATH_PSYCHRO_RESULTS PERL_MM_OPT
 export RICEMATH_PSYCHRO_LIB="$perl_lib"
 perl Makefile.PL
 make test)
rm -r "$perl_tmp"

ada_obj="$PWD/target/ada"
# The gnatcheck tool may sit in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
ada_skip() { printf 'SKIPPED: %s\n' "$1"; }

step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  mkdir -p "$ada_obj"
  RICEMATH_ADA_OBJ="$ada_obj" gprbuild -q -P ada/ricemath_psychro.gpr -p \
    || fail "Ada build failed"
else
  ada_skip gprbuild
fi

step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  RICEMATH_ADA_OBJ="$ada_obj" gnatformat --check -P ada/ricemath_psychro.gpr \
    || fail "gnatformat reports a change"
else
  ada_skip gnatformat
fi

step "Ada: gnatcheck with ada/gnatcheck.rules"
if command -v gnatcheck >/dev/null 2>&1; then
  # Delete an old findings file first, so that this run cannot print findings of an earlier run.
  gc_findings="$ada_obj/lib/gnatcheck.out"
  rm -f -- "$gc_findings"
  if ! gc_out=$(RICEMATH_ADA_OBJ="$ada_obj" gnatcheck -q -P ada/ricemath_psychro.gpr \
      -rules -from="$PWD/ada/gnatcheck.rules" 2>&1); then
    # gnatcheck -q prints nothing for a finding; the findings are in the file gnatcheck.out.
    printf '%s\n' "$gc_out"
    gc_hits=$(grep -E '^[^[:space:]:]+:[0-9]+:[0-9]+:' "$gc_findings" 2>/dev/null || true)
    if [ -n "$gc_hits" ]; then
      printf 'gnatcheck findings (file:line:column: rule), from %s:\n%s\n' \
        "$gc_findings" "$gc_hits"
    else
      printf 'gnatcheck: no finding line (file:line:column) in %s\n' "$gc_findings"
    fi
    fail "gnatcheck reports a problem"
  fi
else
  ada_skip gnatcheck
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  RICEMATH_ADA_OBJ="$ada_obj" gnatprove -P ada/ricemath_psychro.gpr --level=2 \
    --mode=silver -j4 \
    -u ricemath_psychro.adb || fail "gnatprove reports a problem"
else
  ada_skip gnatprove
fi

step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1; then
  ada_log=$(mktemp)
  if RICEMATH_ADA_OBJ="$ada_obj" gprbuild -q -P ada/tests/ricemath_psychro_tests.gpr -p \
       >"$ada_log" 2>&1; then
    "$ada_obj/tests/test_main" || fail "Ada tests failed"
  elif grep -q 'aunit' "$ada_log"; then
    ada_skip aunit
  else
    cat "$ada_log" >&2
    fail "Ada test build failed"
  fi
else
  ada_skip gprbuild
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
excel_start=$SECONDS
step "Excel: generated uncertainty wrappers match the plain inventories"
python3 -I tools/gen_excel_uncertain.py --check
step "Excel: functions.json matches the JSDoc"
require_tool node
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs (added by the add-in build row)"
fi
step "Excel: tsc --strict --noEmit"
require_tool tsc
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required tool @types/node is missing from $JS_TOOLS"
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required tool typescript-eslint is missing from $JS_TOOLS"
# Reject broad suppressions and require a reason on each named exception.
if grep -Rn 'eslint-disable' excel --include='*.ts' --include='*.mjs' \
  | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+(, *[@A-Za-z0-9_/-]+)* -- [^[:space:]].*'; then
  fail "Excel eslint-disable needs named rules and a reason after ' -- '"
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml (added by the add-in build row)"
fi
step "Excel: custom functions under Node over the wasm module"
require_tool node
excel_wasm="$PWD/target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm"
[ -s "$excel_wasm" ] || fail "required wasm32-unknown-unknown target output is missing: $excel_wasm"
mkdir -p target/wasm
cp "$excel_wasm" target/wasm/ricemath_psychro_wasm.wasm
cp target/gate/wasm-fixture-bits.txt target/wasm/fixture_results.tsv
RICEMATH_PSYCHRO_WASM="$PWD/target/wasm/ricemath_psychro_wasm.wasm" \
RICEMATH_PSYCHRO_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  require_tool tsc
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs (added by the add-in build row)"
fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"

matlab_start=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric; do require_tool "$tool"; done
matlab_bad=$(grep -rnE --include='*.m' 'mh:ignore_style|pragma Justify' matlab \
  | grep -vE 'mh:ignore_style[^-]* -- [^ ]|pragma Justify\([^)]*, "[^"]+"\)' || true)
[ -z "$matlab_bad" ] || fail "MATLAB lint exception without a reason: $matlab_bad"
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
step "MATLAB: MEX gateway C lint"
require_tool mkoctfile
octave_inc=$(mkoctfile -p OCTINCLUDEDIR)
M_INC="-Icapi/generated -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes \
  -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion \
  -Wvla -fanalyzer $M_INC -isystem "$octave_inc" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 \
  $M_INC -isystem "$octave_inc"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 \
  --quiet $M_INC matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
require_tool octave
cargo build --offline --locked $J --release -p ricemath-psychro-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/generated -Imatlab/src -Imatlab/generated \
  matlab/src/mex_core.c target/release/libricemath_psychro_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_psychro_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-psychro-wasm --example fixture_bits \
  > target/matlab/fixture_results.tsv
RICEMATH_PSYCHRO_RESULTS="$PWD/target/matlab/fixture_results.tsv" \
  octave --no-gui --no-window-system --norc --quiet \
  --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB steps: %s seconds\n' "$((SECONDS - matlab_start))"

# The XLL steps. Their tools are required: a missing one fails the step and is named.
XLL_CC=x86_64-w64-mingw32-gcc XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow \
  -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef \
  -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/generated -Iexcel-xll/src"

# A failed requirement ends the gate, so the first step checks for all of them.
step "XLL: capi static library (windows-gnu)"
require_tool "$XLL_CC"
grep -qx "$XLL_TARGET" <<< "$installed_targets" \
  || fail "required Rust target '$XLL_TARGET' is not installed; install it with rustup target add $XLL_TARGET"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-psychro-capi

step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-psychro-capi \
  --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^note: native-static-libs: //p')
XLL_NATIVE=${XLL_NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt -lsynchronization}
xll_link() { # <source> <output> [flag]
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS ${3:-} -static-libgcc "$1" "target/$XLL_TARGET/release/libricemath_psychro_capi.a" \
    $XLL_NATIVE -o "$2"
}
xll_link excel-xll/src/xll.c target/xll/ricemath_psychro.xll -shared
xll_link excel-xll/tests/harness.c target/xll/harness.exe

step "XLL: clang-tidy and cppcheck"
xll_inc="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/{src/xll,tests/harness}.c -- \
  --target=x86_64-w64-mingw32 -std=c11 -isystem "$xll_inc" -Icapi/generated -Iexcel-xll/src
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 \
  --platform=win64 --quiet -Icapi/generated -Iexcel-xll/src excel-xll/{src/xll,tests/harness}.c

step "XLL: UDF harness under wine"
require_tool wine
mkdir -p target/xll/run target/xll/tmp
chmod 700 target/xll/run
cargo run --offline --locked $J --quiet -p ricemath-psychro-wasm --example fixture_bits \
  > target/xll/fixture_results.tsv
XDG_RUNTIME_DIR="$PWD/target/xll/run" TMPDIR="$PWD/target/xll/tmp" \
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_psychro.xll target/xll/fixture_results.tsv tests/fixtures
step "R: generated files match the C header (r/)"
python3 -I r/tools/gen_r.py --check

step "R: package builds over the C library and testthat replays the fixture table (r/)"
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' || fail "required R package testthat is not installed"
cargo build --offline --locked $J --release -p ricemath-psychro-capi
bash r/tools/test.sh target/gate/capi-replay-table.txt

step "Java: javac -Xlint:all -Werror, replay and behaviour tests over the C library, javadoc -Xdoclint:all (java/)"
cargo build --offline --locked $J --release -p ricemath-psychro-capi
python3 -I java/gen_java.py
mkdir -p target/java/classes target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test $(find java/src/test/java -name '*.java' | sort)
java_run() { java --enable-native-access=ALL-UNNAMED -Dricemath.psychro.lib="$PWD/target/release/libricemath_psychro_capi.so" -cp target/java/classes:target/java/test "$@"; }
java_run ReplayTest target/gate/capi-replay-table.txt
java_run BehaviourTest capi/generated/ricemath_psychro.h java/README.md
java_run UncertainTest tests/data/uncertain_reference.tsv
java_run ComfortTest .
java_run ComfortUncertainTest .
java_run BulkStatisticsTest target/gate/bulk-reference.tsv
javadoc -Xdoclint:all -Werror --release 22 -quiet -d target/java/doc $(find java/src/main/java -name '*.java' | sort)

step "uncertainty guide: every example matches its displayed output"
python3 -I tools/check_uncertainty_examples.py
node --test tests/uncertainty_docs.mjs

step "Java: jar with the library under native/<os>-<arch>, replay from the jar with no property and no path, pom.xml checked"
java_os=linux; java_arch=x86_64
case "$(uname -m)" in aarch64|arm64) java_arch=aarch64;; esac
rm -rf target/java/jar-native target/java/jar-test
mkdir -p "target/java/jar-native/native/$java_os-$java_arch" target/java/jar-test
cp target/release/libricemath_psychro_capi.so "target/java/jar-native/native/$java_os-$java_arch/"
jar --create --file target/java/ricemath-psychro.jar -C target/java/classes . -C target/java/jar-native .
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-psychro.jar -d target/java/jar-test \
  java/src/test/java/ReplayTest.java java/src/test/java/com/ricemath/psychro/LoaderTest.java
env -u RICEMATH_PSYCHRO_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
  -cp target/java/ricemath-psychro.jar:target/java/jar-test ReplayTest target/gate/capi-replay-table.txt
env -u RICEMATH_PSYCHRO_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
  -cp target/java/ricemath-psychro.jar:target/java/jar-test com.ricemath.psychro.LoaderTest
python3 -I java/check_pom.py java/pom.xml Cargo.toml .github/workflows/maven.yml
node java/test_packaging.mjs

step "C#: generated source is current, build with warnings as errors (no package source), dotnet format, tests over the C library (csharp/)"
cargo build --offline --locked $J --release -p ricemath-psychro-capi
python3 -I csharp/gen_csharp.py
git diff --quiet -- csharp/src/Psychro.g.cs csharp/README.md || fail "csharp/src/Psychro.g.cs or csharp/README.md is not current: commit the output of python3 -I csharp/gen_csharp.py"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
mkdir -p target/csharp/nosource
dotnet restore csharp/tests/RiceMath.Psychro.Tests.csproj --source "$PWD/target/csharp/nosource"
dotnet build csharp/tests/RiceMath.Psychro.Tests.csproj --no-restore -warnaserror
dotnet format csharp/src/RiceMath.Psychro.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Psychro.Tests.csproj --verify-no-changes --no-restore
RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" \
  dotnet target/csharp/bin/RiceMath.Psychro.Tests/Debug/net10.0/RiceMath.Psychro.Tests.dll \
  target/gate/capi-replay-table.txt capi/generated/ricemath_psychro.h csharp/README.md tests/data/uncertain_reference.tsv

step "C#: pack for this platform into target/, check the package fields, replay over the package alone (no library variable)"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -s)" in Linux) os=linux ;; Darwin) os=osx ;; *) os=win ;; esac
case "$(uname -m)" in x86_64|amd64) arch=x64 ;; aarch64|arm64) arch=arm64 ;; *) arch=unknown ;; esac
rid="$os-$arch"
case "$rid" in linux-x64|linux-arm64|osx-x64|osx-arm64|win-x64|win-arm64) ;; *) fail "C# package: unexpected platform '$rid'" ;; esac
rm -rf target/csharp/stage target/csharp/packages target/csharp/nupkg
mkdir -p "target/csharp/stage/$rid" target/csharp/nupkg
cp target/release/libricemath_psychro_capi.so "target/csharp/stage/$rid/"
dotnet restore csharp/src/RiceMath.Psychro.csproj --source "$PWD/target/csharp/nosource"
dotnet pack csharp/src/RiceMath.Psychro.csproj --no-restore -c Release -warnaserror -p:NativeStage="$PWD/target/csharp/stage" -o target/csharp/nupkg
test -f "target/csharp/nupkg/RiceMath.Psychro.$version.nupkg" || fail "C# package version is not the version of Cargo.toml ($version)"
python3 -I - "target/csharp/nupkg/RiceMath.Psychro.$version.nupkg" "$version" "$rid" <<'PY'
import re, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
names = z.namelist()
nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
for need in (r"<id>RiceMath\.Psychro</id>", r"<version>%s</version>" % re.escape(sys.argv[2]),
             r"<license type=\"expression\">MIT OR Apache-2\.0</license>", r"<readme>README\.md</readme>",
             r"<repository [^>]*url=\"https://github\.com/ricemath/", r"<projectUrl>https://ricemath\.com"):
    assert re.search(need, nuspec), "nuspec lacks " + need
assert "<dependency " not in nuspec, "the package has a dependency"
for need in ("README.md", "runtimes/%s/native/libricemath_psychro_capi.so" % sys.argv[3], "lib/net10.0/RiceMath.Psychro.xml"):
    assert need in names, "package lacks " + need
PY
dotnet restore csharp/package-test/RiceMath.Psychro.PackageTests.csproj --source "$PWD/target/csharp/nupkg" \
  --packages "$PWD/target/csharp/packages" -p:PackageUnderTest="$version"
dotnet build csharp/package-test/RiceMath.Psychro.PackageTests.csproj --no-restore -warnaserror -p:PackageUnderTest="$version"
env -u RICEMATH_PSYCHRO_LIB \
  dotnet target/csharp/bin/RiceMath.Psychro.PackageTests/Debug/net10.0/RiceMath.Psychro.PackageTests.dll \
  target/gate/capi-replay-table.txt capi/generated/ricemath_psychro.h csharp/README.md tests/data/uncertain_reference.tsv

step "C#: csharp/pack.sh packs, checks and replays from the package folder"
bash csharp/pack.sh

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
