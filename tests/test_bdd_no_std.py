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


# New step: share bounded command execution for embedded builds and their acceptance checks.
def exercise_embedded(context: dict[str, bool], operation: str) -> None:
    """Exercise the selected embedded build, documentation, or error contract."""
    if operation == "embedded usage is documented":
        text = (ROOT / "README.md").read_text()
        assert "## Embedded use" in text
        assert "default-features = false" in text
        assert "thumbv7em-none-eabihf" in text
        assert "cargo build --offline -p no-std-check --target thumbv7em-none-eabihf" in text
        assert "--example no_std_check" not in text
        return

    if operation == "the no_std library and f32 usage crate are built":
        run(["nice", "-n", "10", "cargo", "build", "--offline", "-j", "4",
             "-p", "no-std-check"])
        context["embedded"] = True
        return

    commands = {
        "the no_std error and fixture checks pass": (
            ["-p", "ricemath-psychro", "--no-default-features",
             "--test", "error_traits", "--test", "fixtures_replay"],
            ["display_and_error_kinds_work_without_std ... ok",
             "every_fixture_row_passes_at_the_spec_tolerance ... ok",
             "every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance ... ok"],
        ),
        "the default error implements std Error": (
            ["-p", "ricemath-psychro", "--test", "error_traits"],
            ["default_error_implements_std_error ... ok"],
        ),
        "the embedded gate builds only the isolated usage crate and library": (
            ["-p", "speccheck", "--test", "sources",
             "the_gate_builds_no_example_for_the_microcontroller_target", "--", "--exact"],
            ["1 passed"],
        ),
    }
    if operation == "the no_std error and fixture checks pass":
        assert context["embedded"]
    arguments, expected = commands[operation]
    result = run(["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4", *arguments])
    for text in expected:
        assert text in result.stdout, result.stdout
    if operation == "the embedded gate builds only the isolated usage crate and library":
        assert not (ROOT / "examples/no_std_check.rs").exists()
        assert "--example no_std_check" not in (ROOT / "tools/gate.sh").read_text()


bdd.given("the implemented psychrometric core")(shared.core_exists)
bdd.given("the existing fixture inventory")(shared.shared.inventory)
bdd.when("fixture replay runs")(shared.shared.replay)
bdd.then("all fixture rows pass the existing tolerances")(shared.replay_passed)
bdd.when(bdd.parsers.re(
    r"(?P<operation>the no_std library and f32 usage crate are built)",
))(exercise_embedded)
bdd.then(bdd.parsers.re(
    r"(?P<operation>the no_std error and fixture checks pass|embedded usage is documented"
    r"|the default error implements std Error"
    r"|the embedded gate builds only the isolated usage crate and library)",
))(exercise_embedded)
