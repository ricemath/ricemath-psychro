"""Acceptance checks for portable libm math; precompile Rust tests before running."""
from pathlib import Path
import subprocess

import pytest
from pytest_bdd import given, when, then, scenarios

# Reuse the existing fixture replay step and its timeout instead of introducing another runner.
from test_bdd_f32_fixture_replay import replay

ROOT = Path(__file__).resolve().parents[1]
scenarios("features/portable_math.feature")


@pytest.fixture
def context():
    return {}


# New step: identify the private portable math boundary for all three acceptance scenarios.
@given("the implemented psychrometric core")
def core_exists():
    assert (ROOT / "src/math.rs").is_file()


def run_check(context, name):
    result = subprocess.run(
        ["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
         "--test", "determinism", name, "--", "--exact"],
        cwd=ROOT, capture_output=True, text=True, timeout=55,
    )
    assert result.returncode == 0, result.stdout + result.stderr
    assert "1 passed" in result.stdout
    context["checked"] = True


# New step: exercise the source guard, including its bypass detection examples.
@when("the math boundary check runs")
def boundary(context):
    run_check(context, "transcendental_calls_use_private_math_module")


# New step: exercise the canonical checksum over both public precisions.
@when("the fixture output hash check runs")
def output_hash(context):
    run_check(context, "fixture_output_bits_match_committed_hash")


# New step: expose successful Rust checks as observable BDD outcomes.
@then("no core source bypasses the private math module")
@then("both precisions match the committed output hash")
def checked(context):
    assert context["checked"]


# New step: the reused replay step runs both precisions with the committed spec tolerances.
@then("all fixture rows pass the existing tolerances")
def replay_passed(context):
    assert "test result: ok" in context["out"]


# New step: both documents must state the new portable math contract.
@then("the portable bit contract is documented")
def documented():
    for path in ("README.md", "docs/spec-format.md"):
        text = (ROOT / path).read_text()
        assert "bit-identical" in text
        assert "libm" in text
