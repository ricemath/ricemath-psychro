#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""The compiled module declares gil_used = false: importing it does not turn the lock on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare
from test_call import check

HERE = Path(__file__).resolve().parent
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def search_path() -> str:
    """Return PYTHONPATH with each entry absolute, as the child runs in another folder."""
    given = os.environ.get("PYTHONPATH", "").split(os.pathsep)
    entries = [str(Path(x).resolve()) for x in given if x]
    return os.pathsep.join(entries or [str(HERE.parent)])


def test_import_keeps_the_lock_state() -> None:
    """A fresh process has the same state before and after the import."""
    done = subprocess.run(
        [sys.executable, "gil_probe.py"],
        cwd=HERE,
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
        env=os.environ | {"PYTHONPATH": search_path()},
    )
    state = json.loads(done.stdout)
    pair = (state["before"], state["after"])
    check([compare(pair, free_threaded=FREE_THREADED)], [True])
    if FREE_THREADED:
        check(state, {"before": False, "after": False})


def test_compare_finds_a_wrong_pair() -> None:
    """The compare function rejects a lock turned on by the import and a lock in a free build."""
    got = [
        compare((True, True), free_threaded=False),
        compare((False, False), free_threaded=True),
        compare((False, True), free_threaded=False),
        compare((False, True), free_threaded=True),
        compare((True, True), free_threaded=True),
    ]
    check(got, [True, True, False, False, False])
