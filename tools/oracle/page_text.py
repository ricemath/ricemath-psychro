"""Refresh page metadata in existing specs without changing fixtures or later spec corrections.

Run: python3 -I tools/oracle/page_text.py
Also applied by specgen.py when it writes a complete spec.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import functions as fx
import yaml

BASIS = (
    "Bounds the Rust f64 implementation must meet against route O (the 50-digit mpmath oracle) "
    "on every fixture row. Set by class; measured results are in validation-report.json."
)
MODEL_NOTE = (
    "No table reference is available for this function. Model accuracy is not established "
    "by agreement with the same equations or another implementation; see the validation report "
    "for any CoolProp comparison and its covered states."
)


def tolerance_unit(f: dict, kind: str) -> str:
    """Describe the replay metric without changing its tolerance."""
    if kind == "T":
        return "per fixture row: dimensionless relative, or absolute in the output unit"
    relative = (
        "dimensionless: abs(got - reference) / (abs(reference) + quantity floor); "
        "floors in docs/spec-format.md"
    )
    if kind == "U":
        return (
            "K for temperatures (IP differences times 5/9); otherwise "
            "abs(converted_SI - IP) / abs(converted_SI), absolute if zero"
        )
    if kind == "I":
        return (
            "recovered input: K for dew/wet-bulb temperatures if either function has a solver; "
            "otherwise " + relative + "; reciprocal pairs use abs(product - 1)"
        )
    if f.get("solver"):
        return (
            "K for dew/wet-bulb outputs (IP differences times 5/9); otherwise "
            + relative
        )
    return relative


def refresh(text: str, f: dict) -> str:
    """Update only page metadata, preserving numerical and behavioral contracts."""
    spec = yaml.safe_load(text)
    if not spec.get("formula_tex"):
        formula = f["formula"]
        text = re.sub(
            r"^(class:.*\n)",
            lambda m: m[0] + "formula_tex: " + formula + "\n",
            text,
            count=1,
            flags=re.MULTILINE,
        )
    if not spec["accuracy"]["numerical"]["basis"].startswith("Measured route O bound"):
        text = re.sub(
            r"(  numerical:\n)    basis:.*?(?=    (?:si|ip):)",
            lambda m: m[1] + "    basis: " + BASIS + "\n",
            text,
            count=1,
            flags=re.DOTALL,
        )
    if (
        spec["accuracy"]["model"]["statement"] == "not stated"
        and "note" not in spec["accuracy"]["model"]
    ):
        text = text.replace(
            "    statement: not stated\n",
            "    statement: not stated\n    note: " + MODEL_NOTE + "\n",
            1,
        )
    before, validation = text.split("\nvalidation:\n", 1)
    validation, after = validation.split("\nedge_cases:", 1)
    validation = re.sub(
        r'^  tolerance_unit: ".*?"\n', "", validation, flags=re.MULTILINE | re.DOTALL
    )
    validation = re.sub(
        r"^- kind: (\w+)\n",
        lambda m: (
            m[0]
            + "  tolerance_unit: "
            + yaml.safe_dump(
                tolerance_unit(f, m[1]), default_style='"', width=10000
            ).strip()
            + "\n"
        ),
        validation,
        flags=re.MULTILINE,
    )
    return before + "\nvalidation:\n" + validation + "\nedge_cases:" + after


def main() -> None:
    """Refresh the existing specifications from the committed text sources."""
    root = Path(__file__).resolve().parents[2]
    for f in fx.FUNCTIONS:
        path = root / "spec/psychro" / (f["name"] + ".yaml")
        path.write_text(refresh(path.read_text(encoding="utf-8"), f), encoding="utf-8")
    print("refreshed page metadata for", len(fx.FUNCTIONS), "specs")


if __name__ == "__main__":
    main()
