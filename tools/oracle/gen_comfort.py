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

mp.mp.dps = 50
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
MPH = F(1609344, 1000000)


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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--date", required=True)
    a = ap.parse_args()
    rows = []

    def add(name, args, val):
        rows.append("\t".join([name] + [str(x) for x in args] + [num(val)]))

    # heat index, Fahrenheit: edges (80 F, 40 %) first, then a grid, plus the task check points
    pts = [(F(90), ex("0.85")), (F(80), ex("0.4")), (F(100), ex("0.5")), (F(80), F(1))]
    pts += [(t, r) for t in grid(F(80), F(120), 14) for r in grid(F("0.4"), F(1), 15)][
        : N - len(pts)
    ]
    for t, r in pts:
        add("heat_index_f", [float(t), float(r)], hi_f(t, r))
    # Celsius: exact edge 80 F = 26.666... C is not a float, so the grid starts a little above it
    ptsc = [(F(35), ex("0.6")), (F(27), ex("0.4"))]
    ptsc += [(t, r) for t in grid(F(27), F(50), 14) for r in grid(F("0.4"), F(1), 15)][
        : N - len(ptsc)
    ]
    for t, r in ptsc:
        add("heat_index_c", [float(t), float(r)], hi_c(t, r))
    # wind chill: edges (50 F, just above 3 mph); check points
    wpts = [(F(0), F(15)), (F(30), F(10)), (F(-20), F(30)), (F(50), ex("3.0001"))]
    wpts += [
        (t, v) for t in grid(F(-40), F(50), 14) for v in grid(F("3.01"), F(60), 15)
    ][: N - len(wpts)]
    for t, v in wpts:
        add("wind_chill_f", [float(t), float(v)], wc_f(t, v))
    cpts = [(F(-10), F(30)), (F(10), ex("4.83")), (F(-30), F(80))]
    cpts += [(t, v) for t in grid(F(-40), F(10), 14) for v in grid(F(5), F(100), 15)][
        : N - len(cpts)
    ]
    for t, v in cpts:
        add("wind_chill_c", [float(t), float(v)], wc_c(t, v))
    # humidex: dew point equal to air temperature is the edge
    hpts = [(F(30), F(15)), (F(30), F(25)), (F(25), F(20)), (F(30), F(30))]
    hpts += [(t, d) for t in grid(F(10), F(45), 14) for d in grid(F(-10), F(1), 15)][
        : N - len(hpts)
    ]
    for t, d in hpts:
        d = min(d, t)
        add("humidex", [float(t), float(d)], humidex(t, d))
    # uncertainty rows: inputs, standard deviations, fit, expected standard deviation
    for t, r in pts[:50]:
        us = [mp.mpf("0.5"), mp.mpf("0.02")]
        mt, mr = m(t), m(r)

        # derivative of the exact-fraction form through mpmath on a plain polynomial
        def poly(x, y):
            y = y * 100
            return sum(m(c) * x**i * y**j for c, i, j in HI_F)

        add(
            "heat_index_f_u",
            [float(t), float(r), 0.5, 0.02, 0.3],
            std(poly, [mt, mr], us, "0.3"),
        )
    for t, v in wpts[:50]:
        add(
            "wind_chill_f_u",
            [float(t), float(v), 1.0, 2.0, 0.0],
            std(wc_f, [m(t), m(v)], [1, 2], 0),
        )
    for t, v in cpts[:50]:
        add(
            "wind_chill_c_u",
            [float(t), float(v), 0.5, 3.0, 0.4],
            std(wc_c, [m(t), m(v)], ["0.5", 3], "0.4"),
        )
    for t, d in hpts[:50]:
        d = min(d, t)
        add(
            "humidex_u",
            [float(t), float(d), 0.5, 1.0, 0.0],
            std(humidex, [m(t), m(d)], ["0.5", 1], 0),
        )
    header = {
        "date": a.date,
        "generator": "tools/oracle/gen_comfort.py",
        "generator_version": f"1.0; python {sys.version_info[0]}.{sys.version_info[1]}; mpmath {mp.__version__}",
        "precision": "50 digits, written with 30",
    }
    with open(a.out, "w", encoding="utf-8") as fh:
        fh.write("# " + json.dumps({"header": header}, sort_keys=True) + "\n")
        fh.write("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
