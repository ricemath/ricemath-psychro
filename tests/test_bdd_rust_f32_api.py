"""BDD acceptance checks for the Rust single-precision API.

Run after `cargo test --offline -j 4 --test f32_api --no-run`.
Requires pytest and pytest-bdd in the test environment; no Python binding is imported.
"""
import importlib
import subprocess
from functools import partial
from pathlib import Path

import pytest

bdd = importlib.import_module("pytest_bdd")

ROOT = Path(__file__).resolve().parents[1]
bdd.scenarios("features/rust_f32_api.feature")
run = partial(subprocess.run, cwd=ROOT, text=True, capture_output=True, timeout=55, check=False)


@pytest.fixture
def context() -> dict[str, bool | str]:
    """Return fresh state for each acceptance scenario."""
    return {}


# New step: this repository has no existing BDD setup for its Rust API.
def api_exists() -> None:
    """Check that both unit systems expose the existing Rust API."""
    assert (ROOT / "src/si.rs").is_file()
    assert (ROOT / "src/ip.rs").is_file()


# New step: dispatch the three Rust API contracts through the same bounded runner.
def exercise_contract(context: dict[str, bool | str], operation: str) -> None:
    """Run the selected Rust contract and record its successful outcome."""
    name = {
        "a consumer compiles against the corresponding f32 modules": "public_inventory",
        "the f32 functions run": "round_once",
        "both APIs receive the same values": "domain_errors",
    }[operation]
    result = run(
        ["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
         "--test", "f32_api", name, "--", "--exact"],
    )
    assert result.returncode == 0, result.stdout + result.stderr
    assert "1 passed" in result.stdout, result.stdout
    context["inventory"] = True


# New step: report successful Rust contracts as observable BDD outcomes.
def inventory_matches(context: dict[str, bool | str]) -> None:
    """Require the selected Rust contract to have passed."""
    assert context["inventory"]


# New step: read the two documentation artifacts named by the acceptance criteria.
def read_docs(context: dict[str, bool | str]) -> None:
    """Read the owner decision and precision contract documents."""
    context["plan"] = (ROOT / "PLAN.md").read_text()
    context["format"] = (ROOT / "docs/spec-format.md").read_text()


# New step: keep the owner decision and numeric contract observable without editing generated specs.
def docs_match(context: dict[str, bool | str]) -> None:
    """Check that the documents state the single-precision contract."""
    plan = context["plan"]
    spec_format = context["format"]
    assert isinstance(plan, str)
    assert isinstance(spec_format, str)
    assert "f32 (S13): **yes**" in plan
    assert "`si32`" in plan
    assert "`ip32`" in plan
    assert "without shadowing" in plan
    assert "Unless a function's spec explicitly states a precision exception" in spec_format
    assert "widen each f32 input exactly" in spec_format
    assert "round each successful numeric result to f32 once at the end" in spec_format
    assert "errors pass through unchanged" in spec_format


bdd.given("the existing f64 SI and IP APIs")(api_exists)
bdd.given("valid f32 inputs and a spec with no precision exception")(api_exists)
bdd.given("representable f32 inputs at domain boundaries")(api_exists)
bdd.given("the implemented f32 API")(api_exists)
bdd.when(bdd.parsers.re(
    r"(?P<operation>a consumer compiles against the corresponding f32 modules"
    r"|the f32 functions run|both APIs receive the same values)",
))(exercise_contract)
bdd.then("the public f32 inventory matches the f64 API")(inventory_matches)
bdd.then("every numeric output matches final rounding of the widened f64 computation")(
    inventory_matches,
)
bdd.then("their domain errors match including adjacent f32 values")(inventory_matches)
bdd.when("its documentation is checked")(read_docs)
bdd.then("the S13 decision and final rounding contract are documented")(docs_match)
