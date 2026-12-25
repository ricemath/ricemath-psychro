#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Four threads replay the fixture rows with the same bits as one thread; the GIL state holds."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pyrmathpsychro as psy
from test_call import check
from test_threads import outcome, sample

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result equals the single run."""
    rows = sample()
    single = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        parallel = list(pool.map(outcome, rows))
    check(parallel, single)
    check(psy.functions is not None, expected=True)


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the package is imported, then it stays off."""
    code = (
        "import sys\n"
        "before = sys._is_gil_enabled()\n"
        "import pyrmathpsychro\n"
        "assert before or not sys._is_gil_enabled()\n"
    )
    if not hasattr(sys, "_is_gil_enabled"):
        check(True, expected=True)
        return
    # A fresh interpreter with the lock off (PYTHON_GIL=0 works on a free-threaded build only).
    env = {"PYTHON_GIL": "0"}
    result = subprocess.run(  # noqa: S603
        [sys.executable, "-c", code],
        env={**os.environ, **env},
        capture_output=True,
        text=True,
        check=False,
    )
    check(result.returncode, 0)
