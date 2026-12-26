# Copyright (c) 2026 ricemath contributors
"""Psychrometric functions with a Rust core: the compiled module when present, else ctypes."""

import importlib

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

try:
    _native_pyo3 = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _native_pyo3 = None

# Each function comes from the compiled module when it is present, else from the ctypes layer.
call = getattr(_native_pyo3, "call", _call.call)
call32 = getattr(_native_pyo3, "call32", _call.call32)
moist_air = getattr(_native_pyo3, "moist_air", _state.moist_air)
moist_air32 = getattr(_native_pyo3, "moist_air32", _state.moist_air32)
call_batch = getattr(_native_pyo3, "call_batch", _batch.call_batch)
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
