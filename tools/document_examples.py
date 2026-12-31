#!/usr/bin/env python3
"""Run Python blocks in the worked examples page and check their printed output."""

import os
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/pages/examples.md"


def blocks(text: str, fence: str) -> list[tuple[str, str]]:
    found = []
    for section in text.split(fence)[1:]:
        code, _, tail = section.partition("```")
        output = tail.split("```text\n", 1)[1].split("```", 1)[0].strip()
        found.append((code.strip(), output))
    return found


def main() -> int:
    env = os.environ.copy()
    env["PYTHONPATH"] = str(ROOT / "python")
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    examples = blocks(PAGE.read_text(encoding="utf-8"), "```python\n")
    if len(examples) < 3:
        raise SystemExit("worked examples page needs at least three Python blocks")
    for index, (code, expected) in enumerate(examples, start=1):
        result = subprocess.run(
            [sys.executable, "-c", code],
            cwd=ROOT,
            env=env,
            check=True,
            capture_output=True,
            text=True,
        )
        if result.stdout.strip() != expected:
            raise SystemExit(
                f"Python example {index} output mismatch: {result.stdout.strip()!r} != {expected!r}"
            )
    print(f"worked examples: {len(examples)} Python blocks passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
