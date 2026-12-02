# Copyright (c) 2026 ricemath contributors
"""Complete, immutable moist-air states from the three native state functions."""

import ctypes
from collections.abc import Mapping
from dataclasses import dataclass
from typing import SupportsFloat

from ._call import UnknownFunctionError, call, call32


@dataclass(frozen=True)
class MoistAir:
    """Eight binary64 properties, in the order of the Rust moist-air state."""

    hum_ratio: float
    t_wet_bulb: float
    t_dew_point: float
    rel_hum: float
    vap_pres: float
    moist_air_enthalpy: float
    moist_air_volume: float
    degree_of_saturation: float


@dataclass(frozen=True)
class MoistAir32:
    """Eight binary32 properties represented exactly as Python floats."""

    hum_ratio: float
    t_wet_bulb: float
    t_dew_point: float
    rel_hum: float
    vap_pres: float
    moist_air_enthalpy: float
    moist_air_volume: float
    degree_of_saturation: float


_STATE_INPUTS = {
    "calc_from_rel_hum": "rel_hum",
    "calc_from_t_dew_point": "t_dew_point",
    "calc_from_t_wet_bulb": "t_wet_bulb",
}


def _state_input(name: str, variant: str) -> str:
    if name not in _STATE_INPUTS:
        raise UnknownFunctionError(100, "unknown_function", "", name, variant)
    return _STATE_INPUTS[name]


def moist_air(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir:
    """Evaluate a state function and retain its supplied state property."""
    field = _state_input(name, variant)
    result = call(name, variant, inputs)
    result[field] = float(inputs[field])
    return MoistAir(**result)


def moist_air32(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir32:
    """Evaluate a binary32 state, including its rounded supplied property."""
    field = _state_input(name, variant)
    result = call32(name, variant, inputs)
    result[field] = ctypes.c_float(float(inputs[field])).value
    return MoistAir32(**result)
