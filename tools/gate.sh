#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network.
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "public text describes user-visible behavior"
bash tools/lint/check_user_text.sh

step "site and generator templates: decision D40 wording check"
cargo run --offline $J --quiet -p docsgen -- check-wording

step "function docs: Usage, Examples, See also (and Errors) on every public function"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/generated"; C_HEADERS="capi/generated/ricemath_psychro.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do have node && node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test (library and spec checker)"
cargo test --offline $J --workspace

step "no_std: fixture replay and error contracts without default features"
cargo test --offline $J -p ricemath-psychro --no-default-features
cargo clippy --offline $J -p ricemath-psychro --no-default-features --lib -- -D warnings
cargo clippy --offline $J -p no-std-check -- -D warnings

step "no_std: Cortex-M4F/M7 build (library and f32 usage crate)"
# The gate is offline; target installation belongs to toolchain setup (as in CI).
if rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
    cargo build --offline $J -p ricemath-psychro --no-default-features --target thumbv7em-none-eabihf
    cargo build --offline $J -p no-std-check --target thumbv7em-none-eabihf
else
    echo "SKIPPED: thumbv7em-none-eabihf is not installed and cannot be installed by this offline gate; install it with rustup target add thumbv7em-none-eabihf"
fi

step "no_std: C library as a static library for Cortex-M4F/M7 (capi without std)"
if rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline $J --release -p ricemath-psychro-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a
  echo "built target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a"
else
  echo "SKIPPED: thumbv7em-none-eabihf is not installed and cannot be installed by this offline gate; no_std C static library"
fi

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_PSYCHRO_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-psychro --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
if rustup target list --installed | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J -p ricemath-psychro --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
  cargo build --offline --locked $J -p ricemath-psychro --lib --no-default-features --target aarch64-unknown-linux-gnu
else
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed"
fi

step "SIMD: aarch64 batch tests and doctests under qemu-user"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)
if ! rustup target list --installed | grep -qx aarch64-unknown-linux-gnu; then
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed; aarch64 tests under qemu-user"
elif [ -z "$QEMU" ]; then
  echo "SKIPPED: qemu-aarch64 is not installed; aarch64 tests under qemu-user"
elif ! have aarch64-linux-gnu-gcc >/dev/null; then
  echo "SKIPPED: aarch64-linux-gnu-gcc is not installed; aarch64 tests under qemu-user"
elif [ ! -d /usr/aarch64-linux-gnu ]; then
  echo "SKIPPED: sysroot /usr/aarch64-linux-gnu is missing; aarch64 tests under qemu-user"
else
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J -p ricemath-psychro --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J -p ricemath-psychro --target aarch64-unknown-linux-gnu --doc
fi

step "spec checker on spec/psychro and tests/fixtures (45 specs expected)"
cargo run --offline $J --quiet -p speccheck -- --spec-dir spec/psychro --fixtures tests/fixtures --expect-count 45

step "regenerate STATUS.md and check it is current"
# Generated status is refreshed during validation; task branches do not commit it.
python3 -I tools/status.py
python3 -I tools/status.py --check

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --workspace --no-deps

step "core crate has no pyo3 in its dependency tree (the Python package is in ricemath-thermo-python)"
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
pkg=$(cargo package --offline --allow-dirty --list 2>/dev/null)
for need in spec/psychro/sat_vap_pres.yaml src/si.rs; do
    if ! printf '%s\n' "$pkg" | grep -qx "$need"; then
        echo "cargo package --list does not hold $need (check the include list in Cargo.toml)" >&2
        exit 1
    fi
done

step "validation-report.json and the replay config match a fresh run"
mkdir -p target/gate
cargo run --offline $J --quiet --example validation_report -- target/gate/validation-report.json target/gate/replay-config.json
python3 -I tools/check_report.py target/gate/validation-report.json target/gate/replay-config.json

step "docs pages are current and have no broken internal link (docsgen check)"
cargo run --offline $J --quiet -p docsgen -- check

step "wasm module builds and replays every fixture row under Node"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIP: node is not installed"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIP: the rust target wasm32-unknown-unknown is not installed (rustup target add wasm32-unknown-unknown)"
else
  cargo build --offline $J --release --target wasm32-unknown-unknown -p ricemath-psychro-wasm
  node tools/wasm-replay/replay.js target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
  cargo run --offline $J --quiet -p ricemath-psychro-wasm --example f32_contract |
    node tools/wasm-replay/f32-contract.js target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
fi

step "wasm: JavaScript module wasm/js/psychro.js, smoke test and types check under Node"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; JavaScript module checks"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: the rust target wasm32-unknown-unknown is not installed; JavaScript module checks"
else
  node tools/wasm-replay/check-types.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
  node tools/wasm-replay/smoke.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
fi

step "wasm: every fixture input through wasm/js/psychro.js, same bits as the native build (f64 and f32)"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; wasm equal-bits replay"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: the rust target wasm32-unknown-unknown is not installed; wasm equal-bits replay"
else
  mkdir -p target/gate
  cargo run --offline $J --quiet -p ricemath-psychro-wasm --example fixture_bits > target/gate/wasm-fixture-bits.txt
  node tools/wasm-replay/bits.mjs target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm < target/gate/wasm-fixture-bits.txt
fi

step "wasm: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; wasm example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: the rust target wasm32-unknown-unknown is not installed; wasm example"
else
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
fi

step "native C API generated sources are current"
python3 -I tools/gen_capi.py --check

step "native C API release library"
cargo build --offline $J --release -p ricemath-psychro-capi

step "native C API C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated capi/tests/smoke.c \
    target/release/libricemath_psychro_capi.a -ldl -lpthread -lm -o target/gate/capi-smoke
  target/gate/capi-smoke
else
  echo "SKIPPED: cc is not installed; native C API smoke test"
fi

step "native C API header is valid C++11"
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_psychro.h"\n' | \
    c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/generated -x c++ -
else
  echo "SKIPPED: c++ is not installed; native C API header check"
fi

step "native C API: header compiles freestanding; header names equal the exported symbols (host and Cortex-M libraries)"
if command -v cc >/dev/null 2>&1; then
  printf '#include "ricemath_psychro.h"\n' | cc -std=c99 -ffreestanding -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/generated -x c -
else
  echo "SKIPPED: cc is not installed; freestanding header check"
fi
python3 -I tools/check_capi_symbols.py capi/generated/ricemath_psychro.h target/release/libricemath_psychro_capi.a
if rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
  python3 -I tools/check_capi_symbols.py capi/generated/ricemath_psychro.h target/thumbv7em-none-eabihf/release/libricemath_psychro_capi.a
else
  echo "SKIPPED: thumbv7em-none-eabihf is not installed; symbol check of the no_std C static library"
fi

step "native C API: fixture table, then every f64 and f32 fixture row replayed in C99"
cargo run --offline $J --quiet -p ricemath-psychro-capi --example fixture_table -- \
  target/gate/replay-config.json target/gate/capi-replay-table.txt
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/generated capi/tests/replay.c \
    target/release/libricemath_psychro_capi.a -ldl -lpthread -lm -o target/gate/capi-replay
  target/gate/capi-replay target/gate/capi-replay-table.txt
else
  echo "SKIPPED: cc is not installed; native C API fixture replay"
fi

step "native C API: thread test (4 threads, 3 functions, results bit-equal to one thread)"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -pthread -I capi/generated capi/tests/threads.c \
    target/release/libricemath_psychro_capi.a -ldl -lm -o target/gate/capi-threads
  target/gate/capi-threads
else
  echo "SKIPPED: cc is not installed; native C API thread test"
fi

step "native C API: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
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
else
  echo "SKIPPED: cc is not installed; native C API example"
fi

step "sources of the wasm table follow the specs (static text check)"
cargo test --offline $J -p speccheck --test sources

step "release: versions agree, CITATION.cff, .zenodo.json, workflows and cost record are consistent, crate package list is small"
mkdir -p target/gate
cargo package --offline --allow-dirty --list > target/gate/package-list.txt 2>/dev/null
python3 -I tools/check_release_files.py target/gate/package-list.txt

step "workflows: every uses: line is pinned by a 40-hex commit with a tag comment"
python3 -I tools/check_action_pins.py .github/workflows

step "platform table: .github/workflows/cross.yml and docs/platforms.md name the same targets"
python3 -I tools/check_platforms.py

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  if ! command -v go >/dev/null 2>&1; then
    echo "SKIPPED: go is not installed; $1"
    return 1
  fi
}

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go
   go build ./...
   go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports"; then
  for tool in gofumpt goimports; do
    if command -v "$tool" >/dev/null 2>&1; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out" >&2; exit 1; fi
    else
      echo "SKIPPED: $tool is not installed"
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  for tool in staticcheck golangci-lint; do
    if command -v "$tool" >/dev/null 2>&1; then
      if [ "$tool" = staticcheck ]; then (cd go && staticcheck ./...);
      else (cd go && golangci-lint run ./...); fi
    else
      echo "SKIPPED: $tool is not installed"
    fi
  done
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go
     CGO_ENABLED=1 go test -race -count=1 ./...
     CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go
     CGO_ENABLED=0 go test -count=1 ./...
     CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    os=${pair%/*}; arch=${pair#*/}
    (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "Python: generated function table is current"
python3 -I tools/gen_pytable.py --check

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml --select ALL python
  ruff format --config tools/lint/ruff.toml --check python
fi

step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-psychro-wasm --example fixture_bits > target/python/fixture_bits.txt
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" RICEMATH_PSYCHRO_FIXTURE_BITS="$PWD/target/python/fixture_bits.txt" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed; Python package tests"
fi

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
if ! have python3 >/dev/null; then
  echo "SKIPPED: python3 is not installed; pyo3 package"
elif PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])') && [ ! -f "$PY_INC/Python.h" ]; then
  echo "SKIPPED: Python.h is missing; pyo3 package"
elif ! have maturin >/dev/null; then
  echo "SKIPPED: maturin is not installed; pyo3 package"
else
  (
    export CARGO_TARGET_DIR="$PWD/target/pyo3"
    cargo fmt --manifest-path python/pyo3/Cargo.toml --check
    cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
    cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
    python3 -I -c 'import shutil; shutil.rmtree("target/pyo3/wheels", ignore_errors=True); shutil.rmtree("target/pyo3/site", ignore_errors=True)'
    maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
    python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
    if python3 -c 'import pytest' >/dev/null 2>&1; then
      PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" RICEMATH_PSYCHRO_FIXTURE_BITS="$PWD/target/python/fixture_bits.txt" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
    else
      echo "SKIPPED: pytest is not installed; pyo3 package tests"
    fi
  )
fi

printf '\nGATE GREEN\n'
