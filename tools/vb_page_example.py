"""Write the first Visual Basic example of vb/README.md and its output to two files.

Run: python3 -I tools/vb_page_example.py <page> <expected output file> <program file>
"""
import re
import sys
from pathlib import Path


def main() -> int:
    """Extract the first ```vb block and the ```text block that follows it."""
    page = Path(sys.argv[1]).read_text(encoding="utf-8")
    m = re.search(r"```vb\n(.*?)```\s*\nOutput:\s*\n\s*```text\n(.*?)```", page, re.DOTALL)
    if not m:
        print("vb_page_example: no vb example with output on the page", file=sys.stderr)
        return 1
    Path(sys.argv[3]).write_text(m.group(1), encoding="utf-8")
    Path(sys.argv[2]).write_text(m.group(2), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
