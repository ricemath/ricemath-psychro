#!/usr/bin/env bash
# Builds the static site in site/: the wasm module (as a base64 script, so a local folder works
# without a network request) and the pages. Nothing is published. Run: nice -n 10 tools/build-site.sh
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
cargo build --offline -j 4 --release --target wasm32-unknown-unknown -p ricemath-psychro-wasm
mkdir -p site/assets
{
  printf '/* Built by tools/build-site.sh: the wasm module as base64. Not committed. */\n'
  printf 'window.RICEMATH_PSYCHRO_WASM_B64="'
  base64 -w0 target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm
  printf '";\n'
} > site/assets/psychro-wasm.js
cargo run --offline -j 4 --quiet -p docsgen -- build
