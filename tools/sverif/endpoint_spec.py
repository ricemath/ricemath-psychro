"""Apply the owner endpoint-domain decision to generated psychrometric specs.

Run after tools/oracle/specgen.py; changes no tolerance, formula or fixture.
"""

import re
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
POLICY = (
    "The displayed bounds are rounded to 7 digits. For each caller type (f64 or f32), "
    "the inclusive inverse limits are the correctly rounded saturation pressures "
    "(sat_vap_pres) of the two temperature endpoints, computed from the published decimal "
    "formula at 50 digits "
    "and rounded once. An outward-rounded endpoint remains accepted; the next value "
    "outside either limit is refused. This also applies to inverse calls in composite "
    "functions. Owner endpoint decision, 2026-12-31."
)


def main() -> None:
    """Replace only the endpoint policy notes; retain all other generated spec text."""
    path = ROOT / "spec/psychro/t_dew_point_from_vap_pres.yaml"
    text = path.read_text()
    replacement = (
        textwrap.fill(
            POLICY,
            width=100,
            initial_indent="      note: ",
            subsequent_indent="        ",
        )
        + "\n"
    )
    text = re.sub(
        r"      note: The (?:two ends shown|displayed bounds).*?(?=    outputs:)",
        lambda _: replacement,
        text,
        flags=re.DOTALL,
    )
    path.write_text(text)
    path = ROOT / "spec/psychro/sat_vap_pres.yaml"
    text = path.read_text()
    marker = "  endpoint_rounding: "
    if marker not in text:
        text = text.replace(
            "behaviour:\n",
            "behaviour:\n"
            + marker
            + "At either temperature endpoint, return the correctly rounded published-formula\n"
            "    pressure in the caller type (f64 or f32), computed independently at 50 digits.\n",
        )
    path.write_text(text)


if __name__ == "__main__":
    main()
