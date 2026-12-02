# Copyright (c) 2026 ricemath contributors
"""Compute a complete SI state, an IP state, a binary32 value and an error."""

import sys

import ricemath_psychro as psy

si = {"t_dry_bulb": 25, "rel_hum": 0.5, "pressure": 101325}
air = psy.moist_air("calc_from_rel_hum", "si", si)
for field in air.__dataclass_fields__:
    sys.stdout.write("si %s=%.12g\n" % (field, getattr(air, field)))

ip = {"t_dry_bulb": 77, "rel_hum": 0.5, "pressure": 14.696}
for field, value in psy.call("calc_from_rel_hum", "ip", ip).items():
    sys.stdout.write("ip %s=%.12g\n" % (field, value))

value32 = psy.call32("sat_vap_pres", "si", {"t_dry_bulb": 25})["vap_pres"]
sys.stdout.write("f32 si vap_pres=%.9g\n" % value32)
try:
    psy.call("sat_vap_pres", "si", {"t_dry_bulb": 500})
except psy.OutOfRangeError as error:
    sys.stdout.write(f"kind={error.kind} input={error.input} status={error.status}\n")
