"""Native C acceptance checks; build the release C crate before this bounded run."""
import ctypes
import importlib
import importlib.util
import re
import shutil
import subprocess
import tomllib
from functools import partial

import pytest

# Register BDD steps explicitly: pytest-bdd discovers their registered fixtures.
bdd = importlib.import_module("pytest_bdd")

shared = importlib.import_module("test_bdd_rust_f32_api")
ROOT = shared.ROOT
context = shared.context
outcomes = importlib.import_module("test_bdd_portable_math")
bdd.scenarios("features/capi.feature")


run = partial(subprocess.run, cwd=ROOT, capture_output=True, text=True, timeout=55, check=True)


def generator():
    spec = importlib.util.spec_from_file_location("gen_capi", ROOT / "tools/gen_capi.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# New step: exercise the generator's stale-file exit and diagnostic behavior on isolated copies.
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
    context["checked"] = True


# New step: compile and link the shipped smoke source with the required strict flags.
def smoke(context, tmp_path):
    if shutil.which("cc") is None:
        pytest.skip("cc unavailable")
    binary = tmp_path / "smoke"
    run(["cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", "capi/generated",
         "capi/tests/smoke.c", "target/release/libricemath_psychro_capi.a",
         "-ldl", "-lpthread", "-lm", "-o", str(binary)])
    output = run([str(binary)]).stdout
    assert "f64:" in output and "f32:" in output
    context["checked"] = True


# New step: cover late bundle errors and every null output position in both precisions and units.
def invalid_calls(context):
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
    assert lib.rm_psychro_version().decode() == tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    context["checked"] = True


# New step: independently compare every declaration, parameter order, unit, range and citation.
def compare_header(context):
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
def cpp_header(tmp_path):
    if shutil.which("c++") is None:
        pytest.skip("c++ unavailable")
    source = tmp_path / "header.cpp"
    source.write_text('#include "ricemath_psychro.h"\n')
    run(["c++", "-std=c++11", "-Wall", "-Wextra", "-Werror", "-fsyntax-only",
         "-I", "capi/generated", str(source)])


bdd.given("the existing f64 SI and IP APIs")(shared.api_exists)
bdd.given("the built native C library")(shared.api_exists)
bdd.when("the native C generator is checked including changed copies")(check_generator)
bdd.then("every stale generated file is named with exit status one")(outcomes.checked)
bdd.when("the C99 smoke program is compiled and run")(smoke)
bdd.then("its f64 and f32 calls and error checks pass")(outcomes.checked)
bdd.when("invalid inputs and null bundle outputs are passed to the C API")(invalid_calls)
bdd.then("error positions and kinds match and no output is changed")(outcomes.checked)
bdd.when("the native header is compared with the specs and Rust signatures")(compare_header)
bdd.then("each precision and variant has its declaration and exact spec citations")(outcomes.checked)
bdd.then("the header compiles with C++11 warnings as errors")(cpp_header)
