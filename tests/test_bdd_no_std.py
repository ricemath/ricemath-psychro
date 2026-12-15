"""Embedded acceptance checks; precompile Rust checks before the bounded BDD run."""

import importlib
import subprocess
from functools import partial

bdd = importlib.import_module("pytest_bdd")
shared = importlib.import_module("test_bdd_portable_math")
context = shared.context
ROOT = shared.ROOT
run = partial(subprocess.run, cwd=ROOT, capture_output=True, text=True, timeout=55, check=True)
bdd.scenarios("features/no_std.feature")


# New step: existing build steps do not disable std or compile the firmware usage crate.
def build_embedded(context: dict[str, bool]) -> None:
    """Build the isolated firmware usage crate without std."""
    run(["nice", "-n", "10", "cargo", "build", "--offline", "-j", "4",
         "-p", "no-std-check"])
    context["embedded"] = True


# New step: validate error formatting and both fixture precisions with std disabled in the library.
def no_std_checks(context: dict[str, bool]) -> None:
    """Check error formatting and fixture replay without std."""
    assert context["embedded"]
    result = run(["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
                  "-p", "ricemath-psychro", "--no-default-features",
                  "--test", "error_traits", "--test", "fixtures_replay"])
    assert "display_and_error_kinds_work_without_std ... ok" in result.stdout
    assert "every_fixture_row_passes_at_the_spec_tolerance ... ok" in result.stdout
    assert "every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance ... ok" in result.stdout


# New step: ensure users can find the feature selection and firmware build instructions.
def embedded_documented() -> None:
    """Check that embedded feature and build instructions are available."""
    text = (ROOT / "README.md").read_text()
    assert "## Embedded use" in text
    assert "default-features = false" in text
    assert "thumbv7em-none-eabihf" in text
    assert "cargo build --offline -p no-std-check --target thumbv7em-none-eabihf" in text
    assert "--example no_std_check" not in text


# New step: prove the default feature keeps the existing std error trait implementation.
def default_error() -> None:
    """Check the default std error trait implementation."""
    result = run(["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
                  "-p", "ricemath-psychro", "--test", "error_traits"])
    assert "default_error_implements_std_error ... ok" in result.stdout


bdd.given("the implemented psychrometric core")(shared.core_exists)
bdd.given("the existing fixture inventory")(shared.shared.inventory)
bdd.when("fixture replay runs")(shared.shared.replay)
bdd.then("all fixture rows pass the existing tolerances")(shared.replay_passed)
bdd.when("the no_std library and f32 usage crate are built")(build_embedded)
bdd.then("the no_std error and fixture checks pass")(no_std_checks)
bdd.then("embedded usage is documented")(embedded_documented)
bdd.then("the default error implements std Error")(default_error)


# New step: the embedded gate flags and isolated crate manifest need a source regression check.
def embedded_gate_safe() -> None:
    """Check that embedded builds use the isolated usage crate."""
    result = run(["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4",
                  "-p", "speccheck", "--test", "sources",
                  "the_gate_builds_no_example_for_the_microcontroller_target", "--", "--exact"])
    assert "1 passed" in result.stdout, result.stdout
    assert not (ROOT / "examples/no_std_check.rs").exists()
    assert "--example no_std_check" not in (ROOT / "tools/gate.sh").read_text()


bdd.then("the embedded gate builds only the isolated usage crate and library")(embedded_gate_safe)
