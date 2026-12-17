"""Read the function specs (spec/psychro/*.yaml) and the Rust signatures (src/si.rs, src/ip.rs).

Shared readers of the generators in tools/ (tools/gen_capi.py). They came from tools/gen_python.py,
which went with the Python package to the repository ricemath-thermo-python. Needs PyYAML.
"""
import re
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
SPECS = ROOT / "spec" / "psychro"
BUNDLES = ("calc_from_rel_hum", "calc_from_t_dew_point", "calc_from_t_wet_bulb")


def load_specs() -> dict:
    """Read every spec file, keyed by file stem."""
    specs = {}
    for p in sorted(SPECS.glob("*.yaml")):
        specs[p.stem] = yaml.safe_load(p.read_text(encoding="utf-8"))
    return specs


def rust_params(variant: str) -> dict:
    """Parameter names of every public function of src/<variant>.rs, in signature order."""
    text = (ROOT / "src" / f"{variant}.rs").read_text(encoding="utf-8")
    out = {}
    for m in re.finditer(r"^pub fn (\w+)\(([^)]*)\)", text, re.MULTILINE | re.DOTALL):
        names = re.findall(r"(\w+)\s*:\s*f64", m.group(2))
        out[m.group(1)] = names
    return out


def num(v: object) -> str:
    """Format a number without a trailing .0 when it is whole."""
    if isinstance(v, float) and v == int(v) and abs(v) < 1e15:
        return str(int(v))
    return str(v)


def cite_text(c: dict) -> str:
    """Format one citation of a spec."""
    parts = [c["source"].rstrip(".")]
    if c.get("locator") and not c["source"].rstrip(".").endswith(c["locator"]):
        parts.append(c["locator"])
    if c.get("doi"):
        parts.append("doi " + c["doi"])
    text = ", ".join(parts)
    if c["read"] == "direct":
        who = c.get("read_by", "")
        when = c.get("read_on", "")
        text += f". Read: direct (by {who}, on {when})"
    else:
        text += f". Read: via, {c.get('via', '')}"
    if c.get("note"):
        text += f". Note: {c['note']}"
    return text.rstrip(".") + "."


def range_text(inp: dict) -> str:
    """Format the valid range of one input of a spec."""
    r = inp.get("range")
    if isinstance(r, dict):
        if "max" in r:
            upper = "below" if r.get("max_exclusive") else "to"
            txt = f"Valid from {num(r['min'])} {upper} {num(r['max'])}"
        else:
            txt = f"Valid from {num(r['min'])} upward"
        if inp.get("range_source"):
            txt += f" ({inp['range_source']})"
        return txt + "."
    txt = "Range not stated by the source"
    t = inp.get("tested_range")
    if t:
        txt += f"; tested from {num(t['min'])} to {num(t['max'])}"
    txt += "."
    if inp.get("note"):
        txt += " " + inp["note"]
    return txt
