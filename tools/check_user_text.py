#!/usr/bin/env python3
"""Check that text a user reads has no internal work names.

Fails, with file and line, on:
  * "plan row" or "plan rows";
  * a task name: "PSYCHRO-" and at least three more words in capitals joined by "-";
  * "Row " or "task " (or "Task ") before a name that starts with "PSYCHRO-".

Checked: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments of src/. Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ and docs/sources/ (their names, such as RM-...-OK, are real
COBOL names). The key "row:" of a spec file is not checked: no page shows it.

Usage: python3 -I tools/check_user_text.py [--self-test] [ROOT]
"""

import re
import sys
import tempfile
from pathlib import Path

# Work notes in docs/*.md that no page links to. Each entry: path -> reason.
WORK_NOTES = {}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "internal word 'plan row'"),
    (re.compile(r"\bPSYCHRO-[A-Z0-9]+(?:-[A-Z0-9]+){2,}"), "task name"),
    (re.compile(r"\b(?:Row|task|Task) PSYCHRO-"), "task name after 'Row' or 'task'"),
]

SPEC_KEYS = ("source", "via", "read", "locator", "note")
SPEC_KEY_RE = re.compile(r"^(\s*)(?:- )?(" + "|".join(SPEC_KEYS) + r"):")
YAML_KEY_RE = re.compile(r"^\s*(?:- )?[A-Za-z_]+:")


def user_files(root: Path):
    seen = set()

    def add(path: Path):
        if path.is_file() and path not in seen:
            seen.add(path)
            yield path

    for name in ("README.md", "CHANGELOG.md"):
        yield from add(root / name)
    for path in sorted(root.glob("*/README.md")):
        yield from add(path)
    for sub in ("docs", ):
        for path in sorted((root / sub).glob("*.md")):
            if path.relative_to(root).as_posix() not in WORK_NOTES:
                yield from add(path)
    for sub in ("docs/pages", "docs/guide", "docs/validation"):
        base = root / sub
        if base.is_dir():
            for path in sorted(base.rglob("*")):
                if path.is_file() and path.suffix in {".md", ".html", ".txt", ".rst"}:
                    yield from add(path)


def scan_markdown(path: Path, root: Path):
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if not in_code:
            yield path, number, line


def scan_spec(path: Path):
    lines = path.read_text(encoding="utf-8").splitlines()
    for index, line in enumerate(lines):
        match = SPEC_KEY_RE.match(line)
        if not match:
            continue
        indent = len(match.group(1))
        yield path, index + 1, line
        # Continuation lines of the same value: more indented, until the next key.
        for follow in range(index + 1, len(lines)):
            text = lines[follow]
            if not text.strip():
                continue
            if len(text) - len(text.lstrip()) <= indent or YAML_KEY_RE.match(text):
                break
            yield path, follow + 1, text


def scan_rust_docs(path: Path):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith("///") or stripped.startswith("//!"):
            yield path, number, line


def collect(root: Path):
    for path in user_files(root):
        yield from scan_markdown(path, root)
    spec = root / "spec"
    if spec.is_dir():
        for path in sorted(spec.rglob("*.yaml")):
            yield from scan_spec(path)
    src = root / "src"
    if src.is_dir():
        for path in sorted(src.rglob("*.rs")):
            yield from scan_rust_docs(path)


def check(root: Path):
    failures = []
    for path, number, line in collect(root):
        for pattern, reason in PATTERNS:
            if pattern.search(line):
                failures.append(f"{path.relative_to(root).as_posix()}:{number}: {reason}: {line.strip()}")
                break
    return failures


def self_test():
    cases = [
        ("README.md", "Use the plan row for this.", False),
        ("docs/guide/x.md", "See PSYCHRO-COMFORT-INDICES-RS for the source.", False),
        ("src/x.rs", "//! The task PSYCHRO-COMFORT-INDICES-RS sets it.", False),
        ("src/y.rs", "//! The specification is in spec/psychro/x.yaml.", True),
        ("docs/guide/y.md", "The COBOL name RM-KNOT-OK is a real name.", True),
        ("docs/guide/z.md", "```\nplan row\n```\n", True),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for rel in ("src", "docs/guide", "spec/psychro"):
            (root / rel).mkdir(parents=True)
        ok = True
        for rel, text, should_pass in cases:
            target = root / rel
            target.write_text(text + "\n", encoding="utf-8")
            failures = check(root)
            passed = not failures
            if passed != should_pass:
                ok = False
                print(f"self-test FAILED for {rel}: {text!r}: {failures}")
            target.unlink()
        if not ok:
            return 1
    print("self-test OK: plan row and task name fail; COBOL name passes")
    return 0


def main(argv):
    if argv and argv[0] == "--self-test":
        return self_test()
    root = Path(argv[0]) if argv else Path(__file__).resolve().parent.parent
    failures = check(root)
    for failure in failures:
        print(failure)
    if failures:
        print(f"check_user_text: {len(failures)} internal word(s) in user-facing text")
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
