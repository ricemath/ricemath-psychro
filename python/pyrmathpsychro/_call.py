# Copyright (c) 2026 ricemath contributors
"""Standard-library ctypes bindings for the native psychrometrics library."""

import ctypes
import importlib.util
import os
import sys
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from types import MappingProxyType
from typing import SupportsFloat

from ._errors import (
    ERROR_TYPES,
    LibraryNotFoundError,
    PsychroError,
    UnknownFunctionError,
    UnknownVariantError,
)
from ._uncertain import propagate
from .generated.table import FUNCTIONS

STATE_FIELDS = (
    "hum_ratio",
    "t_wet_bulb",
    "t_dew_point",
    "rel_hum",
    "vap_pres",
    "moist_air_enthalpy",
    "moist_air_volume",
    "degree_of_saturation",
)
# The humidity property that each state function takes and that its result repeats.
STATE_INPUTS = {
    "calc_from_rel_hum": "rel_hum",
    "calc_from_t_dew_point": "t_dew_point",
    "calc_from_t_wet_bulb": "t_wet_bulb",
}


@dataclass(frozen=True)
class FunctionInfo:
    """The signature and unit systems of one function."""

    index: int
    name: str
    inputs: tuple[str, ...]
    outputs: tuple[str, ...]
    variants: tuple[str, ...]


functions = MappingProxyType(
    {
        name: FunctionInfo(
            i, name, ins, STATE_FIELDS if name in STATE_INPUTS else outs, units
        )
        for i, (name, ins, outs, units) in enumerate(FUNCTIONS)
    },
)
names = tuple(functions)

# Load the explicit library path, the library of the wheel, the repository release library or, last,
# the file of the pyo3 module (a source package has no separate C library: the module holds it).
_FILENAME = "libricemath_psychro_capi." + (
    "dylib" if sys.platform == "darwin" else "so"
)
if sys.platform == "win32":
    _FILENAME = "ricemath_psychro_capi.dll"
WHEEL_LIBRARY = Path(__file__).resolve().parent / "_lib" / _FILENAME
REPOSITORY_LIBRARY = Path(__file__).resolve().parents[2] / "target/release" / _FILENAME


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without an import, or None when it is not found."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


_SELECTED = os.environ.get("RICEMATH_PSYCHRO_LIB")
_MODULE = _module_file()
if _SELECTED is not None:
    _PATH = Path(_SELECTED)
elif WHEEL_LIBRARY.is_file():
    _PATH = WHEEL_LIBRARY
elif REPOSITORY_LIBRARY.is_file():
    _PATH = REPOSITORY_LIBRARY
else:
    _PATH = _MODULE if _MODULE is not None else REPOSITORY_LIBRARY
if not _PATH.is_file():
    _MESSAGE = (
        f"library not found: RICEMATH_PSYCHRO_LIB={_SELECTED!r}; "
        f"wheel {WHEEL_LIBRARY}; repository build {REPOSITORY_LIBRARY}; "
        f"pyo3 module file {_MODULE}"
    )
    raise LibraryNotFoundError(_MESSAGE)
LIBRARY_PATH = _PATH.resolve()
LIB = ctypes.CDLL(str(LIBRARY_PATH))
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


def find(name: str, variant: str) -> FunctionInfo:
    """Return the signature of a function, or raise for an unknown name or unit system."""
    if name not in functions:
        raise UnknownFunctionError(100, "unknown_function", "", name, variant)
    info = functions[name]
    if variant not in info.variants:
        raise UnknownVariantError(101, "unknown_variant", "", name, variant)
    return info


def check_keys(
    mapping: Mapping[str, object], expected: tuple[str, ...], what: str
) -> None:
    """Raise TypeError unless the mapping has exactly the expected names."""
    missing, extra = set(expected) - mapping.keys(), mapping.keys() - set(expected)
    if missing or extra:
        message = f"missing {what}: {sorted(missing)}; extra {what}: {sorted(extra)}"
        raise TypeError(message)


def has(name: str, variant: str) -> bool:
    """Return whether the function supports the requested unit system."""
    return name in functions and variant in functions[name].variants


def call(
    name: str, variant: str, inputs: Mapping[str, SupportsFloat]
) -> dict[str, float]:
    """Evaluate a function with exactly its named inputs, converted to float."""
    return _call(name, variant, inputs, ctypes.c_double, "")


def call32(
    name: str, variant: str, inputs: Mapping[str, SupportsFloat]
) -> dict[str, float]:
    """Evaluate with inputs and outputs rounded to IEEE binary32."""
    return _call(name, variant, inputs, ctypes.c_float, "_f32")


def _call(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat],
    scalar: type[ctypes.c_double] | type[ctypes.c_float],
    suffix: str,
) -> dict[str, float]:
    info = find(name, variant)
    check_keys(inputs, info.inputs, "inputs")
    # The C function gives no output for the humidity property that the caller supplies.
    supplied = STATE_INPUTS.get(name)
    outputs = {key: scalar() for key in info.outputs if key != supplied}
    try:
        values = [scalar(float(inputs[key])) for key in info.inputs]
    except (TypeError, ValueError):
        return propagate(name, variant, inputs, single=bool(suffix))
    status = getattr(LIB, f"rm_psychro_{name}_{variant}{suffix}")(
        *values,
        *(ctypes.byref(out) for out in outputs.values()),
    )
    if status:
        kind = LIB.rm_psychro_error_kind_name(status).decode("utf-8")
        index = status // 256 - 1
        input_name = info.inputs[index] if 0 <= index < len(info.inputs) else ""
        raise ERROR_TYPES.get(kind, PsychroError)(
            status, kind, input_name, name, variant
        )
    if supplied is not None:
        outputs[supplied] = scalar(float(inputs[supplied]))
    return {key: outputs[key].value for key in info.outputs}


__version__ = LIB.rm_psychro_version().decode("utf-8")
