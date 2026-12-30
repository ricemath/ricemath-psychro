#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Offline tests using a small caller-owned measured number with source identities."""

import math
import struct
import sys
from array import array
from collections.abc import Callable, Mapping
from pathlib import Path
from typing import Any, assert_type, cast

import pyrmathpsychro as psy
import pytest
from pyrmathpsychro import _call, _state
from test_call import check


class Measured:
    """A linear measured number whose arithmetic retains shared source identities."""

    def __init__(
        self,
        nominal: float,
        std_dev: float,
        slopes: dict[object, float] | None = None,
    ) -> None:
        """Create an independent source, or a derived linear value."""
        self.nominal, self.std_dev = nominal, std_dev
        self.slopes = {object(): std_dev} if slopes is None else slopes

    def __add__(self, other: "Measured | float") -> "Measured":
        """Add the contributions of shared sources before computing variance."""
        if not isinstance(other, Measured):
            other = Measured(other, 0, {})
        slopes = self.slopes.copy()
        for key, value in other.slopes.items():
            slopes[key] = slopes.get(key, 0) + value
        return Measured(
            self.nominal + other.nominal, math.hypot(*slopes.values()), slopes
        )

    __radd__ = __add__

    def __mul__(self, factor: float) -> "Measured":
        """Scale each source contribution."""
        return Measured(
            self.nominal * factor,
            self.std_dev * abs(factor),
            {key: factor * value for key, value in self.slopes.items()},
        )

    __rmul__ = __mul__

    def __sub__(self, other: "Measured | float") -> "Measured":
        """Subtract through the same source-aware addition."""
        return self + other * -1

    def covariance(self, other: object) -> float:
        """Return the covariance of two expressions of the shared sources."""
        if not isinstance(other, Measured):
            return 0.0
        return sum(
            value * other.slopes.get(key, 0) for key, value in self.slopes.items()
        )


def bits(value: float) -> bytes:
    """Read the exact binary64 result bits."""
    return struct.pack("!d", value)


@pytest.mark.parametrize("invoke", [psy.call, _call.call])
def test_reference_gradients(
    invoke: Callable[[str, str, Mapping[str, Any]], Any],
) -> None:
    """Given reference rows, when measured inputs run, then bits and gradients agree."""
    source = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    for line in source.read_text().splitlines():
        if line.startswith("#"):
            continue
        unit, name, output, raw, gradient = line.split("\t")
        values = [float(x) for x in raw.split(",")]
        args = dict(zip(psy.functions[name].inputs, values, strict=True))
        plain = invoke(name, unit, args)[output]
        expected = [float(x) for x in gradient.split(",")]
        measured = [Measured(x, 1e-6) for x in values]
        inputs = dict(zip(args, measured, strict=True))
        result = invoke(name, unit, inputs)[output]
        check(isinstance(result, Measured), expected=True)
        check(bits(result.nominal), bits(plain))
        check(result.std_dev, pytest.approx(math.hypot(*expected) * 1e-06, rel=1e-09))
        for x, g in zip(measured, expected, strict=True):
            key = next(iter(x.slopes))
            check(result.slopes[key] / 1e-06, pytest.approx(g, rel=1e-09, abs=1e-12))
    check("pyrmathuncertain" not in sys.modules, expected=True)


@pytest.mark.parametrize("invoke", [psy.call, psy.call32, _call.call, _call.call32])
def test_shared_source(invoke: Callable[[str, str, Mapping[str, Any]], Any]) -> None:
    """Given the same source in two calls, when subtracted, then derivatives combine."""
    x = Measured(25, 0.1)
    a = invoke("dry_air_enthalpy", "si", {"t_dry_bulb": x})["dry_air_enthalpy"]
    b = invoke("t_kelvin_from_t_celsius", "si", {"t_celsius": x})["t_kelvin"]
    check((a - b).std_dev, pytest.approx(1005 * 0.1))
    check((a - a).std_dev, 0)
    exact = invoke("dry_air_enthalpy", "si", {"t_dry_bulb": Measured(25, 0)})
    check(exact["dry_air_enthalpy"].std_dev, 0)
    plain = invoke("dry_air_enthalpy", "si", {"t_dry_bulb": 25})
    check(type(plain) is dict, expected=True)
    check(type(plain["dry_air_enthalpy"]) is float, expected=True)
    check(bits(a.nominal), bits(plain["dry_air_enthalpy"]))


@pytest.mark.parametrize("invoke", [psy.call, psy.call32, _call.call, _call.call32])
@pytest.mark.parametrize("sd", [-1, -1e-50, math.inf, math.nan])
def test_bad_deviation(
    invoke: Callable[[str, str, Mapping[str, Any]], Any], sd: float
) -> None:
    """Given a bad std_dev, when dispatched, then the binding error names it."""
    with pytest.raises(psy.PsychroError, match="t_dry_bulb std_dev"):
        invoke("sat_vap_pres", "si", {"t_dry_bulb": Measured(25, sd)})


def test_errors_limits_and_jump() -> None:
    """Given bad nominals, limits and jumps, when called, then errors and notes survive."""
    with pytest.raises(psy.OutOfRangeError, match="t_dry_bulb"):
        psy.call("sat_vap_pres", "si", {"t_dry_bulb": Measured(500, 0.1)})
    with pytest.warns(psy.NearLimitWarning, match="t_dry_bulb"):
        psy.call("sat_vap_pres", "si", {"t_dry_bulb": Measured(199.9, 0.1)})
    with pytest.warns(psy.NearLimitWarning, match="t_dry_bulb"):
        psy.call("sat_vap_pres", "si", {"t_dry_bulb": Measured(0.01, 0.1)})
    with pytest.raises(psy.PsychroError, match="hum_ratio"):
        psy.call(
            "hum_ratio_from_t_wet_bulb",
            "si",
            {
                "t_dry_bulb": 10,
                "t_wet_bulb": Measured(0, 0.1),
                "pressure": 101325,
            },
        )


def test_batch_rejects_measured() -> None:
    """Given measured batch inputs, when called, then a clear type error is raised."""
    with pytest.raises(TypeError):
        psy.call_batch(
            "sat_vap_pres",
            "si",
            {"t_dry_bulb": cast("Any", [Measured(25, 0.1)])},
            {"vap_pres": array("d", [0])},
            array("i", [0]),
        )


@pytest.mark.parametrize("invoke", [psy.call, _call.call, psy.call32, _call.call32])
def test_correlated_corner(
    invoke: Callable[[str, str, Mapping[str, Any]], Any],
) -> None:
    """Given linked branch inputs, when propagated, then the full covariance is used."""
    x = Measured(20, 0.2)
    result = invoke(
        "rel_hum_from_t_dew_point", "si", {"t_dry_bulb": x, "t_dew_point": x + 0}
    )
    check(result["rel_hum"].std_dev, pytest.approx(0, abs=1e-12))
    check(result["rel_hum"].nominal, 1)


@pytest.mark.parametrize(
    "invoke",
    [psy.moist_air, psy.moist_air32, _state.moist_air, _state.moist_air32],
)
def test_partial_state(invoke: Callable[[str, str, Mapping[str, Any]], Any]) -> None:
    """Given a jump in one field, when a state runs, then others and reasons survive."""
    inputs = {
        "t_dry_bulb": Measured(2, 0.05),
        "rel_hum": Measured(0.69, 0.01),
        "pressure": 101325,
    }
    result = invoke("calc_from_rel_hum", "si", inputs)
    check(result.t_wet_bulb is None, expected=True)
    check("jump" in result.unavailable["t_wet_bulb"], expected=True)
    check(isinstance(result.hum_ratio, Measured), expected=True)
    check(isinstance(result.rel_hum, Measured), expected=True)
    check("jump" in repr(result), expected=True)


@pytest.mark.parametrize(
    ("invoke", "evaluate"),
    [
        (psy.moist_air, psy.call),
        (psy.moist_air32, psy.call32),
        (_state.moist_air, _call.call),
        (_state.moist_air32, _call.call32),
    ],
)
def test_state_fields(
    invoke: Callable[[str, str, Mapping[str, Any]], Any],
    evaluate: Callable[[str, str, Mapping[str, Any]], Any],
) -> None:
    """Given a measured state, when accessed, then every field matches its mapping."""
    inputs = {"t_dry_bulb": Measured(25, 0.1), "rel_hum": 0.5, "pressure": 101325}
    result = invoke("calc_from_rel_hum", "si", inputs)
    expected = evaluate("calc_from_rel_hum", "si", inputs)
    fields = {
        "hum_ratio": result.hum_ratio,
        "t_wet_bulb": result.t_wet_bulb,
        "t_dew_point": result.t_dew_point,
        "rel_hum": result.rel_hum,
        "vap_pres": result.vap_pres,
        "moist_air_enthalpy": result.moist_air_enthalpy,
        "moist_air_volume": result.moist_air_volume,
        "degree_of_saturation": result.degree_of_saturation,
    }
    check(result.unavailable, {})
    check(fields.keys(), expected.keys())
    for name, value in fields.items():
        check(isinstance(value, Measured), expected=True)
        check(bits(value.nominal), bits(expected[name].nominal))
        check(value.std_dev, expected[name].std_dev)
        check((value - expected[name]).std_dev, 0)


def test_partial_mapping_and_mixed_inputs() -> None:
    """Given mixed inputs, when a bundle jumps, then available fields keep source links."""
    inputs = {"t_dry_bulb": Measured(2, 0.05), "rel_hum": 0.69, "pressure": 101325}
    result = psy.call("calc_from_rel_hum", "si", inputs)
    check(result["t_wet_bulb"] is None, expected=True)
    check("jump" in repr(result), expected=True)
    rel_hum = result["rel_hum"]
    if not isinstance(rel_hum, Measured):
        pytest.fail("mixed-input field lost its measured type")
    check(rel_hum.std_dev, 0)
    check(rel_hum.nominal, 0.69)


def test_numeric_conversion_does_not_probe_attributes() -> None:
    """Given a numeric input, when called, then optional attributes are never inspected."""

    class Number:
        """A float-convertible object whose optional attributes must stay untouched."""

        def __float__(self) -> float:
            """Provide the existing numeric conversion."""
            return 25.0

        @property
        def nominal(self) -> float:
            """Fail if the ordinary path probes measured attributes."""
            pytest.fail("plain numeric path inspected nominal")

        std_dev = nominal

    inputs = {"t_dry_bulb": Number()}
    check(
        psy.call("sat_vap_pres", "si", inputs),
        psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25}),
    )
    check("pyrmathuncertain" not in sys.modules, expected=True)


@pytest.mark.parametrize("invoke", [psy.call, psy.call32, _call.call, _call.call32])
def test_signed_zero(invoke: Callable[[str, str, Mapping[str, Any]], Any]) -> None:
    """Given a negative zero nominal, when measured, then even its sign bit survives."""
    plain = invoke("dry_air_enthalpy", "si", {"t_dry_bulb": -0.0})["dry_air_enthalpy"]
    result = invoke("dry_air_enthalpy", "si", {"t_dry_bulb": Measured(-0.0, 0.1)})
    check(bits(result["dry_air_enthalpy"].nominal), bits(plain))


def test_overload_types() -> None:
    """Given plain and mixed mappings, when typed, then the plain overload stays precise."""
    plain = {"t_dry_bulb": 25.0}
    measured = {"t_dry_bulb": Measured(25, 0.1)}
    assert_type(psy.call("dry_air_enthalpy", "si", plain), dict[str, float])
    assert_type(psy.call32("dry_air_enthalpy", "si", plain), dict[str, float])
    result = assert_type(
        psy.call("dry_air_enthalpy", "si", measured),
        dict[str, float] | psy.UncertainResult[Measured],
    )
    if not isinstance(result, psy.UncertainResult):
        pytest.fail("measured mapping lost its result type")
    assert_type(
        psy.call32("dry_air_enthalpy", "si", measured),
        dict[str, float] | psy.UncertainResult[Measured],
    )
    plain_state = {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
    mixed_state: dict[str, float | Measured] = {
        "t_dry_bulb": Measured(25, 0.1),
        "rel_hum": 0.5,
        "pressure": 101325.0,
    }
    assert_type(psy.moist_air("calc_from_rel_hum", "si", plain_state), psy.MoistAir)
    assert_type(psy.moist_air32("calc_from_rel_hum", "si", plain_state), psy.MoistAir32)
    state = assert_type(
        psy.moist_air("calc_from_rel_hum", "si", mixed_state),
        "psy.MoistAir | psy.UncertainMoistAir[Measured]",
    )
    if not isinstance(state, psy.UncertainMoistAir):
        pytest.fail("mixed-input state lost its result type")
    assert_type(
        psy.moist_air32("calc_from_rel_hum", "si", mixed_state),
        "psy.MoistAir32 | psy.UncertainMoistAir[Measured]",
    )
