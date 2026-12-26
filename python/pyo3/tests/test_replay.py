#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Replay every Rust fixture row through scalar, state and batch bindings."""

import os
import struct
import sys
from array import array
from collections import Counter, defaultdict
from pathlib import Path

import pytest
from pyrmathpsychro import _native_pyo3 as psy
from test_call import verify

VARIABLE = "RICEMATH_PSYCHRO_FIXTURE_BITS"
FORMATS = {"F64": ("d", 16), "F32": ("f", 8)}
MAX_REPORTED = 20
ROW_FIELDS = 8


def read_rows() -> list[list[str]]:
    """Require a complete fixture stream, including its END count."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"{VARIABLE} must name the Rust fixture bits file")
    lines = Path(value).read_text().splitlines()
    rows = [line.split() for line in lines[:-1]]
    verify(bool(lines) and lines[-1].startswith("END "))
    verify(lines[-1].split() == ["END", str(len(rows))])
    verify(all(len(row) == ROW_FIELDS and row[0] in FORMATS for row in rows))
    verify({row[1] for row in rows} == set(psy.names))
    verify({row[0] for row in rows} == set(FORMATS))
    return rows


def report(diffs: list[str]) -> None:
    """Fail with at most twenty detailed differences."""
    if diffs:
        pytest.fail(f"{len(diffs)} difference(s):\n" + "\n".join(diffs[:MAX_REPORTED]))


def tag(row: list[str]) -> str:
    """Identify a row even when the inputs contain non-finite values."""
    precision, name, variant, bits, *_ = row
    return f"{name} {variant} {precision} inputs {bits}"


def test_every_fixture_line_pyo3() -> None:
    """Given every fixture row, when scalar and state calls run, then all bits/errors agree."""
    rows = read_rows()
    diffs = []
    for row in rows:
        precision, name, variant, bits, code, outputs, kind, input_name = row
        info = psy.functions[name]
        inputs = dict(
            zip(
                info.inputs,
                (
                    struct.unpack(">" + FORMATS[precision][0], bytes.fromhex(x))[0]
                    for x in bits.split(",")
                ),
                strict=True,
            ),
        )
        wide = precision == "F64"
        runs = (psy.call if wide else psy.call32,) + (
            (psy.moist_air if wide else psy.moist_air32,)
            if name.startswith("calc_from_")
            else ()
        )
        for invoke in runs:
            try:
                result = invoke(name, variant, inputs)
            except psy.PsychroError as error:
                expected = (int(code), kind, "" if input_name == "-" else input_name)
                actual = (error.code, error.kind, error.input)
                if (
                    actual != expected
                    or type(error).__name__ != kind.title().replace("_", "") + "Error"
                ):
                    diffs.append(f"{tag(row)}: error {actual}, expected {expected}")
            else:
                if code != "0":
                    diffs.append(f"{tag(row)}: expected error {code}, got values")
                    continue
                values = (
                    result
                    if isinstance(result, dict)
                    else {k: getattr(result, k) for k in info.outputs}
                )
                actual = [
                    struct.pack(">" + FORMATS[precision][0], values[k]).hex()
                    for k in info.outputs
                ]
                if actual != outputs.split(","):
                    diffs.append(f"{tag(row)}: outputs {actual}, expected {outputs}")
    counts = Counter(row[0] for row in rows)
    sys.stdout.write(
        f"replay counts: {dict(counts)}, errors {sum(row[4] != '0' for row in rows)}\n",
    )
    report(diffs)


def test_every_fixture_line_batch() -> None:
    """Given rows grouped by function/variant, when batched, then every status and bit agrees."""
    groups = defaultdict(list)
    for row in read_rows():
        groups[tuple(row[:3])].append(row)
    diffs = []
    for (precision, name, variant), rows in groups.items():
        info = psy.functions[name]
        code = FORMATS[precision][0]
        values = [
            [struct.unpack(">" + code, bytes.fromhex(x))[0] for x in row[3].split(",")]
            for row in rows
        ]
        inputs = {
            k: array(code, [v[i] for v in values]) for i, k in enumerate(info.inputs)
        }
        outputs = {k: array(code, [0.0] * len(rows)) for k in info.outputs}
        statuses = array("i", [-1] * len(rows))
        invoke = psy.call_batch if precision == "F64" else psy.call32_batch
        invoke(name, variant, inputs, outputs, statuses)
        for lane, row in enumerate(rows):
            error_code = int(row[4])
            index = info.inputs.index(row[7]) + 1 if row[7] != "-" else 0
            expected_status = error_code | (index << 8) if error_code else 0
            if statuses[lane] != expected_status:
                diffs.append(
                    f"{tag(row)}: status {statuses[lane]}, expected {expected_status}"
                )
            if not error_code:
                actual = [
                    struct.pack(">" + code, outputs[k][lane]).hex()
                    for k in info.outputs
                ]
                if actual != row[5].split(","):
                    diffs.append(
                        f"{tag(row)}: batch outputs {actual}, expected {row[5]}"
                    )
    report(diffs)


def test_file_is_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no fixture variable, when replay starts, then it fails naming the variable."""
    monkeypatch.delenv(VARIABLE, raising=False)
    with pytest.raises(pytest.fail.Exception, match=VARIABLE):
        read_rows()


def test_end_count_is_required(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    """Given a truncated stream, when replay starts, then the END count fails validation."""
    source = Path(os.environ[VARIABLE]).read_text().splitlines()
    broken = tmp_path / "truncated.txt"
    broken.write_text("\n".join(source[1:]) + "\n")
    monkeypatch.setenv(VARIABLE, str(broken))
    with pytest.raises(pytest.fail.Exception):
        read_rows()
