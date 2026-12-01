#!/usr/bin/env python3
"""Join the test log and the accuracy JSON of one target; print the rows of docs/platforms.md.

    python3 -I tools/platform_report.py make --target T --test-log test.log --accuracy accuracy.json --out platform-T.json
    python3 -I tools/platform_report.py table DIR

`make` sums the "test result: ... N passed; M failed" lines of a `cargo test` log and copies the
largest ulp error from the JSON of `cargo run --example accuracy -- --json PATH`.
`table` reads every platform-*.json of DIR and prints the table rows of docs/platforms.md; a target
without a file stays `not measured yet`. Standard library only. Nothing here is typed by hand.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NOT_YET = "not measured yet"


def arg(name):
    return sys.argv[sys.argv.index(name) + 1]


def doc_targets():
    text = (ROOT / "docs" / "platforms.md").read_text(encoding="utf-8")
    return re.findall(r"^\|\s*`([^`]+)`\s*\|", text, re.MULTILINE)


def make():
    log = Path(arg("--test-log")).read_text(encoding="utf-8", errors="replace")
    passed = failed = 0
    results = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed", log)
    for p, f in results:
        passed += int(p)
        failed += int(f)
    acc = json.loads(Path(arg("--accuracy")).read_text(encoding="utf-8"))
    target = arg("--target")
    if acc["target"] != target:
        raise SystemExit(f"the accuracy file is for {acc['target']}, not for {target}")
    if not results:
        raise SystemExit("no 'test result' line in the test log")
    out = {
        "target": target,
        "tests_passed": passed,
        "tests_failed": failed,
        "max_ulp": acc["max_ulp"],
        "accuracy": acc,
    }
    Path(arg("--out")).write_text(json.dumps(out, indent=2) + "\n", encoding="utf-8")


def table():
    found = {}
    for f in sorted(Path(sys.argv[2]).glob("platform-*.json")):
        d = json.loads(f.read_text(encoding="utf-8"))
        found[d["target"]] = d
    print("| target | tests passed | largest ulp error |")
    print("|---|---|---|")
    for t in doc_targets():
        d = found.get(t)
        if d is None:
            print(f"| `{t}` | {NOT_YET} | {NOT_YET} |")
            continue
        n = f"{d['tests_passed']}" + (f", {d['tests_failed']} failed" if d["tests_failed"] else "")
        ulp = "no value" if d["max_ulp"] is None else f"{d['max_ulp']:.3g}"
        print(f"| `{t}` | {n} | {ulp} |")


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "make":
        make()
    elif len(sys.argv) == 3 and sys.argv[1] == "table":
        table()
    else:
        raise SystemExit(__doc__)
