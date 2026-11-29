"""Replays every fixture file of the repository through the Python API.

The files are the ones the Rust test `tests/fixtures_replay.rs` reads (the counts of measurements.json), read
in place from tests/fixtures/. The tolerance of each route is the one in the spec of the function;
the rows of the findings F2 to F5 use the measured bounds of tests/common/findings.rs.
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest

import replay

FILES = replay.fixture_files()


@pytest.mark.parametrize(
    ("kind", "function", "path"), FILES, ids=[f"{k}/{f}" for k, f, _ in FILES]
)
def test_file_passes_at_the_spec_tolerance(kind: str, function: str, path: Path) -> None:
    report = replay.replay_file(path)
    assert report.rows > 0
    assert not report.failures, f"{len(report.failures)} of {report.rows} rows failed:\n" + "\n".join(
        report.failures[:20]
    )


def test_the_whole_fixture_set_was_replayed() -> None:
    # The counts are the ones the generator wrote, not typed here (finding J8 of docs/psy-8-review.md).
    totals = json.loads((replay.FIXTURE_DIR / "measurements.json").read_text())["totals"]
    assert len(FILES) == totals["files"]
    rows = 0
    routes: dict[str, int] = {}
    bounded = 0
    for _, _, path in FILES:
        report = replay.replay_file(path)
        rows += report.rows
        bounded += report.bounded
        for route, n in report.routes.items():
            routes[route] = routes.get(route, 0) + n
    for route in ("O", "X", "T", "M", "I", "L", "U"):
        assert routes.get(route, 0) > 0, f"no row of route {route} was replayed"
    assert rows == totals["rows"]
    print(f"rows replayed: {rows}; by route: {routes}")
    # F2 to F5: every entry of findings.rs names a row that exists in the fixtures.
    assert len(replay.findings()) == 17
    assert bounded == 17


def test_both_variants_are_replayed() -> None:
    variants: dict[str, int] = {}
    for _, _, path in FILES:
        for row in replay.read_rows(path):
            variants[row["variant"]] = variants.get(row["variant"], 0) + 1
    assert variants.keys() == {"si", "ip"}
    assert all(n > 1000 for n in variants.values())
