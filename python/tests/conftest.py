"""Shared helpers: where the repository's specs and fixtures are (read in place, never copied)."""

from __future__ import annotations

from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SPEC_DIR = REPO / "spec" / "psychro"
FIXTURE_DIR = REPO / "tests" / "fixtures"
FINDINGS_RS = REPO / "tests" / "common" / "findings.rs"
FIXTURE_KINDS = ("oracle", "psychrolib", "table", "coolprop")
