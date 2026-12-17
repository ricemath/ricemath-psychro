"""Compare a freshly measured validation report with the committed one.

    python3 -I tools/check_report.py FRESH_REPORT FRESH_CONFIG

The commit, the dirty flag and the date of a run always differ, so they are left out; every
other number must be equal. The replay config has no such fields and must be equal as a whole.
Exit 1 and say how to refresh the files if they differ.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIP = ("commit", "dirty", "date")


def load(p: str | Path) -> dict:
    """Read one JSON file."""
    return json.loads(Path(p).read_text(encoding="utf-8"))


def core(r: dict) -> dict:
    """Return the report without the fields that differ on every run."""
    return {k: v for k, v in r.items() if k not in SKIP}


def main() -> int:
    """Compare the fresh files with the committed ones; return the exit code."""
    fresh_report, fresh_config = sys.argv[1], sys.argv[2]
    bad = []
    if core(load(fresh_report)) != core(load(ROOT / "validation-report.json")):
        bad.append("validation-report.json")
    if load(fresh_config) != load(ROOT / "wasm" / "replay-config.json"):
        bad.append("wasm/replay-config.json")
    if bad:
        print("stale: " + ", ".join(bad))
        print(
            "run: cargo run --offline --release --example validation_report"
            " -- validation-report.json wasm/replay-config.json",
        )
        print("then: cargo run --offline -p docsgen -- build")
        return 1
    print(
        "validation-report.json and wasm/replay-config.json match a fresh run"
        " (commit and date left out)",
    )
    return 0


sys.exit(main())
