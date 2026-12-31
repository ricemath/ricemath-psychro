#!/usr/bin/env python3
"""Run Python blocks in the worked examples page and check their printed output."""

import runpy
import sys
import tempfile
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/pages/examples.md"


def blocks(text: str, fence: str) -> list[tuple[str, str]]:
    """Return code and expected output for each fenced example."""
    found = []
    for section in text.split(fence)[1:]:
        code, _, tail = section.partition("```")
        output = tail.split("```text\n", 1)[1].split("```", 1)[0].strip()
        found.append((code.strip(), output))
    return found


def main() -> int:
    """Run each Python example and compare its printed output."""
    sys.path.insert(0, str(ROOT / "python"))
    examples = blocks(PAGE.read_text(encoding="utf-8"), "```python\n")
    if len(examples) < 3:
        print("worked examples page needs at least three Python blocks", file=sys.stderr)
        return 1
    for index, (code, expected) in enumerate(examples, start=1):
        output = StringIO()
        with tempfile.TemporaryDirectory() as directory:
            script = Path(directory) / "example.py"
            script.write_text(code, encoding="utf-8")
            with redirect_stdout(output):
                runpy.run_path(str(script), run_name="__main__")
        actual = output.getvalue().strip()
        if actual != expected:
            print(
                f"Python example {index} output mismatch: {actual!r} != {expected!r}",
                file=sys.stderr,
            )
            return 1
    print(f"worked examples: {len(examples)} Python blocks passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
