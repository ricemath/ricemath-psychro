#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""The package holds assistant.json, equal to docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_data_equals_docs_copy() -> None:
    """Given the package, when assistant.json is opened, then it equals the docs file."""
    packaged = resources.files("pyrmathpsychro").joinpath("assistant.json").read_bytes()
    if packaged != SOURCE.read_bytes():
        msg = "assistant.json differs from docs/assistant/functions.json"
        raise AssertionError(msg)
    if json.loads(packaged)["library"] != "pyrmathpsychro":
        msg = "wrong library name"
        raise AssertionError(msg)
