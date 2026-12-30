#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the PsychroLib names, their unit-system switch and their results."""

import math
from collections.abc import Iterator
from pathlib import Path
from threading import Thread

import pyrmathpsychro as psy
import pytest
import yaml
from pyrmathpsychro import psychrolib
from test_call import check
from test_replay import STATE_NAMES, decode, parse, read_lines

ROOT = Path(__file__).resolve().parents[2]
SPECS = {
    path.stem: yaml.safe_load(path.read_text(encoding="utf-8"))
    for path in sorted((ROOT / "spec/psychro").glob("*.yaml"))
}
STATE = vars(psychrolib)["_STATE"]
ROWS_PER_VARIANT = 20
CONVERSIONS = {
    "GetTRankineFromTFahrenheit": ("t_rankine_from_t_fahrenheit", "ip", 32.0),
    "GetTFahrenheitFromTRankine": ("t_fahrenheit_from_t_rankine", "ip", 491.67),
    "GetTKelvinFromTCelsius": ("t_kelvin_from_t_celsius", "si", 0.0),
    "GetTCelsiusFromTKelvin": ("t_celsius_from_t_kelvin", "si", 273.15),
}


@pytest.fixture(autouse=True)
def _unset_system() -> Iterator[None]:
    STATE["system"] = None
    yield
    STATE["system"] = None


def test_unit_system_is_unset_at_first() -> None:
    """Given no choice, when a function needs the unit system, then ValueError says so."""
    for function, args in (
        (psychrolib.GetUnitSystem, ()),
        (psychrolib.isIP, ()),
        (psychrolib.GetTDewPointFromRelHum, (25.0, 0.5)),
    ):
        with pytest.raises(ValueError, match="not set"):
            function(*args)


def test_switch() -> None:
    """Given each unit system, when chosen, then the state functions report it."""
    psychrolib.SetUnitSystem(psychrolib.SI)
    check((psychrolib.GetUnitSystem(), psychrolib.isIP()), (psychrolib.SI, False))
    psychrolib.SetUnitSystem(psychrolib.IP)
    check((psychrolib.GetUnitSystem(), psychrolib.isIP()), (psychrolib.IP, True))
    with pytest.raises(ValueError, match="unit system must be"):
        psychrolib.SetUnitSystem(3)
    check(psychrolib.GetUnitSystem(), psychrolib.IP)


def test_every_psychrolib_name_exists() -> None:
    """Given the specs, when the names are read, then the module has all 45 functions."""
    names = {spec["upstream"]["name"] for spec in SPECS.values()}
    check(len(names), 45)
    check(set(SPECS), set(psy.names))
    check(names <= set(psychrolib.__all__), expected=True)
    check(all(callable(getattr(psychrolib, name)) for name in names), expected=True)


def test_each_function_follows_the_unit_system() -> None:
    """Given fixture rows, when both names are called, then the results and errors are equal."""
    counts: dict[tuple[str, str], int] = {}
    for precision, name, variant, bits, code, *_ in parse(read_lines())[0]:
        key = (name, variant)
        if precision != "F64" or (
            counts.get(key, 0) >= ROWS_PER_VARIANT and code == "0"
        ):
            continue
        counts[key] = counts.get(key, 0) + 1
        args = [decode(value, precision) for value in bits.split(",")]
        spec = SPECS[name]["variants"][variant]
        check(
            tuple(value["name"] for value in spec["inputs"]), psy.functions[name].inputs
        )
        inputs = dict(zip(psy.functions[name].inputs, args, strict=True))
        psychrolib.SetUnitSystem(psychrolib.SI if variant == "si" else psychrolib.IP)
        function = getattr(psychrolib, SPECS[name]["upstream"]["name"])
        if code != "0":
            with pytest.raises(psy.PsychroError) as caught:
                function(*args)
            check(caught.value.code, int(code))
            continue
        result = psy.call(name, variant, inputs)
        outputs = [value["name"] for value in spec["outputs"]]
        want = tuple(result[key] for key in outputs)
        check(function(*args), want if name in STATE_NAMES else want[0])
    check(
        set(counts),
        {(n, v) for n, info in psy.functions.items() for v in info.variants},
    )


def test_temperature_conversions_ignore_the_unit_system() -> None:
    """Given any unit system or none, when converted, then the result is the same."""
    for system in (psychrolib.SI, psychrolib.IP, None):
        STATE["system"] = system
        for upstream, (name, variant, value) in CONVERSIONS.items():
            info = psy.functions[name]
            want = psy.call(name, variant, {info.inputs[0]: value})[info.outputs[0]]
            check(getattr(psychrolib, upstream)(value), want)


def test_state_tuple_order() -> None:
    """Given a state, when calculated, then the tuple has the order of PsychroLib."""
    psychrolib.SetUnitSystem(psychrolib.SI)
    air = psy.moist_air(
        "calc_from_rel_hum",
        "si",
        {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0},
    )
    tail = (
        air.vap_pres,
        air.moist_air_enthalpy,
        air.moist_air_volume,
        air.degree_of_saturation,
    )
    check(
        psychrolib.CalcPsychrometricsFromRelHum(25.0, 0.5, 101325.0),
        (air.hum_ratio, air.t_wet_bulb, air.t_dew_point, *tail),
    )


def test_errors_are_value_errors() -> None:
    """Given bad values, when called, then the errors are ValueError, as in PsychroLib."""
    psychrolib.SetUnitSystem(psychrolib.SI)
    with pytest.raises(ValueError, match="out_of_range on input rel_hum") as caught:
        psychrolib.GetVapPresFromRelHum(20.0, 1.5)
    check(type(caught.value), psy.OutOfRangeError)
    with pytest.raises(ValueError, match="non_finite"):
        psychrolib.GetSatVapPres(math.nan)
    with pytest.raises(TypeError):
        psychrolib.GetSatVapPres(t_dry_bulb=20.0)


def test_state_is_shared_and_only_in_this_module() -> None:
    """Given a choice in one thread, when read in another, then it is shared; call ignores it."""
    inputs = {"t_dry_bulb": 25.0}
    before = psy.call("sat_vap_pres", "si", inputs)
    thread = Thread(target=psychrolib.SetUnitSystem, args=(psychrolib.IP,))
    thread.start()
    thread.join()
    check(psychrolib.GetUnitSystem(), psychrolib.IP)
    check(psy.call("sat_vap_pres", "si", inputs), before)
