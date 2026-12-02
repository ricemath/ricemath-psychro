#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the built wheel's identity, ABI, typing files and version."""

import tomllib
import zipfile
from email.parser import Parser
from pathlib import Path

from test_call import verify

ROOT = Path(__file__).resolve().parents[3]


def test_wheel() -> None:
    """Given the gate wheel, when inspected, then ABI, contents and version match the crate."""
    wheels = list((ROOT / "target/pyo3/wheels").glob("*.whl"))
    verify(len(wheels) == 1)
    wheel = wheels[0]
    verify("-cp311-abi3-" in wheel.name)
    version = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())["package"]["version"]
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        verify(
            any(
                Path(n).name.startswith("ricemath_psychro_pyo3.") and n.endswith((".so", ".pyd"))
                for n in names
            ),
        )
        verify(any(n.endswith(".pyi") and "ricemath_psychro_pyo3" in n for n in names))
        verify("ricemath_psychro_pyo3/py.typed" in names)
        verify(not any("ricemath/thermo" in n or "ricemath_thermo" in n for n in names))
        metadata = Parser().parsestr(
            archive.read(next(n for n in names if n.endswith(".dist-info/METADATA"))).decode(),
        )
        verify(metadata["Name"] == "ricemath-psychro-pyo3")
        verify(metadata["Version"] == version)
        tags = archive.read(next(n for n in names if n.endswith(".dist-info/WHEEL"))).decode()
        verify("Tag: cp311-abi3-" in tags)
