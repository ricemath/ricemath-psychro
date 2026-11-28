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

printf '\nGATE GREEN\n'
