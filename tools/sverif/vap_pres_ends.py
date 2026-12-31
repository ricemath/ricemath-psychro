"""Audit rounding of saturation endpoints from spec/psychro/sat_vap_pres.yaml.

The independent 50-digit route O is tools/oracle/psychro_model.py, pws.
No library implementation is imported or called.
"""

import importlib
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
        single = struct.unpack("f", struct.pack("f", nearest))[0]
        print(unit, side, "exact", model.mp.nstr(exact, 50))
        for width, value in ((64, nearest), (32, single)):
            relation = "below" if model.mpf(value) < exact else "above"
            print(f"  f{width}: {value!r} ({relation} exact)")
