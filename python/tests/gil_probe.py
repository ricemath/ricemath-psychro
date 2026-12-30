#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Print the state of the GIL before and after the import of the package, as JSON."""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when this interpreter runs with a global lock."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def compare(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import did not turn the lock on (and a free-threaded build has none)."""
    if free_threaded:
        return pair == (False, False)
    return pair[0] == pair[1]


def main() -> None:
    """Read the lock state, import the package in this fresh process, read it again."""
    before = gil_enabled()
    importlib.import_module("pyrmathpsychro")

    sys.stdout.write(json.dumps({"before": before, "after": gil_enabled()}) + "\n")


if __name__ == "__main__":
    main()
