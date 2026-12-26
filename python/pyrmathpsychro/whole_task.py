# Copyright (c) 2026 ricemath contributors
"""Whole-task functions: one call gives the complete answer in one record."""

from __future__ import annotations

import ctypes
from dataclasses import dataclass

from ._call import LIB
from ._errors import ERROR_TYPES, PsychroError

_NAME = "air_state"
_KINDS = ("rel_hum", "t_dew_point", "t_wet_bulb")
_FIELDS = (
    "t_dry_bulb",
    "pressure",
    "rel_hum",
    "hum_ratio",
    "specific_hum",
    "t_wet_bulb",
    "t_dew_point",
    "vap_pres",
    "vapor_pressure_deficit",
    "enthalpy",
    "volume",
    "density",
    "degree_of_saturation",
)


class _CAirState(ctypes.Structure):
    """C record rm_psychro_air_state."""

    _fields_ = tuple((name, ctypes.c_double) for name in _FIELDS)


@dataclass(frozen=True)
class AirState:
    """The state of moist air from `air_state`. SI units only.

    Units: `t_dry_bulb`, `t_wet_bulb`, `t_dew_point` in degC; `pressure`, `vap_pres` and
    `vapor_pressure_deficit` in Pa; `rel_hum` and `degree_of_saturation` as fractions;
    `hum_ratio` in kg/kg dry air; `specific_hum` in kg/kg moist air; `enthalpy` in J/kg dry
    air; `volume` in m3/kg dry air; `density` in kg/m3.

    Example:
        >>> air_state(25.0, rel_hum=0.5, pressure=101325.0).t_dew_point  # doctest: +SKIP
        13.86397327...
    """

    t_dry_bulb: float
    pressure: float
    rel_hum: float
    hum_ratio: float
    specific_hum: float
    t_wet_bulb: float
    t_dew_point: float
    vap_pres: float
    vapor_pressure_deficit: float
    enthalpy: float
    volume: float
    density: float
    degree_of_saturation: float


def _declare() -> None:
    fn = LIB.rm_psychro_air_state_si
    fn.argtypes = [
        ctypes.c_double,
        ctypes.c_int32,
        ctypes.c_double,
        ctypes.c_double,
        ctypes.c_void_p,
    ]
    fn.restype = ctypes.c_int32


_declare()


def air_state(
    t_dry_bulb: float,
    *,
    pressure: float,
    rel_hum: float | None = None,
    t_dew_point: float | None = None,
    t_wet_bulb: float | None = None,
) -> AirState:
    """Return the whole state of moist air from two measured values and the pressure.

    Give exactly one of `rel_hum` (fraction, 0.5 and not 50), `t_dew_point` (degC) or
    `t_wet_bulb` (degC). `t_dry_bulb` is in degC and `pressure` in Pa. A caller with measured
    inputs uses the uncertain forms of `calc_from_rel_hum`, `calc_from_t_dew_point` and
    `calc_from_t_wet_bulb`.

    Raises:
        TypeError: none or more than one second value is given.
        PsychroError: an input is out of range or not finite; `input` names the argument.

    Example:
        >>> s = air_state(25.0, rel_hum=0.5, pressure=101325.0)  # doctest: +SKIP
        >>> round(s.t_dew_point, 2)  # doctest: +SKIP
        13.86
    """
    values = {"rel_hum": rel_hum, "t_dew_point": t_dew_point, "t_wet_bulb": t_wet_bulb}
    given = [k for k in _KINDS if values[k] is not None]
    if len(given) != 1:
        msg = "air_state needs exactly one of rel_hum, t_dew_point, t_wet_bulb"
        raise TypeError(msg)
    kind = given[0]
    second = float(values[kind])  # type: ignore[arg-type]
    out = _CAirState()
    status = LIB.rm_psychro_air_state_si(
        float(t_dry_bulb),
        _KINDS.index(kind),
        second,
        float(pressure),
        ctypes.byref(out),
    )
    if status:
        name = LIB.rm_psychro_error_kind_name(status).decode("utf-8")
        names = ("t_dry_bulb", kind, "pressure")
        index = status // 256 - 1
        field = names[index] if 0 <= index < len(names) else ""
        raise ERROR_TYPES.get(name, PsychroError)(status, name, field, _NAME, "si")
    return AirState(
        t_dry_bulb=out.t_dry_bulb,
        pressure=out.pressure,
        rel_hum=out.rel_hum,
        hum_ratio=out.hum_ratio,
        specific_hum=out.specific_hum,
        t_wet_bulb=out.t_wet_bulb,
        t_dew_point=out.t_dew_point,
        vap_pres=out.vap_pres,
        vapor_pressure_deficit=out.vapor_pressure_deficit,
        enthalpy=out.enthalpy,
        volume=out.volume,
        density=out.density,
        degree_of_saturation=out.degree_of_saturation,
    )


__all__ = ("AirState", "air_state")
