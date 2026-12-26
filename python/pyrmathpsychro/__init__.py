# Copyright (c) 2026 ricemath contributors
"""Psychrometric functions with a Rust core: the compiled module when present, else ctypes."""

from __future__ import annotations

import importlib
from typing import TYPE_CHECKING

from . import _array, _batch, _call, _state
from ._call import FunctionInfo, __version__, functions, has, names
from ._errors import (
    InconsistentInputsError,
    LengthMismatchError,
    LibraryNotFoundError,
    NoConvergenceError,
    NonFiniteError,
    OutOfRangeError,
    PsychroError,
    UnknownFunctionError,
    UnknownVariantError,
)
from ._state import MoistAir, MoistAir32, UncertainMoistAir
from ._uncertain import NearLimitWarning, UncertainResult
from .whole_task import AirState, air_state

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping

    from typing_extensions import Buffer

    from ._stats import BulkStatistics

try:
    _native_pyo3 = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _native_pyo3 = None

# Each function comes from the compiled module when it is present, else from the ctypes layer.
call = getattr(_native_pyo3, "call", _call.call)
call32 = getattr(_native_pyo3, "call32", _call.call32)
moist_air = getattr(_native_pyo3, "moist_air", _state.moist_air)
moist_air32 = getattr(_native_pyo3, "moist_air32", _state.moist_air32)
_plain_call_batch = getattr(_native_pyo3, "call_batch", None)


def _native_call_batch(
    name: str,
    variant: str,
    inputs: Mapping[str, Buffer],
    out: Mapping[str, Buffer] | None = None,
    out_status: Buffer | None = None,
    **statistics: object,
) -> BulkStatistics | None:
    """Evaluate over binary64 buffers; statistics go to the C library (see _batch.call_batch)."""
    if statistics or _plain_call_batch is None:
        return _batch.call_batch(name, variant, inputs, out, out_status, **statistics)
    return _plain_call_batch(name, variant, inputs, out, out_status)


call_batch: Callable[..., object] = _native_call_batch


call32_batch = getattr(_native_pyo3, "call32_batch", _batch.call32_batch)
call_array = _array.call_array
call32_array = _array.call32_array
batch_kernel = getattr(_native_pyo3, "batch_kernel", _batch.batch_kernel)

__all__ = (
    "AirState",
    "FunctionInfo",
    "InconsistentInputsError",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "MoistAir",
    "MoistAir32",
    "NearLimitWarning",
    "NoConvergenceError",
    "NonFiniteError",
    "OutOfRangeError",
    "PsychroError",
    "UncertainMoistAir",
    "UncertainResult",
    "UnknownFunctionError",
    "UnknownVariantError",
    "__version__",
    "air_state",
    "batch_kernel",
    "call",
    "call32",
    "call32_array",
    "call32_batch",
    "call_array",
    "call_batch",
    "functions",
    "has",
    "moist_air",
    "moist_air32",
    "names",
)
