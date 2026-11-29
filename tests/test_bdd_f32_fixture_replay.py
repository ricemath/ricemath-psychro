"""BDD acceptance checks for the f32 tolerance of the specs and the f32 fixture replay.

Needs pytest and pytest-bdd. The specgen scenario also needs the oracle environment of
tools/oracle (mpmath and PyYAML, the `.venv` named in tools/oracle/specgen.py): run this file with
that environment's python, `python -m pytest tests/test_bdd_f32_fixture_replay.py`.
The replay scenarios run `cargo test --offline --test fixtures_replay`.
"""
import json
import math
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import yaml
from pytest_bdd import given, scenarios, then, when

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

import functions as fx  # noqa: E402

scenarios("features/f32_fixture_replay.feature")


@pytest.fixture
def context():
    return {}


def ulp32(x):
    """Spacing of binary32 numbers above |x| rounded to binary32, from frexp (not from specgen)."""
    a = abs(struct.unpack("<f", struct.pack("<f", x))[0])
    if a == 0.0:
        return 2.0 ** -149
    _, e = math.frexp(a)
    return max(2.0 ** (e - 24), 2.0 ** -149)


def ulp_term(spec, unit, quantity, value, ulps):
    """`ulps` f32 ULPs of `value` in the unit of the route tolerance."""
    d = ulps * ulp32(value)
    if "solver_tolerance" in spec["behaviour"] and quantity in ("t_dew_point", "t_wet_bulb"):
        return d * 5.0 / 9.0 if unit == "ip" else d
    den = abs(value) + fx.QTY[quantity][4]
    return d / den if den > 0 else d


def numeric_routes(spec):
    return [r for r in spec["validation"] if isinstance(r["tolerance"], (int, float))]


def load_specs(directory):
    return {p.stem: yaml.safe_load(p.read_text(encoding="utf-8")) for p in sorted(Path(directory).glob("*.yaml"))}


def cargo_test(*args):
    result = subprocess.run(
        ["nice", "-n", "10", "cargo", "test", "--offline", "-j", "4", "--test", "fixtures_replay", *args,
         "--", "--nocapture"],
        cwd=ROOT, text=True, capture_output=True, timeout=55,
    )
    assert result.returncode == 0, result.stdout + result.stderr
    return result.stdout


# New step: no existing step reads the committed specs and sorts their reference values by which term dominates.
@given("specs with both f64-dominant and f32-ULP-dominant tolerances")
def both_kinds(context):
    specs = load_specs(ROOT / "spec" / "psychro")
    kinds = set()
    for spec in specs.values():
        ulps = spec["accuracy"]["f32"]["ulps"]
        for ex in spec["examples"]:
            for q, v in ex["outputs"].items():
                for r in numeric_routes(spec):
                    kinds.add("f64" if r["tolerance"] > ulp_term(spec, ex["variant"], q, v, ulps) else "f32")
    assert kinds == {"f64", "f32"}, kinds
    context["committed"] = specs


# New step: no existing step runs the spec generator; it writes into a temporary folder only.
@when("tools/oracle/specgen.py generates the specs")
def generate(context, tmp_path):
    result = subprocess.run(
        [sys.executable, "-I", "tools/oracle/specgen.py", "--fixtures", "tests/fixtures", "--out", str(tmp_path)],
        cwd=ROOT, text=True, capture_output=True, timeout=55,
    )
    assert result.returncode == 0, result.stdout + result.stderr
    context["generated"] = load_specs(tmp_path)
    context["generated_text"] = {p.stem: p.read_text(encoding="utf-8") for p in tmp_path.glob("*.yaml")}


# New step: the f32 tolerance block is new in the spec format, so no existing step checks it.
@then("every generated spec contains an f32 tolerance")
def has_f32(context):
    generated = context["generated"]
    assert len(generated) == len(fx.FUNCTIONS)
    for name, spec in generated.items():
        assert spec["accuracy"]["f32"]["ulps"] == 2, name
        for r in spec["validation"]:
            assert r["f32_tolerance"]["f32_ulps"] == 2, (name, r["kind"])
            assert r["f32_tolerance"]["f64_tolerance"] == r["tolerance"], (name, r["kind"])
        for ex in spec["examples"]:
            assert set(ex["f32_tolerance"]) == set(ex["outputs"]), name
    committed = {p.stem: p.read_text(encoding="utf-8") for p in (ROOT / "spec" / "psychro").glob("*.yaml")}
    assert committed == context["generated_text"], "spec/psychro is not the output of specgen.py"


# New step: checks the max rule of the row on every reference value, against an independent ULP.
@then("the tolerance used for each reference value is the greater of the f64 tolerance and two f32 ULPs")
def greater(context):
    import specgen

    for name, spec in context["generated"].items():
        f = next(x for x in fx.FUNCTIONS if x["name"] == name)
        o_tol = spec["validation"][0]["tolerance"]
        for ex in spec["examples"]:
            u = ex["variant"]
            for q, v in ex["outputs"].items():
                assert ex["f32_tolerance"][q] == max(o_tol, ulp_term(spec, u, q, v, 2)), (name, q)
                for r in numeric_routes(spec):
                    got = specgen.f32_tolerance(r["tolerance"], v, q, u, specgen.solver_output(f, q))
                    assert got == max(r["tolerance"], ulp_term(spec, u, q, v, 2)), (name, r["kind"], q)


# New step: no existing step reads the fixture inventory that the generator recorded.
@given("the existing fixture inventory")
def inventory(context):
    totals = json.loads((ROOT / "tests" / "fixtures" / "measurements.json").read_text(encoding="utf-8"))["totals"]
    files = sorted(p.relative_to(ROOT).as_posix() for p in (ROOT / "tests" / "fixtures").glob("*/*.jsonl"))
    assert len(files) == totals["files"]
    context["files"] = files


# New step: runs the f64 and the f32 replay of the existing Rust replay test file.
@when("fixture replay runs")
def replay(context):
    context["out"] = cargo_test()


# New step: reads the f32 replay result that the Rust test prints.
@then("every row exercises its f32 function at its spec f32 tolerance")
def f32_replayed(context):
    out = context["out"]
    assert "test every_fixture_row_passes_in_f32_at_the_spec_f32_tolerance ... ok" in out, out
    assert "f32 rows replayed: " in out, out


# New step: the f64 replay and the unchanged fixture files are two separate observable outcomes.
@then("the f64 replay still runs and the fixture file inventory is unchanged")
def f64_and_inventory(context):
    out = context["out"]
    assert "test every_fixture_row_passes_at_the_spec_tolerance ... ok" in out, out
    files = sorted(p.relative_to(ROOT).as_posix() for p in (ROOT / "tests" / "fixtures").glob("*/*.jsonl"))
    assert files == context["files"]
    status = subprocess.run(["git", "status", "--porcelain", "--", "tests/fixtures"], cwd=ROOT, text=True,
                            capture_output=True, check=True)
    assert status.stdout == "", status.stdout


# New step: runs the two Rust checks that feed the f32 replay a mismatched row and an error row.
@when("f32 replay checks a row with a numeric mismatch beyond its f32 tolerance and a row with an expected error")
def negative(context):
    context["out"] = cargo_test("f32_replay_")


# New step: reports the mismatch check of the Rust test as a BDD outcome.
@then("replay reports a failure for the mismatched row")
def mismatch(context):
    assert "test f32_replay_reports_a_row_beyond_its_f32_tolerance ... ok" in context["out"], context["out"]


# New step: reports the expected-error check of the Rust test as a BDD outcome.
@then("replay checks the returned error against the expectation")
def error_checked(context):
    assert "test f32_replay_checks_expected_errors ... ok" in context["out"], context["out"]
