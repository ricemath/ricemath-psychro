"""Write spec/psychro/*.yaml (spec format v0) from the function table and the fixture run.

Run after gen_fixtures.py, with the project virtual environment:

    .venv/bin/python -I tools/oracle/specgen.py --fixtures tests/fixtures --out spec/psychro

To refresh citations while preserving later spec corrections and all numbers:

    python3 -I tools/oracle/specgen.py --citations-only

Facts that come from the code under test (tolerances, the measured step at the triple point, the
edge codes that have rows, which routes have fixture files) are read from tests/fixtures. Words
are written here and are reviewed by the owner (see docs/spec-format.md).
"""

import argparse
import copy
import itertools
import json
import math
import struct
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

import functions as fx
import page_text
import psychro_model as pm
import yaml

Func = dict[str, Any]  # one entry of the function table (functions.py)
Spec = dict[str, Any]  # one spec document

PSY = f"PsychroLib 2.5.0 (MIT) at commit {fx.UPSTREAM_COMMIT}"
ASHRAE_BOOK = "ASHRAE Handbook - Fundamentals (2017), ch. 1"
SOURCES = {
    "ASHRAE": (ASHRAE_BOOK, None),
    "ASHRAE2009": ("ASHRAE Handbook - Fundamentals (2009), ch. 1", None),
    "OKE": ("Oke, T. R., Boundary Layer Climates (1987)", None),
    "HESS": (
        ("Hess, Introduction to Theoretical Meteorology (1959); Stull, "
        "Meteorology for Scientists and Engineers, 2nd edition (2000)"),
        None,
    ),
}
EDGE_REASON = {
    "S01": "no input has a range stated by the source; S09 covers the tested range",
    "S02": "no input has a range stated by the source and the function checks none",
    "S04": "the function has no branch point",
    "S05": "no pair of inputs can be inconsistent",
    "S06": "the function has no physical limit apart from its range",
    "S07": "the function has no solver",
    "S08": "no inverse function with fixture rows for this function",
    "S09": "every input has a stated range; S01 covers its limits",
    "S10": "see the note in `notes`",
    "S11": "no input where negative zero can differ from zero",
    "S13": (
        "original f64 fixture rows do not exercise the f32 API; substitute "
        "coverage: tests/f32_api.rs and tests/fixtures_replay.rs"
    ),
}
LATER = {"S12", "S14"}  # listed: tests of the implementation, not fixture rows


def sig_up(x: float, digits: int = 1) -> float:
    """Round up to a number with `digits` significant digits (for tolerances)."""
    if x <= 0:
        return 0.0
    e = math.floor(math.log10(x))
    f = 10 ** (e - digits + 1)
    return math.ceil(x / f) * f


# ---- f32 tolerance (row PSYCHRO-F32-API-FOR-THE-45-FUNCTIONS-2) ----------------------
F32_ULPS = 2
F32_RULE = (
    "for each reference value: the greater of the f64 tolerance and "
    "f32_ulps units in the last place "
    "of the reference value rounded to binary32 (the spacing above its "
    "magnitude), in the unit of the "
    "f64 tolerance (K for a solver output, degF times 5/9 in IP; otherwise "
    "relative to |value| plus "
    "the floor of the quantity)"
)
F32_BASIS = (
    "Tolerance of the single-precision API (modules si32 and ip32) on the "
    "fixture rows. The f32 functions "
    "widen their inputs, compute in f64 and round each result once to "
    "binary32, so a result can never be "
    "closer than half a binary32 unit in the last place; " + F32_RULE + "."
)


def to_f32(x: float) -> float:
    """`x` rounded to the nearest binary32 value (ties to even), as a Python float."""
    try:
        return struct.unpack("<f", struct.pack("<f", x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def f32_ulp(x: float) -> float:
    """Return the spacing of binary32 numbers above |x| (infinite beyond the f32 range)."""
    a = abs(to_f32(x))
    if not math.isfinite(a):
        return math.inf
    bits = struct.unpack("<I", struct.pack("<f", a))[0]
    return struct.unpack("<f", struct.pack("<I", bits + 1))[0] - a


def f32_ulp_term(
    value: float, quantity: str, unit: str, solver_output: bool, ulps: int = F32_ULPS
) -> float:
    """`ulps` binary32 units in the last place of `value`, in the unit of the route tolerance."""
    d = ulps * f32_ulp(value)
    if solver_output:
        return d * 5.0 / 9.0 if unit == "ip" else d
    den = abs(value) + fx.QTY[quantity][4]
    return d / den if den > 0 else d


def f32_tolerance(
    f64_tol: float, value: float, quantity: str, unit: str, solver_output: bool
) -> float:
    """Return the f32 tolerance: the greater of `f64_tol` and `F32_ULPS` f32 ULPs."""
    return max(float(f64_tol), f32_ulp_term(value, quantity, unit, solver_output, F32_ULPS))


def f32_entry(f64_tol: float) -> Spec:
    """Return the `f32_tolerance` block of a validation route."""
    return {"f64_tolerance": f64_tol, "f32_ulps": F32_ULPS, "rule": F32_RULE}


def solver_output(f: Func, quantity: str) -> bool:
    """Return whether `quantity` is a solver output of the function `f`."""
    return bool(f.get("solver")) and quantity in ("t_dew_point", "t_wet_bulb")


def load_rows(path: Path) -> tuple[Any, list[Any]]:
    """Return the header and the rows of a fixture file (None and no rows if absent)."""
    if not path.exists():
        return None, []
    lines = path.read_text(encoding="utf-8").splitlines()
    return json.loads(lines[0])["header"], [json.loads(x) for x in lines[1:]]


def temp_like(name: str) -> bool:
    """Return whether the quantity `name` is a temperature."""
    return fx.QTY[name][3] == "t"


def out_abs(unit_sym: str) -> float:
    """Absolute bound near zero, by output unit (a target for the implementation)."""
    scale = {"K": 1e-9, "degC": 1e-9, "degF": 2e-9, "degR": 2e-9, "Pa": 1e-6, "psi": 1e-10,
             "J/kg": 1e-6, "Btu/lb": 1e-9, "m3/kg": 1e-12, "ft3/lb": 1e-11, "kg/m3": 1e-12,
             "lb/ft3": 1e-13, "m": 1e-9, "ft": 1e-8}  # fmt: skip
    return scale.get(unit_sym, 1e-12)


def class_rel(cls: str) -> float:
    """Return the relative tolerance of an accuracy class."""
    return {"exact": 2.3e-16, "closed": 1e-12, "composite": 1e-11, "iterative": 1e-9,
            "bundle": 1e-9}[cls]  # fmt: skip


def range_entry(f: Func, name: str, kind: str, unit: str, vp: dict[str, Any]) -> Spec:
    """Return the spec entry of input `name` of function `f` for the unit system `unit`."""
    q = fx.QTY[name]
    u = q[1] if unit == "ip" else q[0]
    d = {"name": name, "unit": u, "description": q[2]}
    k = pm.CONSTANTS[unit]
    if kind in ("T", "TD"):
        d["range"] = {"min": float(k["t_min"]), "max": float(k["t_max"])}
        d["range_source"] = "PsychroLib GetSatVapPres temperature checks"
        if kind == "TD":
            d["note"] = (
                "PsychroLib checks this dry bulb only through the dew point: its "
                "Newton iteration starts "
                "at the dry bulb and calls GetSatVapPres there, which raises for a "
                "temperature outside "
                "the range. Finding J1 of docs/psy-8-review.md."
            )
    elif kind == "RH":
        d["range"] = {"min": 0.0, "max": 1.0}
        d["range_source"] = f"PsychroLib {f['upstream']} relative-humidity checks"
    elif kind == "NN":
        d["range"] = {"min": 0.0}
        d["range_source"] = f"PsychroLib {f['upstream']} nonnegative-input checks"
    elif kind == "Q":
        d["range"] = {"min": 0.0, "max": 1.0, "max_exclusive": True}
        d["range_source"] = "PsychroLib GetHumRatioFromSpecificHum checks (0 <= q < 1)"
    elif kind == "VP":
        lo, hi = vp[unit]
        d["range"] = {"min": float(f"{lo:.6e}"), "max": float(f"{hi:.6e}")}
        d["range_source"] = (
            "PsychroLib GetSatVapPres at the two ends of its temperature range, "
            "as checked by GetTDewPointFromVapPres; the limits depend on the "
            "numeric values shown, in the unit of the variant"
        )
    else:
        t = fx.TESTED[name]
        lo, hi = (t[0], t[1]) if unit == "si" else (t[2], t[3])
        d["range"] = pm_not_stated()
        d["tested_range"] = {"min": lo, "max": hi}
        if kind == "PR":
            d["note"] = (
                "PsychroLib does not check the pressure. ricemath returns out_of_range "
                "for a pressure "
                "that is zero or below, because the equations divide by it."
            )
    fname = f["name"]
    if (fname, name) in (
        ("t_dew_point_from_rel_hum", "rel_hum"),
        ("t_dew_point_from_hum_ratio", "hum_ratio"),
    ):
        d["note"] = (
            "The dew point is not defined for a vapour pressure below the "
            "saturation pressure at the lowest "
            "temperature of the range (sat_vap_pres at %s). For relative humidity "
            "this is a value near 0, "
            "including 0 itself, which is inside the stated range; for the "
            "humidity ratio it is a value that "
            "gives a vapour pressure that low at the given pressure. PsychroLib "
            "raises its range error for "
            "the vapour pressure in that case; ricemath returns out_of_range "
            "naming this input, the one the "
            "caller gave. Decision H2 of docs/psy-7-decisions.md."
            % ("-148 degF" if unit == "ip" else "-100 degC")
        )
    if fname == "t_dew_point_from_vap_pres" and kind == "VP":
        d["note"] = (
            "The two ends shown are rounded to 7 digits. The exact ends are the "
            "saturation pressures at "
            "the two ends of the temperature range, sat_vap_pres(%s) and sat_vap_pres(%s), and "
            "both are accepted, as PsychroLib compares with its own saturation pressure at those "
            "temperatures. Decision H3 of docs/psy-7-decisions.md."
            % (("-148 degF", "392 degF") if unit == "ip" else ("-100 degC", "200 degC"))
        )
    return d


def pm_not_stated() -> str:
    """Return the range text for an input whose range the source does not state."""
    return "range not stated by the source"


def groups(name: str) -> dict[str, bool]:
    """Return which constant groups the function `name` uses."""
    return {"pws": name in fx.USES_PWS, "wb": name in fx.USES_WB_BRANCH, "floor": name in fx.FLOOR}


def _group_constants(name: str, k: dict[str, Any]) -> list[Spec]:
    """Return the constants of the saturation, wet-bulb and floor groups."""
    out: list[Spec] = []
    g = groups(name)
    if g["pws"]:
        out.append({"name": "t_triple", "value": float(k["t_triple"]),
                    "source": "PsychroLib GetSatVapPres, TRIPLE_POINT_WATER; ice/liquid switch"})
        out.append({"name": "ln_pws_coefficients_ice",
                    "value": {str(a): b for a, b in k["ice"].items()},
                    "source": "PsychroLib GetSatVapPres ice coefficients"})
        out.append({"name": "ln_pws_coefficients_water",
                    "value": {str(a): b for a, b in k["water"].items()},
                    "source": "PsychroLib GetSatVapPres liquid-water coefficients"})
    if g["wb"]:
        keys = ["latent_heat_term", "ratio_term", "cp_air", "cp_vapour_term", "cp_liquid"]
        out.append({"name": "wet_bulb_constants_above_freezing",
                    "value": dict(zip(keys, k["wb_above"], strict=False)),
                    "source": "PsychroLib GetHumRatioFromTWetBulb above-freezing coefficients"})
        out.append({"name": "wet_bulb_constants_below_freezing",
                    "value": dict(zip(keys, k["wb_below"], strict=False)),
                    "source": "PsychroLib GetHumRatioFromTWetBulb below-freezing coefficients"})
        out.append({"name": "t_freeze", "value": float(k["t_freeze"]),
                    "source": "PsychroLib GetHumRatioFromTWetBulb freezing-point switch"})
    if g["floor"]:
        out.append({"name": "min_hum_ratio", "value": 1e-7,
                    "source": "PsychroLib MIN_HUM_RATIO; design point P4 of the ricemath plan"})
    return out


def _named_constants(name: str, k: dict[str, Any], unit: str, asrc: str) -> list[Spec]:
    """Return the constants that depend on the function name."""
    out: list[Spec] = []
    if name in (
        "hum_ratio_from_vap_pres",
        "vap_pres_from_hum_ratio",
        "sat_hum_ratio",
        "hum_ratio_from_rel_hum",
        "hum_ratio_from_t_dew_point",
        "t_dew_point_from_hum_ratio",
    ):
        out.append({"name": "mass_ratio_water_dry_air", "value": 0.621945, "source": asrc})
    if name in (
        "dry_air_density",
        "dry_air_volume",
        "moist_air_volume",
        "moist_air_density",
        "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    ):
        out.append({"name": "r_dry_air", "value": float(k["r_da"]),
                    "source": "PsychroLib R_DA_" + unit.upper() + "; " + asrc})
    if name in (
        "moist_air_volume",
        "moist_air_density",
        "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    ):
        out.append({"name": "volume_factor", "value": 1.607858, "source": asrc})
    if name in (
        "dry_air_enthalpy",
        "moist_air_enthalpy",
        "t_dry_bulb_from_enthalpy_and_hum_ratio",
        "hum_ratio_from_enthalpy_and_t_dry_bulb",
    ):
        out.append({"name": "cp_dry_air", "value": k["h_dry"], "source": asrc})
    return out


def constants_for(f: Func, unit: str) -> list[Spec]:
    """Return the constants of function `f` for the unit system `unit`."""
    name = f["name"]
    k = pm.CONSTANTS[unit]
    asrc = f"PsychroLib {f['upstream']}"
    out = _group_constants(name, k)
    out.extend(_named_constants(name, k, unit, asrc))
    if name.startswith("standard_atm"):
        out.extend(
            {"name": key, "value": k[key], "source": asrc}
            for key in ("std_p0", "std_p_k", "std_p_exp", "std_t0", "std_t_k")
            if name.endswith("pressure") or key.startswith("std_t")
        )
    if name in ("sea_level_pressure", "station_pressure"):
        out.extend(
            {"name": key, "value": k[key], "source": "PsychroLib GetSeaLevelPressure"}
            for key in ("lapse_half", "h_r", "h_g")
            if k[key] is not None
        )
    out.extend(
        {"name": cname, "value": float(val), "source": src}
        for cname, val, src in f.get("consts_" + unit, [])
    )
    return out


def citations(f: Func) -> list[Spec]:
    """Return the citations of function `f`."""
    cites = [
        {
            "source": "PsychroLib 2.5.0 (MIT), src/python/psychrolib/__init__.py at commit "
            + fx.UPSTREAM_COMMIT,
            "locator": f"function {f['upstream']} and its docstring",
            "read": "direct",
            "read_by": fx.READ_BY,
            "read_on": fx.READ_ON,
        }
    ]
    cites.append(
        {
            "source": (
                "Meyer D, Thevenard D (2019), PsychroLib: a library of psychrometric "
                "functions to calculate thermodynamic properties of air, Journal of "
                "Open Source Software 4(33), 1137"
            ),
            "locator": "Summary",
            "doi": "10.21105/joss.01137",
            "read": "direct",
            "read_by": fx.READ_BY,
            "read_on": fx.READ_ON,
            "note": "read as paper/paper.md of the PsychroLib repository at the commit above",
        }
    )
    return cites


WET_BULB_SOLVER_USERS = {
    "t_wet_bulb_from_hum_ratio",
    "t_wet_bulb_from_rel_hum",
    "t_wet_bulb_from_t_dew_point",
    "calc_from_t_dew_point",
    "calc_from_rel_hum",
}
MOISTURE_NAMED = {
    "calc_from_rel_hum": "rel_hum",
    "calc_from_t_dew_point": "t_dew_point",
    "calc_from_t_wet_bulb": "t_wet_bulb",
    "t_dew_point_from_t_wet_bulb": "t_wet_bulb",
    "rel_hum_from_t_wet_bulb": "t_wet_bulb",
    "t_wet_bulb_from_rel_hum": "rel_hum",
    "t_wet_bulb_from_t_dew_point": "t_dew_point",
}


_ABS_T = (
    "Return out_of_range naming %s for an absolute temperature at or below "
    "zero (dry bulb at or below "
    "-273.15 degC or -459.67 degF), where the equation divides by it. "
    "PsychroLib has no such check. Finding H8, "
    "decision in docs/psy-7-decisions.md."
)
EXTRA_GUARDS = {
    "dry_air_volume": _ABS_T % "t_dry_bulb",
    "dry_air_density": _ABS_T % "t_dry_bulb",
    "moist_air_volume": _ABS_T % "t_dry_bulb",
    "moist_air_density": _ABS_T % "t_dry_bulb",
    "sea_level_pressure": _ABS_T.replace(
        "dry bulb at or below", "the mean temperature of the air column at or below"
    )
    % "t_dry_bulb",
    "station_pressure": _ABS_T.replace(
        "dry bulb at or below", "the mean temperature of the air column at or below"
    )
    % "t_dry_bulb",
    "hum_ratio_from_enthalpy_and_t_dry_bulb": (
        "Return out_of_range naming t_dry_bulb where the denominator 2501 + "
        "1.86 t (SI) or 1061 + 0.444 t (IP) is at or "
        "below zero (dry bulb at or below about -1345 degC or -2390 degF), as "
        "the equation would divide by zero or give a "
        "negative ratio. PsychroLib has no such check. Finding H8, decision in "
        "docs/psy-7-decisions.md."
    ),
}


_PROBE = {
    "t_dry_bulb": [-100, -20, 25, 100, 200],
    "t_dew_point": [-100, -20, 25, 100, 200],
    "t_wet_bulb": [-100, -20, 25, 100, 200],
    "rel_hum": [0, 0.5, 1],
    "hum_ratio": [0, 0.01],
    "vap_pres": [0, 100, 3000, 200000, 1e6],
    "pressure": [1000, 101325],
    "specific_hum": [0, 0.5],
    "enthalpy": [0, 50000],
    "volume": [0.9],
    "altitude": [0, 500],
    "station_pressure": [1000, 101325],
    "sea_level_pressure": [1000, 101325],
    "t_celsius": [300],
    "t_kelvin": [300],
    "t_fahrenheit": [300],
    "t_rankine": [300],
}


def inconsistent_names(f: Func) -> list[str]:
    """Return the inputs that the oracle names in an inconsistent_inputs error.

    Found by trying a small pool of SI values (J2 of docs/psy-8-review.md: the specs did
    not say where this error occurs).
    """
    names = [n for n, _ in f["inputs"]]
    if f.get("single") == "ip":
        return []
    seen = set()
    for combo in itertools.product(*[_PROBE[n] for n in names]):
        r = pm.evaluate("si", f["name"], {n: float(v) for n, v in zip(names, combo, strict=False)})
        if r[0] == "error" and r[1] == "inconsistent_inputs":
            seen.add(r[2])
    return sorted(seen)


_INCONSISTENT_TEXT = {
    "pressure": (
        "the saturation pressure of the air at the stated temperature (the dry "
        "bulb, the dew point or the wet "
        "bulb, as the function uses it) is not below the total pressure, so "
        "the saturated humidity ratio is "
        "not defined (error names pressure; PsychroLib has no such check)"
    ),
    "t_dew_point": "the dew point is above the dry bulb (error names t_dew_point)",
    "t_wet_bulb": "the wet bulb is above the dry bulb (error names t_wet_bulb)",
}


def _out_of_range_text(f: Func) -> str:
    """Return the out_of_range behaviour text of function `f`."""
    has_stated = any(k in ("T", "TD", "RH", "NN", "Q", "VP") for _, k in f["inputs"])
    if has_stated:
        return (
            "Return the error out_of_range, naming the first input outside the stated range "
            "(PsychroLib raises ValueError for the same cases)."
        )
    if any(k == "PR" for _, k in f["inputs"]):
        return (
            "Return out_of_range for a pressure that is zero or below. No other "
            "range is stated or checked."
        )
    return "No range is stated by the source and none is checked."


def _solver_text(f: Func) -> str:
    """Return the solver behaviour text of function `f` (it has a solver)."""
    if f["solver"] == "dew":
        # Text for users: what the code in src/system.rs does (method, tolerance, end).
        return (
            "The dew point is found by bisection on the saturation pressure, "
            "between the lowest and the "
            "highest temperature of the range. The result is within "
            "solver_tolerance of the exact dew point. "
            "The function always returns: a value, or the error no_convergence if "
            "the bisection ends after "
            "its cap of 200 halvings without meeting the tolerance. Near 0 degC: "
            "the saturation pressure is "
            "over ice below the triple point (0.01 degC, 32.018 degF) and over "
            "water at and above it, so a dew "
            "point below the triple point is the frost point (over ice). A vapour "
            "pressure in the small gap "
            "between the two equations at the triple point gives the triple point. "
            "The result is never above "
            "the dry bulb. (PsychroLib GetTDewPointFromVapPres uses Newton-Raphson "
            "with a 0.001 K tolerance.)"
        )
    return (
        "The wet bulb is found by bisection on the wet-bulb equation of "
        "PsychroLib GetHumRatioFromTWetBulb, "
        "between the dew point and the dry bulb. The result is within "
        "solver_tolerance of the exact wet "
        "bulb. The function always returns: a value, or the error "
        "no_convergence if the bisection ends "
        "after its cap of 200 halvings without meeting the tolerance. Near 0 "
        "degC: the wet-bulb equation "
        "uses the over-ice coefficients below the freezing point (0 degC, 32 "
        "degF) and the over-water "
        "coefficients at and above it; the saturation pressure at the wet bulb "
        "is over ice below the "
        "triple point (0.01 degC, 32.018 degF) and over water at and above it. (PsychroLib "
        "GetTWetBulbFromHumRatio uses bisection with a 0.001 K tolerance.)"
    )


def _branch_points_text(g: dict[str, bool], step: Any) -> str:
    """Return the branch-points behaviour text."""
    br = []
    if g["pws"]:
        br.append(
            "Following PsychroLib GetSatVapPres, saturation pressure switches from "
            "ice to liquid at the triple point "
            "(0.01 degC, 32.018 degF); the two equations do not agree there. The "
            "triple point is the decimal number: "
            "the binary64 value nearest to 0.01 (or 32.018) lies just above it and "
            "is on the liquid side, "
            "where PsychroLib, which compares the binary64 value with <=, takes "
            "the ice equation (owner "
            "point J5 of docs/psy-8-review.md)."
        )
        if step:
            s = step
            br.append(
                f"Measured step in SI at the triple point: ice {s['si']['ice'][:12]} Pa, "
                f"water {s['si']['water'][:12]} Pa "
                f"(relative {s['si']['relative']:.3e}); IP: {s['ip']['relative']:.3e}. "
                "The inverse takes the smallest "
                "temperature whose saturation pressure is at least the given pressure."
            )
    if g["wb"]:
        br.append(
            "Following PsychroLib GetHumRatioFromTWetBulb, the wet-bulb equations "
            "switch between the above- and below-freezing branches at the freezing "
            "point (0 degC, 32 degF)."
        )
    return " ".join(br) if br else "none"


def behaviour(f: Func, step: Any) -> Spec:
    """Return the behaviour block of function `f`; `step` is the measured triple-point step."""
    name, g = f["name"], groups(f["name"])
    b: Spec = {}
    b["out_of_range"] = _out_of_range_text(f)
    b["lower_bound"] = (
        "The humidity ratio is floored at 1e-7 (design point P4), as PsychroLib does. "
        "Inputs below it are raised to it, not rejected."
        if g["floor"]
        else "none"
    )
    b["branch_points"] = _branch_points_text(g, step)
    b["non_finite"] = (
        "Return the error non_finite, naming the input, for NaN, +Inf or -Inf. "
        "Never panic (edge case S03)."
    )
    if f.get("solver"):
        b["solver"] = _solver_text(f)
        b["solver_tolerance"] = 1e-9
        b["solver_tolerance_unit"] = "K (or degF multiplied by 5/9 in the IP variant)"
        b["no_convergence"] = (
            "Return the error no_convergence if the solver ends without meeting the tolerance."
        )
    _behaviour_rest(f, name, b)
    return b


def _old_behaviour_unused(f: Func, step: Any) -> Spec:  # noqa: C901, PLR0912
    name, g = f["name"], groups(f["name"])
    has_stated = any(k in ("T", "TD", "RH", "NN", "Q", "VP") for _, k in f["inputs"])
    b = {}
    if has_stated:
        b["out_of_range"] = (
            "Return the error out_of_range, naming the first input outside the stated range "
            "(PsychroLib raises ValueError for the same cases)."
        )
    elif any(k == "PR" for _, k in f["inputs"]):
        b["out_of_range"] = (
            "Return out_of_range for a pressure that is zero or below. No other "
            "range is stated or checked."
        )
    else:
        b["out_of_range"] = "No range is stated by the source and none is checked."
    b["lower_bound"] = (
        "The humidity ratio is floored at 1e-7 (design point P4), as PsychroLib does. "
        "Inputs below it are raised to it, not rejected."
        if g["floor"]
        else "none"
    )
    br = []
    if g["pws"]:
        br.append(
            "Following PsychroLib GetSatVapPres, saturation pressure switches from "
            "ice to liquid at the triple point "
            "(0.01 degC, 32.018 degF); the two equations do not agree there. The "
            "triple point is the decimal number: "
            "the binary64 value nearest to 0.01 (or 32.018) lies just above it and "
            "is on the liquid side, "
            "where PsychroLib, which compares the binary64 value with <=, takes "
            "the ice equation (owner "
            "point J5 of docs/psy-8-review.md)."
        )
        if step:
            s = step
            br.append(
                f"Measured step in SI at the triple point: ice {s['si']['ice'][:12]} Pa, "
                f"water {s['si']['water'][:12]} Pa "
                f"(relative {s['si']['relative']:.3e}); IP: {s['ip']['relative']:.3e}. "
                "The inverse takes the smallest "
                "temperature whose saturation pressure is at least the given pressure."
            )
    if g["wb"]:
        br.append(
            "Following PsychroLib GetHumRatioFromTWetBulb, the wet-bulb equations "
            "switch between the above- and below-freezing branches at the freezing "
            "point (0 degC, 32 degF)."
        )
    b["branch_points"] = " ".join(br) if br else "none"
    b["non_finite"] = (
        "Return the error non_finite, naming the input, for NaN, +Inf or -Inf. "
        "Never panic (edge case S03)."
    )
    if f.get("solver"):
        if f["solver"] == "dew":
            # Text for users: what the code in src/system.rs does (method, tolerance, end).
            b["solver"] = (
                "The dew point is found by bisection on the saturation pressure, "
                "between the lowest and the "
                "highest temperature of the range. The result is within "
                "solver_tolerance of the exact dew point. "
                "The function always returns: a value, or the error no_convergence if "
                "the bisection ends after "
                "its cap of 200 halvings without meeting the tolerance. Near 0 degC: "
                "the saturation pressure is "
                "over ice below the triple point (0.01 degC, 32.018 degF) and over "
                "water at and above it, so a dew "
                "point below the triple point is the frost point (over ice). A vapour "
                "pressure in the small gap "
                "between the two equations at the triple point gives the triple point. "
                "The result is never above "
                "the dry bulb. (PsychroLib GetTDewPointFromVapPres uses Newton-Raphson "
                "with a 0.001 K tolerance.)"
            )
        else:
            b["solver"] = (
                "The wet bulb is found by bisection on the wet-bulb equation of "
                "PsychroLib GetHumRatioFromTWetBulb, "
                "between the dew point and the dry bulb. The result is within "
                "solver_tolerance of the exact wet "
                "bulb. The function always returns: a value, or the error "
                "no_convergence if the bisection ends "
                "after its cap of 200 halvings without meeting the tolerance. Near 0 "
                "degC: the wet-bulb equation "
                "uses the over-ice coefficients below the freezing point (0 degC, 32 "
                "degF) and the over-water "
                "coefficients at and above it; the saturation pressure at the wet bulb "
                "is over ice below the "
                "triple point (0.01 degC, 32.018 degF) and over water at and above it. (PsychroLib "
                "GetTWetBulbFromHumRatio uses bisection with a 0.001 K tolerance.)"
            )
        b["solver_tolerance"] = 1e-9
        b["solver_tolerance_unit"] = "K (or degF multiplied by 5/9 in the IP variant)"
        b["no_convergence"] = (
            "Return the error no_convergence if the solver ends without meeting the tolerance."
        )
    if name in WET_BULB_SOLVER_USERS:
        b["hot_humid_states"] = (
            "The wet-bulb bisection may probe a wet bulb whose saturation pressure "
            "is not below the total "
            "pressure (hot, humid states). The saturated humidity ratio is not "
            "defined there. As PsychroLib does "
            "(it divides by the negative difference and floors the result), the "
            "probe counts as not above the "
            "target, and the result moves toward the dry bulb. Finding H9 of "
            "docs/psy-6-review.md, decision in "
            "docs/psy-7-decisions.md. The public humidity-ratio functions keep "
            "their pressure check. A probe "
            "outside the temperature range names t_dry_bulb."
        )
    if name in MOISTURE_NAMED:
        b["error_input"] = (
            "An error always names one of the inputs of this function. An error "
            "about the humidity ratio between "
            "two inner steps names {}, the input that carried the moisture. An "
            "error of the temperature bracket "
            "of the wet-bulb solver names t_dry_bulb. Finding H1, decision in "
            "docs/psy-7-decisions.md."
        )
    inc = inconsistent_names(f)
    if inc:
        b["inconsistent_inputs"] = (
            "Return the error inconsistent_inputs where "
            + "; or where ".join(_INCONSISTENT_TEXT[n] for n in inc)
            + ". Finding J2 of docs/psy-8-review.md (the pressure sentence is item A1 of PSY-8)."
        )
    if name in EXTRA_GUARDS:
        b["additional_guard"] = EXTRA_GUARDS[name]
    if name == "standard_atm_pressure":
        b["out_of_range"] = (
            "No range is stated by the source. The result is 0.0 where 1 - k * altitude is exactly "
            "0 (as PsychroLib); where it is below 0 the function returns out_of_range for the "
            "altitude (PsychroLib fails). Finding H7, decision in docs/psy-7-decisions.md."
        )
    return b


def example_row(rows, unit):
    for r in rows:
        if r["variant"] == unit and r["route"] == "O" and not r["edge"] and "expected_f64" in r:
            return r
    return None


def numerical_accuracy(f, variants, variant_specs):
    num: dict[str, Any] = {"basis": page_text.BASIS}
    for u in variants:
        rel = f.get("oracle_tolerance", class_rel(f["cls"]))
        ab = max(out_abs(variant_specs[u]["outputs"][0]["unit"], f["cls"]), 0.0)
        num[u] = {"rel": rel, "abs": f.get(f"numerical_abs_{u}", ab)}
    if f.get("tolerance_note"):
        num["basis"] = (
            "Measured route O bound from tests/common/findings.rs. "
            + f["tolerance_note"]
            + " Measured results are in validation-report.json."
        )
    return num


def table_summary(trows, u):
    rs = [r for r in trows if r["variant"] == u]
    if not rs:
        return None
    devs = []
    for r in rs:
        e, o = float(next(iter(r["expected"].values()))), float(r["oracle_value"])
        devs.append(abs(e - o) / abs(e) if e else abs(e - o))
    rels = sorted(r["tolerance"]["rel"] for r in rs if "rel" in r["tolerance"])
    abss = sorted(r["tolerance"]["abs"] for r in rs if "abs" in r["tolerance"])
    tol = []
    if rels:
        tol.append(f"relative {rels[0]:g} to {rels[-1]:g} on {len(rels)} rows")
    if abss:
        tol.append(f"absolute {abss[0]:g} to {abss[-1]:g} on {len(abss)} rows")
    return (
        f"{u}: {len(rs)} table values; largest deviation of the oracle from the table "
        f"value {max(devs):.3e} (relative; absolute where the value is 0); "
        f"tolerances in the PsychroLib tests: {', '.join(tol)}"
    )


def model_accuracy(fdir, name, m, variants):
    model = {"statement": "not stated"}
    tb = m["table"]
    if tb:
        _, trows = load_rows(fdir / "table" / f"{name}.jsonl")
        parts = []
        for u in variants:
            summary = table_summary(trows, u)
            if summary:
                parts.append(summary)
        model = {
            "statement": (
                "Model versus the table values carried by the PsychroLib tests, "
                "measured by the fixture generator. "
            )
            + "; ".join(parts),
            "citation": {
                "source": "PsychroLib tests at the commit above",
                "locator": ", ".join(fx.UPSTREAM_TESTS),
                "read": "direct",
                "read_by": fx.READ_BY,
                "read_on": fx.READ_ON,
            },
        }
    return model


def psychrolib_route(xs):
    tol = 0.0
    for d in xs.values():
        tol = max(tol, d["max"] * 2 if d["kind"] == "rel" else d["max"] * 2)
    solver_x = any(d["kind"] == "abs_K" for d in xs.values())
    entry = {
        "kind": "X",
        "partner": "PsychroLib 2.5.0 (Python), called through tools/oracle/gen_fixtures.py",
        "tolerance": max(sig_up(tol), 2e-3 if solver_x else 1e-12),
        "shares_code": False,
    }
    entry["measured_max"] = {k: d["max"] for k, d in sorted(xs.items())}
    entry["measured_unit"] = {
        k: ("K" if d["kind"] == "abs_K" else "relative to |value| plus a floor")
        for k, d in sorted(xs.items())
    }
    if solver_x:
        entry["note"] = (
            "PsychroLib stops at 0.001 K, so this route cannot check a solver "
            "output more tightly; route O does."
        )
    return entry


def unit_route(orows, u):
    diffs = {}
    for r in orows:
        if r["route"] == "U":
            for k, v in r["diff"].items():
                diffs.setdefault(k, []).append(v)
    med = {k: sorted(v)[len(v) // 2] for k, v in diffs.items()}
    p95 = {k: sorted(v)[min(len(v) - 1, int(len(v) * 0.95))] for k, v in diffs.items()}
    tol = max((d["max"] for d in u.values()), default=1e-3)
    return {
        "kind": "U",
        "tolerance": sig_up(tol * 2, 1),
        "shares_code": True,
        "measured_max": {k: d["max"] for k, d in u.items()},
        "measured_median": med,
        "measured_p95": p95,
        "note": (
            "the loose tolerance of design point P7: SI and IP use slightly "
            "different constants. The tolerance is "
            "twice the largest measured difference. The maximum comes from "
            "ill-conditioned states (a small humidity "
            "ratio found from a wet bulb far below the dry bulb), where the two "
            "constant sets differ most; "
            "the median and the 95th percentile show the usual size. Units: K for "
            "temperatures, relative (with a "
            "floor, see functions.py) for the rest."
        ),
    }


def validation_routes(f, m, orows, has, routes_present, meas, oracle_tolerance):
    val = [
        {
            "kind": "O",
            "oracle": (
                "mpmath at 50 digits, tools/oracle/psychro_model.py (written from the "
                "cited equations; not PsychroLib code)"
            ),
            "tolerance": oracle_tolerance,
            "shares_code": False,
        }
    ]
    if has["X"]:
        val.append(psychrolib_route(m["x"]))
    if has["T"]:
        val.append(
            {
                "kind": "T",
                "partner": "table values parsed from the PsychroLib tests",
                "tolerance": (
                    "the tolerance written on each row (the one the PsychroLib test uses: "
                    "relative or absolute)"
                ),
                "shares_code": False,
            }
        )
    if has["M"]:
        c = m["coolprop"]
        tol = max((d["max"] for d in c.values()), default=1e-6)
        val.append(
            {
                "kind": "M",
                "partner": (
                    f"CoolProp {meas['coolprop']} (HAPropsSI / PropsSI), a real-gas model, "
                    f"so only a loose check"
                ),
                "tolerance": sig_up(tol * 2, 1) if tol else 1e-6,
                "shares_code": False,
                "measured_max": {k: d["max"] for k, d in c.items()},
            }
        )
    ipart = sorted({r["round_trip"]["via"] for r in orows if r.get("round_trip")})
    if ipart:
        val.append(
            {
                "kind": "I",
                "partners": ipart,
                "tolerance": 1e-8 if f.get("solver") else 1e-10,
                "shares_code": True,
            }
        )
    cparts = [p for r in f["routes"] if r.startswith("C:") for p in r[2:].split(",")]
    if cparts:
        val.append(
            {"kind": "C", "partners": cparts, "tolerance": class_rel(f["cls"]), "shares_code": True}
        )
    if "L" in routes_present:
        val.append(
            {
                "kind": "L",
                "tolerance": f.get("limit_tolerance", 1e-9),
                "shares_code": True,
                "note": f.get(
                    "limit_note",
                    "limit rows: a state that has a known answer (for example relative "
                    "humidity 1 gives the saturation pressure)",
                ),
            }
        )
    if "U" in routes_present:
        val.append(unit_route(orows, m["u"]))
    for entry in val:
        entry["f32_tolerance"] = f32_entry(entry["tolerance"])
    return val


def calls_solver(f):
    """Whether this family or a transitive dependency uses a solver."""
    by_name = {entry["name"]: entry for entry in fx.FUNCTIONS}
    return bool(f.get("solver")) or any(
        calls_solver(by_name[name]) for name in f.get("depends", [])
    )


def excluded_edges(f, listed):
    excl = {}
    for code in (
        "S01",
        "S02",
        "S03",
        "S04",
        "S05",
        "S06",
        "S07",
        "S08",
        "S09",
        "S10",
        "S11",
        "S13",
    ):
        if code in listed:
            continue
        r = EDGE_REASON.get(code, "not applicable")
        if code == "S10":
            if f.get("single"):
                r = (
                    "the quantity exists in one unit system only; substitute coverage: its "
                    "route O rows in tests/fixtures/oracle/"
                )
            else:
                r = (
                    "the SI and IP numbers are not related by one factor (enthalpy has "
                    "different zero points), "
                    "so the generator does not make route U rows; the two variants have "
                    "their own oracle rows"
                )
        if code == "S07" and calls_solver(f):
            r = (
                "solver stress is inherited through a dependency rather than separate "
                "S07 fixture rows; "
                "substitute coverage: tests/sverif.rs::fresh_oracle_points and "
                "tests/f32_api.rs::round_once"
            )
        if "substitute coverage:" not in r:
            r += (
                "; substitute coverage: applicable route O rows in "
                "tests/fixtures/oracle/ and tests/edge_cases.rs"
            )
        excl[code] = r
    return excl


def examples(f, variants, orows, oracle_tolerance):
    ex = []
    for u in variants:
        r = example_row(orows, u)
        if r:
            ex.append(
                {
                    "variant": u,
                    "inputs": {k: float(v) for k, v in r["inputs"].items()},
                    "outputs": dict(r["expected_f64"].items()),
                    "fixture_row": r["id"],
                    "f32_tolerance": {
                        k: f32_tolerance(oracle_tolerance, v, k, u, solver_output(f, k))
                        for k, v in r["expected_f64"].items()
                    },
                }
            )
    return ex


def build_spec(f, m, fdir, vp, meas):
    name = f["name"]
    variants = [f["single"]] if f.get("single") else ["si", "ip"]
    _, orows = load_rows(fdir / "oracle" / f"{name}.jsonl")
    routes_present = {r["route"] for r in orows}
    has = {
        k: (fdir / d / f"{name}.jsonl").exists()
        for k, d in (("X", "psychrolib"), ("T", "table"), ("M", "coolprop"))
    }
    edges = set(m["edge_codes"])
    spec = {
        "id": f"thermo.psychro.{name}",
        "summary": f["summary"],
        "class": f["cls"],
    }
    if f.get("formula"):
        spec["formula_tex"] = f["formula"]
    elif f["cls"] in ("closed", "exact"):
        spec["formula_tex"] = r"\text{see the citations}"
    if f.get("depends"):
        spec["depends_on"] = f["depends"]
    if f.get("single"):
        spec["single_variant"] = "this quantity exists only in the %s unit system" % (
            "IP (Fahrenheit and Rankine)" if f["single"] == "ip" else "SI (Celsius and kelvin)"
        )
    spec["variants"] = {}
    for u in variants:
        v = {
            "inputs": [range_entry(f, n, k, u, vp) for n, k in f["inputs"]],
            "outputs": [
                {
                    "name": o,
                    "unit": fx.QTY[o][1] if u == "ip" else fx.QTY[o][0],
                    "description": fx.QTY[o][2],
                }
                for o in f["outputs"]
            ],
        }
        v["constants"] = constants_for(f, u)
        spec["variants"][u] = v
    spec["citations"] = citations(f)
    spec["behaviour"] = behaviour(
        f, edges, m["step"] if "si" in m["step"] and "ip" in m["step"] else None
    )
    num = numerical_accuracy(f, variants, spec["variants"])
    spec["accuracy"] = {"numerical": num, "model": model_accuracy(fdir, name, m, variants)}
    val = validation_routes(f, m, orows, has, routes_present, meas, num[variants[0]]["rel"])
    spec["accuracy"]["f32"] = {"basis": F32_BASIS, "ulps": F32_ULPS}
    spec["validation"] = val
    # edge cases
    listed = sorted(edges | LATER)
    spec["edge_cases"] = listed
    spec["edge_cases_excluded"] = excluded_edges(f, listed)
    spec["notes"] = (
        "S12 (batch input) and S14 (same bits on x86-64 and ARM, debug and "
        "release) are tests of the "
        "implementation, not fixture rows. Fixture row counts: "
        + ", ".join(f"{u} {m['rows'].get(u, 0)} oracle rows" for u in variants)
        + "."
    )
    key, _ = f["loc"]
    if key != "NONE":
        spec["notes"] += "\nSee also: " + SOURCES[key][0] + ". Further reading only."
    spec["examples"] = examples(f, variants, orows, val[0]["tolerance"])
    spec["upstream"] = {
        "name": f["upstream"],
        "file": fx.UPSTREAM_FILE,
        "commit": fx.UPSTREAM_COMMIT,
    }
    spec["tags"] = f["tags"]
    spec["status"] = "specified"
    return spec


def refresh_citations(text, f):
    """Refresh citation text only, retaining later spec corrections and all numbers."""
    original = yaml.safe_load(text)
    spec = copy.deepcopy(original)
    spec["citations"] = citations(f)
    for variant in spec["variants"].values():
        for inp in variant["inputs"]:
            source = inp.get("range_source", "")
            if "eqn 5 and 6" in source:
                inp["range_source"] = (
                    "PsychroLib GetSatVapPres temperature checks"
                    if "saturation pressure at" not in source
                    else "PsychroLib GetTDewPointFromVapPres checks using GetSatVapPres at the "
                    "temperature-range endpoints"
                )
            elif "PsychroLib" in source and "Get" not in source and "Calc" not in source:
                inp["range_source"] = source.replace("PsychroLib", "PsychroLib " + f["upstream"])
        for constant in variant["constants"]:
            name = constant["name"]
            if name in ("t_triple", "ln_pws_coefficients_ice", "ln_pws_coefficients_water"):
                constant["source"] = "PsychroLib GetSatVapPres, " + name
            elif name in (
                "t_freeze",
                "wet_bulb_constants_above_freezing",
                "wet_bulb_constants_below_freezing",
            ):
                constant["source"] = "PsychroLib GetHumRatioFromTWetBulb, " + name
            else:
                constant["source"] = "PsychroLib " + f["upstream"] + ", " + name
    replacements = {
        "Saturation pressure switches from eqn 5 (ice) to eqn 6 (liquid)": (
            "Following PsychroLib GetSatVapPres, saturation pressure switches from ice to liquid"
        ),
        "The wet-bulb equations switch from eqn 33 (above) to eqn 35 (below)": (
            "Following PsychroLib GetHumRatioFromTWetBulb, the wet-bulb equations "
            "switch between the above- and below-freezing branches"
        ),
        "Dew point by root finding on eqn 5 and 6 (PsychroLib: Newton-Raphson,": (
            "Dew point by root finding on PsychroLib GetSatVapPres "
            "(GetTDewPointFromVapPres: Newton-Raphson,"
        ),
        "Wet bulb by root finding on eqn 33 and 35 (PsychroLib: bisection,": (
            "Wet bulb by root finding on PsychroLib GetHumRatioFromTWetBulb "
            "(GetTWetBulbFromHumRatio: bisection,"
        ),
    }
    for key, value in spec["behaviour"].items():
        if isinstance(value, str):
            updated = value
            for old, new in replacements.items():
                updated = updated.replace(old, new)
            spec["behaviour"][key] = updated
    for route in spec["validation"]:
        if route["kind"] == "T":
            route["partner"] = "table values parsed from the PsychroLib tests"
    key, _ = f["loc"]
    if key != "NONE" and "See also:" not in spec["notes"]:
        spec["notes"] += "\nSee also: " + SOURCES[key][0] + ". Further reading only."
    # Replace only changed top-level fields, preserving scalar spelling elsewhere.
    node = yaml.compose(text)
    edits = []
    for key_node, value_node in node.value:
        key = key_node.value
        if spec[key] != original[key]:
            start = key_node.start_mark.index
            end = value_node.end_mark.index
            replacement = yaml.safe_dump(
                {key: spec[key]}, sort_keys=False, width=100, allow_unicode=True
            )
            edits.append((start, end, replacement))
    for start, end, replacement in reversed(edits):
        text = text[:start] + replacement + text[end:]
    return text


def refresh_exclusions(text, f):
    """Replace only exclusion prose; preserve every other field and scalar spelling."""
    spec = yaml.safe_load(text)
    node = yaml.compose(text)
    for key_node, value_node in node.value:
        if key_node.value == "edge_cases_excluded":
            replacement = yaml.safe_dump(
                {"edge_cases_excluded": excluded_edges(f, spec["edge_cases"])},
                sort_keys=False,
                width=1000,
                allow_unicode=True,
            )
            return (
                text[: key_node.start_mark.index] + replacement + text[value_node.end_mark.index :]
            )
    return text


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fixtures", default="tests/fixtures")
    ap.add_argument("--out", default="spec/psychro")
    ap.add_argument(
        "--check-exclusions",
        action="store_true",
        help="check exclusion prose without writing specs",
    )
    ap.add_argument(
        "--exclusions-only",
        action="store_true",
        help="refresh only exclusion documentation in existing specs",
    )
    ap.add_argument(
        "--citations-only",
        action="store_true",
        help="refresh only source attributions in existing specs",
    )
    a = ap.parse_args()
    fdir, out = Path(a.fixtures), Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    if a.check_exclusions:
        for f in fx.FUNCTIONS:
            path = out / (f["name"] + ".yaml")
            text = path.read_text(encoding="utf-8")
            if refresh_exclusions(text, f) != text:
                sys.exit(f"stale exclusions: {path}")
        return
    if a.exclusions_only:
        for f in fx.FUNCTIONS:
            path = out / (f["name"] + ".yaml")
            path.write_text(
                refresh_exclusions(path.read_text(encoding="utf-8"), f), encoding="utf-8"
            )
        return
    if a.citations_only:
        for f in fx.FUNCTIONS:
            path = out / (f["name"] + ".yaml")
            path.write_text(
                refresh_citations(path.read_text(encoding="utf-8"), f), encoding="utf-8"
            )
        print("refreshed citations in", len(fx.FUNCTIONS), "specs")
        return
    import psychro_model as pm

    meas = json.loads((fdir / "measurements.json").read_text(encoding="utf-8"))
    vp = {u: pm.Model(u).vap_pres_range() for u in ("si", "ip")}
    vp = {u: (float(v[0]), float(v[1])) for u, v in vp.items()}
    for f in fx.FUNCTIONS:
        name = f["name"]
        spec = build_spec(f, meas["functions"][name], fdir, vp, meas)
        text = (
            "# Generated by tools/oracle/specgen.py from tools/oracle/functions.py "
            "and tests/fixtures. Do not edit by hand;\n"
            "# change the generator and run it again.\n"
        )
        text += yaml.safe_dump(spec, sort_keys=False, width=100, allow_unicode=True)
        (out / f"{name}.yaml").write_text(
            refresh_citations(page_text.refresh(text, f), f), encoding="utf-8"
        )
    print("wrote", len(fx.FUNCTIONS), "specs")


if __name__ == "__main__":
    main()
