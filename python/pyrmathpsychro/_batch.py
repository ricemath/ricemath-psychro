# Copyright (c) 2026 ricemath contributors
"""Batch calls without the compiled module: one ctypes call for each lane."""

from __future__ import annotations

from math import nan
from typing import TYPE_CHECKING

from ._call import call, call32, check_keys, find
from ._errors import LengthMismatchError, PsychroError

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping, Sequence

    from typing_extensions import Buffer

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
    out: Mapping[str, Buffer],
    out_status: Buffer,
) -> None:
    """Evaluate a function over equal-length binary64 buffers."""
    _batch(call, "d", (name, variant), (inputs, out), out_status)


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
