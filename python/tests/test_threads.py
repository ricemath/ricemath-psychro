#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Compare independent concurrent C calls with their serial results."""

from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathpsychro as psy
from test_call import check
from test_replay import decode, encode, parse, read_lines

SAMPLE_COUNT = 50
REPEATS = 4
MAX_SECONDS = 20


def sample() -> list[list[str]]:
    """Take the first 50 rows per function, variant and precision, plus error rows."""
    rows, faults = parse(read_lines())
    check(faults, [])
    counts: Counter = Counter()
    selected = []
    for row in rows:
        key = tuple(row[:3])
        counts[key] += 1
        if counts[key] <= SAMPLE_COUNT or row[4] != "0":
            selected.append(row)
    expected = {
        (precision, name, variant)
        for precision in ("F64", "F32")
        for name, info in psy.functions.items()
        for variant in info.variants
    }
    check(set(counts), expected)
    check(any(row[4] != "0" for row in selected), expected=True)
    return selected


def outcome(row: list[str]) -> tuple:
    """Retain every returned bit or the complete error identity."""
    precision, name, variant, bits, *_ = row
    inputs = dict(
        zip(
            psy.functions[name].inputs,
            (decode(x, precision) for x in bits.split(",")),
            strict=True,
        ),
    )
    invoke = psy.call if precision == "F64" else psy.call32
    try:
        result = invoke(name, variant, inputs)
    except psy.PsychroError as error:
        return type(error), error.code, error.kind, error.input, error.status
    return tuple((key, encode(value, precision)) for key, value in result.items())


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when samples run four times, then serial bits agree under 20 s."""
    # The C header and docs/c-api.md Threads contract say there is no global state:
    # independent calls are thread safe. ctypes.CDLL releases the Python lock
    # during each C call; outputs and error metadata belong to the individual call.
    start = monotonic()
    rows = sample()
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(REPEATS):
            check(list(pool.map(outcome, rows)), serial)
    check(monotonic() - start < MAX_SECONDS, expected=True)
