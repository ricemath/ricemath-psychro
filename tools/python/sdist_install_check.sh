#!/usr/bin/env bash
# Install the Python source package into a new virtual environment and replay the fixtures on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# The package must work with NO built C library: no _lib/, no RICEMATH_PSYCHRO_LIB, no PYTHONPATH.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
archive="$(find "$sdist_dir" -maxdepth 1 -name '*.tar.gz' | head -n 1)"
[ -n "$archive" ] || { echo "no .tar.gz in $sdist_dir" >&2; exit 1; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_PSYCHRO_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/bin/python" ]; then py="$work/venv/bin/python"; else py="$work/venv/Scripts/python"; fi

if "$py" -c 'import maturin' >/dev/null 2>&1; then
    "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
    # maturin is a program and no Python module: build the wheel from the unpacked archive.
    mkdir "$work/src"
    tar -xzf "$archive" -C "$work/src"
    src="$(find "$work/src" -mindepth 1 -maxdepth 1 -type d | head -n 1)"
    (cd "$src" && maturin build --release --offline --out "$work/wheelhouse")
    "$py" -m pip install --no-deps --no-index --find-links "$work/wheelhouse" pyrmathpsychro
fi

site="$("$py" -c 'import importlib.util as u, pathlib; print(pathlib.Path(u.find_spec("pyrmathpsychro").origin).parent)')"
if [ -e "$site/_lib" ]; then echo "_lib/ exists in the install: $site/_lib" >&2; exit 1; fi

# The ctypes layer must have loaded the file of the pyo3 module (run outside the repository).
cd "$work"
"$py" - <<'PY'
import sys
from pathlib import Path
from pyrmathpsychro import _call
loaded = Path(_call.LIBRARY_PATH)
if not loaded.name.startswith("_native_pyo3"):
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file")
print("ctypes layer loaded", loaded)
PY
export RICEMATH_PSYCHRO_FIXTURE_BITS="$results"
"$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
