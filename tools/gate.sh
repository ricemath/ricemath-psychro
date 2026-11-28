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
fi

printf '\nGATE GREEN\n'
