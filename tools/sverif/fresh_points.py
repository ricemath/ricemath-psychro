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
import subprocess
import sys
from collections.abc import Callable, Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def native_consumers(cases: list, verify: Callable) -> None:
    """Call the public C ABI and Python consumers on independently specified cases."""
    library = ROOT / "target/release/libricemath_psychro_capi.so"
    native = ctypes.CDLL(str(library))
    modules = [importlib.import_module(n) for n in ("ricemath_psychro", "ricemath_psychro_pyo3")]
    for case in cases:
        args = [float(x) for x in case["args"]]
        inputs = dict(zip(case["inputs"], args, strict=True))
        scalar = ctypes.c_float if case["width"] == "f32" else ctypes.c_double
        suffix = "_f32" if case["width"] == "f32" else ""
        fn = getattr(native, f"rm_psychro_{case['name']}_{case['unit']}{suffix}")
        fn.argtypes = [scalar] * len(args) + [ctypes.POINTER(scalar)] * len(case["outputs"])
        fn.restype = ctypes.c_int32
        values = [scalar() for _ in case["outputs"]]
        status = fn(*args, *(ctypes.byref(v) for v in values))
        error = None
        if status:
            kinds = {
                1: "out_of_range",
                2: "inconsistent_inputs",
                3: "no_convergence",
                4: "non_finite",
            }
            index = (status >> 8) - 1
            error = (kinds[status & 255], case["inputs"][index] if index >= 0 else "")
        verify(
            "C ABI", case, dict(zip(case["outputs"], (v.value for v in values), strict=True)), error
        )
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
    for definition in base["definitions"]:
        name = definition["name"]
        probes = [(v, "non_finite") for v in (math.nan, math.inf, -math.inf)]
        for side, direction in (("min", -1), ("max", 1)):
            edge = definition.get("range", {}).get(side)
            if edge is not None:
                probes.append((edge + direction * max(abs(edge), 1) * 0.125, "out_of_range"))
        if name == "pressure":
            probes.extend(((0, "out_of_range"), (-1.25, "out_of_range")))
        if name in ("t_wet_bulb", "t_dew_point") and "t_dry_bulb" in args:
            probes.append((args["t_dry_bulb"] + 3.125, "inconsistent_inputs"))
        if name == "vap_pres" and "pressure" in args:
            probes.append((args["pressure"] + 0.125, "inconsistent_inputs"))
        for value, kind in probes:
            probe = {**args, name: value}
            if kind == "out_of_range" and any(
                probe.get(n, -math.inf) > probe.get("t_dry_bulb", math.inf)
                for n in ("t_wet_bulb", "t_dew_point")
            ):
                continue
            error_input = (
                "pressure" if (kind, name) == ("inconsistent_inputs", "vap_pres") else name
            )
            yield {
                **base,
                "args": [str(probe[n]) for n in base["inputs"]],
                "error": {"kind": kind, "input": error_input},
            }


def check_bindings() -> None:
    """Run consumers on stdin cases with independent values and spec-derived bounds."""
    cases = [
        probe
        for case in json.load(sys.stdin)
        for probe in (error_cases(case) if "definitions" in case else [case])
    ]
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
    result = subprocess.run(
        ["/usr/bin/env", "node", "--input-type=module"],
        input=node.replace("FRESH_CASES", json.dumps(cases)),
        text=True,
        capture_output=True,
        check=True,
        cwd=ROOT,
        timeout=45,
    )
    for case, actual in zip(cases, json.loads(result.stdout), strict=True):
        verify(
            "JavaScript/wasm",
            case,
            actual.get("outputs", {}),
            tuple(actual["error"]) if "error" in actual else None,
        )
    # Go reflection calls the public methods; the input/output order is from the spec.
    go = r"""package main
import (
    "encoding/json"
    p "github.com/ricemath/ricemath-psychro-rust/go"
    c "github.com/ricemath/ricemath-psychro-rust/go/cgo"
    "os"
    "reflect"
    "strconv"
    "strings"
)
type Case struct {
    Name, Unit, Width string
    Inputs, Outputs []string
    Args []interface{}
}
func camel(s string) string {
    parts := strings.Split(s, "_")
    for i, v := range parts { parts[i] = strings.ToUpper(v[:1]) + v[1:] }
    return strings.Join(parts, "")
}
func main() {
    var cases []Case
    if e := json.NewDecoder(os.Stdin).Decode(&cases); e != nil { panic(e) }
    conversions := map[string][]interface{}{
        "t_kelvin_from_t_celsius": {p.TKelvinFromTCelsius, p.TKelvinFromTCelsius32},
        "t_celsius_from_t_kelvin": {p.TCelsiusFromTKelvin, p.TCelsiusFromTKelvin32},
        "t_rankine_from_t_fahrenheit": {p.TRankineFromTFahrenheit, p.TRankineFromTFahrenheit32},
        "t_fahrenheit_from_t_rankine": {p.TFahrenheitFromTRankine, p.TFahrenheitFromTRankine32},
    }
    results := []interface{}{}
    for _, q := range cases {
        a, a32 := []float64{}, []float32{}
        for _, x := range q.Args {
            v, e := strconv.ParseFloat(x.(string), 64)
            if e != nil { panic(e) }
            a, a32 = append(a, v), append(a32, float32(v))
        }
        systems := map[string][]interface{}{"si": {p.SI, p.SI32}, "ip": {p.IP, p.IP32}}
        width := 0
        if q.Width == "f32" { width = 1 }
        f := reflect.ValueOf(systems[q.Unit][width]).MethodByName(camel(q.Name))
        if !f.IsValid() { f = reflect.ValueOf(conversions[q.Name][width]) }
        in := []reflect.Value{}
        for i, v := range a { in = append(in, reflect.ValueOf(v).Convert(f.Type().In(i))) }
        out := f.Call(in)
        values := map[string]float64{}
        var err interface{}
        if !out[1].IsNil() {
            e := out[1].Interface().(*p.Error)
            err = []string{e.Kind.String(), e.Input}
        } else {
            for _, n := range q.Outputs {
                v := out[0]
                if v.Kind() == reflect.Struct { v = v.FieldByName(camel(n)) }
                values[n] = v.Float()
            }
        }
        var cv []float64
        var ce error
        if width == 1 {
            v, e := c.Call32(q.Name, q.Unit, a32)
            ce = e
            for _, x := range v { cv = append(cv, float64(x)) }
        } else { cv, ce = c.Call(q.Name, q.Unit, a) }
        cvalues := map[string]float64{}
        var cerr interface{}
        if ce != nil {
            e := ce.(*c.CallError)
            name := ""
            if e.InputIndex >= 0 { name = q.Inputs[e.InputIndex] }
            cerr = []string{e.Kind.String(), name}
        } else {
            for i, n := range q.Outputs { cvalues[n] = cv[i] }
        }
        results = append(results, []interface{}{
            map[string]interface{}{"outputs": values, "error": err},
            map[string]interface{}{"outputs": cvalues, "error": cerr},
        })
    }
    if e := json.NewEncoder(os.Stdout).Encode(results); e != nil { panic(e) }
}
"""
    destination = ROOT / "target/sverif-consumer/main.go"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(go)
    result = subprocess.run(
        ["/usr/bin/env", "go", "run", "../target/sverif-consumer/main.go"],
        input=json.dumps(cases),
        text=True,
        capture_output=True,
        cwd=ROOT / "go",
        timeout=45,
        check=True,
    )
    for case, actuals in zip(cases, json.loads(result.stdout), strict=True):
        for label, actual in zip(("Go", "Go/cgo"), actuals, strict=True):
            verify(
                label, case, actual["outputs"], tuple(actual["error"]) if actual["error"] else None
            )
    print(f"fresh binding comparisons: {counts}")


if __name__ == "__main__" and "--check-bindings" in sys.argv:
    check_bindings()
    raise SystemExit

sys.path.insert(0, str(ROOT / "tools/oracle"))
fx = importlib.import_module("functions")
gf = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")
page_text = importlib.import_module("page_text")
pm = importlib.import_module("psychro_model")
sg = importlib.import_module("specgen")


def key(args: dict, width: str) -> tuple:
    """Normalize a tuple to its caller precision."""
    return tuple(
        (n, sg.to_f32(float(v)) if width == "f32" else float(v)) for n, v in sorted(args.items())
    )


def fixture_inputs() -> set:
    """Read fixture tuples without invoking the library."""
    seen = set()
    for path in sorted((ROOT / "tests/fixtures").glob("*/*.jsonl")):
        for line in path.read_text().splitlines()[1:]:
            row = json.loads(line)
            seen.update(
                (path.stem, row["variant"], width, key(row["inputs"], width))
                for width in ("f64", "f32")
            )
    return seen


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
                yield f"edge-{n}-{side}", {**base, n: value}
    for threshold in ("t_freeze", "t_triple"):
        for sign in (-1, 1):
            for n, _ in f["inputs"]:
                if n in ("t_dry_bulb", "t_wet_bulb", "t_dew_point"):
                    value = float(pm.CONSTANTS[unit][threshold]) + sign * 0.000031
                    yield f"{threshold}-{sign}", {**base, n: value}
    for i in range(100):
        yield f"interior-{i}", {n: v * (0.91 + i * 0.0017) for n, v in base.items()}


def upstream_value(upstream: object, other: dict | None, output: str) -> str:
    """Keep unavailable X references distinct from numerical comparisons."""
    if upstream is None:
        return "unavailable:no-upstream"
    if other is None:
        return "unavailable:upstream-rejected"
    value = other[output]
    return format(value, ".17g") if math.isfinite(value) else "unavailable:upstream-nonfinite"


def collect_cell(f: dict, unit: str, width: str, upstream: object, seen: set) -> list[str]:
    """Collect six admissible, non-overlapping input tuples for one API cell."""
    rows, count = [], 0
    for label, candidate in candidates(f, unit):
        args = {n: sg.to_f32(v) if width == "f32" else v for n, v in candidate.items()}
        if any((f["name"], unit, w, key(args, w)) in seen for w in ("f64", "f32")):
            continue
        result = pm.evaluate(unit, f["name"], args)
        if result[0] != "ok":
            continue
        seen.add((f["name"], unit, width, key(args, width)))
        other = gf.psy_call(upstream, unit, f, args) if upstream else None
        inputs = [f"{n}={v!r}" for n, v in args.items()]
        for output, value in result[1].items():
            rows.append(
                "\t".join(
                    [
                        f["name"],
                        unit,
                        width,
                        label,
                        *inputs,
                        *(["-"] * (3 - len(inputs))),
                        output,
                        pm.fmt(value, 17),
                        upstream_value(upstream, other, output),
                    ]
                )
            )
        count += 1
        if count == 6:
            return rows
    raise RuntimeError(f["name"])


def collect(upstream: object) -> list[str]:
    """Collect six successful probes per function, units and width."""
    seen = fixture_inputs()
    return [
        row
        for f in fx.FUNCTIONS
        for unit in gf.variants_of(f)
        for width in ("f64", "f32")
        for row in collect_cell(f, unit, width, upstream, seen)
    ]


def main() -> None:
    """Write the fresh oracle output table."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    options = parser.parse_args()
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
        f"# generator: tools/sverif/fresh_points.py v2 {dt.datetime.now(dt.UTC).date()} "
        f"mpmath {mpmath.__version__} upstream {version}; precision {pm.WORKING_DIGITS}\n"
    )
    destination.write_text(header + "\n".join(rows) + "\n")
    # Importing the page module also checks the metadata dependency is available.
    print(f"{len(rows)} outputs; {page_text.tolerance_unit(fx.FUNCTIONS[0], 'O')}")


if __name__ == "__main__":
    main()
