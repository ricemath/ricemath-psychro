# Copyright (c) 2026 ricemath contributors
"""Standard-library ctypes bindings for the native psychrometrics library."""

from ._call import LIB, FunctionInfo, call, functions, has, names
from ._errors import (
    InconsistentInputsError,
    NoConvergenceError,
    NonFiniteError,
    OutOfRangeError,
    PsychroError,
    UnknownFunctionError,
    UnknownVariantError,
)
from ._native import LibraryNotFoundError

__version__ = LIB.rm_psychro_version().decode("utf-8")
__all__ = (
    "FunctionInfo",
    "InconsistentInputsError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NonFiniteError",
    "OutOfRangeError",
    "PsychroError",
    "UnknownFunctionError",
    "UnknownVariantError",
    "__version__",
    "call",
    "functions",
    "has",
    "names",
)
