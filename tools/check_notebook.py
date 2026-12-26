#!/usr/bin/env python3
"""Run notebooks/first_steps.ipynb in plain Python and compare its stored outputs (standard library only).

Run: python3 -I tools/check_notebook.py [--self-test]

Each code cell is run again, in order, in one namespace, with the package from python/ (the
same path as PYTHONPATH=python for the Python tests in tools/gate.sh). The printed text of each
cell must match the stored text. Numbers in the text must agree with the stored ones to 1e-12
relative (1e-12 absolute for zero). A mismatch names the cell. Jupyter is not needed.

Values from the docs: each entry in DOC_VALUES is a number printed on a documentation page and
the precision the page gives it. The check fails if the package disagrees with that page.
"""
import json
import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(ROOT / "python"))

import gen_notebook  # noqa: E402  (imported after the path is set)

NOTEBOOK = ROOT / "notebooks" / "first_steps.ipynb"
TOLERANCE = 1e-12
NUMBER = re.compile(r"[-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?")

# (label, page, value computed by the package, value on the page, decimals shown on the page)
# Page values are compared at the decimals that the page prints; 1e-12 applies to the notebook.
DOC_VALUES = [
    ("sat_vap_pres at 25 degC", "python/README.md command line", "sat_vap_pres", 3169.2164701436163, None),
    ("dew point at 25 degC, 0.5", "python/README.md quick start", "dew", 13.86, 2),
    ("wet bulb at 25 degC, 0.5", "python/README.md quick start", "wet", 17.89, 2),
    ("enthalpy at 25 degC, 0.5", "python/README.md quick start", "enthalpy", 50322, 0),
]


def package_values():
    """Return the values that DOC_VALUES compares, from the package."""
    import pyrmathpsychro as psy

    air = psy.moist_air("calc_from_rel_hum", "si",
                        {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0})
    return {
        "sat_vap_pres": psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0})["sat_vap_pres"],
        "dew": air.t_dew_point,
        "wet": air.t_wet_bulb,
        "enthalpy": air.moist_air_enthalpy,
    }


def same_number(stored, fresh):
    """Return True when two numbers agree to 1e-12 relative (absolute near zero)."""
    return math.isclose(stored, fresh, rel_tol=TOLERANCE, abs_tol=TOLERANCE)


def compare_text(stored, fresh):
    """Return None when the texts agree, else a reason. Numbers are compared by value."""
    if NUMBER.sub("#", stored) != NUMBER.sub("#", fresh):
        return f"text differs: stored {stored!r}, now {fresh!r}"
    s_numbers = [float(x) for x in NUMBER.findall(stored)]
    f_numbers = [float(x) for x in NUMBER.findall(fresh)]
    for s, f in zip(s_numbers, f_numbers):
        if not same_number(s, f):
            return f"number differs: stored {s!r}, now {f!r}"
    return None


def stored_texts(cell):
    """Return the stored printed text and the stored repr value of a code cell."""
    printed = "".join("".join(o.get("text", [])) for o in cell.get("outputs", [])
                      if o["output_type"] == "stream")
    value = "".join("".join(o["data"]["text/plain"]) for o in cell.get("outputs", [])
                    if o["output_type"] == "execute_result")
    return printed, value


def check(nb):
    """Return a list of failure messages for the notebook dict; empty when all agree."""
    code_cells = [c for c in nb["cells"] if c["cell_type"] == "code"]
    runs = gen_notebook.run_cells([("code", "".join(c["source"])) for c in code_cells])
    failures = []
    for k, (cell, (printed, value)) in enumerate(zip(code_cells, runs), start=1):
        s_printed, s_value = stored_texts(cell)
        reason = compare_text(s_printed, printed)
        if reason is None and value is not None:
            reason = compare_text(s_value, value)
        if reason is None and value is None and s_value:
            reason = "stored value but the cell now gives none"
        if reason:
            failures.append(f"code cell {k} of {len(code_cells)}: {reason}")
    fresh = package_values()
    for label, page, name, expected, decimals in DOC_VALUES:
        got = fresh[name]
        ok = got == expected if decimals is None else round(got, decimals) == expected
        if not ok:
            failures.append(f"{label}: package gives {got!r}, {page} says {expected!r}")
    return failures


def self_test(nb):
    """Change one stored number and check that the failure names that cell."""
    for cell in nb["cells"]:
        if cell["cell_type"] != "code":
            continue
        for out in cell.get("outputs", []):
            if out["output_type"] == "stream" and NUMBER.search("".join(out["text"])):
                text = "".join(out["text"])
                out["text"] = [NUMBER.sub(lambda m: str(float(m.group()) * 1.001), text, count=1)]
                failures = check(nb)
                if not any("code cell" in f and "number differs" in f for f in failures):
                    print("check_notebook self-test: a changed number was not caught", file=sys.stderr)
                    return 1
                print("check_notebook self-test: ok (changed number fails and names the cell)")
                return 0
    print("check_notebook self-test: no stored number found", file=sys.stderr)
    return 1


def main(argv):
    nb = json.loads(NOTEBOOK.read_text(encoding="utf-8"))
    if "--self-test" in argv:
        return self_test(nb)
    failures = check(nb)
    for line in failures:
        print("FAIL", line, file=sys.stderr)
    if failures:
        return 1
    print("check_notebook: every stored output agrees with the package")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
