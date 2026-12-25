# Copyright (c) 2026 ricemath contributors
# ruff: noqa: INP001, RUF100
"""Replay the uncertain comfort reference rows and the process forms through ctypes."""

import math
from pathlib import Path
from typing import cast

import pytest
from pyrmathpsychro import comfort, comfort_u
from test_call import check

ROOT = Path(__file__).resolve().parents[2]
ROWS = ROOT / "tests/fixtures/comfort/comfort.tsv"
REFERENCE = ("heat_index_f", "wind_chill_f", "wind_chill_c", "humidex")
ROWS_EACH = 50
REL = 1e-8
FIT = 0.7


def ok(condition: object) -> None:
    """Fail the test when the condition is false."""
    if not condition:
        pytest.fail("condition is false")


def test_reference_rows_replay() -> None:
    """Given a reference row, when the _u function runs, then the deviation agrees to 1e-8."""
    counts: dict[str, int] = dict.fromkeys(REFERENCE, 0)
    for line in ROWS.read_text().splitlines():
        parts = line.split("\t")
        if line.startswith("#") or not parts[0].endswith("_u"):
            continue
        name = parts[0][:-2]
        a, b, sa, sb, fit, want = (float(x) for x in parts[1:7])
        got = getattr(comfort_u, f"{name}_u")((a, sa), (b, sb), fit)
        ok(abs(got.std_dev - want) <= REL * max(abs(want), 1e-3))
        counts[name] += 1
    ok(all(n == ROWS_EACH for n in counts.values()))


def test_values_equal_the_plain_functions() -> None:
    """Given the other functions, when they run, then the value is the plain value."""
    r = comfort_u.heat_index_c_u((35.0, 0.5), (0.6, 0.03), FIT)
    check(r.value, comfort.heat_index_c(35.0, 0.6))
    ok(r.std_dev >= FIT)
    r = comfort_u.humidex_from_rh_u((30.0, 0.5), (0.6, 0.03))
    check(r.value, comfort.humidex_from_rh(30.0, 0.6))
    ok(r.std_dev > 0.0)
    f = comfort_u.humidex_u_f32((30.0, 0.5), (15.0, 1.0))
    plain = cast("float", comfort.humidex(30.0, 15.0))
    ok(math.isclose(f.value, plain, rel_tol=1e-4))


def test_process_forms() -> None:
    """Given measured streams, when mixed and cooled, then deviations are positive."""
    mix = comfort_u.mix_streams_u(
        (1.0, 0.01),
        (5.0, 0.2),
        (0.004, 0.0002),
        (2.0, 0.01),
        (25.0, 0.2),
        (0.010, 0.0002),
        101325.0,
    )
    ok(mix["t_dry_bulb"].std_dev > 0.0)
    ok(math.isclose(mix["dry_air_flow"].std_dev, math.hypot(0.01, 0.01), rel_tol=1e-6))
    coil = comfort_u.coil_loads_u(
        (1.0, 0.01),
        (30.0, 0.2),
        (0.014, 0.0002),
        (12.0, 0.2),
        (0.0085, 0.0002),
        (12.0, 0.5),
    )
    ok(coil["total"].std_dev > 0.0)


def test_invalid_input_raises() -> None:
    """Given invalid input, when called, then the usual Python error is raised."""
    with pytest.raises(ValueError, match="t_c"):
        comfort_u.heat_index_c_u((35.0, -1.0), (0.6, 0.03))
    with pytest.raises(ValueError, match="m"):
        comfort_u.coil_loads_u(
            (0.0, 0.0),
            (30.0, 0.2),
            (0.014, 0.0002),
            (12.0, 0.2),
            (0.0085, 0.0002),
            (12.0, 0.5),
        )
