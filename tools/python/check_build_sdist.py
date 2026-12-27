"""Check that the source package is built by tools/python/build_sdist.sh.

Usage: python3 -I tools/python/check_build_sdist.py

1. With the licence files present in python/, the script exits 0, the archive holds each of
   LICENSE-MIT, LICENSE-APACHE and NOTICE once at its root, and the files are back in python/
   with the same bytes.
2. No workflow file runs `maturin sdist` directly: every source package job calls the script.
"""

import os
import re
import shutil
import sys
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "tools" / "python" / "build_sdist.sh"
OUT = ROOT / "target" / "sdist-licence-check"
NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
DIRECT = re.compile(r"\bmaturin\s+sdist\b")


def run_script(argv: list[str]) -> tuple[int, str]:
    """Run argv in ROOT without a shell; return the exit code and the stderr text."""
    with tempfile.TemporaryDirectory() as tmp:
        log = Path(tmp) / "output.txt"
        fd = os.open(log, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        try:
            # posix_spawn takes no shell; both streams go to one file, read back below.
            pid = os.posix_spawn(
                argv[0],
                argv,
                os.environ,
                file_actions=[(os.POSIX_SPAWN_DUP2, fd, 1), (os.POSIX_SPAWN_DUP2, fd, 2)],
            )
        finally:
            os.close(fd)
        _, status = os.waitpid(pid, 0)
        text = log.read_text(encoding="utf-8", errors="replace")
    return os.waitstatus_to_exitcode(status), text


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
    bash = shutil.which("bash")
    if bash is None:
        return ["bash not found on PATH"]
    code, stderr = run_script([bash, str(SCRIPT), str(OUT)])
    if code != 0:
        faults.append(f"build_sdist.sh exit {code}: {stderr.strip()[-500:]}")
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
