"""Fail on any `uses:` line in .github/workflows/*.yml without a 40-hex commit and a tag comment.

Usage: python3 -I tools/check_action_pins.py [workflow-dir]
Local actions (`uses: ./path`) and docker refs are not pinned by commit and are skipped
only when they start with `./`.
"""
import re
import sys
from pathlib import Path

USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(?P<ref>\S+)(?P<rest>.*)$")
PINNED = re.compile(r"^[^@\s]+@[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of problem strings for one workflow file."""
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        m = USES.match(line)
        if not m:
            continue
        ref = m.group("ref")
        if ref.startswith("./"):
            continue
        if not PINNED.match(ref):
            problems.append(f"{name}:{number}: not pinned by a 40-hex commit: {ref}")
        elif not re.match(r"^\s*#\s*\S", m.group("rest")):
            problems.append(f"{name}:{number}: no tag comment after the commit: {ref}")
    return problems


def main(argv: list[str]) -> int:
    """Check workflow files and return a failing status for pin violations."""
    root = Path(argv[1] if len(argv) > 1 else ".github/workflows")
    files = sorted(root.glob("*.yml")) + sorted(root.glob("*.yaml"))
    if not files:
        print(f"no workflow files in {root}", file=sys.stderr)
        return 1
    problems = []
    for f in files:
        problems += check_text(str(f), f.read_text(encoding="utf-8"))
    for p in problems:
        print(p, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
