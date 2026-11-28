#!/usr/bin/env bash
# Quick check while working: tests and the spec checker (no clippy, no doc).
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
cargo test --offline -j 4 --workspace
cargo run --offline -j 4 --quiet -p speccheck -- --spec-dir spec/psychro --fixtures tests/fixtures --expect-count 45
