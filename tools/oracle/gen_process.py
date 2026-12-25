"""Write tests/fixtures/process/si_process.jsonl: reference values for src/process.rs.

The properties (enthalpy, saturation, wet bulb, volume, inverse t(h, w)) come from the oracle
model `psychro_model.py` (mpmath, 50 digits). The balances are written here with Python floats
in a different order from the crate: the totals first (m1 w1 + m2 w2), then the division. The
generator shares no code with the crate. The balances are derived for this task from the
conservation of dry air, water and energy; no handbook was read.

Run: python3 -I tools/oracle/gen_process.py --out <file> --date YYYY-MM-DD
"""

import argparse
import json
import sys
from collections.abc import Iterator
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mpmath
from psychro_model import Model

P = 101325.0
M = Model("si")
C_WATER = 4186.0  # the same round value as the crate (not from a read source)
Case = tuple[str, dict, dict]
Stream = tuple[float, float, float]  # dry-air flow, temperature, humidity ratio


def h(t: float, w: float) -> float:
    """Enthalpy of moist air from the oracle."""
    return float(M.moist_air_enthalpy(t, w)["moist_air_enthalpy"])


def t_of(hv: float, w: float) -> float:
    """Dry-bulb temperature from enthalpy and humidity ratio, from the oracle."""
    return float(M.t_dry_bulb_from_enthalpy_and_hum_ratio(hv, w)["t_dry_bulb"])


def ws(t: float) -> float:
    """Saturation humidity ratio at the standard pressure, from the oracle."""
    return float(M.sat_hum_ratio(t, P)["sat_hum_ratio"])


def rh(t: float, w: float) -> float:
    """Relative humidity from the oracle."""
    return float(M.rel_hum_from_hum_ratio(t, w, P)["rel_hum"])


def mix(s1: Stream, s2: Stream) -> dict:
    """Mixing balance: totals first, then the division."""
    (m1, t1, w1), (m2, t2, w2) = s1, s2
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


def state(t: float, w: float) -> dict:
    """A state record."""
    return {"t_dry_bulb": t, "hum_ratio": w, "enthalpy": h(t, w), "rel_hum": rh(t, w)}


def mix_cases() -> Iterator[Case]:
    """Winter and summer mixing, and fog cases."""
    for m1, m2 in [(0.3, 1.0), (1.0, 1.0), (2.5, 1.0)]:
        for t1, w1 in [(-15.0, 0.0008), (5.0, 0.003)]:
            for t2, w2 in [(22.0, 0.009), (30.0, 0.0140)]:
                inp = {"m1": m1, "t1": t1, "w1": w1, "m2": m2, "t2": t2, "w2": w2, "pressure": P}
                yield "mix_streams", inp, mix((m1, t1, w1), (m2, t2, w2))
    for t1, t2 in [(-10.0, 30.0), (0.0, 35.0), (5.0, 40.0)]:
        inp = {"m1": 1.0, "t1": t1, "w1": ws(t1), "m2": 1.0, "t2": t2, "w2": ws(t2), "pressure": P}
        yield "mix_streams", inp, mix((1.0, t1, ws(t1)), (1.0, t2, ws(t2)))


def solve_fraction(s1: tuple[float, float], s2: tuple[float, float], tt: float) -> float:
    """Bisection in binary64 for t(h3(f), w3(f)) = tt."""
    (t1, w1), (t2, w2) = s1, s2
    h1, h2 = h(t1, w1), h(t2, w2)

    def g(f: float) -> float:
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


def fraction_cases() -> Iterator[Case]:
    """Mix fractions for a humidity target and a temperature target."""
    for w1, w2, wt in [(0.010, 0.004, 0.008), (0.012, 0.002, 0.005), (0.003, 0.015, 0.009)]:
        yield (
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
        inp = {"t1": t1, "w1": w1, "t2": t2, "w2": w2, "t_target": tt, "pressure": P}
        yield (
            "mix_fraction_for_temperature",
            inp,
            {"fraction": solve_fraction((t1, w1), (t2, w2), tt)},
        )


def heat_cases() -> Iterator[Case]:
    """Sensible heat and coil loads."""
    for m, ti, to, w in [
        (1.0, 5.0, 25.0, 0.004),
        (2.0, 30.0, 18.0, 0.010),
        (0.5, -10.0, 15.0, 0.001),
    ]:
        inp = {"m": m, "t_in": ti, "t_out": to, "w": w, "pressure": P}
        yield "sensible_heat", inp, {"q": m * (h(to, w) - h(ti, w))}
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
        inp = {"m": m, "t_in": ti, "w_in": wi, "t_out": to, "w_out": wo, "t_condensate": tc}
        exp = {
            "condensate_flow": mc,
            "total": q,
            "sensible": qs,
            "latent": q - qs,
            "sensible_heat_ratio": qs / q,
        }
        yield "coil_loads", inp, exp


def humidifier_cases() -> Iterator[Case]:
    """Steam (vapour enthalpy from the model) and adiabatic humidifiers."""
    for t_steam in (100.0, 150.0):
        hs = h(t_steam, 1.0) - h(t_steam, 0.0)
        for m, ti, wi, sf in [
            (1.0, 20.0, 0.004, 0.002),
            (2.0, 15.0, 0.006, 0.005),
            (0.5, 25.0, 0.0080, 0.001),
        ]:
            w2 = wi + sf / m
            t2 = t_of(h(ti, wi) + (sf / m) * hs, w2)
            inp = {
                "m": m,
                "t_in": ti,
                "w_in": wi,
                "steam_flow": sf,
                "steam_enthalpy": hs,
                "pressure": P,
            }
            yield "humidify_steam", inp, state(t2, w2)
    for ti, wi in [(35.0, 0.010), (28.0, 0.006), (40.0, 0.008), (22.0, 0.005)]:
        twb = float(M.t_wet_bulb_from_hum_ratio(ti, wi, P)["t_wet_bulb"])
        for eff in (0.0, 0.5, 1.0):
            to = ti - eff * (ti - twb)
            wo = float(M.hum_ratio_from_t_wet_bulb(to, twb, P)["hum_ratio"])
            inp = {"t_in": ti, "w_in": wi, "effectiveness": eff, "pressure": P}
            yield "humidify_adiabatic", inp, state(to, wo)


def bypass_cases() -> Iterator[Case]:
    """Coil bypass, bypass factor from enthalpies, dry-air flow."""
    for ti, wi, ta in [(28.0, 0.012, 8.0), (35.0, 0.0180, 12.0), (24.0, 0.009, 10.0)]:
        wa = ws(ta)
        for bf in (0.0, 0.1, 0.25, 0.5, 1.0):
            tot_w = bf * wi + (1 - bf) * wa
            tot_h = bf * h(ti, wi) + (1 - bf) * h(ta, wa)
            inp = {
                "t_in": ti,
                "w_in": wi,
                "t_apparatus_dew_point": ta,
                "bypass_factor": bf,
                "pressure": P,
            }
            yield "coil_bypass", inp, state(t_of(tot_h, tot_w), tot_w)
    for hi, ho, ha in [(80000.0, 40000.0, 30000.0), (62000.0, 38000.0, 25000.0)]:
        yield (
            "bypass_factor_of",
            {"h_in": hi, "h_out": ho, "h_adp": ha},
            {"factor": (ho - ha) / (hi - ha)},
        )
    for q, t, w in [(1.0, 20.0, 0.005), (2.5, 30.0, 0.0140), (0.4, -5.0, 0.001)]:
        v = float(M.moist_air_volume(t, w, P)["moist_air_volume"])
        inp = {"volume_flow": q, "t": t, "w": w, "pressure": P}
        yield "dry_air_mass_flow", inp, {"mass_flow": q / v}


def main() -> None:
    """Write the fixture file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--date", required=True)
    a = ap.parse_args()
    header = {
        "header": {
            "date": a.date,
            "generator": "tools/oracle/gen_process.py",
            "generator_version": f"1.0; mpmath {mpmath.__version__}",
            "precision": "properties at 50 digits, balances in binary64 (totals first, then division)",
            "source": "oracle: psychro_model.py properties; balances derived for this task",
        }
    }
    groups = [mix_cases, fraction_cases, heat_cases, humidifier_cases, bypass_cases]
    lines = [json.dumps(header)]
    n = 0
    for group in groups:
        for fn, inputs, expected in group():
            n += 1
            row = {
                "id": f"process/si/{fn}/{n:04d}",
                "function": fn,
                "inputs": inputs,
                "expected": expected,
            }
            lines.append(json.dumps(row, sort_keys=True))
    Path(a.out).write_text("\n".join(lines) + "\n", encoding="utf-8")
    sys.stdout.write(f"{n} cases\n")


if __name__ == "__main__":
    main()
