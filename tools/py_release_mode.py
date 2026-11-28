#!/usr/bin/env python3
"""Versions, and the switch of the Python binding between development and release.

  py_release_mode.py --check     the versions agree (Cargo.toml, python/Cargo.toml, pyproject.toml,
                                 CHANGELOG.md, CITATION.cff, .zenodo.json) and python/Cargo.toml
                                 is in development form (core by path and by version).
  py_release_mode.py --release   rewrite python/Cargo.toml so the core crate is taken from
                                 crates.io by exact version (no path). The release workflow runs
                                 this after the core crate is published and before it builds the
                                 sdist and the wheels. It deletes python/Cargo.lock in the
                                 checkout (a registry dependency needs a new lock).
  py_release_mode.py --version   print the version of the core crate.

Run with `python3 -I`. No dependency (Python 3.11 or later has tomllib; the checks use text).
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEV_LINE = re.compile(r'^ricemath-psychro = \{ path = "\.\.", version = "=([^"]+)" \}$', re.M)


def first_version(path: pathlib.Path) -> str:
    m = re.search(r'^version = "([^"]+)"', path.read_text(), re.M)
    if not m:
        raise SystemExit(f"no version in {path}")
    return m.group(1)


def check() -> int:
    v = first_version(ROOT / "Cargo.toml")
    problems = []
    for rel in ("python/Cargo.toml", "python/pyproject.toml"):
        if first_version(ROOT / rel) != v:
            problems.append(f"{rel}: version differs from Cargo.toml ({v})")
    m = DEV_LINE.search((ROOT / "python/Cargo.toml").read_text())
    if not m:
        problems.append("python/Cargo.toml: the core dependency is not in development form")
    elif m.group(1) != v:
        problems.append(f"python/Cargo.toml: core dependency is ={m.group(1)}, not ={v}")
    cl = (ROOT / "CHANGELOG.md").read_text()
    if not re.search(rf"^## \[{re.escape(v)}\]", cl, re.M):
        problems.append(f"CHANGELOG.md: no entry '## [{v}]'")
    cff = (ROOT / "CITATION.cff").read_text()
    if not re.search(rf'^version: "?{re.escape(v)}"?\s*$', cff, re.M):
        problems.append(f"CITATION.cff: version is not {v}")
    z = json.loads((ROOT / ".zenodo.json").read_text())
    if z.get("version") != v:
        problems.append(f".zenodo.json: version is not {v}")
    for p in problems:
        print("PROBLEM:", p, file=sys.stderr)
    if not problems:
        print(f"versions agree: {v}; python/Cargo.toml is in development form")
    return 1 if problems else 0


def release() -> int:
    v = first_version(ROOT / "Cargo.toml")
    p = ROOT / "python/Cargo.toml"
    text = p.read_text()
    if not DEV_LINE.search(text):
        print("python/Cargo.toml is not in development form", file=sys.stderr)
        return 1
    p.write_text(DEV_LINE.sub(f'ricemath-psychro = "={v}"', text))
    lock = ROOT / "python/Cargo.lock"
    if lock.exists():
        lock.unlink()
    print(f"python/Cargo.toml now takes ricemath-psychro ={v} from crates.io")
    return 0


if __name__ == "__main__":
    arg = sys.argv[1] if len(sys.argv) == 2 else ""
    if arg == "--check":
        sys.exit(check())
    if arg == "--release":
        sys.exit(release())
    if arg == "--version":
        print(first_version(ROOT / "Cargo.toml"))
        sys.exit(0)
    print(__doc__)
    sys.exit(2)
