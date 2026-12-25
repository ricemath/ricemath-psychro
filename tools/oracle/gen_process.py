"""Write tests/fixtures/process/si_process.jsonl: reference values for src/process.rs.

The properties (enthalpy, saturation, wet bulb, volume, inverse t(h, w)) come from the oracle
model `psychro_model.py` (mpmath, 50 digits). The balances are written here with Python floats
in a different order from the crate: the totals first (m1 w1 + m2 w2), then the division. The
generator shares no code with the crate. The balances are derived for this task from the
conservation of dry air, water and energy; no handbook was read.

Run: python3 -I tools/oracle/gen_process.py --out tests/fixtures/process/si_process.jsonl --date YYYY-MM-DD
"""

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mpmath import mp
from psychro_model import Model

P = 101325.0
M = Model("si")
C_WATER = 4186.0  # the same round value as the crate (not from a read source)


def h(t, w):
    return float(M.moist_air_enthalpy(t, w)["moist_air_enthalpy"])


def t_of(hv, w):
    return float(M.t_dry_bulb_from_enthalpy_and_hum_ratio(hv, w)["t_dry_bulb"])


def ws(t, p=P):
    return float(M.sat_hum_ratio(t, p)["sat_hum_ratio"])


def rh(t, w, p=P):
    return float(M.rel_hum_from_hum_ratio(t, w, p)["rel_hum"])


def mix(m1, t1, w1, m2, t2, w2):
    tot_w = m1 * w1 + m2 * w2
    tot_h = m1 * h(t1, w1) + m2 * h(t2, w2)
    m3 = m1 + m2
    w3 = tot_w / m3
    h3 = tot_h / m3
    t3 = t_of(h3, w3)
    return {
        "dry_air_flow": m3,
        "t_dry_bulb": t3,
        "hum_ratio": w3,
        "enthalpy": h3,
        "rel_hum": rh(t3, w3),
        "fog": w3 > ws(t3),
    }


def state(t, w):
    return {"t_dry_bulb": t, "hum_ratio": w, "enthalpy": h(t, w), "rel_hum": rh(t, w)}


def solve_fraction(t1, w1, t2, w2, tt):
    """Bisection in binary64 for t(h3(f), w3(f)) = tt."""
    h1, h2 = h(t1, w1), h(t2, w2)

    def g(f):
        return t_of(f * h1 + (1 - f) * h2, f * w1 + (1 - f) * w2) - tt

    lo, hi = 0.0, 1.0
    s_lo = g(lo) > 0
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if (g(mid) > 0) == s_lo:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def rows():
    n = 0

    def row(fn, inputs, expected):
        nonlocal n
        n += 1
        return {
            "id": f"process/si/{fn}/{n:04d}",
            "function": fn,
            "inputs": inputs,
            "expected": expected,
        }

    # mixing: winter, summer, and a grid (fog cases appear when the cold stream is dry and cold)
    for m1, m2 in [(0.3, 1.0), (1.0, 1.0), (2.5, 1.0)]:
        for t1, w1 in [(-15.0, 0.0008), (5.0, 0.003)]:
            for t2, w2 in [(22.0, 0.009), (30.0, 0.0140)]:
                inp = {
                    "m1": m1,
                    "t1": t1,
                    "w1": w1,
                    "m2": m2,
                    "t2": t2,
                    "w2": w2,
                    "pressure": P,
                }
                yield row("mix_streams", inp, mix(m1, t1, w1, m2, t2, w2))
    # fog cases: cold air with a warm saturated stream
    for t1, t2 in [(-10.0, 30.0), (0.0, 35.0), (5.0, 40.0)]:
        inp = {
            "m1": 1.0,
            "t1": t1,
            "w1": ws(t1),
            "m2": 1.0,
            "t2": t2,
            "w2": ws(t2),
            "pressure": P,
        }
        yield row("mix_streams", inp, mix(1.0, t1, ws(t1), 1.0, t2, ws(t2)))
    # fractions
    for w1, w2, wt in [
        (0.010, 0.004, 0.008),
        (0.012, 0.002, 0.005),
        (0.003, 0.015, 0.009),
    ]:
        yield row(
            "mix_fraction_for_humidity",
            {"w1": w1, "w2": w2, "w_target": wt},
            {"fraction": (wt - w2) / (w1 - w2)},
        )
    for t1, w1, t2, w2, tt in [
        (30.0, 0.012, 10.0, 0.004, 20.0),
        (35.0, 0.0140, 0.0, 0.002, 12.0),
        (5.0, 0.003, 26.0, 0.010, 18.0),
        (28.0, 0.011, 15.0, 0.008, 27.0),
    ]:
        f = solve_fraction(t1, w1, t2, w2, tt)
        yield row(
            "mix_fraction_for_temperature",
            {"t1": t1, "w1": w1, "t2": t2, "w2": w2, "t_target": tt, "pressure": P},
            {"fraction": f},
        )
    # sensible heat
    for m, ti, to, w in [
        (1.0, 5.0, 25.0, 0.004),
        (2.0, 30.0, 18.0, 0.010),
        (0.5, -10.0, 15.0, 0.001),
    ]:
        yield row(
            "sensible_heat",
            {"m": m, "t_in": ti, "t_out": to, "w": w, "pressure": P},
            {"q": m * (h(to, w) - h(ti, w))},
        )
    # coil loads
    for m, ti, wi, to, wo, tc in [
        (1.0, 30.0, 0.0140, 12.0, 0.0085, 12.0),
        (2.0, 35.0, 0.0200, 10.0, 0.0076, 10.0),
        (0.7, 26.0, 0.0105, 14.0, 0.0099, 14.0),
        (1.5, 28.0, 0.0120, 8.0, 0.0065, 9.0),
        (1.0, 24.0, 0.0090, 14.0, 0.0090, 14.0),
    ]:
        mc = m * (wi - wo)
        q = m * (h(ti, wi) - h(to, wo)) - mc * C_WATER * tc
        qs = m * (h(ti, wo) - h(to, wo))
        yield row(
            "coil_loads",
            {
                "m": m,
                "t_in": ti,
                "w_in": wi,
                "t_out": to,
                "w_out": wo,
                "t_condensate": tc,
            },
            {
                "condensate_flow": mc,
                "total": q,
                "sensible": qs,
                "latent": q - qs,
                "sensible_heat_ratio": qs / q,
            },
        )
    # steam: enthalpy of the vapour in the reference state of the crate (derived from the model)
    for t_steam in (100.0, 150.0):
        hs = h(t_steam, 1.0) - h(t_steam, 0.0)
        for m, ti, wi, sf in [
            (1.0, 20.0, 0.004, 0.002),
            (2.0, 15.0, 0.006, 0.005),
            (0.5, 25.0, 0.0080, 0.001),
        ]:
            w2 = wi + sf / m
            h2 = h(ti, wi) + (sf / m) * hs
            t2 = t_of(h2, w2)
            e = state(t2, w2)
            yield row(
                "humidify_steam",
                {
                    "m": m,
                    "t_in": ti,
                    "w_in": wi,
                    "steam_flow": sf,
                    "steam_enthalpy": hs,
                    "pressure": P,
                },
                e,
            )
    # adiabatic humidifier
    for ti, wi in [(35.0, 0.010), (28.0, 0.006), (40.0, 0.008), (22.0, 0.005)]:
        twb = float(M.t_wet_bulb_from_hum_ratio(ti, wi, P)["t_wet_bulb"])
        for eff in (0.0, 0.5, 1.0):
            to = ti - eff * (ti - twb)
            wo = float(M.hum_ratio_from_t_wet_bulb(to, twb, P)["hum_ratio"])
            yield row(
                "humidify_adiabatic",
                {"t_in": ti, "w_in": wi, "effectiveness": eff, "pressure": P},
                state(to, wo),
            )
    # bypass
    for ti, wi, ta in [(28.0, 0.012, 8.0), (35.0, 0.0180, 12.0), (24.0, 0.009, 10.0)]:
        wa = ws(ta)
        for bf in (0.0, 0.1, 0.25, 0.5, 1.0):
            tot_w = bf * wi + (1 - bf) * wa
            tot_h = bf * h(ti, wi) + (1 - bf) * h(ta, wa)
            yield row(
                "coil_bypass",
                {
                    "t_in": ti,
                    "w_in": wi,
                    "t_apparatus_dew_point": ta,
                    "bypass_factor": bf,
                    "pressure": P,
                },
                state(t_of(tot_h, tot_w), tot_w),
            )
    for hi, ho, ha in [(80000.0, 40000.0, 30000.0), (62000.0, 38000.0, 25000.0)]:
        yield row(
            "bypass_factor_of",
            {"h_in": hi, "h_out": ho, "h_adp": ha},
            {"factor": (ho - ha) / (hi - ha)},
        )
    # dry-air flow
    for q, t, w in [(1.0, 20.0, 0.005), (2.5, 30.0, 0.0140), (0.4, -5.0, 0.001)]:
        v = float(M.moist_air_volume(t, w, P)["moist_air_volume"])
        yield row(
            "dry_air_mass_flow",
            {"volume_flow": q, "t": t, "w": w, "pressure": P},
            {"mass_flow": q / v},
        )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--date", required=True)
    a = ap.parse_args()
    header = {
        "header": {
            "date": a.date,
            "generator": "tools/oracle/gen_process.py",
            "generator_version": f"1.0; mpmath {mp.__version__ if hasattr(mp, '__version__') else ''}",
            "precision": "properties at 50 digits, balances in binary64 (totals first, then division)",
            "source": "oracle: psychro_model.py properties; balances derived for this task",
        }
    }
    with open(a.out, "w", encoding="utf-8") as fh:
        fh.write(json.dumps(header) + "\n")
        count = 0
        for r in rows():
            fh.write(json.dumps(r, sort_keys=True) + "\n")
            count += 1
    print(f"{count} cases")


if __name__ == "__main__":
    main()
