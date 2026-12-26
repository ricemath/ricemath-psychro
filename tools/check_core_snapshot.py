"""Check a vendored copy against its SNAPSHOT file (standard library only).

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder.
A missing, extra, changed or linked file fails and is named.
Usage: check_core_snapshot.py [folder] | --self-test
"""
import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")
SELF_TEST_BASE = Path("target/core-snapshot-selftest")


def read_snapshot(snap: Path) -> dict[str, str]:
    """Return {path: sha256} from the file lines of SNAPSHOT."""
    want: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            want[parts[2]] = parts[1]
    return want


def scan(folder: Path) -> tuple[set[str], list[str]]:
    """Return (regular files as relative paths, linked entries as problems)."""
    links: list[str] = []
    have: set[str] = set()
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            links.append(rel + ": linked")
        elif full.is_file():
            have.add(rel)
    have.discard("SNAPSHOT")
    return have, links


def compare(folder: Path, want: dict[str, str], have: set[str]) -> list[str]:
    """Return the missing, changed and extra problems."""
    problems: list[str] = []
    for rel in sorted(want):
        full = folder / rel
        if rel in have:
            if hashlib.sha256(full.read_bytes()).hexdigest() != want[rel]:
                problems.append(rel + ": changed")
        elif not full.is_symlink():
            problems.append(rel + ": missing")
    problems += [rel + ": extra" for rel in sorted(have - set(want))]
    return problems


def check(folder: Path) -> list[str]:
    """Return a list of problems (empty when the folder matches SNAPSHOT)."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return ["SNAPSHOT: missing"]
    have, links = scan(folder)
    return links + compare(folder, read_snapshot(snap), have)


def report(folder: Path) -> int:
    """Print each problem and return the exit status."""
    problems = check(folder)
    for p in problems:
        sys.stderr.write("check_core_snapshot: " + p + "\n")
    return 1 if problems else 0


def fresh(name: str) -> Path:
    """Copy the default folder below target/ and return the copy."""
    dst = SELF_TEST_BASE / name
    shutil.copytree(DEFAULT, dst)
    return dst


def self_test() -> int:
    """Check that each kind of fault is found, on copies below target/."""
    shutil.rmtree(SELF_TEST_BASE, ignore_errors=True)
    faults: list[str] = []
    if check(fresh("clean")):
        faults.append("clean copy fails")
    d = fresh("changed")
    with (d / "src" / "measured.rs").open("ab") as f:
        f.write(b" ")
    if check(d) != ["src/measured.rs: changed"]:
        faults.append("changed byte not named")
    d = fresh("missing")
    (d / "NOTICE").unlink()
    if check(d) != ["NOTICE: missing"]:
        faults.append("missing file not named")
    d = fresh("extra")
    (d / "EXTRA.txt").write_text("x", encoding="utf-8")
    if check(d) != ["EXTRA.txt: extra"]:
        faults.append("extra file not named")
    d = fresh("linked")
    (d / "NOTICE").unlink()
    (d / "NOTICE").symlink_to("LICENSE-MIT")
    if not any("NOTICE" in p for p in check(d)):
        faults.append("linked file not refused")
    shutil.rmtree(SELF_TEST_BASE, ignore_errors=True)
    for fault in faults:
        sys.stderr.write("self-test: " + fault + "\n")
    return 1 if faults else 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(report(Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT))
