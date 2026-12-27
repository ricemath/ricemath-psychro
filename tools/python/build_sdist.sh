#!/usr/bin/env bash
# Build the Python source package into OUT_FOLDER with maturin.
# Usage: tools/python/build_sdist.sh OUT_FOLDER
# maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the root crate and stops when python/
# holds the same files ("was already added"). So the three files are moved out of python/ for the
# build and put back by a trap at EXIT, also after a failure.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
mkdir -p "$1"
out="$(cd "$1" && pwd)"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
stash="$(mktemp -d)"
moved=()

restore() {
  local name
  for name in "${moved[@]}"; do
    mv "$stash/$name" "$root/python/$name"
  done
  rmdir "$stash"
}
trap restore EXIT

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$root/python/$name" ]; then
    mv "$root/python/$name" "$stash/$name"
    moved+=("$name")
  fi
done

(cd "$root/python" && "${MATURIN:-maturin}" sdist --out "$out")
