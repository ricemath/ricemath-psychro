"""Write python/pyo3/src/keep.rs from the C headers, or check that it is current.

Usage: python3 -I tools/gen_keep.py [--check]

keep.rs holds one static array with a pointer to each exported C function of the capi crate,
so that the linker keeps the exports in the module file (the source package has no built
C library). Without --check the file is written; with --check the exit code is 1 when the
file differs from the header.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADERS = ("ricemath_psychro.h", "ricemath_psychro_uncertain.h", "ricemath_psychro_comfort.h")
DECL = re.compile(r"^(?:int32_t |const char \*)(rm_psychro_\w+)\(", re.MULTILINE)
TARGET = ROOT / "python/pyo3/src/keep.rs"


def names() -> list[str]:
    """Return the sorted exported function names declared in the C headers."""
    found: set[str] = set()
    for header in HEADERS:
        text = (ROOT / "capi/generated" / header).read_text(encoding="utf-8")
        found.update(DECL.findall(text))
    return sorted(found)


def render(functions: list[str]) -> str:
    """Return the text of keep.rs for the function names."""
    lines = [
        "//! Pointers to every exported C function, so the module file keeps the exports.",
        "//! Written by `tools/gen_keep.py` from the C headers; do not edit by hand.",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer for each exported function of the C interface.",
        "#[used]",
        "#[rustfmt::skip]",
        f"static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    lines.extend(
        f"    AtomicPtr::new(ricemath_psychro_capi::{name} as *mut ())," for name in functions
    )
    lines.append("];")
    return "\n".join(lines) + "\n"


def main() -> int:
    """Write or check keep.rs."""
    text = render(names())
    if "--check" in sys.argv[1:]:
        current = TARGET.read_text(encoding="utf-8") if TARGET.is_file() else ""
        if current != text:
            message = "gen_keep: python/pyo3/src/keep.rs is not current; run tools/gen_keep.py"
            print(message, file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
