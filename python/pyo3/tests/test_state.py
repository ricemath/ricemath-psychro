#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Compare moist-air states against the ctypes package and the fixture bits."""

import os
import struct
from pathlib import Path

import pytest
from pyrmathpsychro import _native_pyo3 as psy
from pyrmathpsychro import _state as reference
from test_call import verify

FIELDS = (
    "hum_ratio",
    "t_wet_bulb",
    "t_dew_point",
    "rel_hum",
    "vap_pres",
    "moist_air_enthalpy",
    "moist_air_volume",
    "degree_of_saturation",
)


def test_state_fixtures() -> None:
    """Given the calc_from fixture lines, when moist_air runs, then all 8 fields match."""
    count = 0
    for line in (
        Path(os.environ["RICEMATH_PSYCHRO_FIXTURE_BITS"]).read_text().splitlines()
    ):
        if not line.startswith(("F64 calc_from_", "F32 calc_from_")):
            continue
        precision, name, variant, bits, code, outputs, _kind, _input = line.split()
        if int(code):
            continue
        scalar = ">d" if precision == "F64" else ">f"
        values = [struct.unpack(scalar, bytes.fromhex(x))[0] for x in bits.split(",")]
        inputs = dict(zip(psy.functions[name].inputs, values, strict=True))
        suffix = "" if precision == "F64" else "32"
        state = getattr(psy, "moist_air" + suffix)(name, variant, inputs)
        other = getattr(reference, "moist_air" + suffix)(name, variant, inputs)
        verify(type(state).__name__ == type(other).__name__)
        actual = [struct.pack(scalar, getattr(state, f)).hex() for f in FIELDS]
        verify(actual == outputs.split(","))
        verify(actual == [struct.pack(scalar, getattr(other, f)).hex() for f in FIELDS])
        count += 1
    verify(count > 0)


@pytest.mark.parametrize("suffix", ["", "32"])
def test_state_errors_and_equality(suffix: str) -> None:
    """Given bad names or inputs, when moist_air runs, then typed errors and equality hold."""
    state = getattr(psy, "moist_air" + suffix)
    inputs = {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
    verify(
        state("calc_from_rel_hum", "si", inputs)
        == state("calc_from_rel_hum", "si", inputs)
    )
    with pytest.raises(psy.UnknownFunctionError):
        state("sat_vap_pres", "si", {"t_dry_bulb": 20.0})
    with pytest.raises(psy.UnknownVariantError):
        state("calc_from_rel_hum", "bad", inputs)
    with pytest.raises(psy.OutOfRangeError):
        state("calc_from_rel_hum", "si", {**inputs, "rel_hum": 2.0})
    with pytest.raises(TypeError):
        state("calc_from_rel_hum", "si", {"t_dry_bulb": 25.0})
