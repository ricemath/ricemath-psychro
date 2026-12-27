# Copyright (c) 2026 ricemath contributors
# ruff: noqa: PLR0913, PLR0917, RUF100
"""Comfort indices and air processes for numbers with an uncertainty (ctypes over the C library).

Each function takes `(value, std_dev)` pairs and returns a `Measured` with `value`, `std_dev` and
`note`. The inputs are independent. `fit_uncertainty` is in the unit of the result.
"""

import ctypes
from typing import Any, NamedTuple, Protocol

from ._call import LIB
from ._errors import ERROR_TYPES, PsychroError

PREFIX = "rm_psychro_"


class _In(ctypes.Structure):
    _fields_ = (("value", ctypes.c_double), ("std_dev", ctypes.c_double))


class _In32(ctypes.Structure):
    _fields_ = (("value", ctypes.c_float), ("std_dev", ctypes.c_float))


class _Out(ctypes.Structure):
    _fields_ = (
        ("value", ctypes.c_double),
        ("std_dev", ctypes.c_double),
        ("note", ctypes.c_int32),
    )


class _Out32(ctypes.Structure):
    _fields_ = (
        ("value", ctypes.c_float),
        ("std_dev", ctypes.c_float),
        ("note", ctypes.c_int32),
    )


class _MixOut(ctypes.Structure):
    _fields_ = (
        ("dry_air_flow", _Out),
        ("t_dry_bulb", _Out),
        ("hum_ratio", _Out),
        ("enthalpy", _Out),
        ("rel_hum", _Out),
        ("fog", ctypes.c_int32),
    )


class _CoilOut(ctypes.Structure):
    _fields_ = (
        ("condensate_flow", _Out),
        ("total", _Out),
        ("sensible", _Out),
        ("latent", _Out),
        ("sensible_heat_ratio", _Out),
    )


class Measured(NamedTuple):
    """A value with its standard deviation and the note code of the library."""

    value: float
    std_dev: float
    note: int


ARGS = {
    "heat_index_f": ("t_f", "rel_hum"),
    "heat_index_c": ("t_c", "rel_hum"),
    "wind_chill_f": ("t_f", "v_mph"),
    "wind_chill_c": ("t_c", "v_kmh"),
    "humidex": ("t_c", "dew_point_c"),
    "humidex_from_rh": ("t_c", "rel_hum"),
}
MIX_ARGS = ("m1", "t1", "w1", "m2", "t2", "w2", "pressure")
COIL_ARGS = ("m", "t_in", "w_in", "t_out", "w_out", "t_condensate")


def _declare() -> None:
    for name in ARGS:
        for suffix, kind, out in (("", _In, _Out), ("_f32", _In32, _Out32)):
            fn = getattr(LIB, f"{PREFIX}{name}_u{suffix}")
            fn.argtypes = [kind, kind, ctypes.c_double, ctypes.POINTER(out)]
            fn.restype = ctypes.c_int32
    LIB.rm_psychro_mix_streams_si_u.argtypes = [
        *([_In] * 6),
        ctypes.c_double,
        ctypes.POINTER(_MixOut),
    ]
    LIB.rm_psychro_mix_streams_si_u.restype = ctypes.c_int32
    LIB.rm_psychro_coil_loads_si_u.argtypes = [*([_In] * 6), ctypes.POINTER(_CoilOut)]
    LIB.rm_psychro_coil_loads_si_u.restype = ctypes.c_int32


_declare()


def _raise(status: int, name: str, inputs: tuple[str, ...]) -> None:
    kind = LIB.rm_psychro_error_kind_name(status).decode("utf-8")
    index = status // 256 - 1
    field = inputs[index] if 0 <= index < len(inputs) else ""
    if kind in ERROR_TYPES:
        raise ERROR_TYPES[kind](status, kind, field, name, "")
    if status % 256 == 0:
        raise PsychroError(status, kind, field, name, "")
    message = f"{name}: bad standard deviation of {field or 'an input'} (status {status})"
    raise ValueError(message)


def _measured(out: _Out | _Out32) -> Measured:
    return Measured(float(out.value), float(out.std_dev), int(out.note))


class _Pairs(Protocol):
    """A function of two (value, std_dev) pairs and a fit uncertainty, returning a Measured."""

    def __call__(
        self,
        a: tuple[float, float],
        b: tuple[float, float],
        fit_uncertainty: float = 0.0,
    ) -> Measured: ...


def _comfort(name: str, *, single: bool) -> _Pairs:
    def call(
        a: tuple[float, float],
        b: tuple[float, float],
        fit_uncertainty: float = 0.0,
    ) -> Measured:
        """Call the function with (value, std_dev) pairs."""
        kind, out = (_In32, _Out32()) if single else (_In, _Out())
        suffix = "_f32" if single else ""
        status = getattr(LIB, f"{PREFIX}{name}_u{suffix}")(
            kind(*a),
            kind(*b),
            fit_uncertainty,
            ctypes.byref(out),
        )
        if status:
            _raise(status, name + suffix, ARGS[name])
        return _measured(out)

    return call


heat_index_f_u: _Pairs = _comfort("heat_index_f", single=False)
heat_index_c_u: _Pairs = _comfort("heat_index_c", single=False)
wind_chill_f_u: _Pairs = _comfort("wind_chill_f", single=False)
wind_chill_c_u: _Pairs = _comfort("wind_chill_c", single=False)
humidex_u: _Pairs = _comfort("humidex", single=False)
humidex_from_rh_u: _Pairs = _comfort("humidex_from_rh", single=False)
heat_index_f_u_f32: _Pairs = _comfort("heat_index_f", single=True)
heat_index_c_u_f32: _Pairs = _comfort("heat_index_c", single=True)
wind_chill_f_u_f32: _Pairs = _comfort("wind_chill_f", single=True)
wind_chill_c_u_f32: _Pairs = _comfort("wind_chill_c", single=True)
humidex_u_f32: _Pairs = _comfort("humidex", single=True)
humidex_from_rh_u_f32: _Pairs = _comfort("humidex_from_rh", single=True)


def mix_streams_u(
    m1: tuple[float, float],
    t1: tuple[float, float],
    w1: tuple[float, float],
    m2: tuple[float, float],
    t2: tuple[float, float],
    w2: tuple[float, float],
    pressure: float,
) -> dict[str, Any]:
    """Mix two streams (SI) with a standard deviation for each output."""
    out = _MixOut()
    status = LIB.rm_psychro_mix_streams_si_u(
        *(_In(*x) for x in (m1, t1, w1, m2, t2, w2)),
        pressure,
        ctypes.byref(out),
    )
    if status:
        _raise(status, "mix_streams_si", MIX_ARGS)
    result: dict[str, Any] = {
        f: _measured(getattr(out, f))
        for f in ("dry_air_flow", "t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum")
    }
    result["fog"] = bool(out.fog)
    return result


def coil_loads_u(
    m: tuple[float, float],
    t_in: tuple[float, float],
    w_in: tuple[float, float],
    t_out: tuple[float, float],
    w_out: tuple[float, float],
    t_condensate: tuple[float, float],
) -> dict[str, Measured]:
    """Return the loads of a cooling and dehumidifying coil (SI), each with a deviation."""
    out = _CoilOut()
    status = LIB.rm_psychro_coil_loads_si_u(
        *(_In(*x) for x in (m, t_in, w_in, t_out, w_out, t_condensate)),
        ctypes.byref(out),
    )
    if status:
        _raise(status, "coil_loads_si", COIL_ARGS)
    return {
        f: _measured(getattr(out, f))
        for f in (
            "condensate_flow",
            "total",
            "sensible",
            "latent",
            "sensible_heat_ratio",
        )
    }


__all__ = [
    "Measured",
    "coil_loads_u",
    "heat_index_c_u",
    "heat_index_c_u_f32",
    "heat_index_f_u",
    "heat_index_f_u_f32",
    "humidex_from_rh_u",
    "humidex_from_rh_u_f32",
    "humidex_u",
    "humidex_u_f32",
    "mix_streams_u",
    "wind_chill_c_u",
    "wind_chill_c_u_f32",
    "wind_chill_f_u",
    "wind_chill_f_u_f32",
]
