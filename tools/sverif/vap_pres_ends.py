"""Audit rounding of saturation endpoints from spec/psychro/sat_vap_pres.yaml.

The independent 50-digit route O is tools/oracle/psychro_model.py, pws.
No library implementation is imported or called.
"""

import importlib
import math
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "oracle"))
model = importlib.import_module("psychro_model")

for unit in ("si", "ip"):
    system = model.Model(unit)
    for side in ("min", "max"):
        t = system.k[f"t_{side}"]
        exact = system.pws(t)
        nearest = float(exact)
        # Check that binary64 conversion chose the nearest adjacent value.
        distance = abs(model.mpf(nearest) - exact)
        for neighbor in (math.nextafter(nearest, -math.inf),
                         math.nextafter(nearest, math.inf)):
            assert distance < abs(model.mpf(neighbor) - exact)
        single = struct.unpack("f", struct.pack("f", nearest))[0]
        print(unit, side, "exact", model.mp.nstr(exact, 50))
        for width, value in ((64, nearest), (32, single)):
            relation = "below" if model.mpf(value) < exact else "above"
            try:
                system.t_dew_point_from_vap_pres(system.k["t_max"], value)
                outcome = "accepted"
            except model.OracleError as error:
                if (error.kind, error.name) != ("out_of_range", "vap_pres"):
                    raise
                outcome = "rejected"
            outside = ((side == "min" and relation == "below")
                       or (side == "max" and relation == "above"))
            assert (outcome == "rejected") == outside
            print(f"  f{width}: {value!r} ({relation} exact), oracle {outcome}")
