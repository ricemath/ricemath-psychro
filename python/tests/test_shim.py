"""The PsychroLib-name shim and its unit-system switch."""

from __future__ import annotations

import math
from collections.abc import Iterator
from pathlib import Path
from typing import Any

import pytest
import yaml

import replay
from conftest import SPEC_DIR
from ricemath.thermo.errors import OutOfRangeError
from ricemath.thermo.psychro import ip, psychrolib as psy, si

SPECS = {p.stem: yaml.safe_load(p.read_text(encoding="utf-8")) for p in sorted(Path(SPEC_DIR).glob("*.yaml"))}


@pytest.fixture(autouse=True)
def reset_unit_system() -> Iterator[None]:
    psy._system = None
    yield
    psy._system = None


def test_unit_system_is_unset_at_first() -> None:
    with pytest.raises(ValueError, match="not set"):
        psy.GetUnitSystem()
    with pytest.raises(ValueError, match="not set"):
        psy.GetTDewPointFromRelHum(25.0, 0.5)
    with pytest.raises(ValueError):
        psy.isIP()


def test_switch() -> None:
    psy.SetUnitSystem(psy.SI)
    assert psy.GetUnitSystem() is psy.SI and not psy.isIP()
    psy.SetUnitSystem(psy.IP)
    assert psy.GetUnitSystem() is psy.IP and psy.isIP()
    with pytest.raises(ValueError):
        psy.SetUnitSystem(3)  # type: ignore[arg-type]


def test_all_45_psychrolib_names_exist() -> None:
    names = {s["upstream"]["name"] for s in SPECS.values()}
    assert len(names) == 45
    for n in names:
        assert callable(getattr(psy, n)), n
        assert n in psy.__all__


def test_each_function_follows_the_unit_system() -> None:
    for name, spec in SPECS.items():
        up = spec["upstream"]["name"]
        for variant, module in (("si", si), ("ip", ip)):
            if variant not in spec["variants"] or len(spec["variants"]) == 1:
                continue
            row = _first_row(name, variant)
            psy.SetUnitSystem(psy.SI if variant == "si" else psy.IP)
            kwargs = replay.args_of(row["inputs"])
            args = [kwargs[i["name"]] for i in spec["variants"][variant]["inputs"]]
            native = getattr(module, name)(**kwargs)
            shimmed = getattr(psy, up)(*args)
            if name.startswith("calc_from"):
                outs = [o["name"] for o in spec["variants"][variant]["outputs"]]
                assert shimmed == tuple(getattr(native, o) for o in outs), up
            else:
                assert shimmed == native, up


def _first_row(name: str, variant: str) -> dict[str, Any]:
    for row in replay.read_rows(replay.FIXTURE_DIR / "oracle" / f"{name}.jsonl"):
        if row["variant"] == variant and "error" not in row and row["route"] == "O":
            return row
    raise AssertionError(f"no oracle row for {name}/{variant}")


def test_the_temperature_conversions_ignore_the_unit_system() -> None:
    for system in (psy.SI, psy.IP, None):
        psy._system = system
        assert psy.GetTRankineFromTFahrenheit(32.0) == ip.t_rankine_from_t_fahrenheit(32.0)
        assert psy.GetTFahrenheitFromTRankine(491.67) == ip.t_fahrenheit_from_t_rankine(491.67)
        assert psy.GetTKelvinFromTCelsius(0.0) == si.t_kelvin_from_t_celsius(0.0)
        assert psy.GetTCelsiusFromTKelvin(273.15) == si.t_celsius_from_t_kelvin(273.15)


def test_psychrolib_calc_tuple_order() -> None:
    psy.SetUnitSystem(psy.SI)
    hum_ratio, t_wet_bulb, t_dew_point, vap_pres, enthalpy, volume, deg = psy.CalcPsychrometricsFromRelHum(
        25.0, 0.5, 101325.0
    )
    s = si.calc_from_rel_hum(25.0, 0.5, 101325.0)
    assert (hum_ratio, t_wet_bulb, t_dew_point, vap_pres, enthalpy, volume, deg) == (
        s.hum_ratio, s.t_wet_bulb, s.t_dew_point, s.vap_pres, s.moist_air_enthalpy,
        s.moist_air_volume, s.degree_of_saturation,
    )


def test_errors_are_value_errors_as_in_psychrolib() -> None:
    psy.SetUnitSystem(psy.SI)
    with pytest.raises(ValueError) as info:
        psy.GetVapPresFromRelHum(20.0, 1.5)
    assert isinstance(info.value, OutOfRangeError)
    with pytest.raises(ValueError):
        psy.GetSatVapPres(math.nan)


def test_the_state_lives_only_in_the_shim() -> None:
    assert "only place in the package that holds state" in " ".join((psy.__doc__ or "").split()).lower()
    assert not hasattr(si, "_system") and not hasattr(ip, "_system")
