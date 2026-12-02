# Copyright (c) 2026 ricemath contributors
"""Replay every native fixture line through the ctypes package and compare all bits."""

import os
import struct
import subprocess
import sys
from collections import Counter
from pathlib import Path

import pytest
import ricemath_psychro as psy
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


def to_float(hex_bits: str, precision: str) -> float:
    """Decode hexadecimal bits into the exact Python float."""
    integer, real, _ = WIDE[precision]
    return struct.unpack(real, struct.pack(integer, int(hex_bits, 16)))[0]


def to_hex(value: float, precision: str) -> str:
    """Encode a float as the hexadecimal bits Rust prints."""
    integer, real, width = WIDE[precision]
    return f"{struct.unpack(integer, struct.pack(real, value))[0]:0{width}x}"


def expected_names(name: str) -> tuple[str, ...]:
    """Name the outputs of one line, as the shared table lists them."""
    return STATE_FIELDS if name in STATE_NAMES else psy.functions[name].outputs


def error_class(kind: str) -> type | None:
    """Return the package exception class of an error kind."""
    return getattr(psy, kind.title().replace("_", "") + "Error", None)


def replay_error(
    tag: str,
    call: tuple[str, str, dict[str, float], bool],
    native: tuple[str, str, str],
    diffs: list[str],
) -> None:
    """Check that the package raises the native error class, code, kind and input."""
    name, variant, inputs, wide = call
    code, kind, input_name = native
    invoke = psy.call if wide else psy.call32
    state = psy.moist_air if wide else psy.moist_air32
    for run in (invoke, state) if name in STATE_NAMES else (invoke,):
        try:
            run(name, variant, inputs)
        except psy.PsychroError as error:
            want_input = "" if input_name == "-" else input_name
            got = (type(error), error.code, error.kind, error.input)
            want = (error_class(kind), int(code), kind, want_input)
            if got != want:
                diffs.append(f"{tag}: error native {want}, package {got}")
        else:
            diffs.append(f"{tag}: native error code {code}, package returned a value")


def replay(parts: list[str], diffs: list[str]) -> None:
    """Replay one parsed line and append each difference found."""
    precision, name, variant, bits, code, outs, kind, input_name = parts
    tag = f"{name} {variant} {precision} inputs {bits}"
    if name not in psy.functions or variant not in psy.functions[name].variants:
        diffs.append(f"{tag}: function or variant missing from the package")
        return
    info = psy.functions[name]
    values = [to_float(x, precision) for x in bits.split(",")]
    if len(values) != len(info.inputs):
        diffs.append(f"{tag}: {len(values)} inputs, package takes {len(info.inputs)}")
        return
    inputs = dict(zip(info.inputs, values, strict=True))
    wide = precision == "F64"
    invoke = psy.call if wide else psy.call32
    state = psy.moist_air if wide else psy.moist_air32
    if int(code) != 0:
        replay_error(tag, (name, variant, inputs, wide), (code, kind, input_name), diffs)
        return
    names = expected_names(name)
    want_bits = outs.split(",")
    if len(names) != len(want_bits):
        diffs.append(f"{tag}: {len(want_bits)} native outputs, {len(names)} names")
        return
    want = dict(zip(names, want_bits, strict=True))
    try:
        result = invoke(name, variant, inputs)
        got = {key: to_hex(value, precision) for key, value in result.items()}
        if name in STATE_NAMES:
            full = state(name, variant, inputs)
            got_state = {key: to_hex(getattr(full, key), precision) for key in STATE_FIELDS}
            diffs.extend(
                f"{tag}: state {key} native {want[key]}, package {got_state[key]}"
                for key in STATE_FIELDS
                if got_state[key] != want[key]
            )
    except psy.PsychroError as error:
        diffs.append(f"{tag}: native code 0, package raised {error.kind}")
        return
    diffs.extend(
        f"{tag}: output {key} native {want[key]}, package {value}"
        for key, value in got.items()
        if value != want[key]
    )


def parse(lines: list[str]) -> tuple[list[list[str]], list[str]]:
    """Split the lines into replay rows and format faults."""
    rows: list[list[str]] = []
    faults: list[str] = []
    end = None
    for line in lines:
        parts = line.split(" ")
        if parts[0] == "END" and len(parts) == 2 and parts[1].isdigit():
            end = int(parts[1])
        elif parts[0] in WIDE and len(parts) == 8:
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
    diffs.extend(f"{name}: function has no line" for name in psy.functions if name not in seen)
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
    print(f"replay counts: F64 {count['F64']}, F32 {count['F32']}, error lines {errors}")
    check(count["F64"] > 0 and count["F32"] > 0, expected=True)
