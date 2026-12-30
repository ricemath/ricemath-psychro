# Copyright (c) 2026 ricemath contributors
# ruff: noqa: INP001, RUF100
"""Bulk statistics of call_array and call_batch against a second pass over the stored results."""

import math
from array import array
from typing import Any

import pyrmathpsychro as psy
import pytest

np = pytest.importorskip("numpy")
N = 700
PERIOD = 7
PHASE = 3
LIMIT = 50000.0
PAIR = 2
NAME = ("moist_air_enthalpy", "si")


def ok(condition: object) -> None:
    """Raise when a check is false; pytest shows the failing test."""
    if not condition:
        raise AssertionError


def inputs() -> dict[str, Any]:
    """Columns made by a counter; every seventh dry-bulb value is NaN and fails."""
    idx = np.arange(N)
    return {
        "t_dry_bulb": np.where(idx % PERIOD == PHASE, np.nan, (idx % 45).astype(float)),
        "hum_ratio": 0.002 + 0.00001 * (idx % 100),
    }


def stored() -> tuple[Any, Any]:
    """Return the results and statuses stored by the plain call."""
    values, status = psy.call_array(*NAME, inputs())
    return values["moist_air_enthalpy"], status


def test_statistics_equal_second_pass() -> None:
    """Summary, limits, histogram and failed rows equal a second pass over the stored results."""
    vals, status = stored()
    good = vals[status == 0]
    hi = float(good.max()) + 1.0
    _, _, stats = psy.call_array(
        *NAME,
        inputs(),
        summary=True,
        limits=[LIMIT],
        histogram=(0.0, hi, 10),
    )
    s = stats.summary
    ok((s.count, s.failed) == (len(good), int((status != 0).sum())))
    ok(s.failed > 0)
    ok(math.isclose(s.mean, good.mean(), rel_tol=1e-9))
    ok(math.isclose(s.std_dev, good.std(ddof=1), rel_tol=1e-9))
    ok((s.min, s.max) == (good.min(), good.max()))
    ok(s.max_row == int(np.flatnonzero(status == 0)[good.argmax()]))
    ok(stats.limits[0].below == int((good < LIMIT).sum()))
    ref = np.histogram(good, bins=10, range=(0.0, hi))[0]
    ok(list(stats.histogram.counts) == ref.tolist())
    ok(stats.histogram.outside() == stats.histogram.below + stats.histogram.above)


def test_values_false_and_unchanged_return() -> None:
    """Check values=False makes no array and equals the stored call; plain call is unchanged."""
    vals, status = stored()
    values, st, stats = psy.call_array(*NAME, inputs(), summary=True, values=False)
    ok(values is None)
    ok(st is None)
    ok(stats.summary.count == int((status == 0).sum()))
    plain = psy.call_array(*NAME, inputs())
    ok(len(plain) == PAIR)
    ok(np.array_equal(plain[0]["moist_air_enthalpy"], vals, equal_nan=True))
    # call_batch with statistics only: no output buffers.
    cols = {k: array("d", v.tolist()) for k, v in inputs().items()}
    only: Any = psy.call_batch(*NAME, cols, None, None, summary=True, values=False)
    ok(only.summary.count == int((status == 0).sum()))


def test_chunks_threads_groups_and_empty() -> None:
    """Chunks with first_row, four merged parts, groups, zero rows and all rows failed."""
    vals, status = stored()
    whole = psy.call_array(*NAME, inputs(), summary=True, values=False)[2].summary
    cols = inputs()
    parts = []
    for lo in range(0, N, 175):
        part = {k: v[lo : lo + 175] for k, v in cols.items()}
        parts.append(
            psy.call_array(*NAME, part, summary=True, values=False, first_row=lo)[2]
        )
    merged = parts[0]
    for p in parts[1:]:
        merged.merge(p)
    m = merged.summary
    ok(
        (m.count, m.failed, m.min, m.min_row, m.max, m.max_row)
        == (
            whole.count,
            whole.failed,
            whole.min,
            whole.min_row,
            whole.max,
            whole.max_row,
        ),
    )
    ok(math.isclose(m.mean, whole.mean, rel_tol=1e-9))
    ok(math.isclose(m.std_dev, whole.std_dev, rel_tol=1e-9))
    ids = [i % 3 for i in range(N)]
    groups = psy.call_array(*NAME, cols, groups=ids, values=False)[2].groups
    for k in range(3):
        mine = vals[k::3][status[k::3] == 0]
        ok(groups[k].count == len(mine))
        ok(groups[k].max == mine.max())
    zero = psy.call_array(
        *NAME, {k: v[:0] for k, v in cols.items()}, summary=True, values=False
    )[2]
    ok((zero.summary.count, zero.summary.failed) == (0, 0))
    bad = {
        k: (np.full(5, np.nan) if k == "t_dry_bulb" else v[:5]) for k, v in cols.items()
    }
    allbad = psy.call_array(*NAME, bad, summary=True, values=False)[2].summary
    ok((allbad.count, allbad.failed) == (0, 5))
