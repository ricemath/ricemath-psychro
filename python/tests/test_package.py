#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check public metadata, annotations and deterministic loader failures."""

import ast
import dataclasses
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_psychro as psy

FUNCTION_COUNT = 45

ROOT = Path(__file__).resolve().parents[2]


def test_public_contract() -> None:
    """Given public exports, when compared to stubs and sources, then signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_psychro/__init__.pyi").read_text())
    nodes = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    variables = {node.target.id for node in tree.body if isinstance(node, ast.AnnAssign)}
    for name in psy.__all__:
        check(name in nodes or name in variables, expected=True)
        obj = getattr(psy, name)
        if inspect.isfunction(obj):
            check(
                list(inspect.signature(obj).parameters),
                [arg.arg for arg in nodes[name].args.args],
            )
        if dataclasses.is_dataclass(obj):
            check(
                list(inspect.signature(obj).parameters),
                [node.target.id for node in nodes[name].body if isinstance(node, ast.AnnAssign)],
            )
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    check(psy.__version__, version[1])
    check(len(psy.names), FUNCTION_COUNT)
    check(psy.names, tuple(sorted(psy.functions)))
    header = (ROOT / "capi/generated/ricemath_psychro.h").read_text()
    for name, variant, suffix, params in re.findall(
        r"int32_t rm_psychro_(\w+)_(si|ip)(_f32)?\(([^)]+)\);",
        header,
    ):
        info = psy.functions[name]
        check(psy.has(name, variant), expected=True)
        check(suffix in ("", "_f32"), expected=True)
        inputs, outputs = [], []
        for param in params.split(","):
            key = param.split()[-1]
            (outputs if key.startswith("*") else inputs).append(key.removeprefix("*out_"))
        check(info.inputs, tuple(inputs))
        check(info.outputs, tuple(outputs))
    with pytest.raises(TypeError):
        psy.functions["x"] = psy.functions[psy.names[0]]
    with pytest.raises(dataclasses.FrozenInstanceError):
        psy.functions[psy.names[0]].index = 1
    check(not psy.has("x", "si"), expected=True)
    check(not psy.has("sat_vap_pres", "cgs"), expected=True)


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, when imported, then loading fails with both locations."""
    env = {**os.environ, "RICEMATH_PSYCHRO_LIB": str(tmp_path / "missing.so")}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_psychro"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    check(result.returncode != 0, expected=True)
    check("LibraryNotFoundError" in result.stderr, expected=True)
    check(env["RICEMATH_PSYCHRO_LIB"] in result.stderr, expected=True)
    check(str(ROOT / "target/release") in result.stderr, expected=True)


def check(actual: object, expected: object) -> None:
    """Report unequal values without relying on optimized-away assertions."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")
