#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check public metadata, annotations and deterministic loader failures."""

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_psychro as psy
from test_call import check

ROOT = Path(__file__).resolve().parents[2]


def test_public_contract() -> None:
    """Given public exports, when compared to stubs and sources, then signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_psychro/__init__.pyi").read_text())
    nodes = {n.name: n for n in tree.body if isinstance(n, (ast.ClassDef, ast.FunctionDef))}
    variables = {
        node.target.id
        for node in tree.body
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name)
    }
    for name in psy.__all__:
        check(name in nodes or name in variables, expected=True)
        obj = getattr(psy, name)
        node = nodes.get(name)
        if inspect.isfunction(obj):
            if not isinstance(node, ast.FunctionDef):
                pytest.fail(f"missing function stub: {name}")
            expected = [arg.arg for arg in node.args.args]
            check(list(inspect.signature(obj).parameters), expected)
        if name == "FunctionInfo":
            if not isinstance(node, ast.ClassDef):
                pytest.fail(f"missing class stub: {name}")
            expected = [
                n.target.id
                for n in node.body
                if isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name)
            ]
            check(list(inspect.signature(obj).parameters), expected)
        if isinstance(obj, type) and issubclass(obj, psy.PsychroError):
            error_node = nodes["PsychroError"]
            if not isinstance(error_node, ast.ClassDef):
                pytest.fail("missing PsychroError class stub")
            constructor = next(n for n in error_node.body if isinstance(n, ast.FunctionDef))
            expected = [arg.arg for arg in constructor.args.args][1:]
            check(list(inspect.signature(obj).parameters), expected)
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    if version is None:
        pytest.fail("Cargo package version is missing")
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
    env = {**os.environ, "RICEMATH_PSYCHRO_LIB": str(tmp_path / "missing.so")}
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
