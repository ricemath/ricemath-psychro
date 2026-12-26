# Copyright (c) 2026 ricemath contributors
"""Optional measured inputs, using only the caller's arithmetic operators."""

from __future__ import annotations

import ctypes
import importlib
import sys
import warnings
from math import copysign, isfinite
from typing import TYPE_CHECKING, SupportsFloat, cast

from ._errors import ERROR_TYPES, PsychroError

NOTE_UNAVAILABLE = 2
BAD_STD_DEV = 6
ERROR_UNAVAILABLE = 8

if TYPE_CHECKING:
    from collections.abc import Mapping


class NearLimitWarning(UserWarning):
    """An input limit or a formula seam is within two standard deviations."""


class UncertainResult(dict):
    """Named measured outputs, with reasons for unavailable fields."""

    def __init__(self) -> None:
        """Start with no outputs or unavailable fields."""
        super().__init__()
        self.unavailable: dict[str, str] = {}

    def __repr__(self) -> str:
        """Include unavailable reasons when displaying the result."""
        return f"{super().__repr__()} (unavailable={self.unavailable!r})"


def _correlation(objects: list, deviations: list[float]) -> list[float]:
    """Read the caller's covariance method, preserving repeated input identities."""
    result = []
    for i, x in enumerate(objects):
        for j, y in enumerate(objects):
            r = float(i == j)
            if deviations[i] and deviations[j]:
                if x is y:
                    r = 1.0
                else:
                    covariance = getattr(x, "covariance", None)
                    if callable(covariance):
                        r = float(cast("SupportsFloat", covariance(y))) / (
                            deviations[i] * deviations[j]
                        )
                    else:
                        module = sys.modules.get(type(x).__module__)
                        covariance = getattr(module, "covariance", None)
                        if callable(covariance):
                            r = float(cast("SupportsFloat", covariance(x, y))) / (
                                deviations[i] * deviations[j]
                            )
            result.append(r)
    return result


def _inputs(inputs: Mapping, names: tuple[str, ...]) -> tuple:
    """Convert numeric inputs first, then read measured attributes."""
    objects, values, deviations, measured = [], [], [], []
    for key in names:
        x = inputs[key]
        objects.append(x)
        try:
            value = float(x)
        except (TypeError, ValueError):
            if not hasattr(x, "nominal") or not hasattr(x, "std_dev"):
                message = (
                    f"{key} must be a number or have nominal and std_dev attributes"
                )
                raise TypeError(message) from None
            values.append(float(x.nominal))
            deviations.append(float(x.std_dev))
            measured.append(x)
        else:
            values.append(value)
            deviations.append(0.0)
            measured.append(None)
    if not any(x is not None for x in measured):
        message = "each input must be a number or have nominal and std_dev attributes"
        raise TypeError(message)
    return objects, values, deviations, measured


def propagate(
    name: str, variant: str, inputs: Mapping, *, single: bool = False
) -> dict:
    """Call the propagation ABI after ordinary number conversion has failed."""
    # Imported only on the optional path to avoid a cycle with the plain dispatcher.
    binding = importlib.import_module(f"{__package__}._call")
    lib, state_inputs, find = binding.LIB, binding.STATE_INPUTS, binding.find

    info = find(name, variant)
    objects, values, deviations, measured = _inputs(inputs, info.inputs)
    supplied = state_inputs.get(name)
    keys = [key for key in info.outputs if key != supplied]
    for index, deviation in enumerate(deviations):
        if deviation < 0 or not isfinite(deviation):
            _failure(BAD_STD_DEV + 256 * (index + 1), name, variant, info.inputs, keys)
    scalar = ctypes.c_float if single else ctypes.c_double
    n, m = len(values), len(keys)
    vector, output = scalar * n, scalar * m
    out, sd, notes, gradient = (
        output(),
        output(),
        (ctypes.c_int32 * m)(),
        (scalar * (m * n))(),
    )
    corr = (scalar * (n * n))(*_correlation(objects, deviations))
    suffix = "_f32" if single else ""
    fn = getattr(lib, f"rm_psychro_{name}_{variant}{suffix}_propagate")
    pointer = ctypes.POINTER(scalar)
    fn.argtypes = [pointer] * 5 + [ctypes.POINTER(ctypes.c_int32), pointer]
    fn.restype = ctypes.c_int32
    status = fn(vector(*values), vector(*deviations), corr, out, sd, notes, gradient)
    if status:
        _failure(status, name, variant, info.inputs, keys)
    result = UncertainResult()
    for k, key in enumerate(keys):
        note = notes[k]
        if note % 256 == NOTE_UNAVAILABLE:
            result[key] = None
            result.unavailable[key] = (
                "jump at a formula seam within 2 standard deviations"
            )
            continue
        if note % 256 == 1:
            index = note // 256 - 1
            source = info.inputs[index] if 0 <= index < n else ", ".join(info.inputs)
            warnings.warn(
                f"near_limit: {source} ({key})", NearLimitWarning, stacklevel=3
            )
        result[key] = _compose(out[k], gradient[k * n : (k + 1) * n], measured)
    if supplied is not None:
        index = info.inputs.index(supplied)
        slopes = [float(i == index) for i in range(n)]
        result[supplied] = _compose(scalar(values[index]).value, slopes, measured)
    ordered = UncertainResult()
    ordered.update((key, result[key]) for key in info.outputs)
    ordered.unavailable.update(result.unavailable)
    return ordered


def _failure(status: int, name: str, variant: str, inputs: tuple, keys: list) -> None:
    """Translate native propagation errors to the binding's exception class."""
    binding = importlib.import_module(f"{__package__}._call")
    lib = binding.LIB

    kind = lib.rm_psychro_error_kind_name(status).decode("utf-8")
    index = status // 256 - 1
    input_name = inputs[index] if 0 <= index < len(inputs) else ""
    if status % 256 == BAD_STD_DEV:
        input_name += " std_dev"
    if status % 256 == ERROR_UNAVAILABLE:
        input_name = ", ".join(keys)
    raise ERROR_TYPES.get(kind, PsychroError)(status, kind, input_name, name, variant)


def _compose(value: float, slopes: list[float], measured: list) -> object:
    """Retain all caller source identities, including exact measured inputs."""
    delta = sum(
        g * (x - x.nominal)
        for g, x in zip(slopes, measured, strict=True)
        if x is not None
    )
    if value == 0 and copysign(1, value) < 0:
        return -1 * (0 + -1 * delta)
    return value + delta
