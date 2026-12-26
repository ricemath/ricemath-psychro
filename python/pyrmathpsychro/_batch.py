# Copyright (c) 2026 ricemath contributors
"""Batch calls without the compiled module: one ctypes call per pilot batch."""

from __future__ import annotations

import ctypes
from math import nan
from typing import TYPE_CHECKING, Any

from . import _stats
from ._call import LIB, call, call32, check_keys, find
from ._errors import LengthMismatchError, PsychroError

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping, Sequence

    from typing_extensions import Buffer

    from ._stats import BulkStatistics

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

FORMATS = {"d": ("d", 8), "f": ("f", 4), "i": ("il", 4)}


def _view(item: Buffer, code: str, what: str, *, writable: bool) -> Sequence:
    """Return a flat view of a C-contiguous buffer with the wanted element type."""
    view = memoryview(item)
    if not view.c_contiguous:
        message = f"`{what}` is not C-contiguous"
        raise BufferError(message)
    if writable and view.readonly:
        message = f"`{what}` is read-only"
        raise BufferError(message)
    letters, size = FORMATS[code]
    if view.itemsize != size or view.format.removeprefix("@") not in tuple(letters):
        message = f"`{what}` has the wrong format"
        raise BufferError(message)
    return view.cast("B").cast(code) if view.nbytes else ()


def _pilot(
    code: str,
    target: tuple[str, str],
    ins: Mapping[str, Sequence],
    outs: Mapping[str, Sequence],
    status: Sequence,
) -> None:
    """Run the pilot columns in one C call, preserving input/output aliasing."""
    count = len(status)
    scalar = ctypes.c_double if code == "d" else ctypes.c_float
    pointer = ctypes.POINTER(scalar)
    suffix = "" if code == "d" else "_f32"
    fn = getattr(LIB, f"rm_psychro_{target[0]}_{target[1]}{suffix}_batch")
    fn.argtypes = [
        ctypes.c_size_t,
        *([pointer] * (len(ins) + 1)),
        ctypes.POINTER(ctypes.c_int32),
    ]
    fn.restype = ctypes.c_int32
    # Snapshot inputs to support read-only buffers and overlapping columns.
    vectors = [(scalar * count)(*view) for view in ins.values()]
    values = (scalar * count)()
    codes = (ctypes.c_int32 * count)()
    result = fn(count, *vectors, values, codes)
    if result:
        message = f"batch call failed with status {result}"
        raise RuntimeError(message)
    for view in outs.values():
        for lane, value in enumerate(values):
            view[lane] = value
    for lane, value in enumerate(codes):
        status[lane] = value


def _batch(
    run: Callable,
    code: str,
    target: tuple[str, str],
    maps: tuple[Mapping[str, Buffer], Mapping[str, Buffer]],
    out_status: Buffer,
) -> None:
    info = find(*target)
    inputs, out = maps
    check_keys(inputs, info.inputs, "inputs")
    check_keys(out, info.outputs, "outputs")
    ins = {key: _view(inputs[key], code, key, writable=False) for key in info.inputs}
    outs = {key: _view(out[key], code, key, writable=True) for key in info.outputs}
    status = _view(out_status, "i", "out_status", writable=True)
    count = len(ins[info.inputs[0]])
    for what, view in (*ins.items(), *outs.items(), ("out_status", status)):
        if len(view) != count:
            raise LengthMismatchError(*target, what, count, len(view))
    if target[0] in PILOT:
        _pilot(code, target, ins, outs, status)
        return
    # Read every lane before the first write: an output buffer can also be an input buffer.
    results = []
    for lane in range(count):
        try:
            values = run(*target, {key: view[lane] for key, view in ins.items()})
        except PsychroError as error:
            results.append((error.status, dict.fromkeys(info.outputs, nan)))
        else:
            results.append((0, values))
    for lane, (number, values) in enumerate(results):
        status[lane] = number
        for key, view in outs.items():
            view[lane] = values[key]


def call_batch(
    name: str,
    variant: str,
    inputs: Mapping[str, Buffer],
    out: Mapping[str, Buffer] | None = None,
    out_status: Buffer | None = None,
    **statistics: Any,  # noqa: ANN401
) -> BulkStatistics | None:
    """Evaluate a function over equal-length binary64 buffers.

    Statistics (calculated in the library): `summary=True`, `limits=[...]`,
    `histogram=(low, high, bins)`, `groups=<group number of each row>`, `first_row=<number>`
    and `values=False` (statistics only: `out` and `out_status` are not used and may be None).
    With one of them the call returns a `BulkStatistics`; with none it returns None as before.
    The statistics describe the results of the formula, not the uncertainty of the inputs; a
    failed row is counted and left out; a percentile from a histogram is a range between two
    bin edges.
    """
    if not _stats.options(statistics):
        if out is None or out_status is None:
            message = "`out` and `out_status` are needed without statistics"
            raise TypeError(message)
        _batch(call, "d", (name, variant), (inputs, out), out_status)
        return None
    info = find(name, variant)
    store = None
    if statistics.get("values", True) and out is not None:
        check_keys(out, info.outputs, "outputs")
        store = (out[info.outputs[0]], out_status)
    return _stats.run(name, variant, {k: inputs[k] for k in info.inputs}, store, statistics)


def call32_batch(
    name: str,
    variant: str,
    inputs: Mapping[str, Buffer],
    out: Mapping[str, Buffer],
    out_status: Buffer,
) -> None:
    """Evaluate a function over equal-length binary32 buffers."""
    _batch(call32, "f", (name, variant), (inputs, out), out_status)


def batch_kernel() -> str:
    """Return the name of the kernel that evaluates the lanes."""
    return "ctypes"
