# Copyright (c) 2026 ricemath contributors
"""Immutable function metadata and binary64 dispatch."""

import ctypes
from collections.abc import Mapping
from dataclasses import dataclass
from types import MappingProxyType

from ._errors import (
    InconsistentInputsError,
    NoConvergenceError,
    NonFiniteError,
    OutOfRangeError,
    UnknownFunctionError,
    UnknownVariantError,
)
from ._native import load
from .generated.table import FUNCTIONS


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
        raise UnknownFunctionError(100, 100, "unknown_function", "", (name, variant))
    info = functions[name]
    if variant not in info.variants:
        raise UnknownVariantError(101, 101, "unknown_variant", "", (name, variant))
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
        code = LIB.rm_psychro_error_kind(status)
        kind = LIB.rm_psychro_error_kind_name(status).decode("utf-8")
        index = status // 256 - 1
        input_name = info.inputs[index] if 0 <= index < len(info.inputs) else ""
        error = (OutOfRangeError, InconsistentInputsError, NoConvergenceError, NonFiniteError)[
            code - 1
        ]
        raise error(status, code, kind, input_name, (name, variant))
    return {key: out.value for key, out in zip(info.outputs, outputs, strict=True)}
