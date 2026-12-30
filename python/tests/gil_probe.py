#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Print the state of the GIL before and after the import of the package, as JSON."""

import json
import sys


def gil_enabled() -> bool:
    """Return True when this interpreter runs with a global lock."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def compare(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import did not turn the lock on (and a free-threaded build has none)."""
    if free_threaded:
        return before is False and after is False
    return before == after


def main() -> None:
    """Read the lock state, import the package in this fresh process, read it again."""
    before = gil_enabled()
    import pyrmathpsychro  # noqa: F401, PLC0415

    print(json.dumps({"before": before, "after": gil_enabled()}))


if __name__ == "__main__":
    main()
