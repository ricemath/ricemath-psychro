# Copyright (c) 2026 ricemath contributors
"""Statistics of a batch call, calculated in the C library (never in a Python loop).

The statistics describe the results of the formula, not the uncertainty of the inputs.
A failed row is counted and left out of the mean, the extreme values, the limits and the
histogram. A percentile from a histogram is a range between two bin edges.
The methods are those of the shared number crate (Welford 1962; Chan, Golub and LeVeque 1983);
see the "Sources" line of the batch functions in docs/pages/functions.md.
"""

from __future__ import annotations

import ctypes
from typing import TYPE_CHECKING, Any, NamedTuple

from ._call import LIB, find

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence

MAX_LIMITS, MAX_GROUPS, MAX_BINS = 8, 64, 256
SUMMARY, LIMITS, HISTOGRAM, GROUPS = 1, 2, 4, 8
PILOT = frozenset(
    (
        "moist_air_enthalpy",
        "t_dry_bulb_from_enthalpy_and_hum_ratio",
        "moist_air_volume",
        "moist_air_density",
        "dry_air_density",
        "hum_ratio_from_vap_pres",
    ),
)
_U64, _DBL = ctypes.c_uint64, ctypes.c_double


class _Summary(ctypes.Structure):
    _fields_ = (
        ("count", _U64),
        ("failed", _U64),
        ("mean", _DBL),
        ("std_dev", _DBL),
        ("min", _DBL),
        ("min_row", _U64),
        ("max", _DBL),
        ("max_row", _U64),
        ("state_", _U64 * 10),
    )


class _Stats(ctypes.Structure):
    _fields_ = (
        ("size", ctypes.c_size_t),
        ("flags", ctypes.c_uint32),
        ("n_limits", ctypes.c_uint32),
        ("summary", _Summary),
        ("limit", _DBL * MAX_LIMITS),
        ("below", _U64 * MAX_LIMITS),
        ("at_or_above", _U64 * MAX_LIMITS),
        ("bins", ctypes.c_size_t),
        ("low", _DBL),
        ("high", _DBL),
        ("counts", ctypes.POINTER(_U64)),
        ("hist_below", _U64),
        ("hist_above", _U64),
        ("n_groups", ctypes.c_size_t),
        ("group_ids", ctypes.POINTER(ctypes.c_uint32)),
        ("n_group_ids", ctypes.c_size_t),
        ("groups", ctypes.POINTER(_Summary)),
    )


class Summary(NamedTuple):
    """Count of good rows, failed rows, mean, standard deviation, and extremes with their rows."""

    count: int  # pyright: ignore[reportIncompatibleMethodOverride]
    failed: int
    mean: float
    std_dev: float
    min: float
    min_row: int
    max: float
    max_row: int


class Limit(NamedTuple):
    """Good results below a limit and at or above it."""

    limit: float
    below: int
    at_or_above: int


class Histogram(NamedTuple):
    """Equal bins from `low` to `high`, with the good results outside them."""

    low: float
    high: float
    counts: tuple[int, ...]
    below: int
    above: int

    def outside(self) -> int:
        """Good results below `low` or at or above `high`."""
        return self.below + self.above


def _summary(s: _Summary) -> Summary:
    return Summary(
        s.count, s.failed, s.mean, s.std_dev, s.min, s.min_row, s.max, s.max_row
    )


class BulkStatistics:
    """Statistics of one bulk call; `merge` joins the statistics of two parts of one column."""

    def __init__(
        self,
        *,
        summary: bool = False,
        limits: Sequence[float] = (),
        histogram: tuple[float, float, int] | None = None,
        groups: Sequence[int] | None = None,
        group_count: int | None = None,
    ) -> None:
        """Make empty statistics for the parts that are asked for."""
        self.raw = _Stats()
        status = LIB.rm_psychro_stats_init(
            ctypes.byref(self.raw), ctypes.sizeof(_Stats)
        )
        if status:
            message = f"statistics structure refused, status {status}"
            raise RuntimeError(message)
        self._keep: list[Any] = []  # keeps the group numbers alive for the C call
        self._counts = self._groups = None
        flags = SUMMARY if summary else 0
        if limits:
            if len(limits) > MAX_LIMITS:
                message = f"at most {MAX_LIMITS} limits"
                raise ValueError(message)
            flags |= LIMITS
            self.raw.n_limits = len(limits)
            for k, limit in enumerate(limits):
                self.raw.limit[k] = limit
        if histogram is not None:
            low, high, bins = histogram
            if not 0 < bins <= MAX_BINS:
                message = f"histogram bins must be from 1 to {MAX_BINS}"
                raise ValueError(message)
            flags |= HISTOGRAM
            self._counts = (_U64 * bins)()
            self.raw.bins, self.raw.low, self.raw.high = (
                bins,
                low,
                high,
            )
            self.raw.counts = self._counts
        if groups is not None:
            ids = (ctypes.c_uint32 * len(groups))(*groups)
            n = (
                group_count
                if group_count is not None
                else (max(groups) + 1 if len(groups) else 0)
            )
            if n > MAX_GROUPS:
                message = f"at most {MAX_GROUPS} groups"
                raise ValueError(message)
            flags |= GROUPS
            self._keep.append(ids)
            self._groups = (_Summary * n)()
            fresh = _Stats()
            LIB.rm_psychro_stats_init(ctypes.byref(fresh), ctypes.sizeof(_Stats))
            for k in range(n):
                self._groups[k] = fresh.summary
            self.raw.n_groups = n
            self.raw.group_ids = ids
            self.raw.n_group_ids = len(ids)
            self.raw.groups = self._groups
        self.raw.flags = flags

    @property
    def summary(self) -> Summary | None:
        """The summary of all rows, or None when it was not asked for."""
        return _summary(self.raw.summary) if self.raw.flags & SUMMARY else None

    @property
    def limits(self) -> list[Limit]:
        """Good results below and at or above each limit."""
        r = self.raw
        return [
            Limit(r.limit[k], r.below[k], r.at_or_above[k]) for k in range(r.n_limits)
        ]

    @property
    def histogram(self) -> Histogram | None:
        """The histogram, or None when it was not asked for."""
        r = self.raw
        if self._counts is None:
            return None
        return Histogram(
            r.low, r.high, tuple(self._counts or ()), r.hist_below, r.hist_above
        )

    @property
    def groups(self) -> list[Summary] | None:
        """The summary of each group, or None when groups were not asked for."""
        return None if self._groups is None else [_summary(g) for g in self._groups]

    def merge(self, other: BulkStatistics) -> BulkStatistics:
        """Add the statistics of another part (same options); returns self."""
        status = LIB.rm_psychro_stats_merge(
            ctypes.byref(self.raw), ctypes.byref(other.raw)
        )
        if status:
            message = f"the statistics do not have the same options (status {status})"
            raise ValueError(message)
        return self


def options(kwargs: Mapping[str, Any]) -> bool:
    """Return True when a statistics parameter is present."""
    return any(
        kwargs.get(k) not in (None, False, ())
        for k in ("summary", "limits", "histogram", "groups")
    ) or (kwargs.get("values") is False)


def run(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
    out: tuple[Any, Any] | None,
    kwargs: Mapping[str, Any],
) -> BulkStatistics:
    """Run one batch call with statistics. `out` is (value buffer, status buffer) or None."""
    if name not in PILOT:
        message = f"statistics need one of {sorted(PILOT)}"
        raise ValueError(message)
    info = find(name, variant)
    first_row = int(kwargs.get("first_row", 0))
    stats = BulkStatistics(
        summary=bool(kwargs.get("summary")),
        limits=kwargs.get("limits") or (),
        histogram=kwargs.get("histogram"),
        groups=kwargs.get("groups"),
        group_count=kwargs.get("group_count"),
    )
    cols = [
        (ctypes.c_double * len(memoryview(inputs[k]))).from_buffer_copy(inputs[k])
        for k in info.inputs
    ]
    count = len(cols[0]) if cols else 0
    fn = getattr(LIB, f"rm_psychro_{name}_{variant}_batch_stats")
    ptr = ctypes.POINTER(ctypes.c_double)
    fn.argtypes = [
        ctypes.c_size_t,
        *([ptr] * len(cols)),
        ptr,
        ctypes.POINTER(ctypes.c_int32),
        _U64,
        ctypes.POINTER(_Stats),
    ]
    fn.restype = ctypes.c_int32
    values: Any = None
    status: Any = None
    if out is not None:
        values = (ctypes.c_double * count)()
        status = (ctypes.c_int32 * count)()
    code = fn(count, *cols, values, status, first_row, ctypes.byref(stats.raw))
    if code:
        message = f"batch call with statistics failed with status {code}"
        raise ValueError(message)
    if out is not None:
        memoryview(out[0]).cast("B").cast("d")[:] = (
            memoryview(values).cast("B").cast("d")
        )
        memoryview(out[1]).cast("B").cast("i")[:] = (
            memoryview(status).cast("B").cast("i")
        )
    return stats
