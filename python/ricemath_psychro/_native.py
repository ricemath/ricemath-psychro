# Copyright (c) 2026 ricemath contributors
"""Load and describe the native C ABI."""

import ctypes
import os
import sys
from pathlib import Path

from .generated.table import FUNCTIONS


class LibraryNotFoundError(OSError):
    """Neither the configured library nor the repository build is available."""


def load() -> ctypes.CDLL:
    """Load the explicit library path or the repository release library."""
    filename = {"darwin": "libricemath_psychro_capi.dylib", "win32": "ricemath_psychro_capi.dll"}
    default = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / filename.get(
            sys.platform,
            "libricemath_psychro_capi.so",
        )
    )
    selected = os.environ.get("RICEMATH_PSYCHRO_LIB")
    path = Path(selected) if selected is not None else default
    if not path.is_file():
        message = (
            f"Library not found: RICEMATH_PSYCHRO_LIB={selected!r}; repository build {default}"
        )
        raise LibraryNotFoundError(message)
    lib = ctypes.CDLL(str(path.resolve()))
    for name, inputs, outputs, variants in FUNCTIONS:
        for variant in variants:
            for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
                function = getattr(lib, f"rm_psychro_{name}_{variant}{suffix}")
                function.argtypes = [scalar] * len(inputs) + [ctypes.POINTER(scalar)] * len(outputs)
                function.restype = ctypes.c_int32
    for name, args, result in (
        ("error_kind", [ctypes.c_int32], ctypes.c_int32),
        ("error_kind_name", [ctypes.c_int32], ctypes.c_char_p),
        ("version", [], ctypes.c_char_p),
    ):
        function = getattr(lib, f"rm_psychro_{name}")
        function.argtypes, function.restype = args, result
    return lib
