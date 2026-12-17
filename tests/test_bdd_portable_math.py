"""Portable libm acceptance checks; requires pytest-bdd and precompiled Rust tests."""

import importlib
import subprocess
from functools import partial

# Register steps explicitly: pytest-bdd consumes them dynamically rather than by direct calls.
bdd = importlib.import_module("pytest_bdd")
shared = importlib.import_module("test_bdd_f32_fixture_replay")
context = shared.context
ROOT = shared.ROOT
run = partial(subprocess.run, cwd=ROOT, capture_output=True, text=True, timeout=55, check=True)
bdd.scenarios("features/portable_math.feature")


# New step: identify the private boundary and reuse the unchanged fixture inventory check.
def core_exists(context: dict[str, bool]) -> None:
    """Check the private math boundary and fixture inventory."""
    assert (ROOT / "src/math.rs").is_file()
    shared.inventory(context)


# New step: run the boundary or checksum Rust check with one bounded command runner.
def exercise_check(context: dict[str, bool], operation: str) -> None:
    """Run the selected bounded Rust portable-math contract."""
    name = {
        "math boundary": "transcendental_calls_use_private_math_module",
        "fixture output hash": "fixture_output_bits_match_committed_hash",
    }[operation]
    result = run([
        "nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
        "--test", "determinism", name, "--", "--exact",
    ])
    assert "1 passed" in result.stdout, result.stdout
    context["checked"] = True


# New step: expose successful Rust checks as observable BDD outcomes.
def checked(context: dict[str, bool]) -> None:
    """Require the selected Rust contract to have passed."""
    assert context["checked"]


# New step: reuse both precision checks and the unchanged fixture inventory assertion.
def replay_passed(context: dict[str, bool]) -> None:
    """Verify both precisions and the unchanged fixture inventory."""
    shared.f32_replayed(context)
    shared.f64_and_inventory(context)


# New step: both documents must state the new portable math contract.
def documented() -> None:
    """Check that user documentation states the portable bit contract."""
    for path in ("README.md", "docs/spec-format.md"):
        text = (ROOT / path).read_text()
        assert "bit-identical" in text
        assert "libm" in text


bdd.given("the implemented psychrometric core")(core_exists)
bdd.when(
    bdd.parsers.re(r"the (?P<operation>math boundary|fixture output hash) check runs"),
)(exercise_check)
bdd.when("fixture replay runs")(shared.replay)
bdd.then("no core source bypasses the private math module")(checked)
bdd.then("both precisions match the committed output hash")(checked)
bdd.then("all fixture rows pass the existing tolerances")(replay_passed)
bdd.then("the portable bit contract is documented")(documented)
