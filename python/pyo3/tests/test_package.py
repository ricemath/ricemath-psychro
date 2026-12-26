#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check public metadata, declarations and isolated package dependencies."""

import ast
import inspect
import tomllib
from pathlib import Path

import pyrmathpsychro as public
from pyrmathpsychro import _call as reference
from pyrmathpsychro import _native_pyo3 as psy
from test_call import verify

ROOT = Path(__file__).resolve().parents[3]


def test_package() -> None:
    """Given the extension, when inspected, then metadata and stubs match its API."""
    tree = ast.parse((ROOT / "python/pyrmathpsychro/_native_pyo3.pyi").read_text())
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            verify(
                [
                    key
                    for key, par in inspect.signature(getattr(psy, node.name)).parameters.items()
                    if par.kind is not inspect.Parameter.VAR_KEYWORD
                ]
                == [arg.arg for arg in node.args.args],
            )
    verify(inspect.signature(psy.call) == inspect.signature(psy.call32))
    verify(psy.__version__ == reference.__version__)
    verify(psy.names == reference.names)
    for name, info in psy.functions.items():
        other = reference.functions[name]
        verify(info.index == other.index)
        for field in ("index", "name", "inputs", "outputs", "variants"):
            verify(getattr(info, field) == getattr(other, field))
        for variant in ("si", "ip", "bad"):
            verify(psy.has(name, variant) == reference.has(name, variant))
    verify(not psy.has("unknown", "si"))
    for cls in (
        psy.OutOfRangeError,
        psy.InconsistentInputsError,
        psy.NoConvergenceError,
        psy.NonFiniteError,
        psy.UnknownFunctionError,
        psy.UnknownVariantError,
        psy.LengthMismatchError,
    ):
        verify(cls is getattr(public, cls.__name__))
        verify(issubclass(cls, psy.PsychroError))
    for name in ("call", "call32", "moist_air", "moist_air32", "call32_batch"):
        verify(getattr(public, name) is getattr(psy, name))
    # The public call_batch wraps the compiled one, so statistics can go to the C library.
    verify(callable(public.call_batch) and public.call_batch is not psy.call_batch)
    verify(public.batch_kernel is psy.batch_kernel)


def test_lockfile() -> None:
    """Given the lockfile, when listed, then registry crates stay within the allowance."""
    allowed = {p["name"] for p in tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]}
    extra = (
        "heck libc once_cell portable-atomic proc-macro2 pyo3 pyo3-build-config "
        "pyo3-ffi pyo3-macros pyo3-macros-backend quote syn target-lexicon unicode-ident"
    )
    allowed.update(extra.split())
    locked = tomllib.loads((ROOT / "python/pyo3/Cargo.lock").read_text())["package"]
    verify({p["name"] for p in locked if "source" in p} <= allowed)
