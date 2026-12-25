"""Write the list of comfort and air process functions into the user pages of each language.

Usage: python3 -I tools/gen_comfort_pages.py [--check]

The function list is read from the C header through tools/comfort_header.py; it is never stored.
Each page gets one section between two marker lines. A second run changes nothing. With --check
nothing is written, and the exit status is 1 when a page would change. Standard library only.
"""

import sys
from collections.abc import Callable
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import comfort_header

ROOT = comfort_header.ROOT
BEGIN = "<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->"
END = "<!-- comfort-functions:end -->"
FOOTER = "---\n**[justanyone.com]"


def pascal(short: str) -> str:
    """Return the C# name: heat_index_f_f32 -> HeatIndexFF32."""
    return "".join(p.upper() if p == "f32" else p.capitalize() for p in short.split("_"))


def camel(short: str) -> str:
    """Return the Java name: heat_index_f_f32 -> heatIndexFF32."""
    name = pascal(short)
    return name[0].lower() + name[1:]


# page -> (how the language writes a function name, one plain sentence about the call)
PAGES = {
    "python/README.md": (
        lambda s: f"pyrmathpsychro.comfort.{s}",
        "Each function takes numbers and returns the value, or a result object for a process.",
    ),
    "csharp/README.md": (
        lambda s: f"Comfort.{pascal(s)}",
        "Each method takes numbers and returns the value, or a result record for a process.",
    ),
    "java/README.md": (
        lambda s: f"Comfort.{camel(s)}",
        "Each method takes numbers and returns the value, or a result record for a process.",
    ),
    "perl/README.md": (
        lambda s: f"Math::RiceMath::Psychro::Comfort::{s}",
        "Each function takes numbers and returns the value, or a hash for a process.",
    ),
    "r/README.md": (
        lambda s: s,
        "Each function takes numbers and returns the value, or a list for a process.",
    ),
    "fortran/README.md": (
        lambda s: f"psychro_{s}",
        "Each function takes numbers and returns a status code. The result is an output argument.",
    ),
    "cobol/README.md": (
        lambda s: s,
        "A CALL with the function name runs the C function. The result is in the output items.",
    ),
    "docs/matlab.md": (None, ""),
}


def section(recs: list[dict], fmt: Callable[[str], str], note: str) -> str:
    """Return the text of the section, with its marker lines."""
    intro = (
        f"This language has the {len(recs)} comfort and air process functions of the C library. "
        f"{note} A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a "
        "process in SI or IP units."
    )
    lines = [BEGIN, "", "## Comfort and air process functions", "",
             intro, "", "| Function | What it does |", "|---|---|"]
    lines += [f"| `{fmt(r['short'])}` | {r['desc']}. |" for r in recs]
    return "\n".join([*lines, "", END, ""])


def render(text: str, new: str) -> str:
    """Return the page text with the section in place (replaced, or before the footer)."""
    if BEGIN in text:
        head, rest = text.split(BEGIN, 1)
        return head + new.rstrip("\n") + rest.split(END, 1)[1]
    if FOOTER in text:
        head, tail = text.split(FOOTER, 1)
        return head.rstrip("\n") + "\n\n" + new + "\n" + FOOTER + tail
    return text.rstrip("\n") + "\n\n" + new


def main(argv: list[str]) -> int:
    """Write, or with --check compare, each page."""
    recs = comfort_header.parse()
    changed = []
    for rel, (fmt, note) in PAGES.items():
        if fmt is None:
            continue
        path = ROOT / rel
        old = path.read_text(encoding="utf-8")
        new = render(old, section(recs, fmt, note))
        if new != old:
            changed.append(rel)
            if "--check" not in argv:
                path.write_text(new, encoding="utf-8")
    if changed and "--check" in argv:
        print("would change: " + ", ".join(changed))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
