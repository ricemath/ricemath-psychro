# Copyright (c) 2026 ricemath contributors
"""Standard-library ctypes bindings for the native psychrometrics library."""

from ._call import (
    VERSION as __version__,
)
from ._call import (
    FunctionInfo,
    InconsistentInputsError,
    LibraryNotFoundError,
    NoConvergenceError,
    NonFiniteError,
    OutOfRangeError,
    PsychroError,
    UnknownFunctionError,
    UnknownVariantError,
    call,
    functions,
    has,
    names,
)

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
