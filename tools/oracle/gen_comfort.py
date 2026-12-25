"""Reference values for src/comfort.rs: heat index, wind chill, humidex.

Written from the equations of the task text only (NWS heat-index and wind-chill pages, the
Wikipedia articles "Heat index" and "Humidex"). Shares no code with the crate. The Fahrenheit
heat index and the wind-chill polynomial parts are evaluated in exact `fractions`, the rest in
mpmath at 50 digits. Output: tests/fixtures/comfort/comfort.tsv.

Line format after the header: function, then inputs, then the expected value, tab separated.
The relative humidity is a fraction. `_u` rows have: inputs..., standard deviations..., fit
uncertainty, expected standard deviation.

Run: python3 -I tools/oracle/gen_comfort.py \
    --out tests/fixtures/comfort/comfort.tsv --date YYYY-MM-DD
"""

import argparse
import json
import sys
from fractions import Fraction
from pathlib import Path
from typing import Any

import mpmath as mp

Val = Any  # an mpf, Fraction, float or str: mpmath has no type stubs

N = 200

HI_F = [
    (Fraction("-42.379"), 0, 0),
    (Fraction("2.04901523"), 1, 0),
    (Fraction("10.14333127"), 0, 1),
    (Fraction("-0.22475541"), 1, 1),
    (Fraction("-0.00683783"), 2, 0),
    (Fraction("-0.05481717"), 0, 2),
    (Fraction("0.00122874"), 2, 1),
    (Fraction("0.00085282"), 1, 2),
    (Fraction("-0.00000199"), 2, 2),
]
HI_C = [
    ("-8.78469475556", 0, 0),
    ("1.61139411", 1, 0),
    ("2.33854883889", 0, 1),
    ("-0.14611605", 1, 1),
    ("-0.012308094", 2, 0),
    ("-0.0164248277778", 0, 2),
    ("2.211732e-3", 2, 1),
    ("7.2546e-4", 1, 2),
    ("-3.582e-6", 2, 2),
]


def m(x: Val) -> Val:
    """Exact mpf of a Fraction, int, float or string."""
    if isinstance(x, Fraction):
        return mp.mpf(x.numerator) / x.denominator
    return mp.mpf(x)


def ex(x: Val) -> Fraction:
    """Return the Fraction of the binary64 number that the crate receives."""
    return Fraction(float(x))


def hi_f(t: Val, rh: Val) -> Val:
    """Heat index in F, rh as a fraction."""
    t, r = Fraction(t), Fraction(rh) * 100
    return mp.mpf(sum(c * t**i * r**j for c, i, j in HI_F).numerator) / mp.mpf(
        sum(c * t**i * r**j for c, i, j in HI_F).denominator
    )


def hi_c(t: Val, rh: Val) -> Val:
    """Heat index in C with the Celsius coefficients."""
    t, r = m(Fraction(t)), m(Fraction(rh)) * 100
    return sum(m(c) * t**i * r**j for c, i, j in HI_C)


def wc_f(t: Val, v: Val) -> Val:
    """Wind chill in F for mph."""
    t, v = m(t), m(v)
    p = v ** mp.mpf("0.16")
    return mp.mpf("35.74") + mp.mpf("0.6215") * t - mp.mpf("35.75") * p + mp.mpf("0.4275") * t * p


def wc_c(t: Val, v: Val) -> Val:
    """Wind chill in C for km/h."""
    t, v = m(t), m(v)
    return (wc_f(mp.mpf("1.8") * t + 32, v / mp.mpf("1.609344")) - 32) / mp.mpf("1.8")


def humidex(t: Val, d: Val) -> Val:
    """Humidex from air and dew point in C."""
    t, d = m(t), m(d)
    e = mp.mpf("6.11") * mp.exp(
        mp.mpf("5417.7530") * (1 / mp.mpf("273.16") - 1 / (d + mp.mpf("273.15")))
    )
    return t + mp.mpf("0.5555") * (e - 10)


def grid(lo: Val, hi: Val, n: Val) -> list[Fraction]:
    """Return n exact grid points."""
    return [ex(lo + (hi - lo) * Fraction(i, n - 1)) for i in range(n)]


def num(x: Val) -> str:
    """Format a value with 30 digits."""
    return str(mp.nstr(x, 30))


def std(fn: Val, args: Val, us: Val, fit: Val) -> Val:
    """Return the first-order standard deviation."""
    var = mp.mpf(fit) ** 2
    for k, u in enumerate(us):
        g = mp.diff(
            lambda x, k=k: fn(*[x if j == k else a for j, a in enumerate(args)]),
            args[k],
        )
        var += (g * mp.mpf(u)) ** 2
    return mp.sqrt(var)


def with_grid(first: Val, ta: Val, ra: Val) -> list[Val]:
    """Check points first, then a 14 x 15 grid, cut to N points."""
    return first + [(t, r) for t in grid(*ta) for r in grid(*ra)][: N - len(first)]


def point_sets() -> dict[str, list[Val]]:
    """Return the input points of each function."""
    f1 = Fraction(1)
    return {
        "hi_f": with_grid(
            [
                (Fraction(90), ex("0.85")),
                (Fraction(80), ex("0.4")),
                (Fraction(100), ex("0.5")),
                (Fraction(80), f1),
            ],
            (Fraction(80), Fraction(120), 14),
            (Fraction("0.4"), f1, 15),
        ),
        # exact edge 80 Fraction = 26.666... C is not a float, so the grid starts a little above it
        "hi_c": with_grid(
            [(Fraction(35), ex("0.6")), (Fraction(27), ex("0.4"))],
            (Fraction(27), Fraction(50), 14),
            (Fraction("0.4"), f1, 15),
        ),
        # wind chill edges: 50 Fraction, just above 3 mph
        "wc_f": with_grid(
            [
                (Fraction(0), Fraction(15)),
                (Fraction(30), Fraction(10)),
                (Fraction(-20), Fraction(30)),
                (Fraction(50), ex("3.0001")),
            ],
            (Fraction(-40), Fraction(50), 14),
            (Fraction("3.01"), Fraction(60), 15),
        ),
        "wc_c": with_grid(
            [
                (Fraction(-10), Fraction(30)),
                (Fraction(10), ex("4.83")),
                (Fraction(-30), Fraction(80)),
            ],
            (Fraction(-40), Fraction(10), 14),
            (Fraction(5), Fraction(100), 15),
        ),
        # humidex: dew point equal to air temperature is the edge
        "hx": [
            (t, min(d, t))
            for t, d in with_grid(
                [
                    (Fraction(30), Fraction(15)),
                    (Fraction(30), Fraction(25)),
                    (Fraction(25), Fraction(20)),
                    (Fraction(30), Fraction(30)),
                ],
                (Fraction(10), Fraction(45), 14),
                (Fraction(-10), Fraction(1), 15),
            )
        ],
    }


def poly_hi(x: Val, y: Val) -> Val:
    """Heat index polynomial on plain mpf numbers, for the derivatives."""
    return sum(m(c) * x**i * (y * 100) ** j for c, i, j in HI_F)


# name, point set, value function, value rows kind, u: (u1, u2, fit, function, sd list)
VALUE_ROWS = [
    ("heat_index_f", "hi_f", hi_f),
    ("heat_index_c", "hi_c", hi_c),
    ("wind_chill_f", "wc_f", wc_f),
    ("wind_chill_c", "wc_c", wc_c),
    ("humidex", "hx", humidex),
]
U_ROWS = [
    ("heat_index_f_u", "hi_f", poly_hi, ("0.5", "0.02"), "0.3"),
    ("wind_chill_f_u", "wc_f", wc_f, (1, 2), 0),
    ("wind_chill_c_u", "wc_c", wc_c, ("0.5", 3), "0.4"),
    ("humidex_u", "hx", humidex, ("0.5", 1), 0),
]


def row(name: Val, args: Val, val: Val) -> str:
    """Return one tab separated row."""
    return "\t".join([name] + [str(x) for x in args] + [num(val)])


def build_rows() -> list[str]:
    """Return every fixture row."""
    sets = point_sets()
    rows = [
        row(name, [float(a), float(b)], fn(a, b))
        for name, key, fn in VALUE_ROWS
        for a, b in sets[key]
    ]
    for name, key, fn, us, fit in U_ROWS:
        for a, b in sets[key][:50]:
            sd = std(fn, [m(a), m(b)], list(us), fit)
            rows.append(row(name, [float(a), float(b), *map(float, us), float(fit)], sd))
    return rows


def main() -> None:
    """Write the fixture file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--date", required=True)
    a = ap.parse_args()
    with mp.workdps(50):
        write(a.out, a.date)


def write(out: str, date: str) -> None:
    """Write the header and rows at 50 digits."""
    header = {
        "date": date,
        "generator": "tools/oracle/gen_comfort.py",
        "generator_version": (
            f"1.0; python {sys.version_info[0]}.{sys.version_info[1]}; mpmath {mp.__version__}"
        ),
        "precision": "50 digits, written with 30",
    }
    with Path(out).open("w", encoding="utf-8") as fh:
        fh.write("# " + json.dumps({"header": header}, sort_keys=True) + "\n")
        fh.write("\n".join(build_rows()) + "\n")


if __name__ == "__main__":
    main()
