#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Replay Rust results; verify failures, public metadata, stubs and loader errors."""

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_psychro as psy

SAMPLE_COUNT = 20
ROOT = Path(__file__).resolve().parents[2]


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
    for name, variant, error in (
        ("x", "si", psy.UnknownFunctionError),
        ("sat_vap_pres", "cgs", psy.UnknownVariantError),
    ):
        with pytest.raises(error) as caught:
            psy.call(name, variant, {})
        check((caught.value.function, caught.value.variant), (name, variant))
        check(caught.value.code, 100 if name == "x" else 101)
    for inputs in ({}, {"t_dry_bulb": 20, "extra": 1}):
        with pytest.raises(TypeError, match=r"t_dry_bulb|extra"):
            psy.call("sat_vap_pres", "si", inputs)
    for value, error in ((500, psy.OutOfRangeError), (float("nan"), psy.NonFiniteError)):
        with pytest.raises(error) as caught:
            psy.call("sat_vap_pres", "si", {"t_dry_bulb": value})
        check(caught.value.input, "t_dry_bulb")


def test_public_contract() -> None:
    """Given public exports, when compared to stubs and sources, then signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_psychro/__init__.pyi").read_text())
    nodes = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    classes = {n.name: n for n in tree.body if isinstance(n, ast.ClassDef)}
    variables = {
        node.target.id
        for node in tree.body
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
    }
    for name in vars(psy)["__all__"]:
        check(name in nodes or name in classes or name in variables, expected=True)
        obj = getattr(psy, name)
        if inspect.isfunction(obj):
            expected = [arg.arg for arg in nodes[name].args.args]
            check(list(inspect.signature(obj).parameters), expected)
        if name == "FunctionInfo":
            expected = [
                n.target.id
                for n in classes[name].body
                if isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name)
            ]
            check(list(inspect.signature(obj).parameters), expected)
        if isinstance(obj, type) and issubclass(obj, psy.PsychroError):
            constructor = next(
                n for n in classes["PsychroError"].body if isinstance(n, ast.FunctionDef)
            )
            expected = [arg.arg for arg in constructor.args.args][1:]
            check(list(inspect.signature(obj).parameters), expected)
    version = next(
        re.finditer(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE),
    )
    check(psy.__version__, version[1])
    check(len(psy.names), 45)
    header = (ROOT / "capi/generated/ricemath_psychro.h").read_text()
    for name, info in psy.functions.items():
        for variant in info.variants:
            check(psy.has(name, variant), expected=True)
            for scalar, suffix in (("double", ""), ("float", "_f32")):
                args = [f"{scalar} {key}" for key in info.inputs]
                args += [f"{scalar} *out_{key}" for key in info.outputs]
                signature = f"int32_t rm_psychro_{name}_{variant}{suffix}({', '.join(args)});"
                check(signature in header, expected=True)


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, when imported, then loading fails with both locations."""
    env = os.environ | {"RICEMATH_PSYCHRO_LIB": str(tmp_path / "missing.so")}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_psychro"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    check(result.returncode != 0, expected=True)
    for text in ("LibraryNotFoundError", env["RICEMATH_PSYCHRO_LIB"], str(ROOT / "target/release")):
        check(text in result.stderr, expected=True)


def check(actual: object, expected: object) -> None:
    """Report unequal values without relying on optimized-away assertions."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")
