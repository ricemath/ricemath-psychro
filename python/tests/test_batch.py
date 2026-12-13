#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Compare the batch functions of the public package with its scalar calls."""

import math
import struct
from array import array

import pyrmathpsychro as psy
import pytest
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
        inputs = {k: array(code, [v[i] for v in lanes]) for i, k in enumerate(info.inputs)}
        out = {k: array(code, [0.0] * len(lanes)) for k in info.outputs}
        status = array("i", [-1] * len(lanes))
        batch(name, variant, inputs, out, status)
        for lane, values in enumerate(lanes):
            try:
                want = scalar(name, variant, dict(zip(info.inputs, values, strict=True)))
            except psy.PsychroError as error:
                check(status[lane], error.status)
                check(all(math.isnan(out[k][lane]) for k in info.outputs), expected=True)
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
    ["missing", "extra", "input_length", "status_length", "strided", "readonly", "format"],
)
def test_invalid_buffers_write_nothing(fault: str) -> None:
    """Given invalid buffers, when batched, then an error is raised and nothing is written."""
    result, status = array("d", [-1.0, -1.0]), array("i", [-1, -1])
    inputs: dict[str, object] = {"t_dry_bulb": array("d", [20.0, 21.0])}
    out: dict[str, object] = {"sat_vap_pres": result}
    statuses: object = status
    error: type[Exception] = BufferError
    if fault in {"missing", "extra"}:
        inputs = {} if fault == "missing" else inputs | {"extra": array("d", [0.0, 0.0])}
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
    inputs, out = {"t_dry_bulb": array("d", [1.0, 2.0])}, {"sat_vap_pres": array("d", [0.0])}
    with pytest.raises(psy.LengthMismatchError) as caught:
        psy.call_batch("sat_vap_pres", "si", inputs, out, array("i", [0, 0]))
    error = caught.value
    check((error.argument, error.expected, error.found), ("sat_vap_pres", 2, 1))
    check((error.kind, error.code, error.function), ("length_mismatch", 102, "sat_vap_pres"))
