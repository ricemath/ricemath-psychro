"""Acceptance checks; build wasm and install the Python package before running.

Uses the existing gate invocation directly in memory, without reading a logfile.
Run the gate once to warm the offline build before these bounded scenarios.
"""
import importlib
from pathlib import Path
import re
import runpy
import subprocess

from pytest_bdd import given, scenarios, then, when

# Reuse the existing Rust API setup and scenario context.
from test_bdd_rust_f32_api import api_exists, context  # noqa: F401

ROOT = Path(__file__).resolve().parents[1]
WASM = ROOT / "target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm"
scenarios("features/f32_wasm_status.feature")


def run(*args, input=None):
    result = subprocess.run(args, cwd=ROOT, text=True, input=input,
                            capture_output=True, timeout=55)
    assert result.returncode == 0, result.stdout + result.stderr
    return result.stdout


# New step: existing steps exercise Rust only, so this checks the built wasm ABI under Node.
@when("the built wasm exports are exercised against Rust f32 results")
def exercise_wasm(context):
    samples = run("nice", "-n", "10", "cargo", "run", "--offline", "-j", "4", "--quiet",
                  "-p", "ricemath-psychro-wasm", "--example", "f32_contract")
    context["wasm"] = run("node", "tools/wasm-replay/f32-contract.js", str(WASM), input=samples)


# New step: assert the actual wasm export, numeric and error checks completed.
@then("all 45 f32 exports and supported SI and IP calls match Rust")
def wasm_matches(context):
    assert "45 named exports, 86 SI/IP calls match Rust; f64 and errors preserved" in context["wasm"]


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


# New step: existing Rust steps do not import the installed Python distribution.
@given("the installed Python package")
def python_package(context):
    context["package"] = importlib.import_module("ricemath.thermo.psychro")


# New step: inspect the real modules rather than treating generated stubs as installed code.
@when("its public function inventory is inspected")
def inspect_python(context):
    context["python_modules"] = [
        importlib.import_module("ricemath.thermo._core"),
        context["package"],
        context["package"].si,
        context["package"].ip,
    ]


# New step: check spec-defined f64 inventory and reject f32 additions to the public package.
@then("its f64 functions remain available without f32 counterparts")
def python_matches(context):
    package = context["package"]
    for spec in (ROOT / "spec/psychro").glob("*.yaml"):
        text = spec.read_text(encoding="utf-8")
        for unit in ("si", "ip"):
            if re.search(rf"^  {unit}:$", text, re.M):
                assert callable(getattr(getattr(package, unit), spec.stem))
    for module in context["python_modules"]:
        assert not any(n.endswith("_f32") or n in ("si32", "ip32", "MoistAir32") for n in dir(module))


# New step: no existing step invokes and captures the repository gate without a logfile.
@when("the existing repository gate runs")
def run_gate(context):
    context["gate"] = run("nice", "-n", "10", "tools/gate.sh")


# New step: require the gate's final success marker after a successful process exit.
@then("it exits successfully and ends with GATE GREEN")
def gate_matches(context):
    assert context["gate"].rstrip().endswith("GATE GREEN")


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
