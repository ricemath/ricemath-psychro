#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the PyPI readme of the Python package: example output, links and text rules."""

import re
import subprocess
import tomllib
from pathlib import Path

from test_call import check

ROOT = Path(__file__).resolve().parents[2]
MAX_DESCRIPTION = 120
README = ROOT / "python" / "README.md"


def example_pairs(document: str) -> list[tuple[str, str]]:
    """Return each python block with the text block that directly follows it."""
    pattern = r"```python\n((?:(?!```).)+?)\n```\n\n```text\n(.*?)\n```"
    pairs = re.findall(pattern, document, re.DOTALL)
    check(bool(pairs), expected=True)
    return [(code, output + "\n") for code, output in pairs]


def test_readme_example_output() -> None:
    """Given the readme, when each example runs, then it prints the documented output."""
    probe = ["/usr/bin/env", "python3", "-c", "import pandas"]
    has_pandas = subprocess.run(probe, capture_output=True, check=False).returncode == 0
    for code, expected in example_pairs(README.read_text(encoding="utf-8")):
        if "import pandas" in code and not has_pandas:
            compile(code, str(README), "exec")
            print("SKIP the pandas example: pandas is not installed")
            continue
        result = subprocess.run(
            ["/usr/bin/env", "python3", "-"],
            input=code,
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
            timeout=10,
        )
        check(result.stderr, "")
        check(bool(result.stdout == expected), expected=True)


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and sections are in order."""
    document = README.read_text(encoding="utf-8")
    check(bool(document.splitlines()[0] == "# pyrmathpsychro"), expected=True)
    check(bool("pip install pyrmathpsychro" in document.split("## Install\n", 1)[1]), expected=True)
    rest = document
    for heading in (
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ):
        check(bool(f"\n## {heading}\n" in rest), expected=True)
        rest = rest.split(f"\n## {heading}\n", 1)[1]
    check(bool("<!-- user-page -->" in rest), expected=True)
    check(bool("justanyone.com" in rest), expected=True)


def test_readme_links_absolute() -> None:
    """Given the readme, when its links are read, then each is absolute or inside the page."""
    document = README.read_text(encoding="utf-8")
    links = re.findall(r"\]\(([^)]+)\)", document) + re.findall(r"<([a-z]+:[^>]+)>", document)
    check(bool(links), expected=True)
    for link in links:
        check(bool(link.startswith(("https://", "#"))), expected=True)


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
