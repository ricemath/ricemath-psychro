# Copyright (c) 2026 ricemath contributors
"""Complete, immutable moist-air states from the three native state functions."""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING, SupportsFloat

from ._call import STATE_INPUTS, call, call32
from ._errors import UnknownFunctionError
from ._uncertain import UncertainResult

if TYPE_CHECKING:
    from collections.abc import Mapping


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


def _check_name(name: str, variant: str) -> None:
    if name not in STATE_INPUTS:
        raise UnknownFunctionError(100, "unknown_function", "", name, variant)


def moist_air(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat],
) -> MoistAir | UncertainMoistAir:
    """Evaluate a state function and return its eight properties."""
    _check_name(name, variant)
    result = call(name, variant, inputs)
    if isinstance(result, UncertainResult):
        return UncertainMoistAir(**result, unavailable=result.unavailable)
    return MoistAir(**result)


def moist_air32(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat],
) -> MoistAir32 | UncertainMoistAir:
    """Evaluate a binary32 state, including its rounded supplied property."""
    _check_name(name, variant)
    result = call32(name, variant, inputs)
    if isinstance(result, UncertainResult):
        return UncertainMoistAir(**result, unavailable=result.unavailable)
    return MoistAir32(**result)


@dataclass(frozen=True)
class UncertainMoistAir:
    """Measured state fields and reasons for unavailable fields."""

    hum_ratio: object
    t_wet_bulb: object
    t_dew_point: object
    rel_hum: object
    vap_pres: object
    moist_air_enthalpy: object
    moist_air_volume: object
    degree_of_saturation: object
    unavailable: dict[str, str]
