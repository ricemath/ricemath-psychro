"""The public API: names, docstrings, the MoistAir state, and the absence of global state."""

from __future__ import annotations

import inspect
import pickle
from pathlib import Path

import pytest
import yaml

from conftest import SPEC_DIR
from ricemath.thermo import psychro
from ricemath.thermo.psychro import ip, psychrolib, si

SPECS = {p.stem: yaml.safe_load(p.read_text(encoding="utf-8")) for p in sorted(Path(SPEC_DIR).glob("*.yaml"))}


def test_the_45_functions_exist_in_their_variants() -> None:
    assert len(SPECS) == 45
    for name, spec in SPECS.items():
        for variant, module in (("si", si), ("ip", ip)):
            assert hasattr(module, name) == (variant in spec["variants"]), (name, variant)
    assert sorted(si.__all__) == sorted(n for n, s in SPECS.items() if "si" in s["variants"])
    assert sorted(ip.__all__) == sorted(n for n, s in SPECS.items() if "ip" in s["variants"])


def test_example_of_the_crate_documentation() -> None:
    assert abs(si.t_dew_point_from_rel_hum(25.0, 0.5) - 13.86) < 0.01
    assert abs(si.t_wet_bulb_from_rel_hum(25.0, 0.5, 101_325.0) - 17.9) < 0.1


def test_arguments_by_position_and_by_keyword() -> None:
    a = si.hum_ratio_from_rel_hum(25.0, 0.5, 101325.0)
    b = si.hum_ratio_from_rel_hum(t_dry_bulb=25.0, rel_hum=0.5, pressure=101325.0)
    assert a == b


def test_parameter_names_are_the_spec_names() -> None:
    for name, spec in SPECS.items():
        for variant, module in (("si", si), ("ip", ip)):
            if variant not in spec["variants"]:
                continue
            fn = getattr(module, name)
            names = sorted(i["name"] for i in spec["variants"][variant]["inputs"])
            try:
                sig = inspect.signature(fn)
            except ValueError:  # builtin without a text signature
                continue
            assert sorted(sig.parameters) == names


def test_docstrings_carry_units_range_and_citations() -> None:
    doc = " ".join((si.sat_vap_pres.__doc__ or "").split())
    assert "degC" in doc and "Pa" in doc
    assert "Valid from -100 to 200" in doc
    assert "ASHRAE Handbook - Fundamentals (2017)" in doc
    assert "Read: via" in doc and "as cited by PsychroLib" in doc
    assert "eqn 5 and 6" in doc
    assert "PsychroLib name: GetSatVapPres" in doc
    assert "degF" in (ip.sat_vap_pres.__doc__ or "")
    for name in SPECS:
        for module in (si, ip):
            if hasattr(module, name):
                assert "Sources" in (getattr(module, name).__doc__ or ""), name


def test_the_moist_air_state() -> None:
    s = si.calc_from_rel_hum(25.0, 0.5, 101325.0)
    assert isinstance(s, psychro.MoistAir)
    assert s.rel_hum == 0.5
    assert s.t_dew_point == si.t_dew_point_from_rel_hum(25.0, 0.5)
    assert s == si.calc_from_rel_hum(25.0, 0.5, 101325.0)
    assert s != ip.calc_from_rel_hum(77.0, 0.5, 14.696)
    assert list(s.as_dict()) == [
        "hum_ratio", "t_wet_bulb", "t_dew_point", "rel_hum", "vap_pres",
        "moist_air_enthalpy", "moist_air_volume", "degree_of_saturation",
    ]
    assert pickle.loads(pickle.dumps(s)) == s
    assert repr(s).startswith("MoistAir(hum_ratio=")
    with pytest.raises(AttributeError):
        s.rel_hum = 0.4  # type: ignore[misc]


def test_the_functions_are_stateless() -> None:
    before = (si.sat_vap_pres(25.0), ip.sat_vap_pres(77.0))
    psychrolib.SetUnitSystem(psychrolib.IP)
    try:
        assert (si.sat_vap_pres(25.0), ip.sat_vap_pres(77.0)) == before
        psychrolib.SetUnitSystem(psychrolib.SI)
        assert (si.sat_vap_pres(25.0), ip.sat_vap_pres(77.0)) == before
    finally:
        psychrolib._system = None


def test_package_metadata() -> None:
    import ricemath.thermo as thermo

    assert "psychro" in thermo.__all__
    assert Path(thermo.__file__).parent.joinpath("py.typed").exists()
