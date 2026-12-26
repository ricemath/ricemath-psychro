#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Compare the batch functions of the public package with its scalar calls."""

import math
import runpy
import struct
from array import array
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import pyrmathpsychro as psy
import pytest
from pyrmathpsychro import _batch
from test_call import check
from test_replay import decode, parse, read_lines

SAMPLE_COUNT = 20


@pytest.mark.parametrize("precision", ["F64", "F32"])
def test_lanes_equal_scalar_calls(precision: str) -> None:
    """Given fixture rows, when batched, then each lane has the bits and status of its call."""
    code = "d" if precision == "F64" else "f"
    scalar = psy.call if precision == "F64" else psy.call32
    batch = psy.call_batch if precision == "F64" else psy.call32_batch
    groups: dict[tuple[str, str], list[list[float]]] = {}
    for row in parse(read_lines())[0]:
        lanes = groups.setdefault((row[1], row[2]), [])
        if row[0] == precision and (len(lanes) < SAMPLE_COUNT or row[4] != "0"):
            lanes.append([decode(bits, precision) for bits in row[3].split(",")])
    check({name for name, _ in groups}, set(psy.names))
    for (name, variant), lanes in groups.items():
        info = psy.functions[name]
        inputs = {
            k: array(code, [v[i] for v in lanes]) for i, k in enumerate(info.inputs)
        }
        out = {k: array(code, [0.0] * len(lanes)) for k in info.outputs}
        status = array("i", [-1] * len(lanes))
        batch(name, variant, inputs, out, status)
        for lane, values in enumerate(lanes):
            try:
                want = scalar(
                    name, variant, dict(zip(info.inputs, values, strict=True))
                )
            except psy.PsychroError as error:
                check(status[lane], error.status)
                check(
                    all(math.isnan(out[k][lane]) for k in info.outputs), expected=True
                )
            else:
                check(status[lane], 0)
                got = {k: struct.pack(code, out[k][lane]) for k in info.outputs}
                check(got, {k: struct.pack(code, v) for k, v in want.items()})


def test_empty_buffers() -> None:
    """Given empty buffers, when batched, then the call succeeds."""
    inputs, out = {"t_dry_bulb": array("d")}, {"sat_vap_pres": array("d")}
    psy.call_batch("sat_vap_pres", "si", inputs, out, array("i"))
    check(len(out["sat_vap_pres"]), 0)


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
def test_invalid_buffers_write_nothing(fault: str) -> None:
    """Given invalid buffers, when batched, then an error is raised and nothing is written."""
    result, status = array("d", [-1.0, -1.0]), array("i", [-1, -1])
    inputs: dict[str, object] = {"t_dry_bulb": array("d", [20.0, 21.0])}
    out: dict[str, Any] = {"sat_vap_pres": result}
    statuses: object = status
    error: type[Exception] = BufferError
    if fault in {"missing", "extra"}:
        inputs = (
            {} if fault == "missing" else inputs | {"extra": array("d", [0.0, 0.0])}
        )
        error = TypeError
    elif fault == "input_length":
        inputs["t_dry_bulb"], error = array("d", [20.0]), psy.LengthMismatchError
    elif fault == "status_length":
        statuses, error = array("i", [-1]), psy.LengthMismatchError
    elif fault == "strided":
        inputs["t_dry_bulb"] = memoryview(array("d", [20.0] * 4))[::2]
    elif fault == "readonly":
        out["sat_vap_pres"] = memoryview(result).toreadonly()
    else:
        inputs["t_dry_bulb"] = array("f", [20.0, 21.0])
    with pytest.raises(error):
        psy.call_batch("sat_vap_pres", "si", inputs, out, statuses)
    check((result.tolist(), status.tolist()), ([-1.0, -1.0], [-1, -1]))


def test_length_error_names_the_buffer() -> None:
    """Given a short output, when batched, then the error names it and both lengths."""
    inputs, out = (
        {"t_dry_bulb": array("d", [1.0, 2.0])},
        {"sat_vap_pres": array("d", [0.0])},
    )
    with pytest.raises(psy.LengthMismatchError) as caught:
        psy.call_batch("sat_vap_pres", "si", inputs, out, array("i", [0, 0]))
    error = caught.value
    check((error.argument, error.expected, error.found), ("sat_vap_pres", 2, 1))
    check(
        (error.kind, error.code, error.function),
        ("length_mismatch", 102, "sat_vap_pres"),
    )


@pytest.mark.parametrize("code", ["d", "f"])
def test_pilot_one_c_call_with_overlapping_readonly_input(
    code: str,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Given overlapping columns, when a pilot runs, then one C call preserves every lane."""
    suffix = "" if code == "d" else "_f32"
    symbol = f"rm_psychro_moist_air_enthalpy_si{suffix}_batch"
    native = getattr(_batch.LIB, symbol)
    calls = []

    def counted(*args: object) -> int:
        calls.append(1)
        return native(*args)

    monkeypatch.setattr(_batch, "LIB", SimpleNamespace(**{symbol: counted}))
    temperatures = array(code, [20.0 + i for i in range(66)])
    temperatures[3] = math.nan
    original = temperatures.tolist()[:-1]
    inputs = {
        "t_dry_bulb": memoryview(temperatures)[:-1].toreadonly(),
        "hum_ratio": array(code, [0.01] * 65),
    }
    out = {"moist_air_enthalpy": memoryview(temperatures)[1:]}
    status = array("i", [-1] * 65)
    run = _batch.call_batch if code == "d" else _batch.call32_batch
    scalar = psy.call if code == "d" else psy.call32
    run("moist_air_enthalpy", "si", inputs, out, status)
    check(calls, [1])
    for lane, temperature in enumerate(original):
        if math.isnan(temperature):
            check(status[lane], 260)
            check(math.isnan(out["moist_air_enthalpy"][lane]), expected=True)
        else:
            expected = scalar(
                "moist_air_enthalpy",
                "si",
                {"t_dry_bulb": temperature, "hum_ratio": 0.01},
            )["moist_air_enthalpy"]
            check(status[lane], 0)
            check(
                struct.pack(code, out["moist_air_enthalpy"][lane]),
                struct.pack(code, expected),
            )


def test_documented_pilot_example(
    capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """Given the Python guide example, when run, then its output equals the printed block."""
    document = (Path(__file__).resolve().parents[2] / "docs/python.md").read_text()
    example = document.split("For `moist_air_enthalpy`,", 1)[1]
    program = example.split("```python\n", 1)[1].split("```", 1)[0]
    path = tmp_path / "example.py"
    path.write_text(program, encoding="utf-8")
    runpy.run_path(str(path))
    expected = example.split("```text\n", 1)[1].split("```", 1)[0]
    check(capsys.readouterr().out, expected)
