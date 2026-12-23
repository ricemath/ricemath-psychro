#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the array functions against the scalar calls, with and without NumPy."""

import struct
import subprocess
import sys

import pyrmathpsychro as psy
import pytest
from test_call import check

TEMPS = [-5.0, 10.0, 20.0, 30.0, 500.0]


def bits(value: float) -> bytes:
    """Return the binary64 bits of a number."""
    return struct.pack("d", value)


def expected(temps: list[float]) -> tuple[list[bytes], list[int]]:
    """Return the bits and the status of the scalar call for each temperature."""
    got, codes = [], []
    for temp in temps:
        try:
            value = psy.call("sat_vap_pres", "si", {"t_dry_bulb": temp})["sat_vap_pres"]
        except psy.PsychroError as error:
            got.append(bits(float("nan")))
            codes.append(error.status)
        else:
            got.append(bits(value))
            codes.append(0)
    return got, codes


def check_input(item: object, temps: list[float]) -> None:
    """Run the array call on one input and compare it with the scalar calls."""
    values, status = psy.call_array("sat_vap_pres", "si", {"t_dry_bulb": item})
    want, codes = expected(temps)
    check(status.tolist(), codes)
    check([bits(float(v)) for v in values["sat_vap_pres"]], want)


def test_array_kinds() -> None:
    """Given an array, a strided array and a float32 array, when run, then bits equal the scalar call."""
    np = pytest.importorskip("numpy", reason="NumPy is not installed")
    check_input(np.array(TEMPS), TEMPS)
    wide = np.zeros(2 * len(TEMPS))
    wide[::2] = TEMPS
    check_input(wide[::2], TEMPS)
    single = np.array(TEMPS, dtype=np.float32)
    check_input(single, [float(v) for v in single])


def test_series() -> None:
    """Given a pandas Series, when run, then each value has the bits of the scalar call."""
    pytest.importorskip("numpy", reason="NumPy is not installed")
    pd = pytest.importorskip("pandas", reason="pandas is not installed")
    check_input(pd.Series(TEMPS), TEMPS)


def test_length_and_32() -> None:
    """Given unequal lengths or f32 output, when run, then the error or dtype is right."""
    np = pytest.importorskip("numpy", reason="NumPy is not installed")
    with pytest.raises(psy.LengthMismatchError):
        psy.call_array("moist_air_enthalpy", "si", {"t_dry_bulb": [1.0, 2.0], "hum_ratio": [0.01]})
    values, _ = psy.call32_array("sat_vap_pres", "si", {"t_dry_bulb": [10.0]})
    check(values["sat_vap_pres"].dtype, np.dtype("float32"))


def test_without_numpy() -> None:
    """Given no NumPy, when imported, then scalar calls work and an array call names the extra."""
    code = (
        "import sys\n"
        "sys.modules['numpy'] = None\n"
        "import pyrmathpsychro as psy\n"
        "psy.call('sat_vap_pres', 'si', {'t_dry_bulb': 20.0})\n"
        "try:\n"
        "    psy.call_array('sat_vap_pres', 'si', {'t_dry_bulb': [20.0]})\n"
        "except ImportError as error:\n"
        "    print('pyrmathpsychro[numpy]' in str(error))\n"
    )
    result = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, check=False, timeout=30
    )
    check(result.stderr, "")
    check(result.stdout, "True\n")
