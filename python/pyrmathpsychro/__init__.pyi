# Copyright (c) 2026 ricemath contributors

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any, Generic, Protocol, Self, SupportsFloat, TypeVar, overload

from typing_extensions import Buffer

@dataclass(frozen=True)
class FunctionInfo:
    index: int
    name: str
    inputs: tuple[str, ...]
    outputs: tuple[str, ...]
    variants: tuple[str, ...]

@dataclass(frozen=True)
class AirState:
    # The state of moist air from `air_state`. SI units only (degC, Pa, kg, m3, J).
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

def air_state(
    t_dry_bulb: float,
    *,
    pressure: float,
    rel_hum: float | None = None,
    t_dew_point: float | None = None,
    t_wet_bulb: float | None = None,
) -> AirState: ...

class PsychroError(Exception):
    status: int
    code: int
    kind: str
    input: str
    function: str
    variant: str
    def __init__(self, status: int, kind: str, input_: str, name: str, variant: str) -> None: ...

class OutOfRangeError(PsychroError, ValueError): ...
class InconsistentInputsError(PsychroError, ValueError): ...
class NoConvergenceError(PsychroError, ArithmeticError): ...
class NonFiniteError(PsychroError, ValueError): ...
class UnknownFunctionError(PsychroError, KeyError): ...
class UnknownVariantError(PsychroError, ValueError): ...
class LibraryNotFoundError(OSError): ...

class LengthMismatchError(PsychroError, ValueError):
    argument: str
    expected: int
    found: int
    def __init__(
        self,
        name: str,
        variant: str,
        argument: str,
        expected: int,
        found: int,
    ) -> None: ...

class NearLimitWarning(UserWarning): ...

class _UncertainNumber(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...
    def __sub__(self, other: float, /) -> Self: ...
    def __rmul__(self, other: float, /) -> Self: ...
    def __radd__(self, other: float, /) -> Self: ...

_U = TypeVar("_U", bound=_UncertainNumber)

class UncertainResult(dict[str, _U | None]):
    unavailable: dict[str, str]

@dataclass(frozen=True)
class UncertainMoistAir(Generic[_U]):
    hum_ratio: _U | None
    t_wet_bulb: _U | None
    t_dew_point: _U | None
    rel_hum: _U | None
    vap_pres: _U | None
    moist_air_enthalpy: _U | None
    moist_air_volume: _U | None
    degree_of_saturation: _U | None
    unavailable: dict[str, str]

names: tuple[str, ...]
functions: Mapping[str, FunctionInfo]
__version__: str

def has(name: str, variant: str) -> bool: ...
@overload
def call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]: ...
@overload
def call(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat | _U],
) -> dict[str, float] | UncertainResult[_U]: ...

@dataclass(frozen=True)
class MoistAir:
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
    hum_ratio: float
    t_wet_bulb: float
    t_dew_point: float
    rel_hum: float
    vap_pres: float
    moist_air_enthalpy: float
    moist_air_volume: float
    degree_of_saturation: float

@overload
def call32(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]: ...
@overload
def call32(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat | _U],
) -> dict[str, float] | UncertainResult[_U]: ...
@overload
def moist_air(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir: ...
@overload
def moist_air(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat | _U],
) -> MoistAir | UncertainMoistAir[_U]: ...
@overload
def moist_air32(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir32: ...
@overload
def moist_air32(
    name: str,
    variant: str,
    inputs: Mapping[str, SupportsFloat | _U],
) -> MoistAir32 | UncertainMoistAir[_U]: ...
def batch_kernel() -> str: ...
def call_batch(
    name: str,
    variant: str,
    inputs: Mapping[str, Buffer],
    out: Mapping[str, Buffer] | None = None,
    out_status: Buffer | None = None,
    **statistics: object,
) -> object: ...
def call32_batch(
    name: str,
    variant: str,
    inputs: Mapping[str, Buffer],
    out: Mapping[str, Buffer],
    out_status: Buffer,
) -> None: ...
def call_array(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
    **statistics: object,
) -> tuple[Any, ...]: ...
def call32_array(
    name: str,
    variant: str,
    inputs: Mapping[str, Any],
) -> tuple[dict[str, Any], Any]: ...
