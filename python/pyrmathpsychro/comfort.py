# Copyright (c) 2026 ricemath contributors
"""Comfort indices and air processes over ctypes (generated; do not edit by hand)."""

import ctypes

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
ARGS = {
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


def heat_index_f(t_f: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_f.

    T_f in degF, rel_hum a fraction; result degF.
    """
    out = ctypes.c_double()
    _call("heat_index_f", t_f, rel_hum, out=out)
    return out.value


def heat_index_c(t_c: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_c.

    T_c in degC, rel_hum a fraction; result degC.
    """
    out = ctypes.c_double()
    _call("heat_index_c", t_c, rel_hum, out=out)
    return out.value


def heat_index_f_or_air(t_f: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_f_or_air.

    As heat_index_f; the air temperature outside the fit.
    """
    out = ctypes.c_double()
    _call("heat_index_f_or_air", t_f, rel_hum, out=out)
    return out.value


def heat_index_c_or_air(t_c: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_c_or_air.

    As heat_index_c; the air temperature outside the fit.
    """
    out = ctypes.c_double()
    _call("heat_index_c_or_air", t_c, rel_hum, out=out)
    return out.value


def wind_chill_f(t_f: float, v_mph: float) -> float:
    """Call rm_psychro_wind_chill_f.

    T_f in degF, v_mph in mph; result degF.
    """
    out = ctypes.c_double()
    _call("wind_chill_f", t_f, v_mph, out=out)
    return out.value


def wind_chill_c(t_c: float, v_kmh: float) -> float:
    """Call rm_psychro_wind_chill_c.

    T_c in degC, v_kmh in km/h; result degC.
    """
    out = ctypes.c_double()
    _call("wind_chill_c", t_c, v_kmh, out=out)
    return out.value


def wind_chill_f_or_air(t_f: float, v_mph: float) -> float:
    """Call rm_psychro_wind_chill_f_or_air.

    As wind_chill_f; the air temperature outside the range.
    """
    out = ctypes.c_double()
    _call("wind_chill_f_or_air", t_f, v_mph, out=out)
    return out.value


def wind_chill_c_or_air(t_c: float, v_kmh: float) -> float:
    """Call rm_psychro_wind_chill_c_or_air.

    As wind_chill_c; the air temperature outside the range.
    """
    out = ctypes.c_double()
    _call("wind_chill_c_or_air", t_c, v_kmh, out=out)
    return out.value


def humidex(t_c: float, dew_point_c: float) -> float:
    """Call rm_psychro_humidex.

    T_c and dew_point_c in degC; result humidex number.
    """
    out = ctypes.c_double()
    _call("humidex", t_c, dew_point_c, out=out)
    return out.value


def humidex_from_rh(t_c: float, rel_hum: float) -> float:
    """Call rm_psychro_humidex_from_rh.

    T_c in degC, rel_hum a fraction; result humidex number.
    """
    out = ctypes.c_double()
    _call("humidex_from_rh", t_c, rel_hum, out=out)
    return out.value


def heat_index_in_fitted_range(
    t_f: float,
    rel_hum: float,
) -> int:
    """Call rm_psychro_heat_index_in_fitted_range.

    1 inside the fitted range (t_f degF), else 0; NaN gives 0.
    """
    out = ctypes.c_int32()
    _call("heat_index_in_fitted_range", t_f, rel_hum, out=out)
    return out.value


def humidex_band(h: float) -> int:
    """Call rm_psychro_humidex_band.

    Humidex band code 0 to 4.
    """
    out = ctypes.c_int32()
    _call("humidex_band", h, out=out)
    return out.value


def heat_index_f_f32(t_f: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_f_f32.

    T_f in degF, rel_hum a fraction; result degF.
    """
    out = ctypes.c_float()
    _call("heat_index_f_f32", t_f, rel_hum, out=out)
    return out.value


def heat_index_c_f32(t_c: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_c_f32.

    T_c in degC, rel_hum a fraction; result degC.
    """
    out = ctypes.c_float()
    _call("heat_index_c_f32", t_c, rel_hum, out=out)
    return out.value


def heat_index_f_or_air_f32(t_f: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_f_or_air_f32.

    As heat_index_f; the air temperature outside the fit.
    """
    out = ctypes.c_float()
    _call("heat_index_f_or_air_f32", t_f, rel_hum, out=out)
    return out.value


def heat_index_c_or_air_f32(t_c: float, rel_hum: float) -> float:
    """Call rm_psychro_heat_index_c_or_air_f32.

    As heat_index_c; the air temperature outside the fit.
    """
    out = ctypes.c_float()
    _call("heat_index_c_or_air_f32", t_c, rel_hum, out=out)
    return out.value


def wind_chill_f_f32(t_f: float, v_mph: float) -> float:
    """Call rm_psychro_wind_chill_f_f32.

    T_f in degF, v_mph in mph; result degF.
    """
    out = ctypes.c_float()
    _call("wind_chill_f_f32", t_f, v_mph, out=out)
    return out.value


def wind_chill_c_f32(t_c: float, v_kmh: float) -> float:
    """Call rm_psychro_wind_chill_c_f32.

    T_c in degC, v_kmh in km/h; result degC.
    """
    out = ctypes.c_float()
    _call("wind_chill_c_f32", t_c, v_kmh, out=out)
    return out.value


def wind_chill_f_or_air_f32(t_f: float, v_mph: float) -> float:
    """Call rm_psychro_wind_chill_f_or_air_f32.

    As wind_chill_f; the air temperature outside the range.
    """
    out = ctypes.c_float()
    _call("wind_chill_f_or_air_f32", t_f, v_mph, out=out)
    return out.value


def wind_chill_c_or_air_f32(t_c: float, v_kmh: float) -> float:
    """Call rm_psychro_wind_chill_c_or_air_f32.

    As wind_chill_c; the air temperature outside the range.
    """
    out = ctypes.c_float()
    _call("wind_chill_c_or_air_f32", t_c, v_kmh, out=out)
    return out.value


def humidex_f32(t_c: float, dew_point_c: float) -> float:
    """Call rm_psychro_humidex_f32.

    T_c and dew_point_c in degC; result humidex number.
    """
    out = ctypes.c_float()
    _call("humidex_f32", t_c, dew_point_c, out=out)
    return out.value


def humidex_from_rh_f32(t_c: float, rel_hum: float) -> float:
    """Call rm_psychro_humidex_from_rh_f32.

    T_c in degC, rel_hum a fraction; result humidex number.
    """
    out = ctypes.c_float()
    _call("humidex_from_rh_f32", t_c, rel_hum, out=out)
    return out.value


def heat_index_in_fitted_range_f32(
    t_f: float,
    rel_hum: float,
) -> int:
    """Call rm_psychro_heat_index_in_fitted_range_f32.

    1 inside the fitted range (t_f degF), else 0; NaN gives 0.
    """
    out = ctypes.c_int32()
    _call("heat_index_in_fitted_range_f32", t_f, rel_hum, out=out)
    return out.value


def humidex_band_f32(h: float) -> int:
    """Call rm_psychro_humidex_band_f32.

    Humidex band code 0 to 4.
    """
    out = ctypes.c_int32()
    _call("humidex_band_f32", h, out=out)
    return out.value


def mix_streams_si(  # noqa: PLR0913, PLR0917
    m1: float,
    t1: float,
    w1: float,
    m2: float,
    t2: float,
    w2: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_mix_streams_si.

    Mix two streams; flows per dry air; returns the fields of MixResult.
    """
    out = MixResult()
    _call("mix_streams_si", m1, t1, w1, m2, t2, w2, pressure, out=out)
    return out.as_dict()


def mix_fraction_for_temperature_si(  # noqa: PLR0913, PLR0917
    t1: float,
    w1: float,
    t2: float,
    w2: float,
    t_target: float,
    pressure: float,
) -> float:
    """Call rm_psychro_mix_fraction_for_temperature_si.

    Fraction of stream 1 for a target temperature.
    """
    out = ctypes.c_double()
    _call("mix_fraction_for_temperature_si", t1, w1, t2, w2, t_target, pressure, out=out)
    return out.value


def mix_fraction_for_humidity_si(
    w1: float,
    w2: float,
    w_target: float,
) -> float:
    """Call rm_psychro_mix_fraction_for_humidity_si.

    Fraction of stream 1 for a target humidity ratio.
    """
    out = ctypes.c_double()
    _call("mix_fraction_for_humidity_si", w1, w2, w_target, out=out)
    return out.value


def sensible_heat_si(
    m: float,
    t_in: float,
    t_out: float,
    w: float,
    pressure: float,
) -> float:
    """Call rm_psychro_sensible_heat_si.

    Sensible heat of a stream with no condensate.
    """
    out = ctypes.c_double()
    _call("sensible_heat_si", m, t_in, t_out, w, pressure, out=out)
    return out.value


def coil_loads_si(  # noqa: PLR0913, PLR0917
    m: float,
    t_in: float,
    w_in: float,
    t_out: float,
    w_out: float,
    t_condensate: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_coil_loads_si.

    Loads of a cooling and dehumidifying coil; returns the fields of CoilLoads.
    """
    out = CoilLoads()
    _call("coil_loads_si", m, t_in, w_in, t_out, w_out, t_condensate, out=out)
    return out.as_dict()


def humidify_steam_si(  # noqa: PLR0913, PLR0917
    m: float,
    t_in: float,
    w_in: float,
    steam_flow: float,
    steam_enthalpy: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_humidify_steam_si.

    Add steam to a stream; returns the fields of ProcessState.
    """
    out = ProcessState()
    _call("humidify_steam_si", m, t_in, w_in, steam_flow, steam_enthalpy, pressure, out=out)
    return out.as_dict()


def humidify_adiabatic_si(
    t_in: float,
    w_in: float,
    effectiveness: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_humidify_adiabatic_si.

    Spray or pad humidifier; returns the fields of ProcessState.
    """
    out = ProcessState()
    _call("humidify_adiabatic_si", t_in, w_in, effectiveness, pressure, out=out)
    return out.as_dict()


def coil_bypass_si(
    t_in: float,
    w_in: float,
    t_apparatus_dew_point: float,
    bypass_factor: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_coil_bypass_si.

    Coil with a bypass factor; returns the fields of ProcessState.
    """
    out = ProcessState()
    _call("coil_bypass_si", t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure, out=out)
    return out.as_dict()


def bypass_factor_of_si(
    h_in: float,
    h_out: float,
    h_adp: float,
) -> float:
    """Call rm_psychro_bypass_factor_of_si.

    Bypass factor from enthalpies.
    """
    out = ctypes.c_double()
    _call("bypass_factor_of_si", h_in, h_out, h_adp, out=out)
    return out.value


def dry_air_mass_flow_si(
    volume_flow: float,
    t: float,
    w: float,
    pressure: float,
) -> float:
    """Call rm_psychro_dry_air_mass_flow_si.

    Dry-air mass flow from a volume flow.
    """
    out = ctypes.c_double()
    _call("dry_air_mass_flow_si", volume_flow, t, w, pressure, out=out)
    return out.value


def mix_streams_ip(  # noqa: PLR0913, PLR0917
    m1: float,
    t1: float,
    w1: float,
    m2: float,
    t2: float,
    w2: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_mix_streams_ip.

    Mix two streams; flows per dry air; returns the fields of MixResult.
    """
    out = MixResult()
    _call("mix_streams_ip", m1, t1, w1, m2, t2, w2, pressure, out=out)
    return out.as_dict()


def mix_fraction_for_temperature_ip(  # noqa: PLR0913, PLR0917
    t1: float,
    w1: float,
    t2: float,
    w2: float,
    t_target: float,
    pressure: float,
) -> float:
    """Call rm_psychro_mix_fraction_for_temperature_ip.

    Fraction of stream 1 for a target temperature.
    """
    out = ctypes.c_double()
    _call("mix_fraction_for_temperature_ip", t1, w1, t2, w2, t_target, pressure, out=out)
    return out.value


def mix_fraction_for_humidity_ip(
    w1: float,
    w2: float,
    w_target: float,
) -> float:
    """Call rm_psychro_mix_fraction_for_humidity_ip.

    Fraction of stream 1 for a target humidity ratio.
    """
    out = ctypes.c_double()
    _call("mix_fraction_for_humidity_ip", w1, w2, w_target, out=out)
    return out.value


def sensible_heat_ip(
    m: float,
    t_in: float,
    t_out: float,
    w: float,
    pressure: float,
) -> float:
    """Call rm_psychro_sensible_heat_ip.

    Sensible heat of a stream with no condensate.
    """
    out = ctypes.c_double()
    _call("sensible_heat_ip", m, t_in, t_out, w, pressure, out=out)
    return out.value


def coil_loads_ip(  # noqa: PLR0913, PLR0917
    m: float,
    t_in: float,
    w_in: float,
    t_out: float,
    w_out: float,
    t_condensate: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_coil_loads_ip.

    Loads of a cooling and dehumidifying coil; returns the fields of CoilLoads.
    """
    out = CoilLoads()
    _call("coil_loads_ip", m, t_in, w_in, t_out, w_out, t_condensate, out=out)
    return out.as_dict()


def humidify_steam_ip(  # noqa: PLR0913, PLR0917
    m: float,
    t_in: float,
    w_in: float,
    steam_flow: float,
    steam_enthalpy: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_humidify_steam_ip.

    Add steam to a stream; returns the fields of ProcessState.
    """
    out = ProcessState()
    _call("humidify_steam_ip", m, t_in, w_in, steam_flow, steam_enthalpy, pressure, out=out)
    return out.as_dict()


def humidify_adiabatic_ip(
    t_in: float,
    w_in: float,
    effectiveness: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_humidify_adiabatic_ip.

    Spray or pad humidifier; returns the fields of ProcessState.
    """
    out = ProcessState()
    _call("humidify_adiabatic_ip", t_in, w_in, effectiveness, pressure, out=out)
    return out.as_dict()


def coil_bypass_ip(
    t_in: float,
    w_in: float,
    t_apparatus_dew_point: float,
    bypass_factor: float,
    pressure: float,
) -> dict[str, float | int | bool]:
    """Call rm_psychro_coil_bypass_ip.

    Coil with a bypass factor; returns the fields of ProcessState.
    """
    out = ProcessState()
    _call("coil_bypass_ip", t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure, out=out)
    return out.as_dict()


def bypass_factor_of_ip(
    h_in: float,
    h_out: float,
    h_adp: float,
) -> float:
    """Call rm_psychro_bypass_factor_of_ip.

    Bypass factor from enthalpies.
    """
    out = ctypes.c_double()
    _call("bypass_factor_of_ip", h_in, h_out, h_adp, out=out)
    return out.value


def dry_air_mass_flow_ip(
    volume_flow: float,
    t: float,
    w: float,
    pressure: float,
) -> float:
    """Call rm_psychro_dry_air_mass_flow_ip.

    Dry-air mass flow from a volume flow.
    """
    out = ctypes.c_double()
    _call("dry_air_mass_flow_ip", volume_flow, t, w, pressure, out=out)
    return out.value


_declare()
