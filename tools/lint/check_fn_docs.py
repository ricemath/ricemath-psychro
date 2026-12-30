"""Check that every public function in src/**/*.rs has its rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the function
returns a `Result`. Numeric APIs also need source locators or a linked f64 sibling
and an explicit f32 precision policy. Examples contain a code block.
Prints `file:line: name: missing ...` and exits 1 on any fault.
Macro-generated functions (name starting with `$`) are skipped.
"""

import re
import sys
from pathlib import Path

PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\$?\w+)")


def doc_block(lines: list[str], idx: int) -> list[str]:
    """Return the `///` lines above lines[idx], skipping attributes."""
    i = idx - 1
    # Attributes can span several lines (for example a lint reason).
    while i >= 0 and lines[i].strip().endswith("]"):
        while i >= 0 and not lines[i].strip().startswith("#["):
            i -= 1
        i -= 1
    block = []
    while i >= 0 and lines[i].strip().startswith("///"):
        block.append(lines[i].strip())
        i -= 1
    return block


def signature(lines: list[str], idx: int) -> str:
    """Return the signature text from line idx up to the opening brace."""
    text = ""
    for line in lines[idx : idx + 30]:
        text += line + " "
        if "{" in line or line.rstrip().endswith(";"):
            break
    return text


def contract_sections(path: Path, text: str, heads: set[str]) -> list[str]:
    """Check precision and source sections on scalar numeric functions."""
    missing = []
    if path.name in {"si.rs", "ip.rs"}:
        missing.extend(
            section for section in ("# Arguments", "# Returns", "# Sources") if section not in heads
        )
        if "read:" not in text or "commit" not in text:
            missing.append("source locator and read attribution")
        if (
            "ASHRAE" in text
            and "Further reading only" not in text
            and "as cited by" not in text
        ):
            missing.append("indirect ASHRAE attribution")
    if path.name in {"si32.rs", "ip32.rs"}:
        if "Single-precision version of" not in text:
            missing.append("f64 sibling for units, ranges and sources")
        if not ("f64" in text and "round" in text and "once" in text):
            missing.append("f32 precision policy")
    return missing


def check_file(path: Path) -> list[str]:
    """Return one fault line per public function with missing sections."""
    faults = []
    lines = path.read_text(encoding="utf-8").splitlines()
    for idx, line in enumerate(lines):
        m = PUB_FN.match(line)
        if not m or m.group(1).startswith("$"):
            continue
        # The number-forms tool writes these; it documents them from the plain function.
        # The number-forms tool writes the docs of these forms from the plain function.
        if "generated" in path.parts and m.group(1).endswith(("_f32", "_ratio")):
            continue
        block = doc_block(lines, idx)
        heads = {b[3:].strip() for b in block if b[3:].strip().startswith("# ")}
        need = ["# Usage", "# Examples", "# See also"]
        sig = signature(lines, idx).split("->", 1)
        if len(sig) == 2 and re.match(r"\s*(?:\w+::)*Result\b", sig[1]):
            need.append("# Errors")
        missing = [n for n in need if n not in heads]
        text = "\n".join(reversed(block))
        if "```" not in text:
            missing.append("executable example")
        missing.extend(contract_sections(path, text, heads))
        if missing:
            faults.append(f"{path}:{idx + 1}: {m.group(1)}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check all files under the given root (default src)."""
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("src")
    faults = []
    for path in sorted(root.rglob("*.rs")):
        faults += check_file(path)
    for f in faults:
        print(f)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
