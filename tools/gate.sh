#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 4"

step() { printf '\n== %s\n' "$*"; }

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline $J --workspace --all-targets -- -D warnings

step "cargo test (library and spec checker)"
cargo test --offline $J --workspace

step "spec checker on spec/psychro and tests/fixtures (45 specs expected)"
cargo run --offline $J --quiet -p speccheck -- --spec-dir spec/psychro --fixtures tests/fixtures --expect-count 45

step "STATUS.md is current"
python3 -I tools/status.py --check

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --workspace --no-deps

step "core crate has no pyo3 in its dependency tree (binding stays in python/)"
if cargo tree --offline -p ricemath-psychro | grep -qi pyo3; then
    echo "pyo3 found in the dependency tree of ricemath-psychro" >&2
    exit 1
fi

step "Python binding sources are current (tools/gen_python.py --check)"
python3 -I tools/gen_python.py --check

step "Python binding: rustfmt (python/src/lib.rs; generated.rs is skipped by attribute)"
rustfmt --edition 2024 --check python/src/lib.rs

step "Python binding: clippy -D warnings (needs pyo3 in the offline cache; else skipped here, run by tools/py_gate.sh on wonko)"
if (cd python && cargo fetch --offline --locked >/dev/null 2>&1); then
    (cd python && cargo clippy --offline $J --all-targets -- -D warnings)
else
    echo "SKIPPED: the crates of python/Cargo.lock are not in the offline cache of this host"
fi

printf '\nGATE GREEN\n'
