# Copyright (c) 2026 ricemath contributors
# ruff: noqa: INP001, RUF100
"""Test air_state: the worked examples, the C bits and the errors."""

import ctypes

import pytest
from pyrmathpsychro import AirState, PsychroError, air_state, call
from pyrmathpsychro.whole_task import LIB, _CAirState


def close(got: float, want: float, rel: float = 1e-9) -> bool:
    """Return True when got is within the relative tolerance of want."""
    return abs(got - want) <= rel * abs(want)


def check(condition: object) -> None:
    """Raise AssertionError when the condition is false."""
    if not condition:
        raise AssertionError


def test_worked_examples() -> None:
    """Given the two worked examples, when called, then each field is within tolerance."""
    a = air_state(25.0, rel_hum=0.5, pressure=101325.0)
    check(close(a.hum_ratio, 0.00988104369))
    check(close(a.t_dew_point, 13.86397327))
    check(close(a.vapor_pressure_deficit, 1584.608235, 1e-8))
    b = air_state(30.0, t_wet_bulb=20.0, pressure=95000.0)
    check(close(b.rel_hum, 0.4066153704))
    check(close(b.density, 1.084242446))


def test_same_bits_as_the_c_call() -> None:
    """Given an example, when C and Python run, then the fields have the same bits."""
    out = _CAirState()
    check(LIB.rm_psychro_air_state_si(25.0, 0, 0.5, 101325.0, ctypes.byref(out)) == 0)
    a = air_state(25.0, rel_hum=0.5, pressure=101325.0)
    check(out.hum_ratio.hex() == a.hum_ratio.hex())
    check(out.density.hex() == a.density.hex())
    plain = call(
        "hum_ratio_from_rel_hum",
        "si",
        {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0},
    )
    check(plain["hum_ratio"].hex() == a.hum_ratio.hex())


def test_frozen_record() -> None:
    """The record is frozen."""
    a = air_state(25.0, rel_hum=0.5, pressure=101325.0)
    check(isinstance(a, AirState))
    with pytest.raises(AttributeError):
        a.pressure = 1.0  # type: ignore[misc]


def test_errors_name_the_argument() -> None:
    """Given bad input, when called, then the package error names the argument."""
    with pytest.raises(PsychroError) as info:
        air_state(25.0, rel_hum=50.0, pressure=101325.0)
    check(info.value.input == "rel_hum")
    with pytest.raises(PsychroError) as info:
        air_state(float("nan"), rel_hum=0.5, pressure=101325.0)
    check(info.value.input == "t_dry_bulb")
    with pytest.raises(TypeError):
        air_state(25.0, pressure=101325.0)
    with pytest.raises(TypeError):
        air_state(25.0, rel_hum=0.5, t_wet_bulb=20.0, pressure=101325.0)
