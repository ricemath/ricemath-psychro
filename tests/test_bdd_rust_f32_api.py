"""BDD acceptance checks for the Rust single-precision API.

Run after `cargo test --offline -j 4 --test f32_api --no-run`.
Requires pytest and pytest-bdd in the test environment; no Python binding is imported.
"""
import subprocess
from functools import partial
from pathlib import Path

import pytest
from pytest_bdd import given, scenarios, then, when

ROOT = Path(__file__).resolve().parents[1]
scenarios("features/rust_f32_api.feature")
run = partial(subprocess.run, cwd=ROOT, text=True, capture_output=True, timeout=55, check=False)


@pytest.fixture
def context() -> dict[str, bool | str]:
    """Return fresh state for each acceptance scenario."""
    return {}


# New step: this repository has no existing BDD setup for its Rust API.
@given("the existing f64 SI and IP APIs")
@given("valid f32 inputs and a spec with no precision exception")
@given("representable f32 inputs at domain boundaries")
@given("the implemented f32 API")
def api_exists() -> None:
    """Check that both unit systems expose the existing Rust API."""
    assert (ROOT / "src/si.rs").is_file()
    assert (ROOT / "src/ip.rs").is_file()


def run_contract(name: str) -> None:
    """Run exactly one bounded Rust API contract test."""
    result = run(
        ["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
         "--test", "f32_api", name, "--", "--exact"],
    )
    assert result.returncode == 0, result.stdout + result.stderr
    assert "1 passed" in result.stdout, result.stdout


# New step: compile and exercise the Rust inventory without importing a Python binding.
@when("a consumer compiles against the corresponding f32 modules")
def compile_inventory(context: dict[str, bool | str]) -> None:
    """Compile and verify the public single-precision inventory."""
    run_contract("public_inventory")
    context["inventory"] = True


# New step: expose the observable Rust inventory check as a BDD outcome.
@then("the public f32 inventory matches the f64 API")
def inventory_matches(context: dict[str, bool | str]) -> None:
    """Require the Rust inventory contract to have passed."""
    assert context["inventory"]


# New step: exercise all Rust f32 functions on existing fixture inputs.
@when("the f32 functions run")
def compute(context: dict[str, bool | str]) -> None:
    """Check final rounding across the existing fixture inputs."""
    run_contract("round_once")
    context["rounding"] = True


# New step: report the bitwise rounding contract, including an intermediate-rounding counterexample.
@then("every numeric output matches final rounding of the widened f64 computation")
def rounded_once(context: dict[str, bool | str]) -> None:
    """Require the bitwise final-rounding contract to have passed."""
    assert context["rounding"]


# New step: compare Rust errors on identical widened inputs and neighboring f32 boundary values.
@when("both APIs receive the same values")
def compare_errors(context: dict[str, bool | str]) -> None:
    """Check domain errors on widened inputs and boundary neighbors."""
    run_contract("domain_errors")
    context["errors"] = True


# New step: report the full Error equality checks from the Rust boundary test.
@then("their domain errors match including adjacent f32 values")
def errors_match(context: dict[str, bool | str]) -> None:
    """Require the Rust domain-error contract to have passed."""
    assert context["errors"]


# New step: read the two documentation artifacts named by the acceptance criteria.
@when("its documentation is checked")
def read_docs(context: dict[str, bool | str]) -> None:
    """Read the owner decision and precision contract documents."""
    context["plan"] = (ROOT / "PLAN.md").read_text()
    context["format"] = (ROOT / "docs/spec-format.md").read_text()


# New step: keep the owner decision and numeric contract observable without editing generated specs.
@then("the S13 decision and final rounding contract are documented")
def docs_match(context: dict[str, bool | str]) -> None:
    """Check that the documents state the single-precision contract."""
    plan = context["plan"]
    spec_format = context["format"]
    assert "f32 (S13): **yes**" in plan
    assert "`si32`" in plan
    assert "`ip32`" in plan
    assert "without shadowing" in plan
    assert "Unless a function's spec explicitly states a precision exception" in spec_format
    assert "widen each f32 input exactly" in spec_format
    assert "round each successful numeric result to f32 once at the end" in spec_format
    assert "errors pass through unchanged" in spec_format
