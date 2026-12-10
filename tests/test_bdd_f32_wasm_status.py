"""BDD checks; first build wasm, install Python bindings and pytest-bdd, and warm the gate."""
import ctypes
import importlib
import importlib.util
import re
import runpy
import shutil
import subprocess
import tomllib
from functools import partial
from pathlib import Path
from types import ModuleType

import pytest

# Register steps explicitly: BDD consumes them dynamically rather than by direct calls.
bdd = importlib.import_module("pytest_bdd")
shared = importlib.import_module("test_bdd_rust_f32_api")
context = shared.context
ROOT = shared.ROOT
run = partial(subprocess.run, cwd=ROOT, text=True, capture_output=True, timeout=55, check=True)
bdd.given("the implemented f32 API")(shared.api_exists)
bdd.given("the existing f64 SI and IP APIs")(shared.api_exists)
bdd.scenarios("features/f32_wasm_status.feature")


# New step: share bounded command execution for wasm ABI checks and the repository gate.
def exercise_command(context: dict[str, bool], operation: str) -> None:
    """Run the gate or the wasm contract and check how its output ends."""
    if operation == "existing repository gate runs":
        output = run(["nice", "-n", "10", "tools/gate.sh"]).stdout
        expected = "GATE GREEN"
    else:
        command = (
            "nice -n 10 cargo run --offline -j 4 --quiet "
            "-p ricemath-psychro-wasm --example f32_contract"
        )
        samples = run(command.split()).stdout
        wasm = "target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm"
        output = run(["node", "tools/wasm-replay/f32-contract.js", wasm], input=samples).stdout
        expected = "45 named exports, 86 SI/IP calls match Rust; f64 and errors preserved"

    assert output.rstrip().endswith(expected), output
    context["inventory"] = True


# New step: no existing step renders status coverage from implementation sources.
def report_status(context: dict[str, bool]) -> None:
    """Check that STATUS.md is current and marks all 45 functions in f32."""
    report = runpy.run_path(str(ROOT / "tools/status.py"))["render"]()
    assert report == (ROOT / "STATUS.md").read_text(encoding="utf-8")
    assert "| Status | f32 |" in report
    rows = [line for line in report.splitlines() if line.startswith("| ")][1:]
    assert len(rows) == 45
    assert all(row.endswith("| implemented | implemented |") for row in rows)
    context["inventory"] = True


# New step: inspect the installed modules using the existing spec loader's function inventory.
def inspect_python(context: dict[str, bool]) -> None:
    """Check that the Python package has the f64 functions and no f32 ones."""
    package = importlib.import_module("ricemath.thermo.psychro")
    specs = runpy.run_path(str(ROOT / "tools/spec_read.py"))["load_specs"]()
    for name, spec in specs.items():
        for unit in spec["variants"]:
            assert callable(getattr(getattr(package, unit), name))
    core = importlib.import_module("ricemath.thermo._core")
    f32_only = ("si32", "ip32", "MoistAir32")
    for module in [core, package, package.si, package.ip]:
        assert not any(n.endswith("_f32") or n in f32_only for n in dir(module))
    context["inventory"] = True


bdd.when(
    bdd.parsers.re(
        r"the (?P<operation>built wasm exports are exercised against Rust f32 results"
        r"|existing repository gate runs)"
    )
)(exercise_command)
bdd.then("all 45 f32 exports and supported SI and IP calls match Rust")(shared.inventory_matches)
bdd.then("it exits successfully and ends with GATE GREEN")(shared.inventory_matches)
bdd.when("the status generator reports coverage")(report_status)
bdd.then("its f32 column matches STATUS.md for all 45 functions")(shared.inventory_matches)
bdd.given("the installed Python package")(inspect_python)
bdd.when("its public function inventory is inspected")(inspect_python)
bdd.then("its f64 functions remain available without f32 counterparts")(shared.inventory_matches)


# Native C uses the same spec inventory and bounded command runner as the wasm checks.
outcomes = importlib.import_module("test_bdd_portable_math")

def generator() -> ModuleType:
    """Load tools/gen_capi.py as a module."""
    spec = importlib.util.spec_from_file_location("gen_capi", ROOT / "tools/gen_capi.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# New step: exercise the generator's stale-file exit and diagnostic behavior on isolated copies.
def check_generator(
    context: dict[str, bool],
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Check that the C generator names each stale file and exits with status one."""
    run(["python3", "-I", "tools/gen_capi.py", "--check"])
    gen = generator()
    files = gen.build()
    monkeypatch.setattr(gen, "ROOT", tmp_path)
    monkeypatch.setattr(gen, "build", lambda: files)
    monkeypatch.setattr(gen.sys, "argv", ["gen_capi.py", "--check"])
    for name, text in files.items():
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    assert gen.main() == 0
    for name, text in files.items():
        path = tmp_path / name
        path.write_text(text + "/* changed */\n")
        assert gen.main() == 1
        assert name in capsys.readouterr().err
        path.write_text(text)
    context["checked"] = True


# New step: compile and link the shipped smoke source with the required strict flags.
def smoke(context: dict[str, bool], tmp_path: Path) -> None:
    """Compile and run the C99 smoke program."""
    if shutil.which("cc") is None:
        pytest.skip("cc unavailable")
    binary = tmp_path / "smoke"
    run(["cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", "capi/generated",
         "capi/tests/smoke.c", "target/release/libricemath_psychro_capi.a",
         "-ldl", "-lpthread", "-lm", "-o", str(binary)])
    output = run([str(binary)]).stdout
    assert "f64:" in output
    assert "f32:" in output
    context["checked"] = True


# New step: cover late bundle errors and every null output position in both precisions and units.
def invalid_calls(context: dict[str, bool]) -> None:
    """Check that C API errors report their kind and leave every output unchanged."""
    lib = ctypes.CDLL(str(ROOT / "target/release/libricemath_psychro_capi.so"))
    lib.rm_psychro_error_kind_name.restype = ctypes.c_char_p
    for variant, temperature, pressure in (("si", 25, 101325), ("ip", 77, 14.696)):
        for typ, suffix in ((ctypes.c_double, ""), (ctypes.c_float, "_f32")):
            fn = getattr(lib, f"rm_psychro_calc_from_rel_hum_{variant}{suffix}")
            fn.argtypes = [typ] * 3 + [ctypes.POINTER(typ)] * 7
            fn.restype = ctypes.c_int32
            values = [typ(-123) for _ in range(7)]
            pointers = [ctypes.pointer(v) for v in values]
            for k in range(7):
                args = pointers.copy()
                args[k] = ctypes.POINTER(typ)()
                assert fn(temperature, 0.5, pressure, *args) == 5
                assert all(v.value == -123 for v in values)
            for args, code in (((temperature, 2, pressure), 513),
                               ((temperature, 0.5, 0), 769),
                               ((temperature, 0.5, 0.1), 770),
                               ((float("nan"), 0.5, pressure), 260),
                               ((temperature, float("inf"), pressure), 516)):
                assert fn(*args, *pointers) == code
                assert all(v.value == -123 for v in values)
                kind = code & 255
                assert lib.rm_psychro_error_kind(code) == kind
                assert lib.rm_psychro_error_kind_name(code) == {
                    1: b"out_of_range", 2: b"inconsistent_inputs", 4: b"non_finite",
                }[kind]
            assert fn(temperature, 0.5, pressure, *pointers) == 0
            assert all(v.value != -123 for v in values)
    lib.rm_psychro_version.restype = ctypes.c_char_p
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
    assert lib.rm_psychro_version().decode() == manifest["package"]["version"]
    context["checked"] = True


# New step: independently compare every declaration, parameter order, unit, range and citation.
def compare_header(context: dict[str, bool]) -> None:
    """Compare the C header with the specs, the Rust signatures and the library."""
    gen = generator()
    lib = ctypes.CDLL(str(ROOT / "target/release/libricemath_psychro_capi.so"))
    header = (ROOT / "capi/generated/ricemath_psychro.h").read_text()
    declarations = set(re.findall(r"int32_t (rm_psychro_\w+)\(", header))
    expected = {"rm_psychro_error_kind"}
    for name, spec in gen.load_specs().items():
        for variant, data in spec["variants"].items():
            params = gen.rust_params(variant)[name]
            for ctyp, suffix in (("double", ""), ("float", "_f32")):
                symbol = f"rm_psychro_{name}_{variant}{suffix}"
                expected.add(symbol)
                declaration = header.index("int32_t " + symbol + "(")
                comment = header[header.rfind("/*", 0, declaration):declaration]
                args = [f"{ctyp} {p}" for p in params]
                args += [f'{ctyp} *out_{o["name"]}' for o in data["outputs"]]
                assert f'int32_t {symbol}({", ".join(args)});' in header
                assert spec["summary"].strip() in comment
                for item in data["inputs"] + data["outputs"]:
                    assert f'unit {item["unit"]}.' in comment
                    assert gen.range_text(item) in comment
                for citation in spec["citations"]:
                    assert gen.cite_text(citation) in comment
                assert getattr(lib, symbol)
    assert declarations == expected
    context["checked"] = True


# New step: C++ requires its own compiler and language linkage syntax check.
def cpp_header(tmp_path: Path) -> None:
    """Check that the header compiles as C++11."""
    if shutil.which("c++") is None:
        pytest.skip("c++ unavailable")
    source = tmp_path / "header.cpp"
    source.write_text('#include "ricemath_psychro.h"\n')
    run(["c++", "-std=c++11", "-Wall", "-Wextra", "-Werror", "-fsyntax-only",
         "-I", "capi/generated", str(source)])


bdd.given("the built native C library")(shared.api_exists)
bdd.when("the native C generator is checked including changed copies")(check_generator)
bdd.then("every stale generated file is named with exit status one")(outcomes.checked)
bdd.when("the C99 smoke program is compiled and run")(smoke)
bdd.then("its f64 and f32 calls and error checks pass")(outcomes.checked)
bdd.when("invalid inputs and null bundle outputs are passed to the C API")(invalid_calls)
bdd.then("error positions and kinds match and no output is changed")(outcomes.checked)
bdd.when("the native header is compared with the specs and Rust signatures")(compare_header)
bdd.then("each precision and variant has its declaration and exact spec citations")(
    outcomes.checked
)
bdd.then("the header compiles with C++11 warnings as errors")(cpp_header)
