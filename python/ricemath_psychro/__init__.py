# Copyright (c) 2026 ricemath contributors
"""Standard-library ctypes bindings for the native psychrometrics library."""

import ctypes
import os
import sys
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from types import MappingProxyType

from .generated.table import FUNCTIONS


class LibraryNotFoundError(OSError):
    """Neither the configured library nor the repository build is available."""


def load() -> ctypes.CDLL:
    """Load the explicit library path or the repository release library."""
    filename = "libricemath_psychro_capi." + ("dylib" if sys.platform == "darwin" else "so")
    if sys.platform == "win32":
        filename = "ricemath_psychro_capi.dll"
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    selected = os.environ.get("RICEMATH_PSYCHRO_LIB")
    path = Path(selected) if selected is not None else default
    if not path.is_file():
        message = f"Missing RICEMATH_PSYCHRO_LIB={selected!r}; repository build {default}"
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


class PsychroError(Exception):
    """A failed call, with the native status and the offending input."""

    def __init__(self, status: int, kind: str, input_: str, name: str, variant: str) -> None:
        """Retain the native and portable error metadata."""
        self.status, self.code, self.kind = status, status % 256, kind
        self.input = input_
        self.function, self.variant = name, variant
        message = f"{self.function} ({self.variant}): {kind}"
        super().__init__(message + (f" on input {input_}" if input_ else ""))


class OutOfRangeError(PsychroError, ValueError):
    """An input lies outside its domain."""


class InconsistentInputsError(PsychroError, ValueError):
    """Inputs describe incompatible states."""


class NoConvergenceError(PsychroError, ArithmeticError):
    """The numerical iteration did not converge."""


class NonFiniteError(PsychroError, ValueError):
    """An input is not finite."""


class UnknownFunctionError(PsychroError, KeyError):
    """The requested function does not exist."""


class UnknownVariantError(PsychroError, ValueError):
    """The requested unit system is unavailable."""


@dataclass(frozen=True)
class FunctionInfo:
    """The signature and unit systems of one function."""

    index: int
    name: str
    inputs: tuple[str, ...]
    outputs: tuple[str, ...]
    variants: tuple[str, ...]


functions = MappingProxyType({row[0]: FunctionInfo(i, *row) for i, row in enumerate(FUNCTIONS)})
names = tuple(functions)
LIB = load()


def has(name: str, variant: str) -> bool:
    """Return whether the function supports the requested unit system."""
    return name in functions and variant in functions[name].variants


def call(name: str, variant: str, inputs: Mapping[str, object]) -> dict[str, float]:
    """Evaluate a function with exactly its named inputs, converted to float."""
    if name not in functions:
        raise UnknownFunctionError(100, "unknown_function", "", name, variant)
    info = functions[name]
    if variant not in info.variants:
        raise UnknownVariantError(101, "unknown_variant", "", name, variant)
    missing, extra = set(info.inputs) - inputs.keys(), inputs.keys() - set(info.inputs)
    if missing or extra:
        message = f"missing inputs: {sorted(missing)}; extra inputs: {sorted(extra)}"
        raise TypeError(message)
    outputs = [ctypes.c_double() for _ in info.outputs]
    status = getattr(LIB, f"rm_psychro_{name}_{variant}")(
        *(float(inputs[key]) for key in info.inputs),
        *(ctypes.byref(out) for out in outputs),
    )
    if status:
        kind = LIB.rm_psychro_error_kind_name(status).decode("utf-8")
        index = status // 256 - 1
        input_name = info.inputs[index] if 0 <= index < len(info.inputs) else ""
        error = globals()[kind.title().replace("_", "") + "Error"]
        raise error(status, kind, input_name, name, variant)
    return {key: out.value for key, out in zip(info.outputs, outputs, strict=True)}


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
