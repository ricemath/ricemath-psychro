"""Generate every fixture file of ricemath-psychro (rows of validation routes O, X, T, M, I, L, U).

Run with the project virtual environment (it holds mpmath, PyYAML and CoolProp):

    .venv/bin/python -I tools/oracle/gen_fixtures.py --psychrolib DIR \
        --out tests/fixtures --date 2026-11-28

DIR is a clone of https://github.com/psychrometrics/psychrolib at the commit in PROVENANCE.md.
It is untrusted downloaded data: this script reads two test files as text and loads the Python
module of the library from a file path, and nothing runs with DIR as the working directory.

Every number written to a fixture comes from this script: the oracle (psychro_model.py, mpmath),
PsychroLib's own code, the test files of PsychroLib (parsed, not typed), or CoolProp.
Also writes tests/fixtures/measurements.json, which specgen.py reads to fill the tolerances.
"""

from __future__ import annotations

import argparse
import ast
import importlib
import importlib.util
import itertools
import json
import math
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from types import ModuleType, SimpleNamespace
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable, Iterator, Sequence

sys.path.insert(0, str(Path(__file__).resolve().parent))

import functions as fx
import mpmath
import psychro_model as pm
from mpmath import mpf

ARGS = argparse.Namespace()

GENERATOR = "tools/oracle/gen_fixtures.py"
GENERATOR_VERSION = "1.0"
SOLVER_OUTPUTS = {"t_dew_point", "t_wet_bulb"}
NEXT = math.nextafter
INF = math.inf
TRIPLE = {"si": 0.01, "ip": 32.018}
FREEZE = {"si": 0.0, "ip": 32.0}
# Targets for solver stress rows (S07): temperatures near the bracket ends and the triple point.
SOLVER_TARGETS = {
    "si": [-99.5, -50.0, -0.0001, 0.0099999, 0.01, 0.0100001, 0.5, 60.0, 99.9],
    "ip": [-147.0, -58.0, 31.9999, 32.0179, 32.018, 32.0181, 33.0, 140.0, 211.9],
}
# Hot, humid states (finding H9 of docs/psy-6-review.md): the wet-bulb bisection probes wet bulbs
# whose saturation pressure is not below the total pressure. Inputs only; every expected value
# comes from the oracle. Tuples follow the input order of the function.
HOT_HUMID = {
    "t_wet_bulb_from_hum_ratio": {
        "si": [
            (200.0, 0.2, 101325.0),
            (85.0, 0.004, 1000.0),
            (150.0, 0.2, 101325.0),
            (100.0, 0.05, 101325.0),
        ],
        "ip": [
            (392.0, 0.2, 14.696),
            (185.0, 0.004, 0.145),
            (302.0, 0.2, 14.696),
            (212.0, 0.05, 14.696),
        ],
    },
    "t_wet_bulb_from_rel_hum": {
        "si": [(200.0, 0.01, 101325.0), (150.0, 0.05, 101325.0)],
        "ip": [(392.0, 0.01, 14.696), (302.0, 0.05, 14.696)],
    },
    "t_wet_bulb_from_t_dew_point": {
        "si": [(200.0, 60.0, 101325.0), (150.0, 80.0, 101325.0)],
        "ip": [(392.0, 140.0, 14.696), (302.0, 176.0, 14.696)],
    },
}
ALIAS_OUT = {  # (f, g) -> {g input: ("out", f output) or ("copy", f input)}
    ("sat_vap_pres", "t_dew_point_from_vap_pres"): {"vap_pres": ("out", "sat_vap_pres")},
    ("vap_pres_from_t_dew_point", "t_dew_point_from_vap_pres"): {
        "t_dry_bulb": ("copy", "t_dew_point")
    },
    ("hum_ratio_from_t_dew_point", "t_dew_point_from_hum_ratio"): {
        "t_dry_bulb": ("copy", "t_dew_point")
    },
    ("moist_air_enthalpy", "t_dry_bulb_from_enthalpy_and_hum_ratio"): {
        "enthalpy": ("out", "moist_air_enthalpy")
    },
    ("moist_air_enthalpy", "hum_ratio_from_enthalpy_and_t_dry_bulb"): {
        "enthalpy": ("out", "moist_air_enthalpy")
    },
    ("moist_air_volume", "t_dry_bulb_from_moist_air_volume_and_hum_ratio"): {
        "volume": ("out", "moist_air_volume")
    },
}
ALIAS_REC = {  # (f, g) -> g output that recovers an f input with a different name
    ("t_dry_bulb_from_enthalpy_and_hum_ratio", "moist_air_enthalpy"): (
        "moist_air_enthalpy",
        "enthalpy",
    ),
    ("hum_ratio_from_enthalpy_and_t_dry_bulb", "moist_air_enthalpy"): (
        "moist_air_enthalpy",
        "enthalpy",
    ),
    ("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "moist_air_volume"): (
        "moist_air_volume",
        "volume",
    ),
    ("sat_vap_pres", "t_dew_point_from_vap_pres"): ("t_dew_point", "t_dry_bulb"),
    ("vap_pres_from_t_dew_point", "t_dew_point_from_vap_pres"): ("t_dew_point", "t_dew_point"),
}
RECIPROCAL = {("dry_air_density", "dry_air_volume"), ("dry_air_volume", "dry_air_density")}
CONV_FACTOR = {
    "p": 1 / pm.PA_PER_PSI,
    "z": 1 / pm.FT,
    "v": pm.LB / pm.FT**3,
    "d": pm.FT**3 / pm.LB,
}


def variants_of(f: dict) -> list[str]:
    """List the unit systems supported by a function."""
    return [f["single"]] if f.get("single") else ["si", "ip"]


def idx(unit: str) -> int:
    """Return the SI/IP index used by input grids."""
    return 0 if unit == "si" else 1


def rtext(x: float | mpf) -> str:
    """Exact text of a float input (shortest text that round-trips)."""
    if isinstance(x, float) and math.isnan(x):
        return "nan"
    return repr(float(x))


def mtext(x: float | mpf) -> str:
    """Format an oracle result at the recorded precision."""
    return pm.fmt(x)


# ---- ranges --------------------------------------------------------------------------------
def stated_range(
    f: dict, name: str | None, kind: str, unit: str
) -> tuple[float | None, float | None, bool] | None:
    """Return input bounds; None parts are unbounded."""
    del f, name
    if kind in ("T", "TD"):
        k = pm.CONSTANTS[unit]
        return float(k["t_min"]), float(k["t_max"]), False
    if kind == "RH":
        return 0.0, 1.0, False
    if kind == "NN":
        return 0.0, None, False
    if kind == "Q":
        return 0.0, 1.0, True
    if kind == "VP":
        lo, hi = pm.Model(unit).vap_pres_range()
        return float(lo), float(hi), False
    return None


def tested_range(name: str | None, unit: str) -> tuple[float | None, float | None]:
    """Return the tested input bounds for a unit system."""
    t = fx.TESTED[name]
    i = 0 if unit == "si" else 2
    return t[i], t[i + 1]


# ---- case building -------------------------------------------------------------------------
def thin(g: Sequence[float]) -> list[float]:
    """Keep alternating grid points and the final endpoint."""
    out = list(g[::2])
    if g[-1] not in out:
        out.append(g[-1])
    return out


def grid_product(f: dict, unit: str) -> Iterator[dict[str, float]]:
    """Yield the ordered Cartesian product of input grids."""
    lists = []
    for name, _ in f["inputs"]:
        g = list(fx.GRID[name][idx(unit)])
        if len(f["inputs"]) >= 3:
            g = thin(g)
        lists.append(g)
    for combo in itertools.product(*lists):
        yield {n: float(v) for (n, _), v in zip(f["inputs"], combo, strict=False)}


def nominal_dict(f: dict, unit: str) -> dict[str, float]:
    """Build a nominal input point for the function."""
    d = {}
    for name, _ in f["inputs"]:
        v = fx.NOMINAL.get(name, (None, None))[idx(unit)]
        if v is None:
            v = fx.GRID[name][idx(unit)][0]
        d[name] = float(v)
    return d


def bases(f: dict, unit: str) -> Iterator[dict[str, float]]:
    """Yield the nominal point followed by the input grid."""
    yield nominal_dict(f, unit)
    yield from grid_product(f, unit)


def run(unit: str, f: dict, inputs: dict[str, float]) -> tuple:
    """Evaluate inputs with the independent oracle model."""
    return pm.evaluate(unit, f["name"], inputs)


class Cases:
    """Collects the rows of one function and one unit system."""

    def __init__(self, f: dict, unit: str) -> None:
        """Initialize the function, units and ordered row collection."""
        self.f, self.unit, self.rows = f, unit, []
        self.seen = set()

    def add(
        self, route: str, edge: Iterable[str], inputs: dict[str, float], **extra: object
    ) -> None:
        """Append a case unless its route and inputs were already seen."""
        key = (
            route,
            tuple(edge),
            tuple(sorted((k, rtext(v)) for k, v in inputs.items())),
            extra.get("tag", ""),
        )
        if key in self.seen:
            return
        self.seen.add(key)
        self.rows.append(dict(route=route, edge=list(edge), inputs=dict(inputs), **extra))

    def valid_base(self, **override: float) -> dict[str, float] | None:
        """First base point where the function accepts the override."""
        for base in bases(self.f, self.unit):
            b = {**base, **override}
            if run(self.unit, self.f, b)[0] == "ok":
                return b
        return None

    def error_base(
        self, kind: str, name: str | None = None, **override: float
    ) -> dict[str, float] | None:
        """Find the first base point producing the requested error."""
        for base in bases(self.f, self.unit):
            b = {**base, **override}
            r = run(self.unit, self.f, b)
            if r[0] == "error" and r[1] == kind and (name is None or r[2] == name):
                return b
        return None


def build(f: dict, unit: str) -> Cases:
    """Collect cases in their stable fixture identifier order."""
    c = Cases(f, unit)
    _build_grid(c)
    _build_range_limits(c)
    _build_outside_range(c)
    _build_nonfinite(c)
    _build_branches(c)
    _build_inconsistent(c)
    _build_limits(c)
    _build_solver(c)
    _build_negative_zero(c)
    _build_round_trips(c)
    _build_hot_humid(c)
    _build_dry_bulb_limits(c)
    return c


def _build_grid(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # grid rows (route O)
    for b in grid_product(f, unit):
        if run(unit, f, b)[0] == "ok":
            c.add("O", [], b)


def _build_range_limits(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # S01: stated range limits; S09: tested range limits of inputs with no stated range
    for iname, kind in f["inputs"]:
        sr = None if kind == "TD" else stated_range(f, iname, kind, unit)
        if sr:
            lo, hi, hi_excl = sr
            ends = []
            if lo is not None:
                ends.append(lo * (1 + 1e-9) if kind == "VP" else lo)
            if hi is not None:
                ends.append(hi * (1 - 1e-9) if kind == "VP" else (NEXT(hi, 0.0) if hi_excl else hi))
            for v in ends:
                b = c.valid_base(**{iname: v})
                if b:
                    c.add("O", ["S01"], b)
        else:
            _build_tested_limits(c, iname)


def _build_tested_limits(c: Cases, iname: str) -> None:
    unit = c.unit
    if iname in fx.TESTED:
        lo, hi = tested_range(iname, unit)
        for v in (lo, hi):
            if v is None:
                continue
            b = c.valid_base(**{iname: float(v)})
            if b:
                c.add("O", ["S09"], b)


def _build_outside_range(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # S02: one step outside the stated range
    for iname, kind in f["inputs"]:
        sr = None if kind == "TD" else stated_range(f, iname, kind, unit)
        outside = []
        if sr:
            lo, hi, hi_excl = sr
            if lo is not None:
                outside.append(lo * (1 - 1e-9) if kind == "VP" else NEXT(lo, -INF))
            if hi is not None:
                outside.append(
                    hi * (1 + 1e-9) if kind == "VP" else (hi if hi_excl else NEXT(hi, INF))
                )
        elif kind == "PR":
            outside += [0.0, -1.0]
        for v in outside:
            b = c.error_base("out_of_range", iname, **{iname: v})
            if b:
                c.add("O", ["S02"], b)


def _build_nonfinite(c: Cases) -> None:
    f = c.f
    # S03: non-finite inputs
    for iname, _ in f["inputs"]:
        for v in (float("nan"), INF, -INF):
            b = c.valid_base()
            if b:
                c.add("O", ["S03"], {**b, iname: v})


def _build_branches(c: Cases) -> None:
    f = c.f
    unit = c.unit
    name = c.f["name"]
    # S04: branch points
    names = [n for n, _ in f["inputs"]]
    pts = []
    if name in fx.USES_PWS:
        t = TRIPLE[unit]
        pts.append(("tp", [NEXT(t, -INF), t, NEXT(t, INF)]))
    if name in fx.USES_WB_BRANCH:
        t = FREEZE[unit]
        pts.append(("fp", [NEXT(t, -INF), t, NEXT(t, INF)]))
    for _, vals in pts:
        for iname in names:
            if iname in ("t_dry_bulb", "t_dew_point", "t_wet_bulb"):
                for v in vals:
                    b = c.valid_base(**{iname: v})
                    if b:
                        c.add("O", ["S04"], b)
    _build_triple_gap(c)


def _build_triple_gap(c: Cases) -> None:
    unit = c.unit
    name = c.f["name"]
    if (
        name == "t_dew_point_from_vap_pres"
    ):  # the step in the saturation pressure at the triple point
        m = pm.Model(unit)
        t = mpf(TRIPLE[unit])
        a, w = float(m.pws_branch(t, "ice")), float(m.pws_branch(t, "water"))
        for v in (NEXT(a, 0.0), a, (a + w) / 2, w, NEXT(w, INF)):
            b = c.valid_base(vap_pres=v)
            if b:
                c.add("O", ["S04"], b)


def _build_inconsistent(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # S05: inconsistent inputs
    n5 = 0
    for b in grid_product(f, unit):
        for hi_name in ("t_dew_point", "t_wet_bulb"):
            if hi_name in b and "t_dry_bulb" in b:
                for v in (NEXT(b["t_dry_bulb"], INF), b["t_dry_bulb"] + 5.0):
                    row = {**b, hi_name: v}
                    r = run(unit, f, row)
                    if r[0] == "error" and r[1] == "inconsistent_inputs":
                        c.add("O", ["S05"], row)
                        n5 += 1
        if n5 > 12:
            break
    _build_low_pressure(c)


def _build_low_pressure(c: Cases) -> None:
    f = c.f
    unit = c.unit
    names = [n for n, _ in c.f["inputs"]]
    if "pressure" in names:
        lo_p = float(fx.TESTED["pressure"][0 if unit == "si" else 2])
        k = 0
        for b in grid_product(f, unit):
            row = {**b, "pressure": lo_p}
            r = run(unit, f, row)
            if r[0] == "error" and r[1] == "inconsistent_inputs":
                c.add("O", ["S05"], row)
                k += 1
                if k >= 3:
                    break


def _build_limits(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # S06: physical limits (relative humidity 0 and 1, zero humidity ratio, zero vapour pressure)
    for iname, kind in f["inputs"]:
        lim = {"RH": [0.0, 1.0], "NN": [0.0], "Q": [0.0]}.get(kind, [])
        for v in lim:
            for b in bases(f, unit):
                row = {**b, iname: v}
                r = run(unit, f, row)
                if r[0] == "ok" or (r[0] == "error" and r[1] == "out_of_range"):
                    c.add("O", ["S06"], row)
                    break
    for row in limit_rows(f, unit):
        c.add("L", ["S06"], row)


def _build_solver(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # S07: solver stress at the ends of the bracket and at the triple point
    if f.get("solver") and f["cls"] != "bundle":
        g = first_inverse(f)
        if g:
            partner, amap, rec = g
            out_name = f["outputs"][0]
            for target in SOLVER_TARGETS[unit]:
                for base in bases(f, unit):
                    args = {}
                    for gi in BY[partner]["inputs"]:
                        gname = gi[0]
                        how = amap[gname]
                        args[gname] = target if how == ("out", out_name) else base[how[1]]
                    res = run(unit, BY[partner], args)
                    if res[0] != "ok":
                        continue
                    row = {**base, rec[1]: float(res[1][rec[0]])}
                    if run(unit, f, row)[0] == "ok":
                        c.add("O", ["S07"], row)
                        break


def _build_negative_zero(c: Cases) -> None:
    f = c.f
    # S11: negative zero
    for iname, kind in f["inputs"]:
        zero_ok = kind in ("T", "RH", "NN", "Q") or iname in (
            "t_dry_bulb",
            "altitude",
            "enthalpy",
            "t_fahrenheit",
            "t_celsius",
        )
        if zero_ok:
            b = c.valid_base(**{iname: 0.0})
            if b:
                c.add("O", ["S11"], {**b, iname: -0.0})


def _build_round_trips(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # route I: round trips (S08)
    for partner_name in inverse_names(f):
        g = inverse_map(f, partner_name)
        k = 0
        for b in grid_product(f, unit):
            r = run(unit, f, b)
            if r[0] != "ok":
                continue
            if k % 2 == 0:
                rt = round_trip(f, unit, b, r[1], g)
                if rt:
                    c.add("I", ["S08"], b, round_trip=rt, tag=partner_name)
            k += 1


def _build_hot_humid(c: Cases) -> None:
    f = c.f
    unit = c.unit
    name = c.f["name"]
    # Last, so that the ids of the other rows do not move.
    # S07 (H9): hot, humid states, where the probes of the wet-bulb bisection are above boiling
    for vals in HOT_HUMID.get(name, {}).get(unit, []):
        row = {n: float(v) for (n, _), v in zip(f["inputs"], vals, strict=False)}
        if run(unit, f, row)[0] == "ok":
            c.add("O", ["S07"], row)


def _build_dry_bulb_limits(c: Cases) -> None:
    f = c.f
    unit = c.unit
    # J1: the range of a dry bulb that is checked through the dew point (kind TD): its limits (S01)
    # and one step outside (S02). Made after all other rows, as above.
    for iname, kind in f["inputs"]:
        if kind != "TD":
            continue
        lo, hi, _ = stated_range(f, iname, kind, unit)
        for v in (lo, hi):
            b = c.valid_base(**{iname: v})
            if b:
                c.add("O", ["S01"], b)
        for v in (NEXT(lo, -INF), NEXT(hi, INF)):
            b = c.error_base("out_of_range", iname, **{iname: v})
            if b:
                c.add("O", ["S02"], b)


# ---- inverses ----------------------------------------------------------------------------------
BY = fx.BY_NAME


def inverse_names(f: dict) -> Iterator[str]:
    """Yield inverse partners declared in the validation routes."""
    for r in f["routes"]:
        if r.startswith("I:"):
            yield from r[2:].split(",")


def inverse_map(f: dict, gname: str) -> tuple:
    """Map an inverse partner to forward inputs and outputs."""
    g = BY[gname]
    alias = ALIAS_OUT.get((f["name"], gname), {})
    amap = {}
    for gi, _ in g["inputs"]:
        if gi in alias:
            amap[gi] = alias[gi]
        elif gi in [n for n, _ in f["inputs"]]:
            amap[gi] = ("copy", gi)
        elif gi in f["outputs"]:
            amap[gi] = ("out", gi)
        else:
            message = f"no argument map for {f['name']} -> {gname}: {gi}"
            raise SystemExit(message)
    rec = ALIAS_REC.get((f["name"], gname))
    if rec is None:
        cand = [n for n, _ in f["inputs"] if n in g["outputs"]]
        if len(cand) != 1:
            cand = list(cand)
        rec = (cand[0], cand[0]) if cand else None
    return gname, amap, rec


def first_inverse(f: dict) -> tuple | None:
    """Find an inverse suitable for solver stress cases."""
    for gname in inverse_names(f):
        try:
            g = inverse_map(f, gname)
        except SystemExit:
            continue
        # Solver rows need g to give an f input from an f output.
        if (
            g[2]
            and g[0]
            and (f["name"], gname) not in RECIPROCAL
            and ("out", f["outputs"][0]) in g[1].values()
        ):
            return g
    return None


def round_trip(
    f: dict, unit: str, inputs: dict[str, float], outputs: dict[str, mpf], g: tuple
) -> dict | None:
    """Describe a round trip that the oracle accepts."""
    gname, amap, rec = g
    gf = BY[gname]
    args = {}
    for gi, how in amap.items():
        if how[0] == "out":
            args[gi] = "@" + how[1]
        else:
            args[gi] = rtext(inputs[how[1]])
    if (f["name"], gname) in RECIPROCAL:
        a = {
            k: (outputs[how[1]] if how[0] == "out" else mpf(inputs[how[1]]))
            for k, how in amap.items()
        }
        real = {k: float(v) if isinstance(v, mpf) else v for k, v in a.items()}
        return {
            "via": gname,
            "args": args,
            "relation": "reciprocal",
            "recovers": {gf["outputs"][0]: None},
        }
    # check with the oracle that the round trip recovers the input
    real = {}
    for gi, how in amap.items():
        real[gi] = float(outputs[how[1]]) if how[0] == "out" else float(inputs[how[1]])
    res = run(unit, gf, real)
    if res[0] != "ok":
        return None
    got, want = res[1][rec[0]], mpf(inputs[rec[1]])
    if abs(got - want) > mpf("1e-7") * (abs(want) + 1):
        return None
    return {
        "via": gname,
        "args": args,
        "recovers": {rec[1]: rtext(inputs[rec[1]])},
        "output": rec[0],
    }


# ---- limit rows (route L) ---------------------------------------------------------------------
def limit_rows(f: dict, unit: str) -> list[dict]:
    """Collect up to six accepted physical limit cases."""
    name, out = f["name"], []
    m = pm.Model(unit)
    for b in grid_product(f, unit):
        t = b.get("t_dry_bulb")
        row = None
        if name in ("vap_pres_from_rel_hum", "t_wet_bulb_from_rel_hum"):
            row = {**b, "rel_hum": 1.0}
        elif name == "t_dew_point_from_vap_pres" and t is not None and -100 < t < 200:
            row = {**b, "vap_pres": float(m.pws(t))}
        elif name == "rel_hum_from_t_dew_point":
            row = {**b, "t_dew_point": t}
        elif name == "hum_ratio_from_t_wet_bulb":
            row = {**b, "t_wet_bulb": t}
        elif name in (
            "t_wet_bulb_from_hum_ratio",
            "degree_of_saturation",
            "vapor_pressure_deficit",
        ):
            r = run(unit, BY["sat_hum_ratio"], {"t_dry_bulb": t, "pressure": b["pressure"]})
            if r[0] == "ok":
                row = {**b, "hum_ratio": float(r[1]["sat_hum_ratio"])}
        if row and run(unit, f, row)[0] == "ok":
            out.append(row)
        if len(out) >= 6:
            break
    return out


# ---- evaluating rows ---------------------------------------------------------------------------
_DEFAULT_TO_IP = True


def conv_value(code: str, v: float | mpf, to_ip: object = _DEFAULT_TO_IP) -> float | mpf:
    """Convert a quantity from SI to IP without rounding intermediates."""
    del to_ip
    if code == "t":
        return v * 9 / 5 + 32
    return v * CONV_FACTOR[code]


def u_row(f: dict, unit_rows: object) -> bool | list:
    """Select route U for functions whose SI and IP values have a pure factor."""
    del unit_rows
    codes = {fx.QTY[n][3] for n, _ in f["inputs"]} | {fx.QTY[o][3] for o in f["outputs"]}
    if f.get("single") or "h" in codes:
        return []
    return True


def to_ip_inputs(f: dict, si_inputs: dict[str, float]) -> dict[str, float]:
    """Convert each SI input using its quantity conversion."""
    out = {}
    for n, _ in f["inputs"]:
        code = fx.QTY[n][3]
        v = mpf(si_inputs[n])
        out[n] = float(conv_value(code, v)) if code else float(v)
    return out


def row_json(f: dict, unit: str, case: dict, n: int, counters: object) -> tuple[dict, tuple]:
    """Serialize a case and return its oracle evaluation."""
    del counters
    inputs = case["inputs"]
    r = run(unit, f, inputs)
    ident = f"thermo.psychro.{f['name']}/{unit}/{case['route']}/{n:04d}"
    d = {
        "id": ident,
        "variant": unit,
        "route": case["route"],
        "edge": case["edge"],
        "inputs": {k: rtext(v) for k, v in inputs.items()},
    }
    if r[0] == "ok":
        d["expected"] = {k: mtext(v) for k, v in r[1].items()}
        d["expected_f64"] = {k: float(v) for k, v in r[1].items()}
    else:
        d["error"] = {"kind": r[1], "input": r[2]}
    for key in ("round_trip", "limit"):
        if key in case:
            d[key] = case[key]
    return d, r


def header(source: str, extra: dict | None = None, precision: str | None = None) -> dict:
    """Build fixture provenance and precision metadata."""
    h = {
        "generator": GENERATOR,
        "generator_version": (
            f"{GENERATOR_VERSION}; python {platform.python_version()}; mpmath {mpmath.__version__}"
        ),
        "precision": precision
        or (
            f"{pm.WORKING_DIGITS} working digits, {pm.PRINTED_DIGITS} printed; "
            "inputs are exact binary64 values"
        ),
        "date": ARGS.date,
        "source": source,
    }
    if extra:
        h.update(extra)
    return {"header": h}


def write_jsonl(path: Path, hdr: dict, rows: Iterable[dict]) -> None:
    """Write a header followed by ordered JSON fixture rows."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8") as fh:
        fh.write(json.dumps(hdr, sort_keys=True) + "\n")
        fh.writelines(json.dumps(r, sort_keys=True) + "\n" for r in rows)


# ---- PsychroLib (route X) -----------------------------------------------------------------------
def load_psychrolib(root: Path) -> ModuleType:
    """Load the explicitly selected upstream module."""
    path = Path(root) / "src" / "python" / "psychrolib" / "__init__.py"
    spec = importlib.util.spec_from_file_location("psychrolib_under_test", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def psy_call(
    mod: ModuleType, unit: str, f: dict, inputs: dict[str, float]
) -> dict[str, float] | None:
    """Evaluate upstream code, omitting rejected input points."""
    mod.SetUnitSystem(mod.SI if unit == "si" else mod.IP)
    try:
        res = getattr(mod, f["upstream"])(*[inputs[n] for n, _ in f["inputs"]])
    except (ValueError, ZeroDivisionError, OverflowError):
        return None
    if not isinstance(res, tuple):
        res = (res,)
    return dict(zip(f["outputs"], (float(x) for x in res), strict=False))


# ---- PsychroLib tests (route T), parsed as text --------------------------------------------------
def const_eval(node: ast.AST) -> float | None:
    """Evaluate a literal numeric expression from an upstream assert."""
    if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
        return float(node.value)
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        return -const_eval(node.operand)
    if isinstance(node, ast.BinOp):
        a, b = const_eval(node.left), const_eval(node.right)
        return {ast.Add: a + b, ast.Sub: a - b, ast.Mult: a * b, ast.Div: a / b if b else None}[
            type(node.op)
        ]
    message = "not a literal expression"
    raise ValueError(message)


def _literal_assert(left: ast.Call, right: ast.Call) -> tuple:
    args = [const_eval(a) for a in left.args]
    expected = const_eval(right.args[0])
    tol = {}
    if len(right.args) > 1:
        tol["rel"] = const_eval(right.args[1])
    for kw in right.keywords:
        tol[kw.arg] = const_eval(kw.value)
    return args, expected, tol


def parse_tests(path: Path, unit: str) -> Iterator[tuple]:
    """Yield upstream names, inputs, values, tolerances and names from literal asserts."""
    del unit
    tree = ast.parse(Path(path).read_text(encoding="utf-8"))
    for fn in [
        n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name.startswith("test_")
    ]:
        for node in ast.walk(fn):
            if not (isinstance(node, ast.Assert) and isinstance(node.test, ast.Compare)):
                continue
            cmp_ = node.test
            if not (len(cmp_.ops) == 1 and isinstance(cmp_.ops[0], ast.Eq)):
                continue
            left, right = cmp_.left, cmp_.comparators[0]
            if not (
                isinstance(left, ast.Call)
                and isinstance(left.func, ast.Attribute)
                and left.func.attr.startswith("Get")
            ):
                continue
            if not (isinstance(right, ast.Call) and getattr(right.func, "attr", "") == "approx"):
                continue
            try:
                args, expected, tol = _literal_assert(left, right)
            except (ValueError, KeyError, TypeError):
                continue
            if expected is None or any(a is None for a in args):
                continue
            yield left.func.attr, args, expected, tol or {"rel": 1e-6}, fn.name


# ---- main ----------------------------------------------------------------------------------------
def _route_x(c: SimpleNamespace, unit: str, case: dict, d: dict, r: tuple) -> None:
    psy = c.psy
    f = c.f
    m = c.m
    x_rows = c.x_rows
    # route X: PsychroLib on the same inputs
    if (
        case["route"] in ("O", "L", "I")
        and r[0] == "ok"
        and not any(math.isnan(v) or math.isinf(v) for v in case["inputs"].values())
    ):
        xo = psy_call(psy, unit, f, case["inputs"])
        if xo is not None:
            xr = {
                "id": d["id"].replace("/" + case["route"] + "/", "/X/"),
                "variant": unit,
                "route": "X",
                "edge": case["edge"],
                "inputs": d["inputs"],
                "of": d["id"],
                "expected": {k: repr(v) for k, v in xo.items()},
            }
            x_rows.append(xr)
            for k, v in xo.items():
                o = r[1][k]
                key = f"{unit}/{k}"
                solver_out = f.get("solver") and k in SOLVER_OUTPUTS
                e = abs(mpf(v) - o)
                if solver_out:
                    e = e * (mpf(5) / 9 if unit == "ip" else 1)
                else:
                    scale = fx.QTY[k][4] if k in fx.QTY else 0.0
                    den = abs(o) + mpf(scale)
                    e = e / den if den else e
                cur = m["x"].setdefault(
                    key, {"max": 0.0, "n": 0, "kind": "abs_K" if solver_out else "rel"}
                )
                cur["max"] = max(cur["max"], float(e))
                cur["n"] += 1


def _route_u(c: SimpleNamespace, unit: str, cases: Cases, n_o: int) -> int:
    f = c.f
    m = c.m
    o_rows = c.o_rows
    edge_seen = c.edge_seen
    # route U: SI state converted to IP
    if unit == "si" and not f.get("single"):
        codes = {fx.QTY[n][3] for n, _ in f["inputs"]} | {fx.QTY[o][3] for o in f["outputs"]}
        if "h" not in codes:
            k = 0
            for case in [c for c in cases.rows if c["route"] == "O" and not c["edge"]]:
                k += 1
                if k % 3:
                    continue
                r = run("si", f, case["inputs"])
                ip_in = to_ip_inputs(f, case["inputs"])
                r2 = run("ip", f, ip_in)
                if r[0] != "ok" or r2[0] != "ok":
                    continue
                diff = {}
                for o_name in f["outputs"]:
                    code = fx.QTY[o_name][3]
                    exp_ip = conv_value(code, r[1][o_name]) if code else r[1][o_name]
                    got = r2[1][o_name]
                    if code == "t":
                        diff[o_name] = float(abs(got - exp_ip) * 5 / 9)
                    else:
                        diff[o_name] = (
                            float(abs(got - exp_ip) / abs(exp_ip))
                            if exp_ip != 0
                            else float(abs(got))
                        )
                n_o += 1
                d, _ = row_json(
                    f,
                    "si",
                    {"route": "U", "edge": ["S10"], "inputs": case["inputs"]},
                    n_o,
                    None,
                )
                d["ip"] = {
                    "inputs": {n: rtext(v) for n, v in ip_in.items()},
                    "expected": {kk: mtext(v) for kk, v in r2[1].items()},
                }
                d["diff"] = {kk: float(v) for kk, v in diff.items()}
                d["diff_unit"] = {kk: ("K" if fx.QTY[kk][3] == "t" else "relative") for kk in diff}
                o_rows.append(d)
                edge_seen.add("S10")
                for kk, v in diff.items():
                    cur = m["u"].setdefault(
                        kk,
                        {
                            "max": 0.0,
                            "n": 0,
                            "unit": "K" if fx.QTY[kk][3] == "t" else "relative",
                        },
                    )
                    cur["max"] = max(cur["max"], float(v))
                    cur["n"] += 1
    return n_o


def _route_t(c: SimpleNamespace, unit: str) -> None:
    name = c.name
    f = c.f
    tests = c.tests
    m = c.m
    t_rows = c.t_rows
    # route T from the PsychroLib tests
    if name in fx.TABLE_FUNCS:
        for up, args, exp, tol, test in tests[unit]:
            if up != f["upstream"]:
                continue
            inputs = {n: a for (n, _), a in zip(f["inputs"], args, strict=False)}
            r = run(unit, f, inputs)
            if r[0] != "ok":
                continue
            o = r[1][f["outputs"][0]]
            dev = float(abs(o - mpf(exp)) / (abs(mpf(exp)) if exp else 1))
            t_rows.append(
                {
                    "id": f"thermo.psychro.{name}/{unit}/T/{len(t_rows) + 1:04d}",
                    "variant": unit,
                    "route": "T",
                    "edge": [],
                    "inputs": {k: rtext(v) for k, v in inputs.items()},
                    "expected": {f["outputs"][0]: repr(exp)},
                    "tolerance": tol,
                    "test": test,
                    "origin": fx.TABLE_ORIGINS[up],
                    "oracle_value": mtext(o),
                }
            )
            cur = m["table"].setdefault(unit, {"max_rel_dev": 0.0, "n": 0, "max_accepted": 0.0})
            cur["max_rel_dev"] = max(cur["max_rel_dev"], dev)
            cur["max_accepted"] = max(cur["max_accepted"], tol.get("rel", 0.0))
            cur["n"] += 1


def _coolprop_value(c: SimpleNamespace, i: dict, t: float) -> float | None:
    name, CP, HAPropsSI = c.name, c.CP, c.HAPropsSI
    tk = t + 273.15
    if name == "sat_vap_pres":
        val = CP.PropsSI("P", "T", tk, "Q", 1, "Water")
    elif name == "hum_ratio_from_rel_hum":
        val = HAPropsSI("W", "T", tk, "R", i["rel_hum"], "P", i["pressure"])
    elif name == "t_wet_bulb_from_hum_ratio":
        val = HAPropsSI("B", "T", tk, "W", i["hum_ratio"], "P", i["pressure"]) - 273.15
    elif name == "moist_air_enthalpy":
        val = HAPropsSI("H", "T", tk, "W", i["hum_ratio"], "P", 101325.0)
        if i is not None:
            pass
    elif name == "moist_air_volume":
        val = HAPropsSI("V", "T", tk, "W", i["hum_ratio"], "P", i["pressure"])
    else:
        return None
    return val


def _route_m(c: SimpleNamespace, unit: str, cases: Cases) -> None:
    name = c.name
    f = c.f
    m = c.m
    HAPropsSI = c.HAPropsSI
    c_rows = c.c_rows
    # route M: CoolProp (SI only)
    if "M" in f["routes"] and unit == "si" and HAPropsSI:
        for case in [c for c in cases.rows if c["route"] == "O" and not c["edge"]]:
            i = case["inputs"]
            r = run("si", f, i)
            t = i.get("t_dry_bulb", i.get("t_dry_bulb"))
            if r[0] != "ok" or not (1.0 <= t <= 100.0) or i.get("pressure", 1e5) < 60000:
                continue
            try:
                val = _coolprop_value(c, i, t)
                if val is None:
                    continue
            except (ValueError, RuntimeError):
                continue
            if not math.isfinite(val):
                continue
            o = r[1][f["outputs"][0]]
            inputs = dict(i)
            if name == "moist_air_enthalpy":
                # Enthalpy is pressure independent; CoolProp was called at 101325 Pa.
                pass
            den = abs(o) + mpf(fx.QTY[f["outputs"][0]][4])
            dev = float(abs(mpf(val) - o) / (den or 1))
            kind = "abs_K" if name == "t_wet_bulb_from_hum_ratio" else "rel"
            if kind == "abs_K":
                dev = float(abs(mpf(val) - o))
            c_rows.append(
                {
                    "id": f"thermo.psychro.{name}/si/M/{len(c_rows) + 1:04d}",
                    "variant": "si",
                    "route": "M",
                    "edge": [],
                    "inputs": {k: rtext(v) for k, v in inputs.items()},
                    "expected": {f["outputs"][0]: repr(float(val))},
                    "oracle_value": mtext(o),
                }
            )
            cur = m["coolprop"].setdefault("si", {"max": 0.0, "n": 0, "kind": kind})
            cur["max"] = max(cur["max"], dev)
            cur["n"] += 1


def _generate_function(f: dict, sources: SimpleNamespace) -> dict:
    out = sources.out
    commit = sources.commit
    cp_version = sources.cp_version
    totals = sources.totals
    name = f["name"]
    m = {
        "edge_codes": [],
        "x": {},
        "u": {},
        "table": {},
        "coolprop": {},
        "rows": {},
        "step": {},
    }
    o_rows, x_rows, t_rows, c_rows = [], [], [], []
    edge_seen = set()
    c = SimpleNamespace(
        f=f,
        name=name,
        m=m,
        o_rows=o_rows,
        x_rows=x_rows,
        t_rows=t_rows,
        c_rows=c_rows,
        edge_seen=edge_seen,
        **vars(sources),
    )
    for unit in variants_of(f):
        cases = build(f, unit)
        n_o = 0
        for case in cases.rows:
            n_o += 1
            d, r = row_json(f, unit, case, n_o, None)
            o_rows.append(d)
            edge_seen.update(case["edge"])
            _route_x(c, unit, case, d, r)
        m["rows"][unit] = n_o
        n_o = _route_u(c, unit, cases, n_o)
        _route_t(c, unit)
        _route_m(c, unit, cases)
    # step at the triple point (design point P3), measured once
    if name == "sat_vap_pres":
        for unit in ("si", "ip"):
            mm = pm.Model(unit)
            t = mpf(TRIPLE[unit])
            a, w = mm.pws_branch(t, "ice"), mm.pws_branch(t, "water")
            m["step"][unit] = {
                "ice": mtext(a),
                "water": mtext(w),
                "relative": float((w - a) / w),
            }
    m["edge_codes"] = sorted(edge_seen)
    write_jsonl(
        out / "oracle" / f"{name}.jsonl",
        header("oracle: mpmath, formulas written from the cited equations (psychro_model.py)"),
        o_rows,
    )
    totals["rows"] += len(o_rows)
    totals["files"] += 1
    if "X" in f["routes"]:
        write_jsonl(
            out / "psychrolib" / f"{name}.jsonl",
            header(
                (
                    f"PsychroLib {commit} (src/python/psychrolib/__init__.py), "
                    "binary64 results of its own code"
                ),
                {"psychrolib_commit": commit},
                "binary64 (as printed by Python repr)",
            ),
            x_rows,
        )
        totals["rows"] += len(x_rows)
        totals["files"] += 1
    if t_rows:
        write_jsonl(
            out / "table" / f"{name}.jsonl",
            header(
                (
                    f"values parsed from the PsychroLib tests at {commit}: "
                    f"{', '.join(fx.UPSTREAM_TESTS)}"
                ),
                {"psychrolib_commit": commit},
                "values as written in the test files",
            ),
            t_rows,
        )
        totals["rows"] += len(t_rows)
        totals["files"] += 1
    if c_rows:
        write_jsonl(
            out / "coolprop" / f"{name}.jsonl",
            header(
                f"CoolProp {cp_version} (HAPropsSI, PropsSI), real-gas model",
                {"coolprop_version": cp_version},
                "binary64",
            ),
            c_rows,
        )
        totals["rows"] += len(c_rows)
        totals["files"] += 1
    print(
        (
            f"{name}: oracle {len(o_rows)} rows, psychrolib {len(x_rows)}, "
            f"table {len(t_rows)}, coolprop {len(c_rows)}, edge {m['edge_codes']}"
        ),
        flush=True,
    )
    return m


def _upstream_commit(root: Path) -> str:
    """Capture the selected upstream revision without invoking a shell."""
    executable = shutil.which("git")
    if executable is None:
        message = "git"
        raise FileNotFoundError(message)
    argv = [executable, "-C", str(root), "rev-parse", "HEAD"]
    with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
        actions = [
            (os.POSIX_SPAWN_DUP2, stdout.fileno(), 1),
            (os.POSIX_SPAWN_DUP2, stderr.fileno(), 2),
        ]
        pid = os.posix_spawn(executable, argv, os.environ, file_actions=actions)
        _, status = os.waitpid(pid, 0)
        code = os.waitstatus_to_exitcode(status)
        stdout.seek(0)
        stderr.seek(0)
        output, error = stdout.read().decode(), stderr.read().decode()
        if code:
            raise subprocess.CalledProcessError(code, argv, output, error)
    return output.strip()


def main() -> None:
    """Generate fixtures from the validated upstream revision."""
    ap = argparse.ArgumentParser()
    ap.add_argument(
        "--psychrolib", required=True, help="clone of PsychroLib at the recorded commit"
    )
    ap.add_argument("--out", default="tests/fixtures")
    ap.add_argument("--date", required=True)
    ap.parse_args(namespace=ARGS)
    root = Path(ARGS.psychrolib)
    commit = _upstream_commit(root)
    if commit != fx.UPSTREAM_COMMIT:
        message = f"PsychroLib is at {commit}, expected {fx.UPSTREAM_COMMIT}"
        raise SystemExit(message)
    psy = load_psychrolib(root)
    out = Path(ARGS.out)
    try:
        CP = importlib.import_module("CoolProp.CoolProp")
        HAPropsSI = importlib.import_module("CoolProp.HumidAirProp").HAPropsSI
        cp_version = CP.get_global_param_string("version")
    except ImportError:
        CP = HAPropsSI = None
        cp_version = None

    meas = {
        "generator": GENERATOR,
        "date": ARGS.date,
        "psychrolib_commit": commit,
        "coolprop": cp_version,
        "functions": {},
    }
    totals = {"rows": 0, "files": 0}
    tests = {u: list(parse_tests(root / fx.UPSTREAM_TESTS[idx(u)], u)) for u in ("si", "ip")}

    sources = SimpleNamespace(
        psy=psy,
        tests=tests,
        out=out,
        commit=commit,
        cp_version=cp_version,
        totals=totals,
        CP=CP,
        HAPropsSI=HAPropsSI,
    )
    for f in fx.FUNCTIONS:
        meas["functions"][f["name"]] = _generate_function(f, sources)
    meas["totals"] = totals
    (out / "measurements.json").write_text(
        json.dumps(meas, indent=1, sort_keys=True) + "\n", encoding="utf-8"
    )
    print("total rows", totals["rows"], "files", totals["files"])


if __name__ == "__main__":
    main()
