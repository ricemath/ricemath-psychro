#!/usr/bin/env bash
# Build the contents of the npm package @ricemath/psychro in wasm/js/.
# Builds the wasm32-unknown-unknown module of wasm/Cargo.toml, then copies it to
# wasm/js/psychro.wasm and the licence files of the repository root into wasm/js/.
# The copied files are git-ignored. Extra arguments go to cargo build (for example --offline).
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(dirname "$here")

cargo build --release --target wasm32-unknown-unknown --manifest-path "$here/Cargo.toml" "$@"

target_dir=${CARGO_TARGET_DIR:-$root/target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm" "$here/js/psychro.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$here/js/$f"
done
echo "wasm/js/ is ready: psychro.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
