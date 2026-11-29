"""BDD acceptance checks for the Rust single-precision API.

Run after `cargo test --offline -j 4 --test f32_api --no-run`.
Requires pytest and pytest-bdd in the test environment; no Python binding is imported.
"""
from pathlib import Path
import subprocess

import pytest
from pytest_bdd import given, when, then, scenarios

ROOT = Path(__file__).resolve().parents[1]
scenarios("features/rust_f32_api.feature")


@pytest.fixture
def context():
    return {}


# New step: this repository has no existing BDD setup for its Rust API.
@given("the existing f64 SI and IP APIs")
@given("valid f32 inputs and a spec with no precision exception")
@given("representable f32 inputs at domain boundaries")
@given("the implemented f32 API")
def api_exists():
    assert (ROOT / "src/si.rs").is_file()
    assert (ROOT / "src/ip.rs").is_file()


def run_contract(name):
    result = subprocess.run(
        ["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
         "--test", "f32_api", name, "--", "--exact"],
        cwd=ROOT, text=True, capture_output=True, timeout=55,
    )
    assert result.returncode == 0, result.stdout + result.stderr
    assert "1 passed" in result.stdout, result.stdout


# New step: compile and exercise the Rust inventory without importing a Python binding.
@when("a consumer compiles against the corresponding f32 modules")
def compile_inventory(context):
    run_contract("public_inventory")
    context["inventory"] = True


# New step: expose the observable Rust inventory check as a BDD outcome.
@then("the public f32 inventory matches the f64 API")
def inventory_matches(context):
    assert context["inventory"]


# New step: exercise all Rust f32 functions on existing fixture inputs.
@when("the f32 functions run")
def compute(context):
    run_contract("round_once")
    context["rounding"] = True


# New step: report the bitwise rounding contract, including an intermediate-rounding counterexample.
@then("every numeric output matches final rounding of the widened f64 computation")
def rounded_once(context):
    assert context["rounding"]


# New step: compare Rust errors on identical widened inputs and neighboring f32 boundary values.
@when("both APIs receive the same values")
def compare_errors(context):
    run_contract("domain_errors")
    context["errors"] = True


# New step: report the full Error equality checks from the Rust boundary test.
@then("their domain errors match including adjacent f32 values")
def errors_match(context):
    assert context["errors"]


# New step: read the two documentation artifacts named by the acceptance criteria.
@when("its documentation is checked")
def read_docs(context):
    context["plan"] = (ROOT / "PLAN.md").read_text()
    context["format"] = (ROOT / "docs/spec-format.md").read_text()


# New step: keep the owner decision and numeric contract observable without editing generated specs.
@then("the S13 decision and final rounding contract are documented")
def docs_match(context):
    plan = context["plan"]
    spec_format = context["format"]
    assert "f32 (S13): **yes**" in plan
    assert "`si32`" in plan and "`ip32`" in plan
    assert "without shadowing" in plan
    assert "Unless a function's spec explicitly states a precision exception" in spec_format
    assert "widen each f32 input exactly" in spec_format
    assert "round each successful numeric result to f32 once at the end" in spec_format
    assert "errors pass through unchanged" in spec_format
