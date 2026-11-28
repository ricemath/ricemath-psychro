#!/usr/bin/env bash
# The Python gate of ricemath-thermo (row PSY-3): build the Linux wheel, run pytest, mypy --strict,
# stubtest and clippy of the binding crate.
#
# MUST NOT RUN ON JELTZ. Standing owner rule: no pytest on jeltz. Run it on the box wonko, in a
# copy of the repository under ~/scratch/psy3.scratch-<expiry epoch>. This script refuses to run
# on jeltz and installs everything (maturin, pytest, mypy, pyyaml) into a venv inside the copy:
# nothing system-wide, no sudo, no pip --user.
#
#     ssh wonko 'cd ~/scratch/psy3.scratch-NNN && nice -n 10 tools/py_gate.sh'
#
# Needs the network once (cargo fetch of the binding's crates, uv for the venv). Builds are
# capped at 4 jobs. The macOS and Windows wheels are built only by .github/workflows/wheels.yml.
set -euo pipefail
if [ "$(hostname -s)" = "jeltz" ]; then
    echo "py_gate.sh must not run on jeltz (no pytest on jeltz). Use wonko." >&2
    exit 2
fi
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
ROOT="$(pwd)"
export CARGO_BUILD_JOBS=4
export UV_CACHE_DIR="$ROOT/.uv-cache"
step() { printf '\n== %s\n' "$*"; }

step "venv with maturin, pytest, mypy, pyyaml (inside $ROOT)"
uv venv --quiet --clear "$ROOT/.venv-py"
VENV="$ROOT/.venv-py"
uv pip install --quiet --python "$VENV/bin/python" maturin pytest mypy pyyaml types-PyYAML
export PATH="$VENV/bin:$PATH"

step "core crate has no pyo3 (cargo tree)"
if cargo tree --offline -p ricemath-psychro 2>/dev/null | grep -qi pyo3 ||
    cargo tree -p ricemath-psychro | grep -qi pyo3; then
    echo "pyo3 found in the dependency tree of the core crate" >&2
    exit 1
fi
echo "ok: no pyo3 in the tree of ricemath-psychro"

step "generated sources are current"
python -I tools/gen_python.py --check

cd python
step "cargo fmt --check and clippy -D warnings (binding crate)"
cargo fmt --check
cargo clippy -j 4 --all-targets -- -D warnings

step "maturin build --release (abi3 wheel, this host only)"
rm -rf dist
maturin build --release --out dist --interpreter "$VENV/bin/python"
ls -l dist
uv pip install --quiet --python "$VENV/bin/python" --force-reinstall dist/*.whl

step "pytest (installed wheel; fixtures read in place from ../tests/fixtures)"
python -m pytest -p no:cacheprovider -q

step "mypy --strict (stubs and pure-Python files)"
mypy --strict py
step "mypy --strict on the installed package (uses the .pyi and py.typed)"
mypy --strict -p ricemath.thermo
step "stubtest (stubs against the compiled module)"
python -m mypy.stubtest ricemath.thermo._core --ignore-missing-stub

printf '\nPY GATE GREEN\n'
