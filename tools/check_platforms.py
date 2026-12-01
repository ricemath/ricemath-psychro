#!/usr/bin/env python3
"""Check that .github/workflows/cross.yml and docs/platforms.md name the same targets.

    python3 -I tools/check_platforms.py

The targets of the workflow are the `target` values of the matrix of its jobs. The targets of the
document are the first cells (in backticks) of the table rows. Exit 1 and name each target that
only one of the two files has. The check reads text only; it builds nothing and needs no network.
"""
import re
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent


def workflow_targets():
    wf = yaml.safe_load((ROOT / ".github/workflows/cross.yml").read_text(encoding="utf-8"))
    found = []
    for job in wf["jobs"].values():
        matrix = (job.get("strategy") or {}).get("matrix") or {}
        for entry in matrix.get("include", []):
            if "target" in entry:
                found.append(entry["target"])
    return found


def doc_targets():
    text = (ROOT / "docs/platforms.md").read_text(encoding="utf-8")
    return re.findall(r"^\|\s*`([^`]+)`\s*\|", text, re.MULTILINE)


def main():
    wf, doc = workflow_targets(), doc_targets()
    bad = []
    if not wf:
        bad.append("cross.yml: no target in a job matrix")
    if not doc:
        bad.append("docs/platforms.md: no target row in the table")
    for name, seq in (("cross.yml", wf), ("docs/platforms.md", doc)):
        for t in sorted({t for t in seq if seq.count(t) > 1}):
            bad.append(f"{name}: target {t} is named more than once")
    for t in sorted(set(wf) - set(doc)):
        bad.append(f"target {t} is in cross.yml but not in docs/platforms.md")
    for t in sorted(set(doc) - set(wf)):
        bad.append(f"target {t} is in docs/platforms.md but not in cross.yml")
    if bad:
        print("\n".join(bad))
        return 1
    print(f"cross.yml and docs/platforms.md name the same {len(wf)} targets")
    return 0


if __name__ == "__main__":
    sys.exit(main())
