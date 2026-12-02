"""Replay independent Rust results and verify structured input failures."""

import os
import struct
from pathlib import Path

import pytest
import ricemath_psychro as psy


@pytest.mark.parametrize(
    "name", ("moist_air_enthalpy", "sat_vap_pres", "t_wet_bulb_from_rel_hum", "calc_from_rel_hum")
)
@pytest.mark.parametrize("variant", ("si", "ip"))
def test_fixture_bits(name: str, variant: str) -> None:
    """Given Rust fixture bits, when called, then all result and error bits agree."""
    count = 0
    info = psy.functions[name]
    for line in Path(os.environ["RICEMATH_PSYCHRO_FIXTURE_BITS"]).read_text().splitlines():
        if not line.startswith(f"F64 {name} {variant} "):
            continue
        _, _, _, args, code, output, kind, input_name = line.split()
        values = [struct.unpack(">d", bytes.fromhex(x))[0] for x in args.split(",")]
        inputs = dict(zip(info.inputs, values, strict=True))
        if int(code):
            with pytest.raises(psy.PsychroError) as caught:
                psy.call(name, variant, inputs)
            error = caught.value
            assert error.code == int(code)
            assert error.kind == kind
            assert error.input == ("" if input_name == "-" else input_name)
            index = info.inputs.index(input_name) + 1 if input_name != "-" else 0
            assert error.status == int(code) + 256 * index
        else:
            result = psy.call(name, variant, inputs)
            assert tuple(result) == info.outputs
            assert [struct.pack(">d", value).hex() for value in result.values()] == output.split(
                ","
            )
        count += 1
        if count == 20:
            break
    assert count == 20


@pytest.mark.parametrize(
    ("name", "variant", "inputs", "error", "match"),
    (
        ("x", "si", {}, psy.UnknownFunctionError, "unknown_function"),
        ("sat_vap_pres", "cgs", {}, psy.UnknownVariantError, "unknown_variant"),
        ("sat_vap_pres", "si", {}, TypeError, "t_dry_bulb"),
        ("sat_vap_pres", "si", {"t_dry_bulb": 20, "extra": 1}, TypeError, "extra"),
        ("sat_vap_pres", "si", {"t_dry_bulb": 500}, psy.OutOfRangeError, "t_dry_bulb"),
        ("sat_vap_pres", "si", {"t_dry_bulb": float("nan")}, psy.NonFiniteError, "t_dry_bulb"),
    ),
)
def test_failures(
    name: str, variant: str, inputs: dict[str, float], error: type[Exception], match: str
) -> None:
    """Given invalid inputs, when dispatched, then the specific error identifies the cause."""
    with pytest.raises(error, match=match) as caught:
        psy.call(name, variant, inputs)
    if isinstance(caught.value, psy.PsychroError):
        assert caught.value.function == name
        assert caught.value.variant == variant
        assert caught.value.input == ("t_dry_bulb" if name != "x" and variant == "si" else "")
