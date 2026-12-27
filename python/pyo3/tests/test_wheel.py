#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the built wheel's identity, ABI, layers, typing files and version."""

import os
import re
import tomllib
import zipfile
from email.parser import Parser
from pathlib import Path

import pyrmathpsychro
import pytest
from pyrmathpsychro import _call, _native_pyo3
from test_call import verify

ROOT = Path(__file__).resolve().parents[3]


def test_wheel() -> None:
    """Given the wheel, when inspected, then ABI, contents and version match the crate."""
    value = os.environ.get("RICEMATH_PSYCHRO_WHEEL")
    if not value:
        pytest.fail("RICEMATH_PSYCHRO_WHEEL must name the wheel file")
    wheel = Path(value)
    verify(wheel.name.startswith("pyrmathpsychro-"))
    verify("-cp311-abi3-" in wheel.name)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))[
        "package"
    ]["version"]
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        module = re.compile(r"pyrmathpsychro/_native_pyo3\.(abi3\.so|pyd)")
        verify(sum(module.fullmatch(n) is not None for n in names) == 1)
        library = re.compile(
            r"pyrmathpsychro/_lib/(lib)?ricemath_psychro_capi\.(so|dylib|dll)"
        )
        verify(sum(library.fullmatch(n) is not None for n in names) == 1)
        for source in (ROOT / "python/pyrmathpsychro").rglob("*.py*"):
            if source.suffix in {".py", ".pyi"}:
                verify(source.relative_to(ROOT / "python").as_posix() in names)
        verify("pyrmathpsychro/py.typed" in names)
        metadata = Parser().parsestr(
            archive.read(
                next(n for n in names if n.endswith(".dist-info/METADATA"))
            ).decode(),
        )
        verify(metadata["Name"] == "pyrmathpsychro")
        verify(metadata["Version"] == version)
        verify(
            all("extra == " in item for item in metadata.get_all("Requires-Dist", []))
        )
        for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
            member = next(
                (n for n in names if n.endswith(f"/licenses/{licence}")), None
            )
            verify(member is not None)
            assert member is not None
            verify(archive.read(member) == (ROOT / licence).read_bytes())
        tags = archive.read(
            next(n for n in names if n.endswith(".dist-info/WHEEL"))
        ).decode()
        verify("Tag: cp311-abi3-" in tags)


def test_installed_package() -> None:
    """Given the installed wheel, when imported, then both layers come from the package folder."""
    folder = Path(pyrmathpsychro.__file__).resolve().parent
    verify(folder != ROOT / "python/pyrmathpsychro")
    verify(Path(str(_native_pyo3.__file__)).resolve().parent == folder)
    verify(_call.WHEEL_LIBRARY.is_file())
    verify(_call.WHEEL_LIBRARY.parent == folder / "_lib")
    verify(pyrmathpsychro.__version__ == _native_pyo3.__version__)
