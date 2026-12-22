"""Reference derivatives for the `_u` functions (validation route O, 50 digits).

For each function of the oracle model (tools/oracle/psychro_model.py, written from the cited
equations) and each nominal point, this script computes the partial derivative of each output with
respect to each input by a central difference at 50 working digits. The step is 1e-15 of the
input (at least 1e-15); the bisection of the dew point and the wet bulb ends at 1e-35, so the
error of a derivative is about 1e-20 in relative terms, far inside the tolerance of 1e-9 of the
replay test. It does not read or call the Rust derivatives.

Nominal points are far from every seam (the corner and jump rules are tested by Monte Carlo
runs in tests/uncertain_u.rs).

Usage: python3 -I tools/oracle/uncertain_reference.py  (writes tests/data/uncertain_reference.tsv)
"""

import inspect
import sys
from collections.abc import Callable
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import importlib

from mpmath import mp, mpf

_model = importlib.import_module("psychro_model")
Model, OracleError = _model.Model, _model.OracleError

POINTS = {
    "si": [
        {
            "t_dry_bulb": 25.0,
            "t_dew_point": 12.0,
            "t_wet_bulb": 18.0,
            "rel_hum": 0.5,
            "hum_ratio": 0.01,
            "pressure": 101325.0,
            "vap_pres": 1500.0,
            "enthalpy": 50000.0,
            "volume": 0.85,
            "altitude": 500.0,
            "station_pressure": 95000.0,
            "sea_level_pressure": 101325.0,
            "specific_hum": 0.01,
            "t_kelvin": 300.0,
            "t_celsius": 25.0,
        },
        {
            "t_dry_bulb": 35.0,
            "t_dew_point": 20.0,
            "t_wet_bulb": 25.0,
            "rel_hum": 0.3,
            "hum_ratio": 0.02,
            "pressure": 90000.0,
            "vap_pres": 3000.0,
            "enthalpy": 80000.0,
            "volume": 0.95,
            "altitude": 1500.0,
            "station_pressure": 85000.0,
            "sea_level_pressure": 100000.0,
            "specific_hum": 0.02,
            "t_kelvin": 280.0,
            "t_celsius": -5.0,
        },
        {
            "t_dry_bulb": -5.0,
            "t_dew_point": -10.0,
            "t_wet_bulb": -7.0,
            "rel_hum": 0.6,
            "hum_ratio": 0.002,
            "pressure": 101325.0,
            "vap_pres": 200.0,
            "enthalpy": 5000.0,
            "volume": 0.78,
            "altitude": 0.0,
            "station_pressure": 101325.0,
            "sea_level_pressure": 101325.0,
            "specific_hum": 0.002,
            "t_kelvin": 250.0,
            "t_celsius": 50.0,
        },
    ],
    "ip": [
        {
            "t_dry_bulb": 77.0,
            "t_dew_point": 54.0,
            "t_wet_bulb": 64.0,
            "rel_hum": 0.5,
            "hum_ratio": 0.01,
            "pressure": 14.696,
            "vap_pres": 0.3,
            "enthalpy": 30.0,
            "volume": 13.6,
            "altitude": 1500.0,
            "station_pressure": 14.0,
            "sea_level_pressure": 14.696,
            "specific_hum": 0.01,
            "t_rankine": 540.0,
            "t_fahrenheit": 77.0,
        },
        {
            "t_dry_bulb": 95.0,
            "t_dew_point": 68.0,
            "t_wet_bulb": 77.0,
            "rel_hum": 0.3,
            "hum_ratio": 0.02,
            "pressure": 13.0,
            "vap_pres": 0.5,
            "enthalpy": 40.0,
            "volume": 14.2,
            "altitude": 4000.0,
            "station_pressure": 12.5,
            "sea_level_pressure": 14.5,
            "specific_hum": 0.02,
            "t_rankine": 500.0,
            "t_fahrenheit": 20.0,
        },
        {
            "t_dry_bulb": 20.0,
            "t_dew_point": 10.0,
            "t_wet_bulb": 15.0,
            "rel_hum": 0.6,
            "hum_ratio": 0.002,
            "pressure": 14.696,
            "vap_pres": 0.03,
            "enthalpy": 5.0,
            "volume": 12.5,
            "altitude": 0.0,
            "station_pressure": 14.696,
            "sea_level_pressure": 14.696,
            "specific_hum": 0.002,
            "t_rankine": 470.0,
            "t_fahrenheit": 100.0,
        },
    ],
}


def outputs(result: object) -> dict:
    """Names and values of the outputs of one model call (a number or a dict)."""
    if isinstance(result, dict):
        return dict(result)
    return {"value": result}


def gradients(method: Callable[..., object], names: list, x: dict) -> dict | None:
    """Central differences at 50 digits of each output; None when the model refuses a point."""
    try:
        base = outputs(method(**x))
    except OracleError:
        return None
    grads = {k: [] for k in base}
    for n in names:
        h = max(abs(mpf(x[n])), mpf(1)) * mpf("1e-15")
        up = {**{k: mpf(v) for k, v in x.items()}, n: mpf(x[n]) + h}
        dn = {**{k: mpf(v) for k, v in x.items()}, n: mpf(x[n]) - h}
        try:
            fu, fd = outputs(method(**up)), outputs(method(**dn))
        except OracleError:
            return None
        for k in base:
            grads[k].append((fu[k] - fd[k]) / (2 * h))
    return grads


def main() -> None:
    """Write tests/data/uncertain_reference.tsv."""
    root = Path(__file__).resolve().parents[2]
    functions = sorted(p.stem for p in (root / "spec" / "psychro").glob("*.yaml"))
    lines = [
        (
            "# generator: tools/oracle/uncertain_reference.py; precision: 50 digits"
            " (central difference); columns: unit, function, output, inputs"
            " (shortest text of each float), gradient"
        )
    ]
    for unit, points in POINTS.items():
        model = Model(unit)
        for function in functions:
            method = getattr(model, function, None)
            if not callable(method):
                continue
            names = list(inspect.signature(method).parameters)
            for point in points if names else []:
                x = {n: point[n] for n in names if n in point}
                grads = gradients(method, names, x) if len(x) == len(names) else None
                for k, g in (grads or {}).items():
                    text = ",".join(repr(x[n]) for n in names)
                    gtext = ",".join(str(mp.nstr(v, 30, min_fixed=-8, max_fixed=15)) for v in g)
                    lines.append(f"{unit}\t{function}\t{k}\t{text}\t{gtext}")
    out = root / "tests" / "data" / "uncertain_reference.tsv"
    out.write_text("\n".join(lines) + "\n")
    print(f"wrote {len(lines) - 1} rows to {out}")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
