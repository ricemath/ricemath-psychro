#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Replay the comfort and air process reference rows through the ctypes bindings."""

import json
import math
import re
import time
from pathlib import Path

import pytest
from pyrmathpsychro import comfort
from test_call import check

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/generated/ricemath_psychro_comfort.h"
COMFORT_ROWS = ROOT / "tests/fixtures/comfort/comfort.tsv"
MIN_FUNCTIONS = 40
PLAIN_FUNCTIONS = 5
MIN_ROWS = 200
MIN_PROCESS_ROWS = 50
MAX_SECONDS = 60
BAND_OF_33 = 2
PROCESS_ROWS = ROOT / "tests/fixtures/process/si_process.jsonl"


def test_every_header_function_is_bound() -> None:
    """Each function of the C header is a function of the module."""
    names = re.findall(r"int32_t rm_psychro_(\w+)\(", HEADER.read_text())
    check(len(names) > MIN_FUNCTIONS, expected=True)
    check([n for n in names if not callable(getattr(comfort, n, None))], [])
    check(tuple(names), comfort.NAMES)


def test_comfort_rows_replay() -> None:
    """Every reference row of the five plain comfort functions matches, 1e-9 relative."""
    start, counts = time.monotonic(), {}
    for line in COMFORT_ROWS.read_text().splitlines():
        if line.startswith("#"):
            continue
        name, a, b, want = line.split("\t")[:4]
        if name not in (
            "heat_index_f",
            "heat_index_c",
            "wind_chill_f",
            "wind_chill_c",
            "humidex",
        ):
            continue
        got = getattr(comfort, name)(float(a), float(b))
        check(
            abs(got - float(want)) <= 1e-9 * max(abs(float(want)), 1e-3), expected=True
        )
        counts[name] = counts.get(name, 0) + 1
    check(len(counts), PLAIN_FUNCTIONS)
    check(min(counts.values()) >= MIN_ROWS, expected=True)
    check(time.monotonic() - start < MAX_SECONDS, expected=True)


def test_process_rows_replay() -> None:
    """Every SI process reference row matches, 1e-9 scaled."""
    rows = [json.loads(x) for x in PROCESS_ROWS.read_text().splitlines()][1:]
    check(len(rows) >= MIN_PROCESS_ROWS, expected=True)
    for row in rows:
        name = row["function"] + "_si"
        args = [row["inputs"][a] for a in comfort.ARGS[name]]
        got = getattr(comfort, name)(*args)
        want = row["expected"]
        if not isinstance(got, dict):
            got = {next(iter(want)): got}
        check(set(got), set(want))
        for key, value in want.items():
            if isinstance(value, bool):
                check(got[key], value)
            else:
                scale = max(abs(got[key]), abs(value), 1.0)
                check(abs(got[key] - value) <= 1e-9 * scale, expected=True)


def test_invalid_input_raises() -> None:
    """A NaN input raises the library error and names the input."""
    with pytest.raises(ValueError, match="t_f"):
        comfort.heat_index_f(math.nan, 0.5)


def test_integer_results() -> None:
    """The band and range functions return integers."""
    check(comfort.humidex_band(33.0), BAND_OF_33)
    check(comfort.heat_index_in_fitted_range(90.0, 0.85) in (0, 1), expected=True)
