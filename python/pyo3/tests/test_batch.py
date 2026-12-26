#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check batch calls against the scalar calls, bit for bit."""

import math
import os
import struct
from array import array
from collections.abc import Callable
from pathlib import Path

import pytest
from pyrmathpsychro import _native_pyo3 as psy
from test_call import verify

SIMD = (
    "moist_air_enthalpy",
    "t_dry_bulb_from_enthalpy_and_hum_ratio",
    "moist_air_volume",
    "moist_air_density",
    "dry_air_density",
    "hum_ratio_from_vap_pres",
)
LANE_COUNTS = (0, 1, 63, 64, 65)
LINES = 200
RANGES = {
    "t_dry_bulb": (-20.0, 60.0),
    "hum_ratio": (0.0, 0.03),
    "pressure": (80000.0, 110000.0),
    "enthalpy": (0.0, 120000.0),
    "vap_pres": (100.0, 5000.0),
}
Wrap = Callable[[array], object]


def same(left: float, right: float, code: str) -> bool:
    """Compare two values bit for bit, treating NaNs alike."""
    if math.isnan(left) or math.isnan(right):
        return math.isnan(left) and math.isnan(right)
    return struct.pack(code, left) == struct.pack(code, right)


def sample() -> dict[tuple[str, str, str], list[list[float]]]:
    """Read the first fixture-bits inputs of each function and variant."""
    found: dict[tuple[str, str, str], list[list[float]]] = {}
    for line in (
        Path(os.environ["RICEMATH_PSYCHRO_FIXTURE_BITS"]).read_text().splitlines()
    ):
        if not line.startswith(("F64 ", "F32 ")):
            continue
        precision, name, variant, text, *_ = line.split()
        rows = found.setdefault((precision, name, variant), [])
        if len(rows) < LINES:
            code = ">d" if precision == "F64" else ">f"
            rows.append(
                [struct.unpack(code, bytes.fromhex(x))[0] for x in text.split(",")]
            )
    return found


def run(
    precision: str, name: str, variant: str, rows: list[list[float]], wrap: Wrap
) -> None:
    """Run one batch and compare each lane with the scalar call."""
    wide = precision == "F64"
    code = "d" if wide else "f"
    info = psy.functions[name]
    scalar = psy.call if wide else psy.call32
    batch = psy.call_batch if wide else psy.call32_batch
    columns = {k: array(code, [r[i] for r in rows]) for i, k in enumerate(info.inputs)}
    outs = {k: array(code, [0.0] * len(rows)) for k in info.outputs}
    status = array("i", [-1] * len(rows))
    batch(
        name,
        variant,
        {k: wrap(v) for k, v in columns.items()},
        {k: wrap(v) for k, v in outs.items()},
        wrap(status),
    )
    for lane, row in enumerate(rows):
        inputs = dict(zip(info.inputs, row, strict=True))
        try:
            expected = scalar(name, variant, inputs)
        except psy.PsychroError as error:
            verify(status[lane] == error.status)
            verify(all(math.isnan(outs[k][lane]) for k in info.outputs))
        else:
            verify(status[lane] == 0)
            verify(all(same(outs[k][lane], v, code) for k, v in expected.items()))


@pytest.mark.parametrize("wrap", [lambda a: a, memoryview])
def test_fixture_lanes(wrap: Wrap) -> None:
    """Given fixture lanes of every function, when batched, then lanes equal the scalar call."""
    for (precision, name, variant), rows in sample().items():
        run(precision, name, variant, rows, wrap)
        for count in LANE_COUNTS:
            run(precision, name, variant, (rows * 2)[:count], wrap)


def test_simd_generated_lanes() -> None:
    """Given 10 000 generated lanes, when the six SIMD functions run, then lanes equal call."""
    verify(isinstance(psy.batch_kernel(), str) and bool(psy.batch_kernel()))
    for name in SIMD:
        info = psy.functions[name]
        rows = [
            [
                low + (high - low) * ((i * 7919) % 10_000) / 9999
                for low, high in (RANGES[k] for k in info.inputs)
            ]
            for i in range(10_000)
        ]
        for precision in ("F64", "F32"):
            run(precision, name, "si", rows, lambda a: a)


def test_batch_errors() -> None:
    """Given bad buffers or keys, when batched, then errors are raised and nothing is written."""
    inputs = {"t_dry_bulb": array("d", [20.0, 21.0])}
    out = {"sat_vap_pres": array("d", [-1.0, -1.0])}
    status = array("i", [-1, -1])
    with pytest.raises(TypeError):
        psy.call_batch("sat_vap_pres", "si", {}, out, status)
    short = {"sat_vap_pres": array("d", [-1.0])}
    with pytest.raises(psy.LengthMismatchError) as caught:
        psy.call_batch("sat_vap_pres", "si", inputs, short, status)
    verify(caught.value.argument == "sat_vap_pres")
    verify((caught.value.expected, caught.value.found) == (2, 1))
    verify(short["sat_vap_pres"].tolist() == [-1.0])
    with pytest.raises(BufferError):
        psy.call_batch(
            "sat_vap_pres", "si", inputs, {"sat_vap_pres": bytes(16)}, status
        )
    readonly = memoryview(out["sat_vap_pres"]).toreadonly()
    with pytest.raises(BufferError):
        psy.call_batch("sat_vap_pres", "si", inputs, {"sat_vap_pres": readonly}, status)
    with pytest.raises(BufferError):
        psy.call32_batch("sat_vap_pres", "si", inputs, out, status)
    verify(out["sat_vap_pres"].tolist() == [-1.0, -1.0])
    verify(status.tolist() == [-1, -1])


@pytest.mark.parametrize("code", ["d", "f"])
@pytest.mark.parametrize(
    "fault",
    [
        "missing",
        "extra",
        "input_length",
        "status_length",
        "strided",
        "readonly",
        "format",
    ],
)
def test_invalid_buffers_write_nothing(code: str, fault: str) -> None:
    """Given invalid buffers, when either precision runs, then validation writes nothing."""
    values = array(code, [20.0, 21.0])
    result = array(code, [-1.0, -1.0])
    status = array("i", [-1, -1])
    inputs = {"t_dry_bulb": memoryview(values)}
    out = {"sat_vap_pres": memoryview(result)}
    statuses = memoryview(status)
    error = BufferError
    if fault in {"missing", "extra"}:
        inputs = {} if fault == "missing" else inputs | {"extra": memoryview(values)}
        error = TypeError
    elif fault in {"input_length", "status_length"}:
        if fault == "input_length":
            inputs["t_dry_bulb"] = memoryview(values)[:1]
        else:
            statuses = statuses[:1]
        error = psy.LengthMismatchError
    elif fault == "strided":
        inputs["t_dry_bulb"] = memoryview(array(code, [20.0] * 4))[::2]
    elif fault == "readonly":
        statuses = statuses.toreadonly()
    else:
        inputs["t_dry_bulb"] = memoryview(array("i", [20, 21]))
    batch = psy.call_batch if code == "d" else psy.call32_batch
    with pytest.raises(error):
        batch("sat_vap_pres", "si", inputs, out, statuses)
    verify(result.tolist() == [-1.0, -1.0] and status.tolist() == [-1, -1])
