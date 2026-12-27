"""Check that the source package is built by tools/python/build_sdist.sh.

Usage: python3 -I tools/python/check_build_sdist.py

1. With the licence files present in python/, the script exits 0, the archive holds each of
   LICENSE-MIT, LICENSE-APACHE and NOTICE once at its root, and the files are back in python/
   with the same bytes.
2. No workflow file runs `maturin sdist` directly: every source package job calls the script.
"""

import re
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "tools" / "python" / "build_sdist.sh"
OUT = ROOT / "target" / "sdist-licence-check"
NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
DIRECT = re.compile(r"\bmaturin\s+sdist\b")


def check_build() -> list[str]:
    """Run the script with the copies present and return the faults."""
    faults: list[str] = []
    before = {}
    for name in NAMES:
        copy = ROOT / "python" / name
        if not copy.is_file():
            return [f"copy missing before build: python/{name}"]
        before[name] = copy.read_bytes()
    shutil.rmtree(OUT, ignore_errors=True)
    result = subprocess.run(
        ["bash", str(SCRIPT), str(OUT)], cwd=ROOT, capture_output=True, text=True, check=False
    )
    if result.returncode != 0:
        faults.append(f"build_sdist.sh exit {result.returncode}: {result.stderr.strip()[-500:]}")
    archives = sorted(OUT.glob("*.tar.gz"))
    if len(archives) != 1:
        faults.append(f"expected one .tar.gz in {OUT}, found {len(archives)}")
    else:
        with tarfile.open(archives[0]) as archive:
            names = archive.getnames()
        for name in NAMES:
            roots = [n for n in names if len(n.split("/")) == 2 and n.split("/")[1] == name]
            if len(roots) != 1:
                faults.append(f"{name} at archive root {len(roots)} times, expected 1")
    for name in NAMES:
        copy = ROOT / "python" / name
        if not copy.is_file() or copy.read_bytes() != before[name]:
            faults.append(f"python/{name} not restored with the same bytes")
    return faults


def check_workflows() -> list[str]:
    """Return a fault for each workflow line that runs maturin sdist directly."""
    faults = []
    for path in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if DIRECT.search(line):
                faults.append(f"{path.relative_to(ROOT)}:{number} runs maturin sdist directly")
    return faults


def main() -> int:
    """Run both checks and print the faults."""
    faults = check_build() + check_workflows()
    for fault in faults:
        print(f"check_build_sdist: {fault}", file=sys.stderr)
    if not faults:
        print("check_build_sdist: ok")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
