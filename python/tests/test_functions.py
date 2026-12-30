#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Compare every native function and complete state with Rust fixture bits."""

import ast
import inspect
import os
import struct
from collections import defaultdict
from collections.abc import Callable
from dataclasses import FrozenInstanceError, fields
from pathlib import Path

import pyrmathpsychro as psy
import pytest
from test_call import check

SAMPLE_COUNT = 10
STATE_FIELDS = (
    "hum_ratio",
    "t_wet_bulb",
    "t_dew_point",
    "rel_hum",
    "vap_pres",
    "moist_air_enthalpy",
    "moist_air_volume",
    "degree_of_saturation",
)
STATE_NAMES = ("calc_from_rel_hum", "calc_from_t_dew_point", "calc_from_t_wet_bulb")
CASES = [
    (name, variant) for name, info in psy.functions.items() for variant in info.variants
]
Rows = dict[tuple[str, str, str], list[list[str]]]


def fixture_path() -> Path:
    """Require the gate-generated reference file rather than skipping coverage."""
    value = os.environ.get("RICEMATH_PSYCHRO_FIXTURE_BITS")
    if not value:
        pytest.fail(
            "RICEMATH_PSYCHRO_FIXTURE_BITS must name the Rust fixture bits file"
        )
    return Path(value)


@pytest.fixture(scope="module")
def rows() -> Rows:
    """Read the generated reference once for all parameterized tests."""
    result: Rows = defaultdict(list)
    for line in fixture_path().read_text().splitlines():
        if line.startswith(("F64 ", "F32 ")):
            precision, name, variant, *tail = line.split()
            result[precision, name, variant].append(tail)
    return result


def unpack(bits: str, precision: str) -> list[float]:
    """Decode the hexadecimal IEEE values emitted by Rust."""
    return [
        struct.unpack(">d" if precision == "F64" else ">f", bytes.fromhex(x))[0]
        for x in bits.split(",")
    ]


def pack(value: float, precision: str) -> str:
    """Recover the exact bits returned by ctypes."""
    if precision == "F32":
        check(value, struct.unpack("<f", struct.pack("<f", value))[0])
    return struct.pack(">d" if precision == "F64" else ">f", value).hex()


def check_error(
    error: psy.PsychroError, row: list[str], name: str, variant: str
) -> None:
    """Match the portable code, encoded input index, kind and exception class."""
    _, code, _, kind, input_name = row
    expected_input = "" if input_name == "-" else input_name
    index = psy.functions[name].inputs.index(input_name) + 1 if expected_input else 0
    check(error.code, int(code))
    check(error.status, int(code) + 256 * index)
    check(error.kind, kind)
    check(error.input, expected_input)
    check((error.function, error.variant), (name, variant))
    check(
        type(error) is getattr(psy, kind.title().replace("_", "") + "Error"),
        expected=True,
    )


@pytest.mark.parametrize(("name", "variant"), CASES)
@pytest.mark.parametrize("precision", ["F64", "F32"])
def test_fixture_bits(rows: Rows, name: str, variant: str, precision: str) -> None:
    """Given every signature, when sampled, then Rust status and all output bits agree."""
    samples = rows[precision, name, variant][:SAMPLE_COUNT]
    check(len(samples), SAMPLE_COUNT)
    info = psy.functions[name]
    invoke = psy.call if precision == "F64" else psy.call32
    for index, row in enumerate(samples):
        # Feed original binary64 inputs to also prove the binary32 input rounding.
        values = unpack(rows["F64", name, variant][index][0], "F64")
        inputs = dict(zip(info.inputs, values, strict=True))
        if int(row[1]):
            with pytest.raises(psy.PsychroError) as caught:
                invoke(name, variant, inputs)
            check_error(caught.value, row, name, variant)
        else:
            result = invoke(name, variant, inputs)
            output_names = STATE_FIELDS if name in STATE_NAMES else info.outputs
            expected = dict(zip(output_names, row[2].split(","), strict=True))
            check(tuple(result), info.outputs)
            check(
                {key: pack(value, precision) for key, value in result.items()},
                {key: expected[key] for key in info.outputs},
            )


@pytest.mark.parametrize("name", STATE_NAMES)
@pytest.mark.parametrize("variant", ["si", "ip"])
@pytest.mark.parametrize("precision", ["F64", "F32"])
def test_states(rows: Rows, name: str, variant: str, precision: str) -> None:
    """Given state fixtures, when wrapped, then all eight fields retain Rust bits."""
    invoke = psy.moist_air if precision == "F64" else psy.moist_air32
    state_type = psy.MoistAir if precision == "F64" else psy.MoistAir32
    successes = 0
    for index, row in enumerate(rows[precision, name, variant]):
        inputs = dict(
            zip(
                psy.functions[name].inputs,
                unpack(rows["F64", name, variant][index][0], "F64"),
                strict=True,
            ),
        )
        if int(row[1]):
            with pytest.raises(psy.PsychroError) as caught:
                invoke(name, variant, inputs)
            check_error(caught.value, row, name, variant)
            continue
        state = invoke(name, variant, inputs)
        check(type(state) is state_type, expected=True)
        check(tuple(field.name for field in fields(state)), STATE_FIELDS)
        check(
            [pack(getattr(state, field), precision) for field in STATE_FIELDS],
            row[2].split(","),
        )
        with pytest.raises(FrozenInstanceError):
            state.hum_ratio = 0
        successes += 1
    check(successes >= SAMPLE_COUNT, expected=True)


def test_f32_errors(rows: Rows) -> None:
    """Given error fixtures, when called in f32, then every available error kind agrees."""
    seen = set()
    for name, variant in CASES:
        for row, row64 in zip(
            rows["F32", name, variant], rows["F64", name, variant], strict=True
        ):
            if not int(row[1]):
                continue
            inputs = dict(
                zip(psy.functions[name].inputs, unpack(row[0], "F32"), strict=True)
            )
            with pytest.raises(psy.PsychroError) as caught:
                psy.call32(name, variant, inputs)
            check_error(caught.value, row, name, variant)
            seen.add(row[3])
            if row[1:2] + row[3:] == row64[1:2] + row64[3:]:
                inputs64 = dict(
                    zip(
                        psy.functions[name].inputs, unpack(row64[0], "F64"), strict=True
                    ),
                )
                with pytest.raises(psy.PsychroError) as caught64:
                    psy.call(name, variant, inputs64)
                check(caught.value.input, caught64.value.input)
    check({"out_of_range", "inconsistent_inputs", "non_finite"} <= seen, expected=True)


def test_missing_fixture_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no reference variable, when loading fixtures, then fail with its name."""
    monkeypatch.delenv("RICEMATH_PSYCHRO_FIXTURE_BITS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_PSYCHRO_FIXTURE_BITS"):
        fixture_path()


@pytest.mark.parametrize("invoke", [psy.call32, psy.moist_air, psy.moist_air32])
def test_dispatch_errors(invoke: Callable[..., object]) -> None:
    """Given unknown names or variants, when dispatched, then preserve public errors."""
    with pytest.raises(psy.UnknownFunctionError):
        invoke("missing", "si", {})
    if invoke is not psy.call32:
        with pytest.raises(psy.UnknownFunctionError):
            invoke("sat_vap_pres", "si", {"t_dry_bulb": 20})
    name = "calc_from_rel_hum"
    with pytest.raises(psy.UnknownVariantError):
        invoke(name, "cgs", {})
    for inputs in ({}, {"extra": 0}):
        with pytest.raises(TypeError, match="missing inputs"):
            invoke(name, "si", inputs)


def test_state_stubs() -> None:
    """Given state stubs, when inspected, then constructor fields match runtime types."""
    path = Path(psy.__file__).with_name("__init__.pyi")
    classes = {
        node.name: node
        for node in ast.parse(path.read_text()).body
        if isinstance(node, ast.ClassDef)
    }
    for state_type in (psy.MoistAir, psy.MoistAir32):
        annotations = [
            node.target.id
            for node in classes[state_type.__name__].body
            if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
        ]
        check(tuple(annotations), STATE_FIELDS)
        check(tuple(inspect.signature(state_type).parameters), STATE_FIELDS)
