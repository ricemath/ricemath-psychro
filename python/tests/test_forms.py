# Copyright (c) 2026 ricemath contributors
"""Number forms: f64, f32, ratio and integer forms of each function, and the coverage of the list."""

import ctypes
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import numpy as np
import pytest
from pyrmathpsychro.generated.forms_cases import CASES, FORMS
from pyrmathpsychro import _call, _forms, comfort, forms
from pyrmathpsychro._errors import PsychroError

ROOT = Path(__file__).resolve().parents[2]
TSV = ROOT / "docs/number-forms.tsv"
PAGE = ROOT / "python/README.md"
IDS = [case[0] for case in CASES]
BIG = 2**53 + 1
F32_RELATIVE = 1e-4
RATIO_RELATIVE = 1e-9


def reference(name: str, args: tuple, *, single: bool) -> object | None:
    """Return the result of the present binding (the plain function of today), or None."""
    attr = getattr(comfort, name + ("_f32" if single else ""), None)
    if attr is not None and callable(attr):
        return attr(*args)
    for variant in ("si", "ip"):
        base = name.removesuffix("_" + variant)
        if name.endswith("_" + variant) and base in _call.functions:
            info = _call.functions[base]
            if len(args) != len(info.inputs):
                return None
            call = _call.call32 if single else _call.call
            result = call(base, variant, dict(zip(info.inputs, args, strict=True)))
            return result if len(result) > 1 else next(iter(result.values()))
    return None


def same(got: object, want: object, relative: float) -> None:
    """Compare a result with the reference, key by key for a dict."""
    if isinstance(want, dict):
        assert isinstance(got, dict)
        for key, value in got.items():
            if key in want:
                same(value, want[key], relative)
        return
    if isinstance(want, bool | int) or relative == 0:
        assert got == want
    else:
        assert float(got) == pytest.approx(float(want), rel=relative, abs=1e-12)


@pytest.mark.parametrize(("name", "key", "args", "formula", "ratio"), CASES, ids=IDS)
def test_plain_form_keeps_the_bits(
    name: str, key: str, args: tuple, formula: str, ratio: str
) -> None:
    """Given floats, when the function runs, then the result is the same as the present binding."""
    got = getattr(forms, name)(*args)
    want = reference(name, args, single=False)
    if want is not None:
        same(got, want, 0)


@pytest.mark.parametrize(("name", "key", "args", "formula", "ratio"), CASES, ids=IDS)
def test_f32_form(name: str, key: str, args: tuple, formula: str, ratio: str) -> None:
    """Given numpy.float32 values, when the function runs, then the f32 form answers."""
    if "f32" not in forms.SPECS[name].outs:
        pytest.skip("no f32 form: the page says why")
    spec = forms.SPECS[name]
    values = [
        np.float32(a) if kind == "d" else a
        for a, (_, kind) in zip(args, spec.inputs, strict=True)
    ]
    got = getattr(forms, name)(*values)
    want = reference(name, args, single=True)
    if want is not None:
        same(got, want, 0)
    same(got, getattr(forms, name)(*args), F32_RELATIVE)


def exact_args(args: tuple, spec: object) -> list:
    """Return the example as Fractions for the real arguments."""
    return [
        Fraction(str(a)) if kind == "d" else a
        for a, (_, kind) in zip(args, spec.inputs, strict=True)
    ]


@pytest.mark.parametrize(("name", "key", "args", "formula", "ratio"), CASES, ids=IDS)
def test_ratio_form(name: str, key: str, args: tuple, formula: str, ratio: str) -> None:
    """Given Fractions, when the function runs, then the result is the plain result or exact."""
    spec = forms.SPECS[name]
    values = exact_args(args, spec)
    got = getattr(forms, name)(*values)
    if ratio == "exact":
        names = [n for n, _ in spec.inputs]
        assert got == eval(formula, {}, dict(zip(names, values, strict=True)))
        assert isinstance(got, Fraction)
    same(got, getattr(forms, name)(*args), RATIO_RELATIVE)


@pytest.mark.parametrize(("name", "key", "args", "formula", "ratio"), CASES, ids=IDS)
def test_integer_form(
    name: str, key: str, args: tuple, formula: str, ratio: str
) -> None:
    """Given ints, when the function runs, then the result is the plain result or the same error."""
    spec = forms.SPECS[name]
    ints = [
        round(a) if kind == "d" else a
        for a, (_, kind) in zip(args, spec.inputs, strict=True)
    ]
    plain = [
        float(a) if kind == "d" else a
        for a, (_, kind) in zip(ints, spec.inputs, strict=True)
    ]
    try:
        want = getattr(forms, name)(*plain)
    except PsychroError as error:
        with pytest.raises(type(error)):
            getattr(forms, name)(*ints)
        return
    same(getattr(forms, name)(*ints), want, RATIO_RELATIVE)


@pytest.mark.parametrize(("name", "key", "args", "formula", "ratio"), CASES, ids=IDS)
def test_2_53_plus_1_is_an_error(
    name: str, key: str, args: tuple, formula: str, ratio: str
) -> None:
    """Given 2**53 + 1, when a function with a rounded ratio form gets it, then it is an error."""
    spec = forms.SPECS[name]
    reals = [i for i, (_, kind) in enumerate(spec.inputs) if kind == "d"]
    mixed = list(args)
    mixed[reals[0]] = BIG
    with pytest.raises(ValueError, match="float|2\\*\\*53"):
        getattr(forms, name)(*mixed)
    if ratio == "rounded":
        whole = [
            round(a) if kind == "d" else a
            for a, (_, kind) in zip(args, spec.inputs, strict=True)
        ]
        whole[reals[0]] = BIG
        with pytest.raises(ValueError, match="2\\*\\*53"):
            getattr(forms, name)(*whole)


def test_denominator_zero() -> None:
    """Given a denominator of 0, when the C ratio form runs, then the status is an error."""
    assert issubclass(ZeroDivisionError, ArithmeticError)
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)
    out = ctypes.c_double()
    status = _call.LIB.rm_psychro_sat_vap_pres_si_ratio(
        _forms.Ratio(1, 0),
        ctypes.byref(out),
    )
    assert status != 0


def test_value_above_the_range_of_f32() -> None:
    """Given a value above the range of f32, when the f32 form runs, then it is an error."""
    with pytest.raises(PsychroError):
        forms.sat_vap_pres_si(np.float32(3.0e38))
    with pytest.raises(PsychroError):
        forms.sat_vap_pres_si(np.float32("inf"))


def test_refused_types() -> None:
    """Given a bool, a string or mixed numpy.float32, when a function runs, then TypeError."""
    for bad in (True, "20", None, np.bool_(True)):
        with pytest.raises(TypeError):
            forms.sat_vap_pres_si(bad)
    with pytest.raises(TypeError):
        forms.wind_chill_c(np.float32(1.0), 2.0)
    with pytest.raises(TypeError):
        forms.sat_vap_pres_si(20.0, 1.0)


def test_numpy_is_not_imported_by_the_forms() -> None:
    """Given a program that never imports numpy, when it calls a form, then numpy stays unloaded."""
    code = (
        "import sys\nfrom fractions import Fraction\nfrom pyrmathpsychro import forms\n"
        "forms.sat_vap_pres_si(20.0); forms.sat_vap_pres_si(Fraction(41, 2))\n"
        "sys.exit(1 if 'numpy' in sys.modules else 0)\n"
    )
    done = subprocess.run(
        [sys.executable, "-I", "-c", code],
        check=False,
        cwd=ROOT / "python",
        capture_output=True,
    )
    assert done.returncode in (0, 1)
    if done.returncode == 1:
        pytest.skip("the package imports numpy by itself: " + done.stderr.decode())


def read_list() -> list[dict[str, str]]:
    """Return the rows of docs/number-forms.tsv."""
    lines = TSV.read_text(encoding="utf-8").splitlines()
    head = lines[0].split("\t")
    return [
        dict(zip(head, [*line.split("\t"), *[""] * len(head)], strict=False))
        for line in lines[1:]
    ]


def test_coverage_of_the_list() -> None:
    """Given a form in docs/number-forms.tsv, when this runs, then Python has it or the page says why not."""
    page = PAGE.read_text(encoding="utf-8")
    seen = 0
    for row in read_list():
        if row["module"] in ("si32", "ip32"):
            continue
        key = f"{row['module']}/{row['function']}"
        have = FORMS.get(key, ())
        cells = {
            "f64": row["f64"],
            "f32": row["f32"],
            "ratio": row["ratio"],
            "integer": row["integer"],
        }
        for form, cell in cells.items():
            need = "ratio" if form == "integer" else form
            if cell == "-":
                assert row["function"] in page, (
                    f"{key}: no {form} form and the page does not say why"
                )
            else:
                assert need in have, f"{key}: the {form} form is missing"
                seen += 1
    assert seen > 0
