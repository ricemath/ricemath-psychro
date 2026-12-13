#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the documented example against a fresh subprocess run."""

import subprocess
import sys
from pathlib import Path

import pyrmathpsychro as psy
import pytest
from test_call import check

ROOT = Path(__file__).resolve().parents[2]
MARKER = "<!-- expected output of python/examples/example.py -->"


def expected_output(document: str) -> str:
    """Read the text block after the marker, following the C example block rule."""
    marked = False
    in_block = False
    lines = []
    for line in document.splitlines():
        if not marked:
            marked = line == MARKER
        elif not in_block:
            in_block = line == "```text"
        elif line == "```":
            break
        else:
            lines.append(line)
    if not lines:
        pytest.fail("docs/python.md has no expected output block")
    return "\n".join(lines) + "\n"


def test_example_output() -> None:
    """Given the example, when run, then stdout equals the documented output block."""
    done = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    check(done.stdout, expected_output((ROOT / "docs/python.md").read_text()))
    check(done.stderr, "")


@pytest.mark.parametrize("document", ["", MARKER, MARKER + "\n```text\n```\n"])
def test_empty_output_block_fails(document: str) -> None:
    """Given a missing or empty block, when extracted, then validation fails."""
    with pytest.raises(pytest.fail.Exception, match="no expected output block"):
        expected_output(document)


def test_documented_api() -> None:
    """Given the guide, when inspected, then required sections and all exports are present."""
    document = (ROOT / "docs/python.md").read_text()
    for section in (
        "Status",
        "Install",
        "Setup",
        "API",
        "Units and precision",
        "Batch calls",
        "PsychroLib names",
        "Threads",
        "Equal bits",
        "Call overhead",
        "Example",
    ):
        check(f"## {section}\n" in document, expected=True)
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    for name in psy.__all__:
        check(f"`{name}`" in api, expected=True)
