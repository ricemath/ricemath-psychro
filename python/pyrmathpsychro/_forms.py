# Copyright (c) 2026 ricemath contributors
"""Number forms: one name that looks at the types of its real arguments.

The functions of `forms.py` (written by tools/gen_python_forms.py) call `run` with their table row.
All `float`: the plain form. An `int` or a `Fraction` in all of them: the ratio form. A `float`
beside an `int` or a `Fraction`: the plain form, and each of them must be exact in a `float`.
`numpy.float32` in all of them: the `f32` form. numpy is never imported here.
"""

from __future__ import annotations

import ctypes
import math
import numbers
import sys
from fractions import Fraction
from typing import Any, NamedTuple

from ._call import LIB
from ._errors import ERROR_TYPES, PsychroError

EXACT_LIMIT = 2**53
INT64_LIMIT = 2**63
# The fields of the C result structs by name; forms.py fills it.
STRUCTS: dict[str, tuple[tuple[str, str], ...]] = {}
_SUFFIX = {"f64": "", "f32": "_f32", "ratio": "_ratio"}
_CACHE: dict[str, Any] = {}


class Ratio(ctypes.Structure):
    """C struct rm_ratio: an exact number `num / den`."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


class Spec(NamedTuple):
    """One function: its name, its inputs ("d" real, "i" whole) and its outputs for each form."""

    name: str
    inputs: tuple[tuple[str, str], ...]
    outs: dict[str, tuple[tuple[str, str], ...]]


def _type_name(value: object) -> str:
    return f"{type(value).__module__}.{type(value).__qualname__}"


def _is_f32(value: object) -> bool:
    return _type_name(value) == "numpy.float32"


def _check_type(value: object) -> str:
    """Return the kind of a real argument: float, f32 or exact; refuse the others."""
    if isinstance(value, bool) or _type_name(value) in ("numpy.bool", "numpy.bool_"):
        message = "a bool is not a number here"
        raise TypeError(message)
    if _is_f32(value):
        return "f32"
    if isinstance(value, float):
        return "float"
    if isinstance(value, numbers.Rational):
        return "exact"
    message = (
        f"expected float, int, Fraction or numpy.float32, got {type(value).__name__}"
    )
    raise TypeError(message)


def choose_form(reals: list[object]) -> str:
    """Return `f64`, `f32` or `ratio` for the types of the real arguments."""
    kinds = {_check_type(v) for v in reals}
    if "f32" in kinds:
        if kinds != {"f32"}:
            message = (
                "numpy.float32 beside another type: use numpy.float32 for all numbers"
            )
            raise TypeError(message)
        return "f32"
    return "ratio" if kinds == {"exact"} else "f64"


def _plain(value: object) -> float:
    """Return a float; an int or a Fraction must be exact in a float."""
    if isinstance(value, float):
        return value
    rational = Fraction(value.numerator, value.denominator)  # type: ignore[attr-defined]
    try:
        result = float(rational)
    except OverflowError:
        result = float("inf")
    if not math.isfinite(result) or Fraction(result) != rational:
        message = (
            f"{value} is not exact in a float (above 2**53 or not a binary fraction)"
        )
        raise ValueError(message)
    return result


def _ratio(value: object, *, rounded: bool) -> Ratio:
    num, den = value.numerator, value.denominator  # type: ignore[attr-defined]
    if rounded and den == 1 and abs(num) > EXACT_LIMIT:
        message = f"{value} is above 2**53: a rounded result would hide the error"
        raise ValueError(message)
    if not (-INT64_LIMIT <= num < INT64_LIMIT and den < INT64_LIMIT):
        message = f"{value} does not fit in a ratio of two 64-bit integers"
        raise ValueError(message)
    return Ratio(int(num), int(den))


def _struct(name: str) -> Any:
    if name not in _CACHE:
        scalar = {
            "double": ctypes.c_double,
            "float": ctypes.c_float,
            "int32_t": ctypes.c_int32,
        }
        fields = tuple((field, scalar[ctype]) for field, ctype in STRUCTS[name])
        _CACHE[name] = type(name, (ctypes.Structure,), {"_fields_": fields})
    return _CACHE[name]


def _out_class(ctype: str) -> Any:
    plain = {
        "double": ctypes.c_double,
        "float": ctypes.c_float,
        "int32_t": ctypes.c_int32,
        "rm_ratio": Ratio,
    }
    return plain[ctype] if ctype in plain else _struct(ctype)


def _number(value: float, ctype: str, field: str, form: str) -> object:
    if ctype == "int32_t":
        return bool(value) if field == "fog" else int(value)
    if form == "f32":
        return sys.modules["numpy"].float32(value)
    return value


def _result(obj: Any, ctype: str, field: str, form: str) -> object:
    if ctype == "rm_ratio":
        return Fraction(obj.num, obj.den)
    if ctype in STRUCTS:
        return {f: _number(getattr(obj, f), t, f, form) for f, t in STRUCTS[ctype]}
    return _number(obj.value, ctype, field, form)


def run(spec: Spec, values: tuple[object, ...]) -> object:
    """Call one function in the form that the types of the values choose."""
    if len(values) != len(spec.inputs):
        message = f"{spec.name} takes {len(spec.inputs)} arguments, got {len(values)}"
        raise TypeError(message)
    reals = [v for v, (_, kind) in zip(values, spec.inputs, strict=True) if kind == "d"]
    form = choose_form(reals)
    if form not in spec.outs:
        message = f"{spec.name} has no {form} form; see the Number types page"
        raise TypeError(message)
    if form == "f64" and any(_check_type(v) != "float" for v in reals):
        reals = [_plain(v) for v in reals]  # raises for an int that a float cannot hold
    converted = iter(reals)
    rounded = all(ctype != "rm_ratio" for _, ctype in spec.outs[form])
    arguments: list[object] = []
    for value, (_, kind) in zip(values, spec.inputs, strict=True):
        if kind == "i":
            arguments.append(ctypes.c_int32(int(value)))  # type: ignore[call-overload]
            continue
        number = next(converted)
        if form == "f32":
            arguments.append(ctypes.c_float(number))  # type: ignore[arg-type]
        elif form == "ratio":
            arguments.append(_ratio(number, rounded=rounded))
        else:
            arguments.append(ctypes.c_double(number))  # type: ignore[arg-type]
    outputs = [(name.removeprefix("out_"), ctype) for name, ctype in spec.outs[form]]
    objects = [_out_class(ctype)() for _, ctype in outputs]
    status = getattr(LIB, f"rm_psychro_{spec.name}{_SUFFIX[form]}")(
        *arguments,
        *(ctypes.byref(o) for o in objects),
    )
    if status:
        kind_name = LIB.rm_psychro_error_kind_name(status).decode("utf-8")
        index = status // 256 - 1
        field = spec.inputs[index][0] if 0 <= index < len(spec.inputs) else ""
        raise ERROR_TYPES.get(kind_name, PsychroError)(
            status,
            kind_name,
            field,
            spec.name,
            "",
        )
    results = {
        name: _result(o, ctype, name, form)
        for o, (name, ctype) in zip(objects, outputs, strict=True)
    }
    return next(iter(results.values())) if len(results) == 1 else results
