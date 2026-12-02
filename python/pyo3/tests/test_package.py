#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check public metadata, declarations and isolated package dependencies."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_psychro as reference
import ricemath_psychro_pyo3 as psy

ROOT = Path(__file__).resolve().parents[3]


def test_package() -> None:
    """Given the extension, when inspected, then metadata and stubs match its API."""
    tree = ast.parse((ROOT / "python/pyo3/ricemath_psychro_pyo3.pyi").read_text())
    declarations = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    signatures = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    variables = {
        n.target.id
        for n in tree.body
        if isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name)
    }
    assert {
        n for n in vars(psy) if not n.startswith("_") and (not inspect.ismodule(getattr(psy, n)))
    } == declarations.keys() | variables - {"__version__"}
    for name in ("has", "call", "call32"):
        assert list(inspect.signature(getattr(psy, name)).parameters) == [
            arg.arg for arg in signatures[name].args.args
        ]
    fields = ["index", "name", "inputs", "outputs", "variants"]
    assert list(inspect.signature(psy.FunctionInfo).parameters) == fields
    assert (
        psy.FunctionInfo(index=0, name="example", inputs=(), outputs=(), variants=()).name
        == "example"
    )
    assert psy.__version__ == reference.__version__
    assert psy.names == reference.names
    for name, info in psy.functions.items():
        other = reference.functions[name]
        assert info.index == other.index
        for field in ("index", "name", "inputs", "variants"):
            assert getattr(info, field) == getattr(other, field)
        assert tuple(k for k in info.outputs if k in other.outputs) == other.outputs
        for variant in ("si", "ip", "bad"):
            assert psy.has(name, variant) == reference.has(name, variant)
    assert not psy.has("unknown", "si")
    for name in sorted(n for n in declarations if n.endswith("Error") and n != "PsychroError"):
        assert getattr(psy, name).__bases__[0] is psy.PsychroError
        assert getattr(psy, name).__bases__[1] is getattr(reference, name).__bases__[1]


def test_lockfile() -> None:
    """Given the lockfile, when listed, then registry crates stay within the allowance."""
    allowed = {p["name"] for p in tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]}
    extra = (
        "heck libc once_cell portable-atomic proc-macro2 pyo3 pyo3-build-config "
        "pyo3-ffi pyo3-macros pyo3-macros-backend quote syn target-lexicon unicode-ident"
    )
    allowed.update(extra.split())
    locked = tomllib.loads((ROOT / "python/pyo3/Cargo.lock").read_text())["package"]
    assert {p["name"] for p in locked if "source" in p} <= allowed
