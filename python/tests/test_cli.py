#!/usr/bin/env python3
# Copyright (c) 2026 ricemath contributors
"""Check the command line: list, float and MoistAir results, and the exit codes."""

import json

import pyrmathpsychro as psy
import pytest
from pyrmathpsychro.__main__ import main

USAGE = 2
STATE = ["calc_from_rel_hum", "25", "0.5", "101325"]


def _ok(condition: object) -> None:
    """Fail unless the condition holds, without relying on optimized-away assertions."""
    if not condition:
        pytest.fail("check failed")


def test_list(capsys: pytest.CaptureFixture[str]) -> None:
    """Given --list, when run, then the sorted names print and the exit code is 0."""
    _ok(main(["--list"]) == 0)
    lines = capsys.readouterr().out.splitlines()
    _ok(lines == sorted(lines))
    _ok(set(lines) == {n for n in psy.names if psy.has(n, "si")})


@pytest.mark.parametrize(
    ("flag", "variant", "arg"),
    [([], "si", "25"), (["--ip"], "ip", "77")],
)
def test_float_result(
    capsys: pytest.CaptureFixture[str],
    flag: list[str],
    variant: str,
    arg: str,
) -> None:
    """Given a float function, when run in SI or IP, then repr of the library value prints."""
    _ok(main([*flag, "sat_vap_pres", arg]) == 0)
    expected = psy.call("sat_vap_pres", variant, {"t_dry_bulb": float(arg)})[
        "sat_vap_pres"
    ]
    _ok(capsys.readouterr().out == repr(expected) + "\n")
    _ok(main([*flag, "--json", "sat_vap_pres", arg]) == 0)
    _ok(json.loads(capsys.readouterr().out) == {"result": expected})


def test_moist_air_text_and_json(capsys: pytest.CaptureFixture[str]) -> None:
    """Given a state function, when run, then text and JSON carry every field."""
    air = psy.moist_air(
        "calc_from_rel_hum",
        "si",
        {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0},
    )
    fields = vars(air)
    _ok(main(STATE) == 0)
    expected = "".join(f"{k} {v!r}\n" for k, v in fields.items())
    _ok(capsys.readouterr().out == expected)
    _ok(main(["--json", *STATE]) == 0)
    _ok(json.loads(capsys.readouterr().out) == fields)


@pytest.mark.parametrize(
    "argv",
    [
        ["sat_vap_pres"],
        ["sat_vap_pres", "1", "2"],
        ["no_such_function", "1"],
        ["sat_vap_pres", "abc"],
    ],
)
def test_usage_errors(argv: list[str], capsys: pytest.CaptureFixture[str]) -> None:
    """Given bad count, unknown function or non-number, when run, then exit 2."""
    with pytest.raises(SystemExit) as exit_info:
        main(argv)
    _ok(exit_info.value.code == USAGE)
    _ok("error" in capsys.readouterr().err)


def test_count_message_names_function(capsys: pytest.CaptureFixture[str]) -> None:
    """Given a wrong count, when run, then the message names the function and parameters."""
    with pytest.raises(SystemExit):
        main(["sat_vap_pres"])
    err = capsys.readouterr().err
    _ok("sat_vap_pres" in err)
    _ok("t_dry_bulb" in err)
    _ok("0 given" in err)


def test_negative_number_and_help(capsys: pytest.CaptureFixture[str]) -> None:
    """Given -5 and --help, when run, then -5 is a number and help exits 0."""
    _ok(main(["sat_vap_pres", "-5"]) == 0)
    _ok(main(["sat_vap_pres", "--help"]) == 0)
    _ok("t_dry_bulb" in capsys.readouterr().out)


def test_out_of_range(capsys: pytest.CaptureFixture[str]) -> None:
    """Given an out-of-range input, when run, then exit 1 and stderr starts with error:."""
    _ok(main(["vap_pres_from_rel_hum", "25", "50"]) == 1)
    _ok(capsys.readouterr().err == "error: out_of_range rel_hum\n")
