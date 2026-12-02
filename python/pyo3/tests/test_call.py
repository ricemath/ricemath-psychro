#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Compare sampled fixture calls against the independent ctypes binding path."""

import os
import struct
from collections import Counter
from pathlib import Path

import pytest
import ricemath_psychro as reference
import ricemath_psychro_pyo3 as psy

SAMPLE_COUNT = 20


def test_fixture_calls() -> None:
    """Given each function's fixtures, when both bindings call, then bits and errors agree."""
    seen = Counter()
    for line in Path(os.environ["RICEMATH_PSYCHRO_FIXTURE_BITS"]).read_text().splitlines():
        if not line.startswith(("F64 ", "F32 ")):
            continue
        precision, name, variant, bits, code, outputs, kind, input_name = line.split()
        key = (precision, name, variant)
        if seen[key] >= SAMPLE_COUNT:
            continue
        seen[key] += 1
        scalar = ">d" if precision == "F64" else ">f"
        values = [struct.unpack(scalar, bytes.fromhex(x))[0] for x in bits.split(",")]
        inputs = dict(zip(psy.functions[name].inputs, values, strict=True))
        invoke = "call" if precision == "F64" else "call32"
        if int(code):
            errors = []
            for module in (reference, psy):
                with pytest.raises(module.PsychroError) as caught:
                    getattr(module, invoke)(name, variant, inputs)
                error = caught.value
                errors.append(
                    (
                        type(error).__name__,
                        error.status,
                        error.code,
                        error.kind,
                        error.input,
                        error.function,
                        error.variant,
                        str(error),
                    )
                )
            check(errors[0] == errors[1])
            check(errors[1][2:5] == (int(code), kind, "" if input_name == "-" else input_name))
        else:
            actual = getattr(psy, invoke)(name, variant, inputs)
            expected = dict(zip(psy.functions[name].outputs, outputs.split(","), strict=True))
            check({k: struct.pack(scalar, v).hex() for k, v in actual.items()} == expected)
            other = getattr(reference, invoke)(name, variant, inputs)
            check({k: struct.pack(scalar, actual[k]).hex() for k in other} == {
                k: struct.pack(scalar, v).hex() for k, v in other.items()
            })
    assert set(seen) == {
        (p, n, v) for p in ("F64", "F32") for n in psy.names for v in psy.functions[n].variants
    check(set(seen) == {
        (p, n, v) for p in ("F64", "F32") for n in psy.names for v in psy.functions[n].variants
    })
    check(all(count == SAMPLE_COUNT for count in seen.values()))
@pytest.mark.parametrize("invoke", ["call", "call32"])
def test_invalid_calls(invoke: str) -> None:
    """Given bad names, variants or keys, when called, then ctypes exception contracts hold."""
    for name, variant, inputs in (
        ("unknown", "si", {}),
        ("sat_vap_pres", "bad", {}),
        ("sat_vap_pres", "si", {}),
        ("sat_vap_pres", "si", {"t_dry_bulb": 20, "extra": 0}),
    ):
        errors = []
        for module in (reference, psy):
            with pytest.raises((module.PsychroError, TypeError)) as caught:
                getattr(module, invoke)(name, variant, inputs)
            error = caught.value
            errors.append((type(error).__name__, getattr(error, "status", None)))
        assert errors[0] == errors[1]
        check(errors[0] == errors[1])


def check(condition: bool) -> None:
    """Fail explicitly when a contract differs."""
    if not condition:
        raise AssertionError("binding contract differs")
