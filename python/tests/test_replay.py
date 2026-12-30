#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Replay every native fixture line through the ctypes package and compare all bits."""

import os
import struct
import subprocess
import sys
from collections import Counter
from pathlib import Path

import pyrmathpsychro as psy
import pytest
from test_call import check

VARIABLE = "RICEMATH_PSYCHRO_FIXTURE_BITS"
MAX_REPORTED = 20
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
WIDE = {"F64": ("<Q", "<d", 16), "F32": ("<I", "<f", 8)}


def read_lines() -> list[str]:
    """Return the lines of the reference file; fail when it is not named."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"{VARIABLE} must name the Rust fixture bits file")
    return Path(value).read_text().splitlines()


def decode(bits: str, precision: str) -> float:
    """Decode hexadecimal bits into the exact float."""
    integer, real, _ = WIDE[precision]
    return float(struct.unpack(real, struct.pack(integer, int(bits, 16)))[0])


def encode(value: float, precision: str) -> str:
    """Encode a float as the hexadecimal bits Rust prints."""
    integer, real, width = WIDE[precision]
    return f"{struct.unpack(integer, struct.pack(real, value))[0]:0{width}x}"


def check_error(parts: list[str], inputs: dict[str, float], runs: tuple) -> list[str]:
    """Return the differences for a line that holds a native error."""
    _, name, variant, _, code, _, kind, input_name = parts
    error_type = getattr(psy, kind.title().replace("_", "") + "Error", None)
    want = (error_type, int(code), kind, "" if input_name == "-" else input_name)
    diffs: list[str] = []
    for run in runs:
        try:
            run(name, variant, inputs)
        except psy.PsychroError as error:
            got = (type(error), error.code, error.kind, error.input)
            if got != want:
                diffs.append(f"error native {want}, package {got}")
        else:
            diffs.append(f"native error code {code}, package returned a value")
    return diffs


def check_values(parts: list[str], inputs: dict[str, float], runs: tuple) -> list[str]:
    """Return the differences between native output bits and the package bits."""
    precision, name, variant, _, _, outs, _, _ = parts
    info = psy.functions[name]
    names = STATE_FIELDS if name in STATE_NAMES else info.outputs
    want_bits = outs.split(",")
    if len(names) != len(want_bits):
        return [f"{len(want_bits)} native outputs, {len(names)} names"]
    want_map = dict(zip(names, want_bits, strict=True))
    got_map: dict[str, str] = {}
    try:
        got_map.update(
            {
                k: encode(v, precision)
                for k, v in runs[0](name, variant, inputs).items()
            },
        )
        if len(runs) > 1:
            full = runs[1](name, variant, inputs)
            got_map.update(
                {k: encode(getattr(full, k), precision) for k in STATE_FIELDS},
            )
    except psy.PsychroError as error:
        return [f"native code 0, package raised {error.kind}"]
    return [
        f"output {key} native {want_map[key]}, package {value}"
        for key, value in got_map.items()
        if value != want_map[key]
    ]


def replay(parts: list[str], diffs: list[str]) -> None:
    """Replay one parsed line and append each difference found."""
    precision, name, variant, bits, code, _, _, _ = parts
    tag = f"{name} {variant} {precision} inputs {bits}"
    if name not in psy.functions or variant not in psy.functions[name].variants:
        diffs.append(f"{tag}: function or variant missing from the package")
        return
    info = psy.functions[name]
    values = [decode(x, precision) for x in bits.split(",")]
    if len(values) != len(info.inputs):
        diffs.append(f"{tag}: {len(values)} inputs, package takes {len(info.inputs)}")
        return
    inputs = dict(zip(info.inputs, values, strict=True))
    wide = precision == "F64"
    invoke = psy.call if wide else psy.call32
    state = psy.moist_air if wide else psy.moist_air32
    runs = (invoke, state) if name in STATE_NAMES else (invoke,)
    found = (
        check_error(parts, inputs, runs)
        if int(code) != 0
        else check_values(parts, inputs, runs)
    )
    diffs.extend(f"{tag}: {item}" for item in found)


END_FIELDS = 2
ROW_FIELDS = 8


def parse(lines: list[str]) -> tuple[list[list[str]], list[str]]:
    """Split the lines into replay rows and format faults."""
    rows: list[list[str]] = []
    faults: list[str] = []
    end = None
    for line in lines:
        parts = line.split(" ")
        if parts[0] == "END" and len(parts) == END_FIELDS and parts[1].isdigit():
            end = int(parts[1])
        elif parts[0] in WIDE and len(parts) == ROW_FIELDS:
            rows.append(parts)
        elif line:
            faults.append(f"unknown line: {line[:80]}")
    if end is None:
        faults.append("no END line")
    elif end != len(rows):
        faults.append(f"END says {end}, {len(rows)} lines read")
    return rows, faults


def test_every_fixture_line_equal_bits() -> None:
    """Given the fixture bits, when replayed, then code, kind, input and bits all agree."""
    rows, diffs = parse(read_lines())
    seen = set()
    for parts in rows:
        seen.add(parts[1])
        replay(parts, diffs)
    diffs.extend(
        f"{name}: function has no line" for name in psy.functions if name not in seen
    )
    if diffs:
        shown = "\n".join(diffs[:MAX_REPORTED])
        pytest.fail(f"{len(diffs)} difference(s), first {MAX_REPORTED}:\n{shown}")


def test_file_is_required() -> None:
    """Given the variable unset, when the replay module runs, then it fails naming it."""
    env = {key: value for key, value in os.environ.items() if key != VARIABLE}
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    here = str(Path(__file__).resolve().parent)
    env["PYTHONPATH"] = os.pathsep.join(
        [here, *filter(None, [env.get("PYTHONPATH")])],
    )
    done = subprocess.run(
        [sys.executable, "-c", "import test_replay; test_replay.read_lines()"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    check(done.returncode != 0, expected=True)
    check(VARIABLE in done.stdout + done.stderr, expected=True)


def test_parse_reports_faults() -> None:
    """Given a wrong END count or a stray line, when parsed, then the fault is named."""
    _, faults = parse(["F64 f si 00,00 0 - - -", "END 5", "junk"])
    check(any("END says 5, 1" in fault for fault in faults), expected=True)
    check(any("unknown line" in fault for fault in faults), expected=True)


def test_replay_counts() -> None:
    """Given the fixture bits, when counted, then print the F64, F32 and error counts."""
    rows, _ = parse(read_lines())
    count = Counter(row[0] for row in rows)
    errors = sum(1 for row in rows if row[4] != "0")
    sys.stdout.write(
        f"replay counts: F64 {count['F64']}, F32 {count['F32']}, error lines {errors}\n",
    )
    check(count["F64"] > 0 and count["F32"] > 0, expected=True)
