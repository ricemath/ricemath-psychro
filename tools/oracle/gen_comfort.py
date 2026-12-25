"""Reference values for src/comfort.rs: heat index, wind chill, humidex.

Written from the equations of the task text only (NWS heat-index and wind-chill pages, the
Wikipedia articles "Heat index" and "Humidex"). Shares no code with the crate. The Fahrenheit
heat index and the wind-chill polynomial parts are evaluated in exact `fractions`, the rest in
mpmath at 50 digits. Output: tests/fixtures/comfort/comfort.tsv.

Line format after the header: function, then inputs, then the expected value, tab separated.
The relative humidity is a fraction. `_u` rows have: inputs..., standard deviations..., fit
uncertainty, expected standard deviation.

Run: python3 -I tools/oracle/gen_comfort.py --out tests/fixtures/comfort/comfort.tsv --date YYYY-MM-DD
"""

import argparse
import json
import sys
from fractions import Fraction as F

import mpmath as mp

setattr(mp.mp, "dps", 50)  # noqa: B010
N = 200

HI_F = [
    (F("-42.379"), 0, 0),
    (F("2.04901523"), 1, 0),
    (F("10.14333127"), 0, 1),
    (F("-0.22475541"), 1, 1),
    (F("-0.00683783"), 2, 0),
    (F("-0.05481717"), 0, 2),
    (F("0.00122874"), 2, 1),
    (F("0.00085282"), 1, 2),
    (F("-0.00000199"), 2, 2),
]
HI_C = [
    (mp.mpf("-8.78469475556"), 0, 0),
    (mp.mpf("1.61139411"), 1, 0),
    (mp.mpf("2.33854883889"), 0, 1),
    (mp.mpf("-0.14611605"), 1, 1),
    (mp.mpf("-0.012308094"), 2, 0),
    (mp.mpf("-0.0164248277778"), 0, 2),
    (mp.mpf("2.211732e-3"), 2, 1),
    (mp.mpf("7.2546e-4"), 1, 2),
    (mp.mpf("-3.582e-6"), 2, 2),
]


def m(x):
    """Exact mpf of a Fraction, int, float or string."""
    if isinstance(x, F):
        return mp.mpf(x.numerator) / x.denominator
    return mp.mpf(x)


def ex(x):
    """The Fraction of the binary64 number that the crate receives."""
    return F(float(x))


def hi_f(t, rh):
    t, r = F(t), F(rh) * 100
    return mp.mpf(sum(c * t**i * r**j for c, i, j in HI_F).numerator) / mp.mpf(
        sum(c * t**i * r**j for c, i, j in HI_F).denominator
    )


def hi_c(t, rh):
    t, r = m(F(t)), m(F(rh)) * 100
    return sum(c * t**i * r**j for c, i, j in HI_C)


def wc_f(t, v):
    t, v = m(t), m(v)
    p = v ** mp.mpf("0.16")
    return (
        mp.mpf("35.74")
        + mp.mpf("0.6215") * t
        - mp.mpf("35.75") * p
        + mp.mpf("0.4275") * t * p
    )


def wc_c(t, v):
    t, v = m(t), m(v)
    return (wc_f(mp.mpf("1.8") * t + 32, v / mp.mpf("1.609344")) - 32) / mp.mpf("1.8")


def humidex(t, d):
    t, d = m(t), m(d)
    e = mp.mpf("6.11") * mp.exp(
        mp.mpf("5417.7530") * (1 / mp.mpf("273.16") - 1 / (d + mp.mpf("273.15")))
    )
    return t + mp.mpf("0.5555") * (e - 10)


def grid(lo, hi, n):
    return [ex(lo + (hi - lo) * F(i, n - 1)) for i in range(n)]


def num(x):
    return mp.nstr(x, 30)


def std(fn, args, us, fit):
    var = mp.mpf(fit) ** 2
    for k, u in enumerate(us):
        g = mp.diff(
            lambda x, k=k: fn(*[x if j == k else a for j, a in enumerate(args)]),
            args[k],
        )
        var += (g * mp.mpf(u)) ** 2
    return mp.sqrt(var)


def with_grid(first, ta, ra):
    """Check points first, then a 14 x 15 grid, cut to N points."""
    return first + [(t, r) for t in grid(*ta) for r in grid(*ra)][: N - len(first)]


def point_sets():
    """The input points of each function."""
    f1 = F(1)
    return {
        "hi_f": with_grid(
            [(F(90), ex("0.85")), (F(80), ex("0.4")), (F(100), ex("0.5")), (F(80), f1)],
            (F(80), F(120), 14),
            (F("0.4"), f1, 15),
        ),
        # exact edge 80 F = 26.666... C is not a float, so the grid starts a little above it
        "hi_c": with_grid(
            [(F(35), ex("0.6")), (F(27), ex("0.4"))],
            (F(27), F(50), 14),
            (F("0.4"), f1, 15),
        ),
        # wind chill edges: 50 F, just above 3 mph
        "wc_f": with_grid(
            [(F(0), F(15)), (F(30), F(10)), (F(-20), F(30)), (F(50), ex("3.0001"))],
            (F(-40), F(50), 14),
            (F("3.01"), F(60), 15),
        ),
        "wc_c": with_grid(
            [(F(-10), F(30)), (F(10), ex("4.83")), (F(-30), F(80))],
            (F(-40), F(10), 14),
            (F(5), F(100), 15),
        ),
        # humidex: dew point equal to air temperature is the edge
        "hx": [
            (t, min(d, t))
            for t, d in with_grid(
                [(F(30), F(15)), (F(30), F(25)), (F(25), F(20)), (F(30), F(30))],
                (F(10), F(45), 14),
                (F(-10), F(1), 15),
            )
        ],
    }


def poly_hi(x, y):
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


def row(name, args, val):
    return "\t".join([name] + [str(x) for x in args] + [num(val)])


def build_rows():
    sets = point_sets()
    rows = [
        row(name, [float(a), float(b)], fn(a, b))
        for name, key, fn in VALUE_ROWS
        for a, b in sets[key]
    ]
    for name, key, fn, us, fit in U_ROWS:
        for a, b in sets[key][:50]:
            sd = std(fn, [m(a), m(b)], list(us), fit)
            rows.append(
                row(name, [float(a), float(b), *map(float, us), float(fit)], sd)
            )
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--date", required=True)
    a = ap.parse_args()
    header = {
        "date": a.date,
        "generator": "tools/oracle/gen_comfort.py",
        "generator_version": f"1.0; python {sys.version_info[0]}.{sys.version_info[1]}; mpmath {mp.__version__}",
        "precision": "50 digits, written with 30",
    }
    with open(a.out, "w", encoding="utf-8") as fh:
        fh.write("# " + json.dumps({"header": header}, sort_keys=True) + "\n")
        fh.write("\n".join(build_rows()) + "\n")


if __name__ == "__main__":
    main()
