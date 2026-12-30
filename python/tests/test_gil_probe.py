# Copyright (c) 2026 ricemath contributors
"""The compiled module declares gil_used = false: importing it does not turn the lock on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_lock_state() -> None:
    """A fresh process has the same state before and after the import."""
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=50
    )
    state = json.loads(done.stdout)
    assert compare((state["before"], state["after"]), free_threaded=FREE_THREADED), state
    if FREE_THREADED:
        assert state == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """The compare function rejects a lock turned on by the import and a lock in a free build."""
    assert compare((True, True), free_threaded=False)
    assert compare((False, False), free_threaded=True)
    assert not compare((False, True), free_threaded=False)
    assert not compare((False, True), free_threaded=True)
    assert not compare((True, True), free_threaded=True)
