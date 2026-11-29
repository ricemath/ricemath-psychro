"""Native C acceptance checks; build the release C crate before this bounded run."""
import ctypes
import importlib
import importlib.util
import re
import shutil
import subprocess

import pytest
from pytest_bdd import given, when, then, scenarios

shared = importlib.import_module("test_bdd_rust_f32_api")
ROOT = shared.ROOT
context = shared.context
scenarios("features/capi.feature")
given("the existing f64 SI and IP APIs")(shared.api_exists)


def run(args):
    return subprocess.run(args, cwd=ROOT, capture_output=True, text=True, timeout=55, check=True)


def generator():
    spec = importlib.util.spec_from_file_location("gen_capi", ROOT / "tools/gen_capi.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# New step: exercise the generator's stale-file exit and diagnostic behavior on isolated copies.
@when("the native C generator is checked including changed copies")
def check_generator(context, tmp_path, monkeypatch, capsys):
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
    context["generator"] = True


# New step: expose both generated-file mutation checks as a BDD outcome.
@then("every stale generated file is named with exit status one")
def generator_passed(context):
    assert context["generator"]


# New step: load the native shared library for ABI checks without a Python binding dependency.
@given("the built native C library")
def native_library(context):
    context["library"] = ctypes.CDLL(str(ROOT / "target/release/libricemath_psychro_capi.so"))


# New step: compile and link the shipped smoke source with the required strict flags.
@when("the C99 smoke program is compiled and run")
def smoke(context, tmp_path):
    if shutil.which("cc") is None:
        pytest.skip("cc unavailable")
    binary = tmp_path / "smoke"
    run(["cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", "capi/generated",
         "capi/tests/smoke.c", "target/release/libricemath_psychro_capi.a",
         "-ldl", "-lpthread", "-lm", "-o", str(binary)])
    context["smoke"] = run([str(binary)]).stdout


# New step: the smoke source reports both successful precisions and returns failure on bad errors.
@then("its f64 and f32 calls and error checks pass")
def smoke_passed(context):
    assert "f64:" in context["smoke"] and "f32:" in context["smoke"]


# New step: cover late bundle errors and every null output position in both precisions and units.
@when("invalid inputs and null bundle outputs are passed to the C API")
def invalid_calls(context):
    lib = context["library"]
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
                args[k] = None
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
    import tomllib
    assert lib.rm_psychro_version().decode() == tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    context["errors"] = True


# New step: report preservation checks for all seven bundle outputs and encoded input positions.
@then("error positions and kinds match and no output is changed")
def errors_passed(context):
    assert context["errors"]


# New step: independently compare every declaration, parameter order, unit, range and citation.
@when("the native header is compared with the specs and Rust signatures")
def compare_header(context):
    gen = generator()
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
                assert getattr(context["library"], symbol)
    assert declarations == expected
    context["header"] = True


# New step: expose the exhaustive header and dynamic-export inventory check.
@then("each precision and variant has its declaration and exact spec citations")
def header_passed(context):
    assert context["header"]


# New step: C++ requires its own compiler and language linkage syntax check.
@then("the header compiles with C++11 warnings as errors")
def cpp_header(tmp_path):
    if shutil.which("c++") is None:
        pytest.skip("c++ unavailable")
    source = tmp_path / "header.cpp"
    source.write_text('#include "ricemath_psychro.h"\n')
    run(["c++", "-std=c++11", "-Wall", "-Wextra", "-Werror", "-fsyntax-only",
         "-I", "capi/generated", str(source)])
