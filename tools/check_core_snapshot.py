#!/usr/bin/env python3
"""Check a vendored copy against its SNAPSHOT file (standard library only).

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder.
A missing, extra, changed or linked file fails and is named.
Usage: check_core_snapshot.py [folder] | --self-test
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_snapshot(snap):
    """Return {path: sha256} from the file lines of SNAPSHOT."""
    want = {}
    with open(snap, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                want[parts[2]] = parts[1]
    return want


def scan(folder):
    """Return (regular files as relative paths, linked entries as problems)."""
    links = []
    have = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder)
            if os.path.islink(full):
                links.append(rel + ": linked")
            elif name in files:
                have.add(rel.replace(os.sep, "/"))
    have.discard("SNAPSHOT")
    return have, links


def compare(folder, want, have):
    """Return the missing, changed and extra problems."""
    problems = []
    for rel in sorted(want):
        full = os.path.join(folder, rel)
        if rel in have:
            with open(full, "rb") as f:
                if hashlib.sha256(f.read()).hexdigest() != want[rel]:
                    problems.append(rel + ": changed")
        elif not os.path.islink(full):
            problems.append(rel + ": missing")
    problems += [rel + ": extra" for rel in sorted(have - set(want))]
    return problems


def check(folder):
    """Return a list of problems (empty when the folder matches SNAPSHOT)."""
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return ["SNAPSHOT: missing"]
    have, links = scan(folder)
    return links + compare(folder, read_snapshot(snap), have)


def report(folder):
    problems = check(folder)
    for p in problems:
        print("check_core_snapshot: " + p, file=sys.stderr)
    return 1 if problems else 0


def self_test():
    base = os.path.join("target", "core-snapshot-selftest")
    shutil.rmtree(base, ignore_errors=True)

    def fresh(name):
        dst = os.path.join(base, name)
        shutil.copytree(DEFAULT, dst)
        return dst

    ok = True
    if check(fresh("clean")):
        print("self-test: clean copy fails", file=sys.stderr)
        ok = False
    d = fresh("changed")
    with open(os.path.join(d, "src", "measured.rs"), "ab") as f:
        f.write(b" ")
    if check(d) != ["src/measured.rs: changed"]:
        print("self-test: changed byte not named", file=sys.stderr)
        ok = False
    d = fresh("missing")
    Path(d, "NOTICE").unlink()
    if check(d) != ["NOTICE: missing"]:
        print("self-test: missing file not named", file=sys.stderr)
        ok = False
    d = fresh("extra")
    with open(os.path.join(d, "EXTRA.txt"), "w", encoding="utf-8") as f:
        f.write("x")
    if check(d) != ["EXTRA.txt: extra"]:
        print("self-test: extra file not named", file=sys.stderr)
        ok = False
    d = fresh("linked")
    Path(d, "NOTICE").unlink()
    os.symlink("LICENSE-MIT", os.path.join(d, "NOTICE"))
    if not any("NOTICE" in p for p in check(d)):
        print("self-test: linked file not refused", file=sys.stderr)
        ok = False
    shutil.rmtree(base, ignore_errors=True)
    return 0 if ok else 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    sys.exit(report(sys.argv[1] if len(sys.argv) > 1 else DEFAULT))
