"""Acceptance checks; build wasm and install the Python package before running.

Uses the existing gate invocation directly in memory, without reading a logfile.
Run the gate once to warm the offline build before these bounded scenarios.
Requires pytest-bdd in the test environment, as do the existing BDD modules.
"""

import importlib
import re
import runpy
import subprocess
from functools import partial
from pathlib import Path

from pytest_bdd import given, parsers, scenarios, then, when

# Reuse the existing Rust API setup, registered BDD steps and scenario context.
pytest_plugins = ("test_bdd_rust_f32_api",)

ROOT = Path(__file__).resolve().parents[1]
WASM = ROOT / "target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm"
run = partial(subprocess.run, cwd=ROOT, text=True, capture_output=True, timeout=55, check=True)
scenarios("features/f32_wasm_status.feature")


# New step: share bounded command execution for wasm ABI checks and the repository gate.
@when(parsers.re(r"the (?P<operation>built wasm exports are exercised against Rust f32 results|existing repository gate runs)"))
def exercise_command(context, operation):
    if operation == "existing repository gate runs":
        context["output"] = run(["nice", "-n", "10", "tools/gate.sh"]).stdout
        context["expected"] = "GATE GREEN"
    else:
        samples = run([
            "nice", "-n", "10", "cargo", "run", "--offline", "-j", "4", "--quiet",
            "-p", "ricemath-psychro-wasm", "--example", "f32_contract",
        ]).stdout
        context["output"] = run([
            "node", "tools/wasm-replay/f32-contract.js", str(WASM),
        ], input=samples).stdout
        context["expected"] = "45 named exports, 86 SI/IP calls match Rust; f64 and errors preserved"


# New step: both command checks require a successful exit and their final success marker.
@then("all 45 f32 exports and supported SI and IP calls match Rust")
@then("it exits successfully and ends with GATE GREEN")
def command_matches(context):
    assert context["output"].rstrip().endswith(context["expected"]), context["output"]


# New step: no existing step renders status coverage from implementation sources.
@when("the status generator reports coverage")
def report_status(context):
    context["status"] = runpy.run_path(str(ROOT / "tools/status.py"))["render"]()


# New step: compare the complete generated artifact and each function's f32 coverage.
@then("its f32 column matches STATUS.md for all 45 functions")
def status_matches(context):
    report = context["status"]
    assert report == (ROOT / "STATUS.md").read_text(encoding="utf-8")
    assert "| Status | f32 |" in report
    rows = [line.split(" | ") for line in report.splitlines() if line.startswith("| ")][1:]
    assert len(rows) == 45
    assert all(row[-1] == "implemented |" for row in rows)


# New step: import the installed package at setup and inspect its actual modules on demand.
@given("the installed Python package")
@when("its public function inventory is inspected")
def inspect_python(context):
    package = importlib.import_module("ricemath.thermo.psychro")
    context["package"] = package
    context["python_modules"] = [
        importlib.import_module("ricemath.thermo._core"), package, package.si, package.ip,
    ]


# New step: check spec-defined f64 inventory and reject f32 additions to the public package.
@then("its f64 functions remain available without f32 counterparts")
def python_matches(context):
    package = context["package"]
    for spec in (ROOT / "spec/psychro").glob("*.yaml"):
        text = spec.read_text(encoding="utf-8")
        for unit in ("si", "ip"):
            if re.search(rf"^  {unit}:$", text, re.MULTILINE):
                assert callable(getattr(getattr(package, unit), spec.stem))
    for module in context["python_modules"]:
        assert not any(n.endswith("_f32") or n in ("si32", "ip32", "MoistAir32") for n in dir(module))


def test_status_requires_every_f32_variant(monkeypatch):
    """A missing IP f32 counterpart must not inherit complete coverage from f64 or SI."""
    render = runpy.run_path(str(ROOT / "tools/status.py"))["render"]
    read_text = Path.read_text

    def missing_variant(path, *args, **kwargs):
        text = read_text(path, *args, **kwargs)
        if path == ROOT / "src/ip32.rs":
            return text.replace("pub fn sat_vap_pres(", "fn sat_vap_pres(")
        return text

    monkeypatch.setattr(Path, "read_text", missing_variant)
    row = next(line for line in render().splitlines() if line.startswith("| sat_vap_pres |"))
    assert row.endswith("| implemented | specified |")
