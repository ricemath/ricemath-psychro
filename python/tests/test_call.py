#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Replay independent Rust results and verify structured input failures."""

import os
import struct
from pathlib import Path

import pytest
import ricemath_psychro as psy

SAMPLE_COUNT = 20


@pytest.mark.parametrize(
    "name",
    ["moist_air_enthalpy", "sat_vap_pres", "t_wet_bulb_from_rel_hum", "calc_from_rel_hum"],
)
@pytest.mark.parametrize("variant", ["si", "ip"])
def test_fixture_bits(name: str, variant: str) -> None:
    """Given Rust fixture bits, when called, then all result and error bits agree."""
    count = 0
    info = psy.functions[name]
    for line in Path(os.environ["RICEMATH_PSYCHRO_FIXTURE_BITS"]).read_text().splitlines():
        if not line.startswith(f"F64 {name} {variant} "):
            continue
        _, _, _, args, code, output, kind, input_name = line.split()
        values = (struct.unpack(">d", bytes.fromhex(x))[0] for x in args.split(","))
        inputs = dict(zip(info.inputs, values, strict=True))
        if int(code):
            with pytest.raises(psy.PsychroError) as caught:
                psy.call(name, variant, inputs)
            error = caught.value
            check(error.code, int(code))
            check(error.kind, kind)
            check(error.input, "" if input_name == "-" else input_name)
            index = info.inputs.index(input_name) + 1 if input_name != "-" else 0
            check(error.status, int(code) + 256 * index)
        else:
            result = psy.call(name, variant, inputs)
            expected = output.split(",")
            if name == "calc_from_rel_hum":
                expected.pop(3)  # Rust state includes rel_hum; the C signature omits it.
            check(tuple(result), info.outputs)
            check([struct.pack(">d", value).hex() for value in result.values()], expected)
        count += 1
        if count == SAMPLE_COUNT:
            break
    check(count, SAMPLE_COUNT)


def test_failures() -> None:
    """Given invalid calls, when dispatched, then each specific error identifies its cause."""
    for name, variant, error in [
        ("x", "si", psy.UnknownFunctionError),
        ("sat_vap_pres", "cgs", psy.UnknownVariantError),
    ]:
        with pytest.raises(error) as caught:
            psy.call(name, variant, {})
        check(caught.value.function, name)
        check(caught.value.variant, variant)
        check(caught.value.code, 100 if name == "x" else 101)
    for inputs in ({}, {"t_dry_bulb": 20, "extra": 1}):
        with pytest.raises(TypeError, match=r"t_dry_bulb|extra"):
            psy.call("sat_vap_pres", "si", inputs)
    for value, error in [(500, psy.OutOfRangeError), (float("nan"), psy.NonFiniteError)]:
        with pytest.raises(error) as caught:
            psy.call("sat_vap_pres", "si", {"t_dry_bulb": value})
        check(caught.value.input, "t_dry_bulb")


def check(actual: object, expected: object) -> None:
    """Report unequal values without relying on optimized-away assertions."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")
