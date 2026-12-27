# Copyright (c) 2026 ricemath contributors
# ruff: noqa: ANN202, E501, RUF100
"""Comfort indices and air processes over ctypes (generated; do not edit by hand)."""

import ctypes
from typing import Any, Protocol

from ._call import LIB
from ._errors import ERROR_TYPES, PsychroError

PREFIX = "rm_psychro_"


class MixResult(ctypes.Structure):
    """C result struct rm_psychro_mix_result."""

    _fields_ = (
        ("dry_air_flow", ctypes.c_double),
        ("t_dry_bulb", ctypes.c_double),
        ("hum_ratio", ctypes.c_double),
        ("enthalpy", ctypes.c_double),
        ("rel_hum", ctypes.c_double),
        ("fog", ctypes.c_int32),
    )

    def as_dict(self) -> dict[str, float | int | bool]:
        """Return the fields by name."""
        return {
            "dry_air_flow": self.dry_air_flow,
            "t_dry_bulb": self.t_dry_bulb,
            "hum_ratio": self.hum_ratio,
            "enthalpy": self.enthalpy,
            "rel_hum": self.rel_hum,
            "fog": bool(self.fog),
        }


class ProcessState(ctypes.Structure):
    """C result struct rm_psychro_process_state."""

    _fields_ = (
        ("t_dry_bulb", ctypes.c_double),
        ("hum_ratio", ctypes.c_double),
        ("enthalpy", ctypes.c_double),
        ("rel_hum", ctypes.c_double),
    )

    def as_dict(self) -> dict[str, float | int | bool]:
        """Return the fields by name."""
        return {
            "t_dry_bulb": self.t_dry_bulb,
            "hum_ratio": self.hum_ratio,
            "enthalpy": self.enthalpy,
            "rel_hum": self.rel_hum,
        }


class CoilLoads(ctypes.Structure):
    """C result struct rm_psychro_coil_loads."""

    _fields_ = (
        ("condensate_flow", ctypes.c_double),
        ("total", ctypes.c_double),
        ("sensible", ctypes.c_double),
        ("latent", ctypes.c_double),
        ("sensible_heat_ratio", ctypes.c_double),
    )

    def as_dict(self) -> dict[str, float | int | bool]:
        """Return the fields by name."""
        return {
            "condensate_flow": self.condensate_flow,
            "total": self.total,
            "sensible": self.sensible,
            "latent": self.latent,
            "sensible_heat_ratio": self.sensible_heat_ratio,
        }


NAMES = (
    "heat_index_f",
    "heat_index_c",
    "heat_index_f_or_air",
    "heat_index_c_or_air",
    "wind_chill_f",
    "wind_chill_c",
    "wind_chill_f_or_air",
    "wind_chill_c_or_air",
    "humidex",
    "humidex_from_rh",
    "heat_index_in_fitted_range",
    "humidex_band",
    "heat_index_f_f32",
    "heat_index_c_f32",
    "heat_index_f_or_air_f32",
    "heat_index_c_or_air_f32",
    "wind_chill_f_f32",
    "wind_chill_c_f32",
    "wind_chill_f_or_air_f32",
    "wind_chill_c_or_air_f32",
    "humidex_f32",
    "humidex_from_rh_f32",
    "heat_index_in_fitted_range_f32",
    "humidex_band_f32",
    "mix_streams_si",
    "mix_fraction_for_temperature_si",
    "mix_fraction_for_humidity_si",
    "sensible_heat_si",
    "coil_loads_si",
    "humidify_steam_si",
    "humidify_adiabatic_si",
    "coil_bypass_si",
    "bypass_factor_of_si",
    "dry_air_mass_flow_si",
    "mix_streams_ip",
    "mix_fraction_for_temperature_ip",
    "mix_fraction_for_humidity_ip",
    "sensible_heat_ip",
    "coil_loads_ip",
    "humidify_steam_ip",
    "humidify_adiabatic_ip",
    "coil_bypass_ip",
    "bypass_factor_of_ip",
    "dry_air_mass_flow_ip",
)
ARGS: dict[str, tuple[str, ...]] = {
    "heat_index_f": ("t_f", "rel_hum"),
    "heat_index_c": ("t_c", "rel_hum"),
    "heat_index_f_or_air": ("t_f", "rel_hum"),
    "heat_index_c_or_air": ("t_c", "rel_hum"),
    "wind_chill_f": ("t_f", "v_mph"),
    "wind_chill_c": ("t_c", "v_kmh"),
    "wind_chill_f_or_air": ("t_f", "v_mph"),
    "wind_chill_c_or_air": ("t_c", "v_kmh"),
    "humidex": ("t_c", "dew_point_c"),
    "humidex_from_rh": ("t_c", "rel_hum"),
    "heat_index_in_fitted_range": ("t_f", "rel_hum"),
    "humidex_band": ("h",),
    "heat_index_f_f32": ("t_f", "rel_hum"),
    "heat_index_c_f32": ("t_c", "rel_hum"),
    "heat_index_f_or_air_f32": ("t_f", "rel_hum"),
    "heat_index_c_or_air_f32": ("t_c", "rel_hum"),
    "wind_chill_f_f32": ("t_f", "v_mph"),
    "wind_chill_c_f32": ("t_c", "v_kmh"),
    "wind_chill_f_or_air_f32": ("t_f", "v_mph"),
    "wind_chill_c_or_air_f32": ("t_c", "v_kmh"),
    "humidex_f32": ("t_c", "dew_point_c"),
    "humidex_from_rh_f32": ("t_c", "rel_hum"),
    "heat_index_in_fitted_range_f32": ("t_f", "rel_hum"),
    "humidex_band_f32": ("h",),
    "mix_streams_si": ("m1", "t1", "w1", "m2", "t2", "w2", "pressure"),
    "mix_fraction_for_temperature_si": ("t1", "w1", "t2", "w2", "t_target", "pressure"),
    "mix_fraction_for_humidity_si": ("w1", "w2", "w_target"),
    "sensible_heat_si": ("m", "t_in", "t_out", "w", "pressure"),
    "coil_loads_si": ("m", "t_in", "w_in", "t_out", "w_out", "t_condensate"),
    "humidify_steam_si": ("m", "t_in", "w_in", "steam_flow", "steam_enthalpy", "pressure"),
    "humidify_adiabatic_si": ("t_in", "w_in", "effectiveness", "pressure"),
    "coil_bypass_si": ("t_in", "w_in", "t_apparatus_dew_point", "bypass_factor", "pressure"),
    "bypass_factor_of_si": ("h_in", "h_out", "h_adp"),
    "dry_air_mass_flow_si": ("volume_flow", "t", "w", "pressure"),
    "mix_streams_ip": ("m1", "t1", "w1", "m2", "t2", "w2", "pressure"),
    "mix_fraction_for_temperature_ip": ("t1", "w1", "t2", "w2", "t_target", "pressure"),
    "mix_fraction_for_humidity_ip": ("w1", "w2", "w_target"),
    "sensible_heat_ip": ("m", "t_in", "t_out", "w", "pressure"),
    "coil_loads_ip": ("m", "t_in", "w_in", "t_out", "w_out", "t_condensate"),
    "humidify_steam_ip": ("m", "t_in", "w_in", "steam_flow", "steam_enthalpy", "pressure"),
    "humidify_adiabatic_ip": ("t_in", "w_in", "effectiveness", "pressure"),
    "coil_bypass_ip": ("t_in", "w_in", "t_apparatus_dew_point", "bypass_factor", "pressure"),
    "bypass_factor_of_ip": ("h_in", "h_out", "h_adp"),
    "dry_air_mass_flow_ip": ("volume_flow", "t", "w", "pressure"),
}


def _declare() -> None:
    for name, args in ARGS.items():
        fn = getattr(LIB, PREFIX + name)
        scalar = ctypes.c_float if name.endswith("_f32") else ctypes.c_double
        fn.argtypes = [scalar] * len(args) + [ctypes.c_void_p]
        fn.restype = ctypes.c_int32


def _call(
    name: str,
    *values: float,
    out: ctypes.Structure | ctypes.c_double | ctypes.c_float | ctypes.c_int32,
) -> None:
    status = getattr(LIB, PREFIX + name)(*values, ctypes.byref(out))
    if status:
        kind = LIB.rm_psychro_error_kind_name(status).decode("utf-8")
        index = status // 256 - 1
        names = ARGS[name]
        field = names[index] if 0 <= index < len(names) else ""
        raise ERROR_TYPES.get(kind, PsychroError)(status, kind, field, name, "")


class _Scalar(Protocol):
    """Call one export: the value, or the fields of its result structure."""

    def __call__(self, *values: float) -> float | int | dict[str, float | int | bool]: ...


def _wrap(name: str, doc: str, kind: str) -> _Scalar:
    """Return the public wrapper of one export; kind names the result type."""

    def call(*values: float) -> float | int | dict[str, float | int | bool]:
        out = KINDS[kind]()
        _call(name, *values, out=out)
        return out.as_dict() if hasattr(out, "as_dict") else out.value

    for attr, val in (("__name__", name), ("__doc__", doc)):
        setattr(call, attr, val)
    return call


# Any: each KINDS value is a different ctypes type, called with no argument.
KINDS: dict[str, Any] = {
    "CoilLoads": CoilLoads,
    "MixResult": MixResult,
    "ProcessState": ProcessState,
    "double": ctypes.c_double,
    "float": ctypes.c_float,
    "int32_t": ctypes.c_int32,
}

heat_index_f: _Scalar = _wrap(
    "heat_index_f",
    "Call rm_psychro_heat_index_f: T_f in degF, rel_hum a fraction; result degF.",
    "double",
)
heat_index_c: _Scalar = _wrap(
    "heat_index_c",
    "Call rm_psychro_heat_index_c: T_c in degC, rel_hum a fraction; result degC.",
    "double",
)
heat_index_f_or_air: _Scalar = _wrap(
    "heat_index_f_or_air",
    "Call rm_psychro_heat_index_f_or_air: As heat_index_f; the air temperature outside the fit.",
    "double",
)
heat_index_c_or_air: _Scalar = _wrap(
    "heat_index_c_or_air",
    "Call rm_psychro_heat_index_c_or_air: As heat_index_c; the air temperature outside the fit.",
    "double",
)
wind_chill_f: _Scalar = _wrap(
    "wind_chill_f",
    "Call rm_psychro_wind_chill_f: T_f in degF, v_mph in mph; result degF.",
    "double",
)
wind_chill_c: _Scalar = _wrap(
    "wind_chill_c",
    "Call rm_psychro_wind_chill_c: T_c in degC, v_kmh in km/h; result degC.",
    "double",
)
wind_chill_f_or_air: _Scalar = _wrap(
    "wind_chill_f_or_air",
    "Call rm_psychro_wind_chill_f_or_air: As wind_chill_f; the air temperature outside the range.",
    "double",
)
wind_chill_c_or_air: _Scalar = _wrap(
    "wind_chill_c_or_air",
    "Call rm_psychro_wind_chill_c_or_air: As wind_chill_c; the air temperature outside the range.",
    "double",
)
humidex: _Scalar = _wrap(
    "humidex",
    "Call rm_psychro_humidex: T_c and dew_point_c in degC; result humidex number.",
    "double",
)
humidex_from_rh: _Scalar = _wrap(
    "humidex_from_rh",
    "Call rm_psychro_humidex_from_rh: T_c in degC, rel_hum a fraction; result humidex number.",
    "double",
)
heat_index_in_fitted_range: _Scalar = _wrap(
    "heat_index_in_fitted_range",
    "Call rm_psychro_heat_index_in_fitted_range: 1 inside the fitted range (t_f degF), else 0; NaN gives 0.",
    "int32_t",
)
humidex_band: _Scalar = _wrap(
    "humidex_band",
    "Call rm_psychro_humidex_band: Humidex band code 0 to 4.",
    "int32_t",
)
heat_index_f_f32: _Scalar = _wrap(
    "heat_index_f_f32",
    "Call rm_psychro_heat_index_f_f32: T_f in degF, rel_hum a fraction; result degF.",
    "float",
)
heat_index_c_f32: _Scalar = _wrap(
    "heat_index_c_f32",
    "Call rm_psychro_heat_index_c_f32: T_c in degC, rel_hum a fraction; result degC.",
    "float",
)
heat_index_f_or_air_f32: _Scalar = _wrap(
    "heat_index_f_or_air_f32",
    "Call rm_psychro_heat_index_f_or_air_f32: As heat_index_f; the air temperature outside the fit.",
    "float",
)
heat_index_c_or_air_f32: _Scalar = _wrap(
    "heat_index_c_or_air_f32",
    "Call rm_psychro_heat_index_c_or_air_f32: As heat_index_c; the air temperature outside the fit.",
    "float",
)
wind_chill_f_f32: _Scalar = _wrap(
    "wind_chill_f_f32",
    "Call rm_psychro_wind_chill_f_f32: T_f in degF, v_mph in mph; result degF.",
    "float",
)
wind_chill_c_f32: _Scalar = _wrap(
    "wind_chill_c_f32",
    "Call rm_psychro_wind_chill_c_f32: T_c in degC, v_kmh in km/h; result degC.",
    "float",
)
wind_chill_f_or_air_f32: _Scalar = _wrap(
    "wind_chill_f_or_air_f32",
    "Call rm_psychro_wind_chill_f_or_air_f32: As wind_chill_f; the air temperature outside the range.",
    "float",
)
wind_chill_c_or_air_f32: _Scalar = _wrap(
    "wind_chill_c_or_air_f32",
    "Call rm_psychro_wind_chill_c_or_air_f32: As wind_chill_c; the air temperature outside the range.",
    "float",
)
humidex_f32: _Scalar = _wrap(
    "humidex_f32",
    "Call rm_psychro_humidex_f32: T_c and dew_point_c in degC; result humidex number.",
    "float",
)
humidex_from_rh_f32: _Scalar = _wrap(
    "humidex_from_rh_f32",
    "Call rm_psychro_humidex_from_rh_f32: T_c in degC, rel_hum a fraction; result humidex number.",
    "float",
)
heat_index_in_fitted_range_f32: _Scalar = _wrap(
    "heat_index_in_fitted_range_f32",
    "Call rm_psychro_heat_index_in_fitted_range_f32: 1 inside the fitted range (t_f degF), else 0; NaN gives 0.",
    "int32_t",
)
humidex_band_f32: _Scalar = _wrap(
    "humidex_band_f32",
    "Call rm_psychro_humidex_band_f32: Humidex band code 0 to 4.",
    "int32_t",
)
mix_streams_si: _Scalar = _wrap(
    "mix_streams_si",
    "Call rm_psychro_mix_streams_si: Mix two streams; flows per dry air.",
    "MixResult",
)
mix_fraction_for_temperature_si: _Scalar = _wrap(
    "mix_fraction_for_temperature_si",
    "Call rm_psychro_mix_fraction_for_temperature_si: Fraction of stream 1 for a target temperature.",
    "double",
)
mix_fraction_for_humidity_si: _Scalar = _wrap(
    "mix_fraction_for_humidity_si",
    "Call rm_psychro_mix_fraction_for_humidity_si: Fraction of stream 1 for a target humidity ratio.",
    "double",
)
sensible_heat_si: _Scalar = _wrap(
    "sensible_heat_si",
    "Call rm_psychro_sensible_heat_si: Sensible heat of a stream with no condensate.",
    "double",
)
coil_loads_si: _Scalar = _wrap(
    "coil_loads_si",
    "Call rm_psychro_coil_loads_si: Loads of a cooling and dehumidifying coil.",
    "CoilLoads",
)
humidify_steam_si: _Scalar = _wrap(
    "humidify_steam_si",
    "Call rm_psychro_humidify_steam_si: Add steam to a stream.",
    "ProcessState",
)
humidify_adiabatic_si: _Scalar = _wrap(
    "humidify_adiabatic_si",
    "Call rm_psychro_humidify_adiabatic_si: Spray or pad humidifier.",
    "ProcessState",
)
coil_bypass_si: _Scalar = _wrap(
    "coil_bypass_si",
    "Call rm_psychro_coil_bypass_si: Coil with a bypass factor.",
    "ProcessState",
)
bypass_factor_of_si: _Scalar = _wrap(
    "bypass_factor_of_si",
    "Call rm_psychro_bypass_factor_of_si: Bypass factor from enthalpies.",
    "double",
)
dry_air_mass_flow_si: _Scalar = _wrap(
    "dry_air_mass_flow_si",
    "Call rm_psychro_dry_air_mass_flow_si: Dry-air mass flow from a volume flow.",
    "double",
)
mix_streams_ip: _Scalar = _wrap(
    "mix_streams_ip",
    "Call rm_psychro_mix_streams_ip: Mix two streams; flows per dry air.",
    "MixResult",
)
mix_fraction_for_temperature_ip: _Scalar = _wrap(
    "mix_fraction_for_temperature_ip",
    "Call rm_psychro_mix_fraction_for_temperature_ip: Fraction of stream 1 for a target temperature.",
    "double",
)
mix_fraction_for_humidity_ip: _Scalar = _wrap(
    "mix_fraction_for_humidity_ip",
    "Call rm_psychro_mix_fraction_for_humidity_ip: Fraction of stream 1 for a target humidity ratio.",
    "double",
)
sensible_heat_ip: _Scalar = _wrap(
    "sensible_heat_ip",
    "Call rm_psychro_sensible_heat_ip: Sensible heat of a stream with no condensate.",
    "double",
)
coil_loads_ip: _Scalar = _wrap(
    "coil_loads_ip",
    "Call rm_psychro_coil_loads_ip: Loads of a cooling and dehumidifying coil.",
    "CoilLoads",
)
humidify_steam_ip: _Scalar = _wrap(
    "humidify_steam_ip",
    "Call rm_psychro_humidify_steam_ip: Add steam to a stream.",
    "ProcessState",
)
humidify_adiabatic_ip: _Scalar = _wrap(
    "humidify_adiabatic_ip",
    "Call rm_psychro_humidify_adiabatic_ip: Spray or pad humidifier.",
    "ProcessState",
)
coil_bypass_ip: _Scalar = _wrap(
    "coil_bypass_ip",
    "Call rm_psychro_coil_bypass_ip: Coil with a bypass factor.",
    "ProcessState",
)
bypass_factor_of_ip: _Scalar = _wrap(
    "bypass_factor_of_ip",
    "Call rm_psychro_bypass_factor_of_ip: Bypass factor from enthalpies.",
    "double",
)
dry_air_mass_flow_ip: _Scalar = _wrap(
    "dry_air_mass_flow_ip",
    "Call rm_psychro_dry_air_mass_flow_ip: Dry-air mass flow from a volume flow.",
    "double",
)

__all__ = [
    "ARGS",
    "NAMES",
    "MixResult",
    "ProcessState",
    "bypass_factor_of_ip",
    "bypass_factor_of_si",
    "coil_bypass_ip",
    "coil_bypass_si",
    "coil_loads_ip",
    "coil_loads_si",
    "dry_air_mass_flow_ip",
    "dry_air_mass_flow_si",
    "heat_index_c",
    "heat_index_c_f32",
    "heat_index_c_or_air",
    "heat_index_c_or_air_f32",
    "heat_index_f",
    "heat_index_f_f32",
    "heat_index_f_or_air",
    "heat_index_f_or_air_f32",
    "heat_index_in_fitted_range",
    "heat_index_in_fitted_range_f32",
    "humidex",
    "humidex_band",
    "humidex_band_f32",
    "humidex_f32",
    "humidex_from_rh",
    "humidex_from_rh_f32",
    "humidify_adiabatic_ip",
    "humidify_adiabatic_si",
    "humidify_steam_ip",
    "humidify_steam_si",
    "mix_fraction_for_humidity_ip",
    "mix_fraction_for_humidity_si",
    "mix_fraction_for_temperature_ip",
    "mix_fraction_for_temperature_si",
    "mix_streams_ip",
    "mix_streams_si",
    "sensible_heat_ip",
    "sensible_heat_si",
    "wind_chill_c",
    "wind_chill_c_f32",
    "wind_chill_c_or_air",
    "wind_chill_c_or_air_f32",
    "wind_chill_f",
    "wind_chill_f_f32",
    "wind_chill_f_or_air",
    "wind_chill_f_or_air_f32",
]

_declare()
