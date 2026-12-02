# Copyright (c) 2026 ricemath contributors
"""Standard-library ctypes bindings for the native psychrometrics library."""

import ctypes
import os
import sys
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from types import MappingProxyType
from typing import SupportsFloat

from .generated.table import FUNCTIONS


class LibraryNotFoundError(OSError):
    """Neither the configured library nor the repository build is available."""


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

# Load the explicit library path or the repository release library.
_FILENAME = "libricemath_psychro_capi." + ("dylib" if sys.platform == "darwin" else "so")
if sys.platform == "win32":
    _FILENAME = "ricemath_psychro_capi.dll"
_DEFAULT = Path(__file__).resolve().parents[2] / "target/release" / _FILENAME
_SELECTED = os.environ.get("RICEMATH_PSYCHRO_LIB")
_PATH = Path(_SELECTED) if _SELECTED is not None else _DEFAULT
if not _PATH.is_file():
    _MESSAGE = f"Missing RICEMATH_PSYCHRO_LIB={_SELECTED!r}; repository build {_DEFAULT}"
    raise LibraryNotFoundError(_MESSAGE)
LIB = ctypes.CDLL(str(_PATH.resolve()))
for _name, _inputs, _outputs, _variants in FUNCTIONS:
    for _variant in _variants:
        for _suffix, _scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            _function = getattr(LIB, f"rm_psychro_{_name}_{_variant}{_suffix}")
            _pointer = ctypes.POINTER(_scalar)
            _function.argtypes = [_scalar] * len(_inputs) + [_pointer] * len(_outputs)
            _function.restype = ctypes.c_int32
for _name, _args, _result in (
    ("error_kind", [ctypes.c_int32], ctypes.c_int32),
    ("error_kind_name", [ctypes.c_int32], ctypes.c_char_p),
    ("version", [], ctypes.c_char_p),
):
    _function = getattr(LIB, f"rm_psychro_{_name}")
    _function.argtypes, _function.restype = _args, _result


def has(name: str, variant: str) -> bool:
    """Return whether the function supports the requested unit system."""
    return name in functions and variant in functions[name].variants


def call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]:
    """Evaluate a function with exactly its named inputs, converted to float."""
    return _call(name, variant, inputs, ctypes.c_double, "")


def call32(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]:
    """Evaluate with inputs and outputs rounded to IEEE binary32."""
    return _call(name, variant, inputs, ctypes.c_float, "_f32")


def _call(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat],
    scalar: type[ctypes.c_double] | type[ctypes.c_float],
    suffix: str,
) -> dict[str, float]:
    if name not in functions:
        raise UnknownFunctionError(100, "unknown_function", "", name, variant)
    info = functions[name]
    if variant not in info.variants:
        raise UnknownVariantError(101, "unknown_variant", "", name, variant)
    missing, extra = set(info.inputs) - inputs.keys(), inputs.keys() - set(info.inputs)
    if missing or extra:
        message = f"missing inputs: {sorted(missing)}; extra inputs: {sorted(extra)}"
        raise TypeError(message)
    outputs = [scalar() for _ in info.outputs]
    status = getattr(LIB, f"rm_psychro_{name}_{variant}{suffix}")(
        *(scalar(float(inputs[key])) for key in info.inputs),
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
