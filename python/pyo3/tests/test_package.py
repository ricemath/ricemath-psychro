#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check public metadata, type declarations and isolated package dependencies."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_psychro as reference
import ricemath_psychro_pyo3 as psy

ROOT = Path(__file__).resolve().parents[3]


def test_package() -> None:
    """Given the loaded extension, when inspected, then metadata and stubs match its API."""
    tree = ast.parse((ROOT / "python/pyo3/ricemath_psychro_pyo3.pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    variables = {node.target.id for node in tree.body if isinstance(node, ast.AnnAssign)}
    check({n for n in vars(psy) if not n.startswith("_")} == declarations.keys() | variables)
    for name in ("has", "call", "call32"):
        check(list(inspect.signature(getattr(psy, name)).parameters) == [
            arg.arg for arg in declarations[name].args.args
        ])
    assert psy.__version__ == reference.__version__
    assert psy.names == reference.names
    check(psy.__version__ == reference.__version__)
    check(psy.names == reference.names)
        check((info.index, info.name, info.inputs, info.variants) == (
            other.index,
            other.name,
            other.inputs,
            other.variants,
        ))
        check(tuple(k for k in info.outputs if k in other.outputs) == other.outputs)
        for variant in ("si", "ip", "bad"):
            check(psy.has(name, variant) == reference.has(name, variant))
    assert not psy.has("unknown", "si")
    for name in (
        "OutOfRangeError",
        "InconsistentInputsError",
        "NoConvergenceError",
        "NonFiniteError",
        "UnknownFunctionError",
    check(not psy.has("unknown", "si"))
    ):
        check(getattr(psy, name).__bases__[0] is psy.PsychroError)
        check(getattr(psy, name).__bases__[1] is getattr(reference, name).__bases__[1])


def test_lockfile() -> None:
    """Given the isolated lockfile, when listed, then registry crates stay within the allowance."""
    allowed = {p["name"] for p in tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]}
    allowed.update(
        [
            "heck",
            "libc",
            "once_cell",
            "portable-atomic",
            "proc-macro2",
            "pyo3",
            "pyo3-build-config",
            "pyo3-ffi",
            "pyo3-macros",
            "pyo3-macros-backend",
            "quote",
            "syn",
            "target-lexicon",
            "unicode-ident",
        ]
    )
    locked = tomllib.loads((ROOT / "python/pyo3/Cargo.lock").read_text())["package"]
    assert {p["name"] for p in locked if "source" in p} <= allowed
    check({p["name"] for p in locked if "source" in p} <= allowed)


def check(condition: bool) -> None:
    """Fail explicitly when a contract differs."""
    if not condition:
        raise AssertionError("binding contract differs")
