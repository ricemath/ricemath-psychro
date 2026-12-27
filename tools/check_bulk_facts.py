"""Check docs/bulk-facts.json against the code (standard library only).

Run from anywhere: python3 -I tools/check_bulk_facts.py [--facts FILE] [--self-test]

The counts are calculated from the code, never typed here:
  * functions: the `stats_api!(...)` lines of src/batch.rs (Rust), the `_batch_stats` symbols of
    capi/generated/ricemath_psychro.h (C: one SI and one IP symbol for each function) and the
    keyword parameters of python/pyrmathpsychro/_stats.py (Python);
  * statistics: the public fields of `BulkStatistics` in vendor/generated/num-core/src/bulk.rs.
The measured entries are checked for their form only (function, rows, positive ns, no machine
name); the gate never compares a time.
Exit 0 when the file agrees; exit 1 with the expected and the found value of each difference.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FACTS = ROOT / "docs" / "bulk-facts.json"
KEYS = {"functions", "languages", "statistics", "measured", "languages_missing"}
# Languages that can have the bulk statistics later; the check lists those that do not have them.
LATER = ["ada", "cobol", "excel", "perl"]
MEASURED_KEYS = {"function", "rows", "loop_ns_per_row", "bulk_ns_per_row"}
FORBIDDEN_KEYS = {"machine", "host", "hostname", "cpu"}


def code_facts(root: Path = ROOT) -> dict:
    """Calculate the facts from the code in `root`."""
    batch = (root / "src/batch.rs").read_text()
    names = re.findall(r"^stats_api!\(\w+ => (\w+)_values,", batch, re.MULTILINE)
    header = (root / "capi/generated/ricemath_psychro.h").read_text()
    in_c = sorted({
        n for n in names for u in ("si", "ip")
        if f"rm_psychro_{n}_{u}_batch_stats" in header
    })
    core = (root / "vendor/generated/num-core/src/bulk.rs").read_text()
    body = re.search(r"pub struct BulkStatistics<[^>]*> \{(.*?)\n\}", core, re.DOTALL)
    fields = sorted(re.findall(r"^\s*pub (\w+):", body.group(1), re.MULTILINE)) if body else []
    py = (root / "python/pyrmathpsychro/_stats.py").read_text()
    in_py = [f for f in fields if re.search(rf"^\s*{f}\b\s*:", py, re.MULTILINE)]
    languages = []
    if names:
        languages.append("rust")
    if in_c == sorted(names):
        languages.append("c")
    if in_py == fields:
        languages.append("python")
    r_src = (root / "r/R/bulk.R").read_text() if (root / "r/R/bulk.R").exists() else ""
    if "psychro_bulk_merge" in r_src and "histogram" in r_src:
        languages.append("r")
    f_src = root / "fortran/src/ricemath_psychro_bulk.f90"
    if f_src.exists() and "psychro_stats_merge" in f_src.read_text():
        languages.append("fortran")
    m_src = root / "matlab/src/ricemath_psychro_bulk_merge.m"
    if m_src.exists() and (root / "matlab/src/mex_bulk.h").exists():
        languages.append("matlab")
    for language, path in (("csharp", "csharp/src/BulkStatistics.cs"),
                           ("go", "go/cgo/bulk.go"),
                           ("java", "java/src/main/java/com/ricemath/psychro/BulkStatistics.java")):
        source = root / path
        if source.exists() and "rm_psychro_stats_merge" in source.read_text():
            languages.append(language)
    wasm = root / "wasm/src/bulk.rs"
    js = root / "wasm/js/psychro.js"
    if wasm.exists():
        native = set(re.findall(r"batch::(\w+)_values_stats\(", wasm.read_text()))
        wrapper = js.read_text()
        listed = re.search(r"const bulkNames = \[(.*?)\];", wrapper, re.DOTALL)
        in_js = set(re.findall(r'"(\w+)"', listed.group(1))) if listed else set()
        if native == set(names) == in_js and "merge(other)" in wrapper:
            languages.append("javascript")
    return {"functions": sorted(names), "languages": sorted(languages), "statistics": fields,
            "languages_missing": [x for x in LATER if x not in languages]}


def positive(value: object) -> bool:
    """Return True for a real number above zero (a bool is not one)."""
    return isinstance(value, (int, float)) and not isinstance(value, bool) and value > 0


def check_entry(k: int, entry: dict, code: dict) -> list[str]:
    """Return one message for each difference in one measured entry."""
    problems: list[str] = []
    if set(entry) & FORBIDDEN_KEYS:
        found = sorted(set(entry) & FORBIDDEN_KEYS)
        problems.append(f"measured[{k}]: a machine name field: found {found}")
    if set(entry) != MEASURED_KEYS:
        problems.append(
            f"measured[{k}]: expected keys {sorted(MEASURED_KEYS)}, found {sorted(entry)}")
        return problems
    if entry["function"] not in code["functions"]:
        problems.append(
            f"measured[{k}]: function expected one of {code['functions']}, "
            f"found {entry['function']}")
    if not (isinstance(entry["rows"], int) and entry["rows"] > 0):
        problems.append(f"measured[{k}]: rows expected a positive integer, found {entry['rows']}")
    problems.extend(
        f"measured[{k}]: {key} expected above 0, found {entry[key]}"
        for key in ("loop_ns_per_row", "bulk_ns_per_row")
        if not positive(entry[key])
    )
    return problems


def check(facts: dict, code: dict) -> list[str]:
    """Return one message for each difference."""
    problems: list[str] = []
    unknown = set(facts) - KEYS
    if unknown:
        problems.append(f"unknown key: expected {sorted(KEYS)}, found {sorted(unknown)}")
    count = facts.get("functions")
    if count != len(code["functions"]):
        problems.append(
            f"functions with a bulk call: expected {len(code['functions'])}, found {count}")
    if sorted(facts.get("languages", [])) != code["languages"]:
        problems.append(f"languages: expected {code['languages']}, found {facts.get('languages')}")
    if sorted(facts.get("statistics", [])) != code["statistics"]:
        problems.append(
            f"statistics: expected {code['statistics']}, found {facts.get('statistics')}")
    if sorted(facts.get("languages_missing", [])) != code["languages_missing"]:
        problems.append(
            f"languages_missing: expected {code['languages_missing']}, "
            f"found {facts.get('languages_missing')}")
    for k, entry in enumerate(facts.get("measured", [])):
        problems += check_entry(k, entry, code)
    if not facts.get("measured"):
        problems.append("measured: expected at least one entry, found none")
    return problems


def self_test() -> int:
    """Run the check on the real file (must pass) and on a wrong count (must fail)."""
    code = code_facts()
    good = json.loads(FACTS.read_text())
    if check(good, code):
        print("self-test: the real file must pass", file=sys.stderr)
        return 1
    bad = good | {"functions": good["functions"] + 1}
    if not any("expected" in m and "found" in m for m in check(bad, code)):
        print("self-test: a wrong count must fail", file=sys.stderr)
        return 1
    print("check_bulk_facts self-test ok")
    return 0


def main() -> int:
    """Run the check and return the exit code."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--facts", type=Path, default=FACTS)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    problems = check(json.loads(args.facts.read_text()), code_facts())
    for message in problems:
        print(f"bulk-facts: {message}", file=sys.stderr)
    if problems:
        return 1
    print(f"bulk-facts: {args.facts.name} agrees with the code")
    return 0


if __name__ == "__main__":
    sys.exit(main())
