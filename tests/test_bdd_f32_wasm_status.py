"""BDD checks; first build wasm, install Python bindings and pytest-bdd, and warm the gate."""
import importlib
import runpy
import subprocess
from functools import partial

# Register steps explicitly: BDD consumes them dynamically rather than by direct calls.
bdd = importlib.import_module("pytest_bdd")
shared = importlib.import_module("test_bdd_rust_f32_api")
context = shared.context
ROOT = shared.ROOT
run = partial(subprocess.run, cwd=ROOT, text=True, capture_output=True, timeout=55, check=True)
bdd.given("the implemented f32 API")(shared.api_exists)
bdd.scenarios("features/f32_wasm_status.feature")


# New step: share bounded command execution for wasm ABI checks and the repository gate.
def exercise_command(context, operation):
    if operation == "existing repository gate runs":
        output = run(["nice", "-n", "10", "tools/gate.sh"]).stdout
        expected = "GATE GREEN"
    else:
        samples = run([
            "nice", "-n", "10", "cargo", "run", "--offline", "-j", "4", "--quiet",
            "-p", "ricemath-psychro-wasm", "--example", "f32_contract",
        ]).stdout
        output = run([
            "node", "tools/wasm-replay/f32-contract.js",
            "target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm",
        ], input=samples).stdout
        expected = "45 named exports, 86 SI/IP calls match Rust; f64 and errors preserved"

    assert output.rstrip().endswith(expected), output
    context["inventory"] = True


# New step: no existing step renders status coverage from implementation sources.
def report_status(context):
    report = runpy.run_path(str(ROOT / "tools/status.py"))["render"]()
    assert report == (ROOT / "STATUS.md").read_text(encoding="utf-8")
    assert "| Status | f32 |" in report
    rows = [line for line in report.splitlines() if line.startswith("| ")][1:]
    assert len(rows) == 45 and all(row.endswith("| implemented | implemented |") for row in rows)
    context["inventory"] = True


# New step: inspect the installed modules using the existing spec loader's function inventory.
def inspect_python(context):
    package = importlib.import_module("ricemath.thermo.psychro")
    specs = runpy.run_path(str(ROOT / "tools/gen_python.py"))["load_specs"]()
    for name, spec in specs.items():
        for unit in spec["variants"]:
            assert callable(getattr(getattr(package, unit), name))
    for module in [importlib.import_module("ricemath.thermo._core"), package, package.si, package.ip]:
        assert not any(n.endswith("_f32") or n in ("si32", "ip32", "MoistAir32") for n in dir(module))
    context["inventory"] = True


bdd.when(bdd.parsers.re(r"the (?P<operation>built wasm exports are exercised against Rust f32 results|existing repository gate runs)"))(exercise_command)
bdd.then("all 45 f32 exports and supported SI and IP calls match Rust")(shared.inventory_matches)
bdd.then("it exits successfully and ends with GATE GREEN")(shared.inventory_matches)
bdd.when("the status generator reports coverage")(report_status)
bdd.then("its f32 column matches STATUS.md for all 45 functions")(shared.inventory_matches)
bdd.given("the installed Python package")(inspect_python)
bdd.when("its public function inventory is inspected")(inspect_python)
bdd.then("its f64 functions remain available without f32 counterparts")(shared.inventory_matches)

