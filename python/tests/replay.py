"""Replay of the fixture files through the Python API, with the rules of the Rust tests.

This is a port of tests/common/mod.rs, tests/common/replay.rs and tests/common/findings.rs of the
repository. Tolerances are read from the spec files (fixture rule 5); the measured bounds of the
findings F2 to F5 are read from tests/common/findings.rs itself, so that the two test suites
cannot drift apart. The only numbers written here are the unit conversion factors of route U and
the floors of the error measure, which are those of the Rust helper.
"""

from __future__ import annotations

import functools
import json
import math
import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Callable, Optional

import yaml

from conftest import FINDINGS_RS, FIXTURE_DIR, FIXTURE_KINDS, SPEC_DIR
from ricemath.thermo import psychro
from ricemath.thermo.errors import PsychroError

Row = dict[str, Any]
Outputs = dict[str, float]


# ---- calling a function by name ------------------------------------------------------------


def call(variant: str, name: str, args: dict[str, float]) -> Optional[Outputs]:
    """Call a function of the module `variant`; None if it has no such function.

    Raises PsychroError as the function does.
    """
    module = {"si": psychro.si, "ip": psychro.ip}.get(variant)
    fn: Optional[Callable[..., Any]] = getattr(module, name, None)
    if fn is None:
        return None
    result = fn(**args)
    if isinstance(result, psychro.MoistAir):
        return {k: float(v) for k, v in result.as_dict().items()}
    return {_output_name(name): float(result)}


@functools.lru_cache(maxsize=None)
def _output_name(function: str) -> str:
    """The name of the single output of a function (from its spec)."""
    outputs = load_spec(function).raw["variants"]
    first = outputs[next(iter(outputs))]["outputs"]
    return str(first[0]["name"])


# ---- reading files -------------------------------------------------------------------------


def fixture_files() -> list[tuple[str, str, Path]]:
    out = []
    for kind in FIXTURE_KINDS:
        for p in sorted((FIXTURE_DIR / kind).glob("*.jsonl")):
            out.append((kind, p.stem, p))
    return out


def read_rows(path: Path) -> list[Row]:
    lines = path.read_text(encoding="utf-8").splitlines()
    header = json.loads(lines[0])
    assert "header" in header, f"{path}: first line is not a header"
    return [json.loads(line) for line in lines[1:] if line.strip()]


def parse_f64(v: Any) -> float:
    return float(v)


def args_of(v: dict[str, Any]) -> dict[str, float]:
    return {k: parse_f64(x) for k, x in v.items()}


# ---- the spec ------------------------------------------------------------------------------


def _number(v: Any) -> Optional[float]:
    if isinstance(v, bool):
        return None
    if isinstance(v, (int, float)):
        return float(v)
    if isinstance(v, str):
        try:
            return float(v)
        except ValueError:
            return None
    return None


@dataclass
class Spec:
    name: str
    solver: bool
    tol: dict[str, float]
    raw: dict[str, Any] = field(repr=False)


@functools.lru_cache(maxsize=None)
def load_spec(name: str) -> Spec:
    raw = yaml.safe_load((SPEC_DIR / f"{name}.yaml").read_text(encoding="utf-8"))
    tol: dict[str, float] = {}
    for r in raw["validation"]:
        t = _number(r.get("tolerance"))
        if t is not None:
            tol[r["kind"]] = t
    return Spec(
        name=name,
        solver=_number(raw["behaviour"].get("solver_tolerance")) is not None,
        tol=tol,
        raw=raw,
    )


# ---- the measured bounds of the findings F2 to F5 ------------------------------------------

_EXCEPTION = re.compile(
    r'row:\s*"([^"]+)",\s*bound:\s*([0-9._e+-]+),\s*finding:\s*"(F\d)"', re.S
)


@functools.lru_cache(maxsize=None)
def findings() -> dict[str, tuple[float, str]]:
    """Row id (after the thermo.psychro. prefix) -> (bound, finding), from findings.rs."""
    text = FINDINGS_RS.read_text(encoding="utf-8")
    return {m[1]: (float(m[2].replace("_", "")), m[3]) for m in _EXCEPTION.finditer(text)}


def bound_for(row_id: str) -> Optional[float]:
    short = row_id.removeprefix("thermo.psychro.")
    hit = findings().get(short)
    return hit[0] if hit else None


# ---- error measures ------------------------------------------------------------------------


def scale_of(quantity: str) -> float:
    """The floor that the fixture generator adds to |value| in a relative difference."""
    if quantity in ("hum_ratio", "specific_hum", "sat_hum_ratio"):
        return 1e-7
    if quantity == "vapor_pressure_deficit":
        return 1e-9
    if quantity in (
        "t_dry_bulb", "t_dew_point", "t_wet_bulb", "t_celsius", "t_kelvin", "t_fahrenheit",
        "t_rankine", "rel_hum", "degree_of_saturation", "sat_air_enthalpy", "dry_air_enthalpy",
        "moist_air_enthalpy", "enthalpy", "standard_atm_temperature",
    ):
        return 1.0
    return 0.0


def is_solver_output(spec: Spec, quantity: str) -> bool:
    return spec.solver and quantity in ("t_dew_point", "t_wet_bulb")


def measure(spec: Spec, variant: str, quantity: str, got: float, want: float) -> float:
    d = abs(got - want)
    if math.isnan(d):
        return math.inf
    if is_solver_output(spec, quantity):
        return d * 5.0 / 9.0 if variant == "ip" else d
    den = abs(want) + scale_of(quantity)
    return d / den if den > 0.0 else d


# ---- unit conversion of route U ------------------------------------------------------------

POUND = 0.45359237  # kg per lb, exact
FOOT = 0.3048  # m per ft, exact
INCH = 0.0254  # m per inch, exact
G0 = 9.80665  # m s^-2, exact

TEMPERATURE, PRESSURE, VOLUME, DENSITY, SAME = "T", "P", "V", "D", "S"


def dim_of(quantity: str) -> str:
    if quantity in ("t_dry_bulb", "t_dew_point", "t_wet_bulb", "standard_atm_temperature"):
        return TEMPERATURE
    if quantity in (
        "vap_pres", "sat_vap_pres", "pressure", "vapor_pressure_deficit", "station_pressure",
        "sea_level_pressure", "standard_atm_pressure",
    ):
        return PRESSURE
    if quantity in ("dry_air_volume", "moist_air_volume", "volume"):
        return VOLUME
    if quantity in ("dry_air_density", "moist_air_density"):
        return DENSITY
    return SAME


def si_to_ip(quantity: str, v: float) -> float:
    pa_per_psi = POUND * G0 / (INCH * INCH)
    dim = dim_of(quantity)
    if dim == TEMPERATURE:
        return v * 9.0 / 5.0 + 32.0
    if dim == PRESSURE:
        return v / pa_per_psi
    if dim == VOLUME:
        return v * POUND / FOOT**3
    if dim == DENSITY:
        return v * FOOT**3 / POUND
    return v


# ---- the replay ----------------------------------------------------------------------------


def _check_error(row: Row, args: dict[str, float], variant: str, name: str) -> Optional[str]:
    kind, inp = row["error"]["kind"], row["error"]["input"]
    try:
        got = call(variant, name, args)
    except PsychroError as e:
        if e.kind == kind and e.input == inp:
            return None
        return f"expected error {kind} on `{inp}`, got {e.kind} on `{e.input}`"
    return f"expected error {kind} on `{inp}`, got values {got}"


def _check_values(
    spec: Spec, variant: str, expected: Outputs, got: Outputs, tol: float
) -> Optional[str]:
    for name, want in expected.items():
        if name not in got:
            return f"no output `{name}`"
        have = got[name]
        e = measure(spec, variant, name, have, want)
        if not (e <= tol):  # a NaN error must fail
            return f"`{name}` is {have:e}, expected {want:e}, error {e:e} above {tol:e}"
    return None


def _check_table(row: Row, got: Outputs) -> Optional[str]:
    for name, want in args_of(row["expected"]).items():
        if name not in got:
            return f"no output `{name}`"
        d = abs(got[name] - want)
        tol = row["tolerance"]
        if "rel" in tol:
            ok = d <= tol["rel"] * abs(want)
        elif "abs" in tol:
            ok = d <= tol["abs"]
        else:
            return "table row without a tolerance"
        if not ok:
            return f"`{name}` is {got[name]:e}, table value {want:e}, tolerance {tol}"
    return None


def _check_round_trip(spec: Spec, variant: str, row: Row, inputs: dict[str, float]) -> Optional[str]:
    rt = row["round_trip"]
    via = rt["via"]
    first = call(variant, spec.name, inputs)
    assert first is not None, "no such function"
    args: dict[str, float] = {}
    for k, v in rt["args"].items():
        if isinstance(v, str) and v.startswith("@"):
            args[k] = first[v[1:]]
        else:
            args[k] = parse_f64(v)
    second = call(variant, via, args)
    assert second is not None, "no such inverse function"
    tol = spec.tol["I"]
    if rt.get("relation") == "reciprocal":
        a, b = next(iter(first.values())), next(iter(second.values()))
        e = abs(a * b - 1.0)
        return None if e <= tol else f"product {a:e} * {b:e} differs from 1 by {e:e}, tolerance {tol:e}"
    output = rt["output"]
    got = second[output]
    want = parse_f64(next(iter(rt["recovers"].values())))
    via_spec = load_spec(via)
    measured_by = spec if spec.solver else via_spec
    e = measure(measured_by, variant, output, got, want)
    if e <= tol:
        return None
    return f"round trip through `{via}` gives {got:e}, start value {want:e}, error {e:e} above {tol:e}"


def _check_units(spec: Spec, row: Row, inputs: dict[str, float]) -> Optional[str]:
    ip_inputs = args_of(row["ip"]["inputs"])
    si = call("si", spec.name, inputs)
    ip = call("ip", spec.name, ip_inputs)
    assert si is not None and ip is not None
    tol = spec.tol["U"]
    for name, ip_value in ip.items():
        converted = si_to_ip(name, si[name])
        d = abs(converted - ip_value)
        if dim_of(name) == TEMPERATURE:
            e = d * 5.0 / 9.0
        elif converted != 0.0:
            e = d / abs(converted)
        else:
            e = d
        if not (e <= tol):
            return (
                f"`{name}`: SI gives {converted:e} in IP units, IP gives {ip_value:e}, "
                f"difference {e:e} above {tol:e}"
            )
    return None


@dataclass
class Report:
    rows: int = 0
    routes: dict[str, int] = field(default_factory=dict)
    failures: list[str] = field(default_factory=list)
    bounded: int = 0  # rows that used a measured bound of a finding


def replay(spec: Spec, rows: list[Row]) -> Report:
    report = Report()
    for row in rows:
        report.rows += 1
        route, variant, row_id = row["route"], row["variant"], row["id"]
        report.routes[route] = report.routes.get(route, 0) + 1
        inputs = args_of(row["inputs"])
        try:
            if "error" in row:
                msg = _check_error(row, inputs, variant, spec.name)
            elif route in ("O", "L", "X", "M"):
                got = call(variant, spec.name, inputs)
                if got is None:
                    msg = f"no function for variant {variant}"
                else:
                    bound = bound_for(row_id)
                    if bound is not None:
                        report.bounded += 1
                    tol = bound if bound is not None else spec.tol[route]
                    msg = _check_values(spec, variant, args_of(row["expected"]), got, tol)
            elif route == "T":
                got = call(variant, spec.name, inputs)
                msg = "no function" if got is None else _check_table(row, got)
            elif route == "I":
                msg = _check_round_trip(spec, variant, row, inputs)
            elif route == "U":
                msg = _check_units(spec, row, inputs)
            else:
                msg = f"unknown route {route}"
        except PsychroError as e:
            msg = f"unexpected error {e.kind} on `{e.input}`"
        if msg:
            report.failures.append(f"{row_id} [{route}] {msg}")
    return report


@functools.lru_cache(maxsize=None)
def replay_file(path: Path) -> Report:
    return replay(load_spec(path.stem), read_rows(path))
