"""Generate independent probes; run with target/sverif-venv/bin/python -I.

Inputs are deterministic, rejected on fixture overlap in both caller widths.
The optional upstream checkout must be the provenance-pinned PsychroLib commit.
"""

import argparse
import ctypes
import datetime as dt
import importlib
import json
import math
import os
import struct
import subprocess
import sys
from collections.abc import Callable, Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))


def native_consumers(cases: list, verify: Callable) -> None:
    """Call the public C ABI and Python consumers on independently specified cases."""
    library = ROOT / "target/release/libricemath_psychro_capi.so"
    native = ctypes.CDLL(str(library))
    layers = ("pyrmathpsychro._call", "pyrmathpsychro._native_pyo3")
    modules = [importlib.import_module(n) for n in layers]
    for case in cases:
        args = [float(x) for x in case["args"]]
        inputs = dict(zip(case["inputs"], args, strict=True))
        scalar = ctypes.c_float if case["width"] == "f32" else ctypes.c_double
        suffix = "_f32" if case["width"] == "f32" else ""
        fn = getattr(native, f"rm_psychro_{case['name']}_{case['unit']}{suffix}")
        fn.argtypes = [scalar] * len(args) + [ctypes.POINTER(scalar)] * len(
            case["outputs"]
        )
        fn.restype = ctypes.c_int32
        values = [scalar() for _ in case["outputs"]]
        status = fn(*args, *(ctypes.byref(v) for v in values))
        error = None
        if status:
            kinds = (
                "",
                "out_of_range",
                "inconsistent_inputs",
                "no_convergence",
                "non_finite",
            )
            index = (status >> 8) - 1
            error = (kinds[status & 255], case["inputs"][index] if index >= 0 else "")
        outputs = dict(zip(case["outputs"], (v.value for v in values), strict=True))
        verify("C ABI", case, outputs, error)
        for module in modules:
            outputs, error = {}, None
            try:
                outputs = getattr(module, "call32" if suffix else "call")(
                    case["name"], case["unit"], inputs
                )
            except module.PsychroError as exc:
                error = (exc.kind, exc.input)
            verify(module.__name__, case, outputs, error)


def error_cases(base: dict) -> Iterator[dict]:
    """Probe each spec range and public error contract at otherwise fresh inputs."""
    args = dict(zip(base["inputs"], map(float, base["args"]), strict=True))
    for definition in base["variant"]["inputs"]:
        name = definition["name"]
        probes = [(v, "non_finite") for v in (math.nan, math.inf, -math.inf)]
        for side, direction in (("min", -1), ("max", 1)):
            bounds = definition.get("range")
            edge = bounds.get(side) if isinstance(bounds, dict) else None
            if edge is not None:
                probes.append(
                    (edge + direction * max(abs(edge), 1) * 0.125, "out_of_range")
                )
        if name == "pressure":
            probes.extend(((0, "out_of_range"), (-1.25, "out_of_range")))
        if name in ("t_wet_bulb", "t_dew_point") and "t_dry_bulb" in args:
            probes.append((args["t_dry_bulb"] + 3.125, "inconsistent_inputs"))
        if name == "vap_pres" and "pressure" in args:
            probes.append((args["pressure"] + 0.125, "inconsistent_inputs"))
        for value, kind in probes:
            probe = args | {name: value}
            if kind == "out_of_range" and any(
                probe.get(n, -math.inf) > probe.get("t_dry_bulb", math.inf)
                for n in ("t_wet_bulb", "t_dew_point")
            ):
                continue
            error_input = (
                "pressure"
                if (kind, name) == ("inconsistent_inputs", "vap_pres")
                else name
            )
            yield base | {
                "args": [str(probe[n]) for n in base["inputs"]],
                "error": {"kind": kind, "input": error_input},
            }


def run_consumer(data: str, *, go: bool = False) -> list:
    """Run a bounded JSON consumer and reject failures or malformed results."""
    options = {"input": data, "text": True, "timeout": 45}
    if go:
        result = subprocess.check_output(
            [
                "/usr/bin/env",
                "go",
                "run",
                "-tags",
                "ricemath_capi",
                "../target/sverif-consumer/main.go",
            ],
            cwd=ROOT / "go",
            **options,
        )
    else:
        result = subprocess.check_output(
            ["/usr/bin/env", "node", "--input-type=module"], cwd=ROOT, **options
        )
    return json.loads(result)


def check_bindings() -> None:
    """Run consumers on stdin cases with independent values and spec-derived bounds."""
    cases = []
    for case in json.load(sys.stdin):
        for field in ("inputs", "outputs"):
            case[field] = [v["name"] for v in case["variant"][field]]
        case["args"] = [str(case["named_args"][n]) for n in case["inputs"]]
        cases.extend([case] if "route" in case else error_cases(case))
    sys.path.insert(0, str(ROOT / "python"))
    sys.path.insert(0, str(ROOT / "target/pyo3/site"))
    library = ROOT / "target/release/libricemath_psychro_capi.so"
    os.environ["RICEMATH_PSYCHRO_LIB"] = str(library)
    counts = {}

    def verify(label: str, case: dict, outputs: dict, error: tuple | None) -> None:
        """Check a numerical O/X value or an independently specified error."""
        if "error" in case:
            want = case["error"]
            assert error == (want["kind"], want["input"]), (label, case, error)
        else:
            assert error is None, (label, case, error)
            got = outputs[case["output"]]
            assert math.isfinite(got), (label, case, got)
            assert abs(got - case["want"]) <= case["bound"], (label, case, got)
        kind = "fresh_error" if "error" in case else case["route"]
        counter = counts.setdefault(label, {})
        counter[kind] = counter.get(kind, 0) + 1

    native_consumers(cases, verify)
    node = r"""import {readFileSync} from "node:fs";
import {load} from "./wasm/js/psychro.js";
const wasm = "target/wasm32-unknown-unknown/release/ricemath_psychro_wasm.wasm";
const psy = await load(readFileSync(wasm));

const cases = FRESH_CASES;
const results = cases.map(c => {
  const number = v => v === "inf" ? Infinity : v === "-inf" ? -Infinity : Number(v);
  const inputs = Object.fromEntries(c.inputs.map((n,i) => [n, number(c.args[i])]));
  try {return {outputs: psy[c.width === "f32" ? "call32" : "call"](c.name,c.unit,inputs)};}
  catch(e) {return {error:[e.kind,e.input]};}
});
process.stdout.write(JSON.stringify(results));
"""
    actuals = run_consumer(node.replace("FRESH_CASES", json.dumps(cases)))
    for case, actual in zip(cases, actuals, strict=True):
        verify(
            "JavaScript/wasm",
            case,
            actual.get("outputs", {}),
            tuple(actual["error"]) if "error" in actual else None,
        )

    destination = ROOT / "target/sverif-consumer/main.go"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(go_consumer(cases))
    results = run_consumer(json.dumps(cases), go=True)
    for case, actuals in zip(cases, results, strict=True):
        for label, actual in zip(("Go", "Go/cgo"), actuals, strict=True):
            verify(
                label,
                case,
                actual["outputs"],
                tuple(actual["error"]) if actual["error"] else None,
            )
    print(f"fresh binding comparisons: {counts}")


def go_consumer(cases: list) -> str:
    """Generate typed public Go calls using the spec metadata."""

    # Generate typed calls from spec-ordered cases instead of maintaining a second call table.
    def camel(name: str) -> str:
        return "".join(part[0].upper() + part[1:] for part in name.split("_"))

    dispatch = {}
    for case in cases:
        name, unit, width = (case[n] for n in ("name", "unit", "width"))
        symbol = "p." + (unit.upper() + ("32" if width == "f32" else "") + ".")
        if name.startswith(("t_kelvin_", "t_celsius_", "t_rankine_", "t_fahrenheit_")):
            symbol = "p."
        symbol += camel(name) + ("32" if symbol == "p." and width == "f32" else "")
        args = [f"a[{i}]" for i in range(len(case["inputs"]))]
        if width == "f32":
            args = [f"float32({v})" for v in args]
        values = [
            "v." + camel(n) if name.startswith("calc_") else "v"
            for n in case["outputs"]
        ]
        key = f"{unit}:{width}:{name}"
        dispatch[key] = (
            f'case "{key}": v,e := {symbol}({",".join(args)}); '
            f"return []float64{{{','.join('float64(' + v + ')' for v in values)}}},e"
        )
    return r"""package main
import (
    "encoding/json"
    p "ricemath.com/psychro"
    c "ricemath.com/psychro/cgo"
    "os"
    "strconv"
)
type Case struct { Name, Unit, Width string; Inputs, Outputs, Args []string }
func call(q Case, a []float64) ([]float64,error) {
    switch q.Unit+":"+q.Width+":"+q.Name { DISPATCH }
    panic("missing API cell")
}
func result(q Case, values []float64, err error) map[string]interface{} {
    outputs := map[string]float64{}
    var failure interface{}
    switch e := err.(type) {
    case *p.Error: failure = []string{e.Kind.String(),e.Input}
    case *c.CallError:
        name := ""
        if e.InputIndex >= 0 { name = q.Inputs[e.InputIndex] }
        failure = []string{e.Kind.String(),name}
    case nil:
        for i,n := range q.Outputs { outputs[n] = values[i] }
    default: panic(err)
    }
    return map[string]interface{}{"outputs":outputs,"error":failure}
}
func main() {
    var cases []Case
    if e := json.NewDecoder(os.Stdin).Decode(&cases); e != nil { panic(e) }
    results := []interface{}{}
    for _,q := range cases {
        a,a32 := []float64{},[]float32{}
        for _,x := range q.Args {
            v,e := strconv.ParseFloat(x,64)
            if e != nil { panic(e) }
            a,a32 = append(a,v),append(a32,float32(v))
        }
        v,e := call(q,a)
        native := result(q,v,e)
        if q.Width == "f32" {
            narrowed,err := c.Call32(q.Name,q.Unit,a32)
            v,e = nil,err
            for _,x := range narrowed { v = append(v,float64(x)) }
        } else { v,e = c.Call(q.Name,q.Unit,a) }
        results = append(results,[]interface{}{native,result(q,v,e)})
    }
    if e := json.NewEncoder(os.Stdout).Encode(results); e != nil { panic(e) }
}
""".replace("DISPATCH", "\n".join(dispatch.values()))


if __name__ == "__main__" and "--check-bindings" in sys.argv:
    check_bindings()
    raise SystemExit

sys.path.insert(0, str(ROOT / "tools/oracle"))
fx = importlib.import_module("functions")
gf = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")
pm = importlib.import_module("psychro_model")
rounded_domain = importlib.import_module("rounded_domain")


def key(args: dict, width: str) -> tuple:
    """Normalize a tuple to its caller precision, bitwise so that a negative zero is distinct."""
    sg = importlib.import_module("specgen")
    return tuple(
        (n, struct.pack("<d", sg.to_f32(float(v)) if width == "f32" else float(v)))
        for n, v in sorted(args.items())
    )


def fixture_inputs() -> set:
    """Read fixture tuples without invoking the library."""
    seen = set()
    for path in sorted((ROOT / "tests/fixtures").glob("*/*.jsonl")):
        if path.stem not in {f["name"] for f in fx.FUNCTIONS}:
            continue
        for line in path.read_text().splitlines()[1:]:
            row = json.loads(line)
            seen.update(
                (path.stem, row["variant"], width, key(row["inputs"], width))
                for width in ("f64", "f32")
            )
    return seen


def regime_candidates(f: dict, unit: str, base: dict) -> Iterator[tuple[str, dict]]:
    """Draw probes on both sides of the freezing and triple-point thresholds."""
    for threshold in ("t_freeze", "t_triple"):
        for sign in (-1, 1):
            for n, _ in f["inputs"]:
                if n in ("t_dry_bulb", "t_wet_bulb", "t_dew_point"):
                    value = float(pm.CONSTANTS[unit][threshold]) + sign * 0.000031
                    yield f"{threshold}-{sign}", base | {n: value}
            # Fallback: all temperatures on one side, so ordering rules still hold.
            temps = [
                n
                for n, _ in f["inputs"]
                if n in ("t_dry_bulb", "t_wet_bulb", "t_dew_point")
            ]
            if len(temps) > 1:
                value = float(pm.CONSTANTS[unit][threshold]) + sign * 0.000031
                yield f"{threshold}-{sign}", base | dict.fromkeys(temps, value)


def candidates(f: dict, unit: str) -> Iterator[tuple[str, dict]]:
    """Draw near-boundary and interior candidates deterministically."""
    base = gf.nominal_dict(f, unit)
    # Perturb every nominal input so single-input calls are fresh too.
    shift = 0.001 + 0.000013 * fx.FUNCTIONS.index(f)
    base = {n: v * (1 + shift) + 0.000123 for n, v in base.items()}
    yield "interior", base
    for side in (0, 1):
        for n, kind in f["inputs"]:
            bounds = gf.stated_range(f, n, kind, unit)
            if bounds is None:
                bounds = (*gf.tested_range(n, unit), False)
            edge = bounds[side]
            if edge is not None:
                # Near, but distinct from, the endpoint at either caller width.
                direction = 1 if side == 0 else -1
                value = edge + direction * max(abs(edge), 1) * 0.0000031
                yield f"edge-{n}-{side}", base | {n: value}
    yield from regime_candidates(f, unit, base)
    for i in range(100):
        yield f"interior-{i}", {n: v * (0.91 + i * 0.0017) for n, v in base.items()}


def upstream_value(upstream: object, other: dict | None, output: str) -> str:
    """Keep unavailable X references distinct from numerical comparisons."""
    if upstream is None:
        return "unavailable:no-upstream"
    if other is None:
        return "unavailable:upstream-rejected"
    value = other[output]
    return (
        format(value, ".17g")
        if math.isfinite(value)
        else "unavailable:upstream-nonfinite"
    )


def is_seen(seen: set, name: str, unit: str, args: dict) -> bool:
    """Check a candidate against fixtures at both caller widths."""
    return any((name, unit, w, key(args, w)) in seen for w in ("f64", "f32"))


def output_rows(
    prefix: list[str], result: tuple, upstream: object, other: dict | None
) -> list[str]:
    """Format one successful probe as table rows."""
    if prefix[3].startswith(CORE_PREFIXES) and len(result[1]) > 1:
        # One physical cell holds all bundle fields; the Rust reader expands every comparison.
        return [
            "\t".join(
                [
                    *prefix,
                    ",".join(result[1]),
                    ",".join(pm.fmt(v, 17) for v in result[1].values()),
                    "unavailable:no-upstream",
                ]
            )
        ]
    return [
        "\t".join(
            [
                *prefix,
                output,
                pm.fmt(value, 17),
                upstream_value(upstream, other, output),
            ]
        )
        for output, value in result[1].items()
    ]


def collect_one(
    f: dict, unit: str, width: str, seen: set, upstream: object
) -> list[str]:
    """Collect probes for one function, unit and width."""
    sg = importlib.import_module("specgen")
    rows, count, done = [], 0, set()
    for label, candidate in candidates(f, unit):
        if label in done:
            continue
        args = {n: sg.to_f32(v) if width == "f32" else v for n, v in candidate.items()}
        if is_seen(seen, f["name"], unit, args):
            continue
        result = rounded_domain.evaluate(unit, f["name"], args, width)
        if result[0] != "ok":
            continue
        seen.add((f["name"], unit, width, key(args, width)))
        if label.startswith("t_"):
            done.add(label)
        other = gf.psy_call(upstream, unit, f, args) if upstream else None
        inputs = [f"{n}={v!r}" for n, v in args.items()]
        prefix = [f["name"], unit, width, label, *inputs, *(["-"] * (3 - len(inputs)))]
        rows += output_rows(prefix, result, upstream, other)
        # Interior draws stop at six; edge and regime probes are all kept.
        count += label.startswith("interior")
        if count == 6 and label.startswith("interior-"):
            break
    if count < 6:
        raise RuntimeError(f["name"])
    return rows


ALT = "-inward"


def next_in(x: float, width: str, direction: float) -> float:
    """Return the adjacent representable value of the caller width."""
    if width == "f64":
        return math.nextafter(x, direction)
    bits = struct.unpack("<I", struct.pack("<f", x))[0]
    if x == 0:
        bits = 1 if direction > 0 else 0x80000001
    elif (x > 0) == (direction > 0):
        bits += 1
    else:
        bits -= 1
    return struct.unpack("<f", struct.pack("<I", bits))[0]


def neighbors(label: str, edge: float, width: str) -> Iterator[tuple[str, float]]:
    """Yield an edge at the caller width with the value below and above it."""
    sg = importlib.import_module("specgen")
    at = sg.to_f32(edge) if width == "f32" else edge
    yield f"{label}-below", next_in(at, width, -math.inf)
    yield f"{label}-at", at
    yield f"{label}-above", next_in(at, width, math.inf)


def cancellation_root(f: dict, unit: str) -> float | None:
    """Return the input of an affine one-input conversion where the output cancels to zero."""
    name = f["name"]
    if len(f["inputs"]) != 1 or not name.startswith("t_") or "_from_t_" not in name:
        return None
    n = f["inputs"][0][0]
    y0, y1 = (
        next(iter(pm.evaluate(unit, name, {n: x})[1].values())) for x in (0.0, 1.0)
    )
    return float(-y0 / (y1 - y0))


def generic_probes(
    f: dict,
    inp: tuple,
    unit: str,
    width: str,
    base: dict,
) -> Iterator[tuple[str, dict]]:
    """Yield the signed-zero, extreme and stated-edge cells of one input."""
    n, kind = inp
    big, tiny = (1e300, 1e-300) if width == "f64" else (1e30, 1e-30)
    for value, tag in ((0.0, "zero+"), (-0.0, "zero-")):
        yield f"m-{tag}-{n}", base | {n: value}
    for value in (big, -big, tiny, -tiny):
        yield f"m-extreme-{n}-{value:g}", base | {n: value}
        # A fixture can hold the extreme itself; one decade inward is the fallback cell.
        inward = value / 10 if abs(value) > 1 else value * 10
        yield f"m-extreme-{n}-{value:g}{ALT}", base | {n: inward}
    bounds = gf.stated_range(f, n, kind, unit)
    for side in (0, 1):
        if bounds is not None and bounds[side] is not None:
            for label, value in neighbors(f"m-edge-{n}-{side}", bounds[side], width):
                yield label, base | {n: value}


def threshold_probes(
    f: dict,
    n: str,
    unit: str,
    width: str,
    base: dict,
) -> Iterator[tuple[str, dict]]:
    """Yield the freezing, triple-point, saturation, floor and unity neighbors of one input."""
    k = pm.CONSTANTS[unit]
    temp_names = ("t_dry_bulb", "t_wet_bulb", "t_dew_point")
    if n in temp_names:
        temps = [m for m, _ in f["inputs"] if m in temp_names]
        for threshold in ("t_freeze", "t_triple"):
            for label, value in neighbors(f"m-{threshold}-{n}", float(k[threshold]), width):
                yield label, base | {n: value}
                yield label + "-chain", base | dict.fromkeys(temps, value)
    edges = {"hum_ratio": ("m-floor", float(pm.MIN_HUM_RATIO)), "rel_hum": ("m-one", 1.0)}
    if n == "vap_pres" and "pressure" in base:
        edges[n] = ("m-saturation", base["pressure"])
    if n in edges:
        for label, value in neighbors(*edges[n], width):
            yield label, base | {n: value}


def matrix_probes(
    f: dict, unit: str, width: str, base: dict
) -> Iterator[tuple[str, dict]]:
    """Signed-zero, extreme, adjacent-neighbor, threshold, cancellation and projection cells."""
    for n, kind in f["inputs"]:
        yield from generic_probes(f, (n, kind), unit, width, base)
        yield from threshold_probes(f, n, unit, width, base)
    yield from core_boundary_probes(f, unit, width, base)
    root = cancellation_root(f, unit)
    if root is not None:
        for label, value in neighbors("m-cancel", root, width):
            yield label, {f["inputs"][0][0]: value}


def format_limit_probes(f: dict, _unit: str, width: str, base: dict) -> Iterator[tuple[str, dict]]:
    """Derive D3.3/11/14/20/21 cells from format limits and the cited oracle formulas."""
    smallest, normal, largest = (
        (math.ulp(0.0), sys.float_info.min, sys.float_info.max)
        if width == "f64"
        else (2.0**-149, 2.0**-126, float.fromhex("0x1.fffffep+127"))
    )
    for n, _ in f["inputs"]:
        for tag, value in (("subnormal", smallest), ("normal", normal), ("finite", largest)):
            for sign in (-1, 1):
                yield f"m-format-{n}-{tag}-{sign}", base | {n: sign * value}


def saturation_probes(f: dict, unit: str, width: str, base: dict) -> Iterator[tuple[str, dict]]:
    """Bracket total pressure independently at saturation."""
    name, model = f["name"], pm.Model(unit)
    # Each saturation-dependent pressure conflict, including the RH-zero path.
    temperature = next((n for n in ("t_wet_bulb", "t_dew_point", "t_dry_bulb") if n in base), None)
    if (
        "pressure" in base
        and temperature is not None
        and name
        not in (
            "dry_air_density",
            "dry_air_volume",
            "moist_air_density",
            "moist_air_volume",
            "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
        )
    ):
        for rh in (0.0, 1.0) if "rel_hum" in base else (None,):
            args = base if rh is None else base | {"rel_hum": rh}
            edge = model.pws(args[temperature])
            if rh is not None and name == "hum_ratio_from_rel_hum":
                edge *= rh
            for label, value in neighbors(f"m-pressure-saturation-rh{rh}", float(edge), width):
                yield label, args | {"pressure": value}


def inverse_gap_probes(f: dict, unit: str, width: str, base: dict) -> Iterator[tuple[str, dict]]:
    """Bracket both gap boundaries and an interior pressure for inverse callers."""
    k, mp = pm.CONSTANTS[unit], mpmath.mp
    name, model = f["name"], pm.Model(unit)
    if name in (
        "t_dew_point_from_vap_pres",
        "t_dew_point_from_rel_hum",
        "t_dew_point_from_hum_ratio",
    ):
        ice = model.pws_branch(k["t_triple"], "ice")
        water = model.pws_branch(k["t_triple"], "water")
        for tag, pressure in (("ice", ice), ("middle", (ice + water) / 2), ("water", water)):
            for label, value in neighbors(f"m-gap-{tag}", float(pressure), width):
                args = base | {"t_dry_bulb": float(k["t_triple"] + 5)}
                if name.endswith("vap_pres"):
                    args["vap_pres"] = value
                elif name.endswith("rel_hum"):
                    args["rel_hum"] = float(mp.mpf(value) / model.pws(args["t_dry_bulb"]))
                else:
                    args["hum_ratio"] = float(
                        pm.EPS_RATIO * value / (mp.mpf(args["pressure"]) - value)
                    )
                yield label, args
                yield label + "-cap", args | {"t_dry_bulb": float(k["t_triple"] - 5)}


def denominator_probes(f: dict, unit: str, width: str, base: dict) -> Iterator[tuple[str, dict]]:
    """Bracket absolute, enthalpy and mean-column denominator roots."""
    k, mp = pm.CONSTANTS[unit], mpmath.mp
    name = f["name"]
    if name in ("dry_air_density", "dry_air_volume", "moist_air_density", "moist_air_volume"):
        for label, value in neighbors("m-guard-absolute", float(-k["zero_offset"]), width):
            yield label, base | {"t_dry_bulb": value}
    if name == "hum_ratio_from_enthalpy_and_t_dry_bulb":
        a, b = ("2501", "1.86") if unit == "si" else ("1061", "0.444")
        for label, value in neighbors("m-guard-enthalpy", float(-mp.mpf(a) / mp.mpf(b)), width):
            yield label, base | {"t_dry_bulb": value}
    if name in ("sea_level_pressure", "station_pressure"):
        # Both the dry-bulb guard and the mean-column guard have independent cells.
        for label, value in neighbors("m-guard-absolute", float(-k["zero_offset"]), width):
            yield label, base | {"t_dry_bulb": value}
        root = -2 * (mp.mpf(base["t_dry_bulb"]) + k["zero_offset"]) / mp.mpf(k["lapse_half"])
        for label, value in neighbors("m-guard-column", float(root), width):
            yield label, base | {"altitude": value}


def power_projection_probes(
    f: dict, unit: str, width: str, _base: dict
) -> Iterator[tuple[str, dict]]:
    """Derive the atmosphere power root and lossy round-trip projections."""
    k, mp = pm.CONSTANTS[unit], mpmath.mp
    name, model = f["name"], pm.Model(unit)
    if name == "standard_atm_pressure":
        root = 1 / mp.mpf(k["std_p_k"])
        for label, value in neighbors("m-power-zero", float(root), width):
            yield label, {"altitude": value}
    if name == "hum_ratio_from_specific_hum":
        # W -> q -> W' projects W below the floor onto the floor, at either width.
        for i, w in enumerate((0.0, float(pm.MIN_HUM_RATIO / 2), float(pm.MIN_HUM_RATIO * 2))):
            q = model.specific_hum_from_hum_ratio(w)["specific_hum"]
            yield f"m-project-floor-{i}", {"specific_hum": float(q)}
    if name == "vap_pres_from_t_dew_point":
        # Supersaturated vapour pressure -> capped dew point -> saturation pressure.
        db = float(k["t_triple"] + 7)
        pw = model.pws(db) * mp.mpf("1.25")
        td = model.t_dew_point_from_vap_pres(db, pw)["t_dew_point"]
        yield "m-project-cap", {"t_dew_point": float(td)}


def core_boundary_probes(f: dict, unit: str, width: str, base: dict) -> Iterator[tuple[str, dict]]:
    """Combine the six independently derived boundary families."""
    sg = importlib.import_module("specgen")
    base = {n: sg.to_f32(v) if width == "f32" else v for n, v in base.items()}
    for generator in (
        format_limit_probes,
        saturation_probes,
        inverse_gap_probes,
        denominator_probes,
        power_projection_probes,
    ):
        yield from generator(f, unit, width, base)


CORE_PREFIXES = ("m-format-", "m-pressure-", "m-gap-", "m-guard-", "m-power-", "m-project-")


def core_evaluate(unit: str, name: str, args: dict) -> tuple:
    """Apply the specs' additional guards absent from the historical formula oracle."""
    mp, k = mpmath.mp, pm.CONSTANTS[unit]
    guarded = (
        "dry_air_density",
        "dry_air_volume",
        "moist_air_density",
        "moist_air_volume",
        "sea_level_pressure",
        "station_pressure",
    )
    t = mp.mpf(args.get("t_dry_bulb", 0))
    if name in guarded:
        absolute = t + k["zero_offset"]
        column = absolute + mp.mpf(k["lapse_half"]) * args.get("altitude", 0) / 2
        invalid = (
            column <= 0 if name in ("sea_level_pressure", "station_pressure") else absolute <= 0
        )
        if invalid:
            return "error", "out_of_range", "t_dry_bulb"
    if name == "hum_ratio_from_enthalpy_and_t_dry_bulb":
        a, b = ("2501", "1.86") if unit == "si" else ("1061", "0.444")
        if mp.mpf(a) + mp.mpf(b) * t <= 0:
            return "error", "out_of_range", "t_dry_bulb"
    return pm.evaluate(unit, name, args)


def collect_matrix(f: dict, unit: str, width: str, fixtures: set) -> list[str]:
    """Record the oracle result or the oracle error of every matrix cell."""
    sg = importlib.import_module("specgen")
    base = gf.nominal_dict(f, unit)
    shift = 0.002 + 0.000017 * fx.FUNCTIONS.index(f)
    base = {n: v * (1 + shift) + 0.000231 for n, v in base.items()}
    rows, done = [], set()
    for label, candidate in matrix_probes(f, unit, width, base):
        args = {n: sg.to_f32(v) if width == "f32" else v for n, v in candidate.items()}
        # The key is bitwise: a negative zero is a different input from a positive zero.
        if label.endswith(ALT) and label.removesuffix(ALT) in done:
            continue
        # Only the cell's own width can overlap a fixture (tests/sverif.rs reject_fixture_overlap):
        # an f64 extreme that overflows to infinity at f32 is not a fixture's infinite input.
        if label in done or (f["name"], unit, width, key(args, width)) in fixtures:
            continue
        done.add(label)
        if not all(math.isfinite(v) for v in args.values()):
            continue
        if label.startswith(CORE_PREFIXES):
            result = core_evaluate(unit, f["name"], args)
        else:
            result = rounded_domain.evaluate(unit, f["name"], args, width)
        inputs = [f"{n}={v!r}" for n, v in args.items()]
        prefix = [f["name"], unit, width, label, *inputs, *(["-"] * (3 - len(inputs)))]
        if result[0] == "ok":
            rows += output_rows(prefix, result, None, None)
        else:
            rows.append("\t".join([*prefix, "!error", f"{result[1]}:{result[2]}", "-"]))
    return rows


def pack_format_rows(rows: list[str]) -> list[str]:
    """Store opposite signs in aligned TSV vectors; identical fields are broadcast."""
    packed, pending = [], {}
    for row in rows:
        cells = row.split("\t")
        if not cells[3].startswith("m-format-"):
            packed.append(row)
            continue
        key = (*cells[:3], cells[3].removesuffix("-1").removesuffix("-"))
        if key not in pending:
            pending[key] = len(packed)
            packed.append(row)
        else:
            index = pending.pop(key)
            previous = packed[index].split("\t")
            packed[index] = "\t".join(
                a if a == b else f"{a}|{b}" for a, b in zip(previous, cells, strict=True)
            )
    return packed


def unpack_rows(rows: list[str]) -> Iterator[list[str]]:
    """Expand aligned signed-input vectors without dropping any oracle comparison."""
    for row in rows:
        vectors = [field.split("|") for field in row.split("\t")]
        count = max(map(len, vectors))
        if any(len(v) not in (1, count) for v in vectors):
            message = f"unaligned oracle vector: {row}"
            raise ValueError(message)
        for index in range(count):
            yield [v[0] if len(v) == 1 else v[index] for v in vectors]


def collect(upstream: object) -> list[str]:
    """Collect six successful probes per function, units and width."""
    seen, rows = fixture_inputs(), []
    fixtures = seen.copy()
    for f in fx.FUNCTIONS:
        for unit in gf.variants_of(f):
            for width in ("f64", "f32"):
                rows += collect_one(f, unit, width, seen, upstream)
                rows += collect_matrix(f, unit, width, fixtures)
    return pack_format_rows(rows)


def check_existing() -> None:
    """Reevaluate recorded O digits without writing the generated table."""
<<<<<<< HEAD
    rows = (
        (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()[1:]
    )
    for row in rows:
        cells = row.split("\t")
        args = dict(item.split("=", 1) for item in cells[4:7] if item != "-")
        args = {name: float(value) for name, value in args.items()}
        result = rounded_domain.evaluate(cells[1], cells[0], args, cells[2])
=======
    rows = (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()[1:]
    for cells in unpack_rows(rows):
        row = "\t".join(cells)
        args = dict(item.split("=", 1) for item in cells[4:7] if item != "-")
        args = {name: float(value) for name, value in args.items()}
        evaluate = core_evaluate if cells[3].startswith(CORE_PREFIXES) else pm.evaluate
        result = evaluate(cells[1], cells[0], args)
>>>>>>> 6e03d76d3008ab8101304ec031ec5b4221a488f5
        if cells[7] == "!error":
            if result[0] != "error" or f"{result[1]}:{result[2]}" != cells[8]:
                message = f"oracle error changed: {row}; reevaluated {result!r}"
                raise ValueError(message)
            continue
        if result[0] != "ok":
            message = f"oracle rejected recorded input: {row}"
            raise ValueError(message)
        for output, text in zip(cells[7].split(","), cells[8].split(","), strict=True):
            expected = float(pm.fmt(result[1][output], 17))
            if expected != float(text):
                message = f"oracle digits changed: {row}; reevaluated {expected!r}"
                raise ValueError(message)
    print(f"{len(rows)} recorded O outputs reproduced; mpmath {mpmath.__version__}")


def refresh_rounded_domain() -> None:
    """Regenerate recorded evidence under the owner-approved typed domain policy."""
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    header, *rows = path.read_text().splitlines()
    updated = []
    for row in rows:
        cells = row.split("\t")
        args = dict(item.split("=", 1) for item in cells[4:7] if item != "-")
        result = rounded_domain.evaluate(
            cells[1], cells[0], {n: float(v) for n, v in args.items()}, cells[2]
        )
        if result[0] == "ok":
            if cells[7] == "!error":
                cells[7] = next(iter(result[1]))
            cells[8] = pm.fmt(result[1][cells[7]], 17)
        else:
            cells[7:10] = ["!error", f"{result[1]}:{result[2]}", "-"]
        updated.append("\t".join(cells))
    header = header.replace("fresh_points.py v3", "fresh_points.py v4")
    path.write_text(header + "\n" + "\n".join(updated) + "\n")
    print(f"{len(updated)} recorded outputs regenerated with rounded inverse domains")


def main() -> None:
    """Write the fresh oracle output table."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    parser.add_argument("--check-existing", action="store_true")
    parser.add_argument("--refresh-rounded-domain", action="store_true")
    options = parser.parse_args()
    if options.refresh_rounded_domain:
        refresh_rounded_domain()
        return
    if options.check_existing:
        check_existing()
        return
    upstream = None
    if options.upstream_src:
        head = subprocess.check_output(
            ["/usr/bin/git", "rev-parse", "HEAD"],
            cwd=options.upstream_src,
            text=True,
        ).strip()
        if head != fx.UPSTREAM_COMMIT:
            parser.error("upstream commit differs from PROVENANCE.md")
        # A correct HEAD alone does not pin an edited working-tree module.
        source = "src/python/psychrolib/__init__.py"
        committed = subprocess.check_output(
            ["/usr/bin/git", "show", "HEAD:src/python/psychrolib/__init__.py"],
            cwd=options.upstream_src,
        )
        if (options.upstream_src / source).read_bytes() != committed:
            parser.error("upstream Python source differs from the pinned commit")
        upstream = gf.load_psychrolib(options.upstream_src)
    rows = collect(upstream)
    destination = ROOT / "tests/sverif/generated/fresh_points.tsv"
    version = fx.UPSTREAM_COMMIT if upstream else "none"
    header = (
        f"# generator: tools/sverif/fresh_points.py v4 {dt.datetime.now(dt.UTC).date()} "
<<<<<<< HEAD
        f"mpmath {mpmath.__version__} upstream {version}; precision {pm.WORKING_DIGITS}\n"
=======
        f"mpmath {mpmath.__version__} upstream {version}; precision {pm.WORKING_DIGITS}; "
        "aligned | vectors, comma-separated bundle outputs\n"
>>>>>>> 6e03d76d3008ab8101304ec031ec5b4221a488f5
    )
    destination.write_text(header + "\n".join(rows) + "\n")
    print(f"{len(rows)} outputs")


if __name__ == "__main__":
    main()
