#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the PyPI readme of the Python package: example output, links and text rules."""

import re
import subprocess
import tomllib
from pathlib import Path

import pytest
from test_call import check

ROOT = Path(__file__).resolve().parents[2]
MAX_DESCRIPTION = 120
README = ROOT / "python" / "README.md"


def example_and_output(document: str) -> tuple[str, str]:
    """Return the first python block and the text block that follows it."""
    match = re.search(r"```python\n(.+?)\n```.*?```text\n(.*?)\n```", document, re.DOTALL)
    if match is None:
        pytest.fail("the document has no example with output")
    check(bool(match[2].strip()), expected=True)
    return match[1], match[2] + "\n"


def test_readme_example_output() -> None:
    """Given the readme, when its example runs, then it prints the documented output."""
    code, expected = example_and_output(README.read_text(encoding="utf-8"))
    result = subprocess.run(
        ["/usr/bin/env", "python3", "-"],
        input=code,
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    check(bool(result.stderr == ""), expected=True)
    check(bool(result.stdout == expected), expected=True)


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and sections are in order."""
    document = README.read_text(encoding="utf-8")
    check(bool(document.splitlines()[0] == "# pyrmathpsychro"), expected=True)
    check(bool("pip install pyrmathpsychro" in document.split("## Install\n", 1)[1]), expected=True)
    rest = document
    for heading in (
        "Install",
        "Example",
        "What you can calculate",
        "PsychroLib names",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ):
        check(bool(f"\n## {heading}\n" in rest), expected=True)
        rest = rest.split(f"\n## {heading}\n", 1)[1]
    check(bool("MIT OR Apache-2.0" in rest), expected=True)
    check(bool("https://crates.io/crates/ricemath-psychro" in document), expected=True)


def test_readme_links_absolute() -> None:
    """Given the readme, when its links are read, then each starts with https://."""
    document = README.read_text(encoding="utf-8")
    links = re.findall(r"\]\(([^)]+)\)", document) + re.findall(r"<([a-z]+:[^>]+)>", document)
    check(bool(links), expected=True)
    for link in links:
        check(bool(link.startswith("https://")), expected=True)


def test_readme_forbidden_text() -> None:
    """Given the readme, when read, then it has no repository work text."""
    document = README.read_text(encoding="utf-8")
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        check(bool(text not in document), expected=True)


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names README.md and the project URLs."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    check(bool('readme = "README.md"' in text), expected=True)
    project = tomllib.loads(text)["project"]
    check(bool(project["readme"] == "README.md"), expected=True)
    check(bool(len(project["description"]) <= MAX_DESCRIPTION), expected=True)
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        check(bool(urls[key].startswith("https://")), expected=True)


def test_python_guide_install() -> None:
    """Given docs/python.md, when read, then Install has pip and a build from source."""
    document = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    install = document.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    check(bool("pip install pyrmathpsychro" in install), expected=True)
    check(bool("maturin build" in install), expected=True)
    check(bool("not published" not in document), expected=True)
    check(bool("not yet published" not in document), expected=True)
