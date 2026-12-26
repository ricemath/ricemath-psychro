#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Exercise the benchmark's quick mode and its portable output contract."""

import subprocess
import sys
from pathlib import Path

from test_call import verify

TABLE_ROWS = 4


def test_bench() -> None:
    """Given quick mode, when run, then four positive rows and machine details arrive in 10 s."""
    root = Path(__file__).resolve().parents[3]
    done = subprocess.run(
        [sys.executable, "python/pyo3/bench/overhead.py", "--quick"],
        cwd=root,
        capture_output=True,
        text=True,
        timeout=10,
        check=True,
    )
    lines = done.stdout.splitlines()
    verify(lines[0] == "| call | ctypes ns/call | pyo3 ns/call | ratio |")
    rows = [line for line in lines[2:] if line.startswith("|")]
    verify(len(rows) == TABLE_ROWS)
    for row in rows:
        verify(all(float(value.strip()) > 0 for value in row.split("|")[2:5]))
    verify(
        any(
            line.startswith("Machine: ")
            and "Python " in line
            and "batch_kernel()=" in line
            for line in lines
        ),
    )
