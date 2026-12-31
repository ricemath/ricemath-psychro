"""Generate rounded saturation endpoints from spec/psychro/sat_vap_pres.yaml.

Source: tools/oracle/psychro_model.py, Model.pws (published decimal formula).
Work at 50 digits; no library implementation is imported or called.
"""

import argparse
import importlib
import math
import struct
import sys
from pathlib import Path
from typing import SupportsFloat

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
model = importlib.import_module("psychro_model")


def rounded(exact: SupportsFloat, width: str) -> float:
    """Round once, verifying both adjacent candidates against the exact real value."""
    value = float(exact)
    if width == "f32":
        bits = struct.unpack("<I", struct.pack("<f", value))[0]
        candidates = [
            struct.unpack("<f", struct.pack("<I", b))[0]
            for b in (bits - 1, bits, bits + 1)
        ]
        value = min(candidates, key=lambda x: abs(model.mpf(x) - exact))
    else:
        candidates = [
            math.nextafter(value, -math.inf),
            value,
            math.nextafter(value, math.inf),
        ]
    assert all(
        abs(model.mpf(value) - exact) < abs(model.mpf(x) - exact)
        for x in candidates
        if x != value
    )
    return value


def endpoints(unit: str, width: str) -> tuple[float, ...]:
    """Inclusive inverse limits, independently rounded in the caller's type."""
    system = model.Model(unit)
    return tuple(rounded(system.pws(system.k[f"t_{s}"]), width) for s in ("min", "max"))


def rust_literal(value: str) -> str:
    """Separate significant decimal digits for native Rust style."""
    text = repr(float(value))
    mantissa, *exponent = text.split("e")
    whole, fraction = mantissa.split(".")
    grouped = f"{int(whole):_}." + "_".join(
        fraction[i : i + 3] for i in range(0, len(fraction), 3)
    )
    return grouped + ("e" + exponent[0] if exponent else "")


def main() -> None:
    """Write reproducible endpoint evidence and implementation constant regions."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    rows = [
        "# generator: tools/sverif/vap_pres_ends.py v2; precision 50; date 2026-12-31"
    ]
    values = {}
    for unit in ("si", "ip"):
        system = model.Model(unit)
        values[unit] = []
        for side in ("min", "max"):
            t = system.k[f"t_{side}"]
            exact = system.pws(t)
            values[unit].append(model.mp.nstr(exact, 50))
            for width in ("f64", "f32"):
                value = rounded(exact, width)
                rows.append(f"{unit}\t{width}\t{float(t)!r}\t{value!r}")
    text = "\n".join(rows) + "\n"
    if not args.write:
        print(text, end="")
        return
    (ROOT / "tests/sverif/generated/vap_pres_ends.tsv").write_text(text)
    # These regions are generated; the forward and inverse paths share their constants.
    for path, unit, prefix in (
        ("src/system.rs", "si", "    //"),
        ("src/system.rs", "ip", "    //"),
        ("go/system.go", "si", "\t//"),
        ("go/system.go", "ip", "\t//"),
        ("ada/src/ricemath_psychro-si_units.adb", "si", "   -- "),
        ("ada/src/ricemath_psychro-inch_pound.adb", "ip", "   -- "),
    ):
        file = ROOT / path
        source = file.read_text()
        start = f"{prefix} BEGIN GENERATED {unit.upper()} ENDPOINTS"
        end = f"{prefix} END GENERATED {unit.upper()} ENDPOINTS"
        low, high = values[unit]
        if path.startswith("src/"):
            body = (
                f"    pws_min: {rust_literal(low)},\n    pws_max: {rust_literal(high)},"
            )
        elif path.startswith("go/"):
            body = f"\tpwsMin: {float(low)!r}, pwsMax: {float(high)!r},"
        else:
            body = (
                f"   Pws_Min{'     ' if unit == 'si' else ' '}: constant Real :=\n     {low};\n"
                f"   Pws_Max{'     ' if unit == 'si' else ' '}: constant Real :=\n     {high};"
            )
        region = (
            f"{start}\n{prefix} tools/sverif/vap_pres_ends.py; "
            f"Model.pws, 50 digits.\n{body}\n{end}"
        )
        a, b = source.index(start), source.index(end) + len(end)
        file.write_text(source[:a] + region + source[b:])


if __name__ == "__main__":
    main()
