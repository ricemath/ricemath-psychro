"""The error mapping: Rust error kinds to Python exceptions."""

from __future__ import annotations

import copy
import math
import pickle

import pytest

from ricemath.thermo import errors, psychro
from ricemath.thermo.psychro import ip, si

KINDS = {
    "out_of_range": errors.OutOfRangeError,
    "inconsistent_inputs": errors.InconsistentInputsError,
    "no_convergence": errors.NoConvergenceError,
    "non_finite": errors.NonFiniteError,
}


@pytest.mark.parametrize("bad", [math.nan, math.inf, -math.inf])
@pytest.mark.parametrize("module", [si, ip])
def test_non_finite_input_names_the_input(bad: float, module: object) -> None:
    with pytest.raises(errors.NonFiniteError) as info:
        module.t_dew_point_from_rel_hum(bad, 0.5)  # type: ignore[attr-defined]
    assert info.value.kind == "non_finite"
    assert info.value.input == "t_dry_bulb"
    with pytest.raises(errors.NonFiniteError) as info:
        module.t_dew_point_from_rel_hum(20.0, bad)  # type: ignore[attr-defined]
    assert info.value.input == "rel_hum"


def test_out_of_range() -> None:
    with pytest.raises(errors.OutOfRangeError) as info:
        si.vap_pres_from_rel_hum(20.0, 1.5)
    assert (info.value.kind, info.value.input) == ("out_of_range", "rel_hum")
    assert str(info.value) == "input `rel_hum` is out of range"
    with pytest.raises(errors.OutOfRangeError) as info:
        si.sat_vap_pres(-150.0)
    assert info.value.input == "t_dry_bulb"
    with pytest.raises(errors.OutOfRangeError) as info:
        si.dry_air_density(20.0, 0.0)
    assert info.value.input == "pressure"
    with pytest.raises(errors.OutOfRangeError):
        ip.sat_vap_pres(-200.0)


def test_inconsistent_inputs() -> None:
    # Fixture row hum_ratio_from_t_dew_point/si/O/0045: the saturation pressure at a dew point
    # of 10 degC is above a total pressure of 1000 Pa, so no state exists.
    with pytest.raises(errors.InconsistentInputsError) as info:
        si.hum_ratio_from_t_dew_point(10.0, 1000.0)
    assert info.value.kind == "inconsistent_inputs"
    assert info.value.input == "pressure"


def test_every_error_is_a_value_error_with_one_base_class() -> None:
    for kind, cls in KINDS.items():
        assert issubclass(cls, errors.PsychroError)
        assert issubclass(cls, ValueError)
        exc = errors.make_error(kind, "t_dry_bulb")
        assert type(exc) is cls
        assert (exc.kind, exc.input) == (kind, "t_dry_bulb")
    assert psychro.PsychroError is errors.PsychroError
    with pytest.raises(ValueError):
        si.sat_vap_pres(math.nan)


def test_no_convergence_is_mapped_although_the_solvers_always_converge() -> None:
    exc = errors.make_error("no_convergence", "t_wet_bulb")
    assert isinstance(exc, errors.NoConvergenceError)
    assert str(exc) == "input `t_wet_bulb` did not give a converged solution"


def test_errors_survive_pickle_and_copy() -> None:
    exc = errors.make_error("out_of_range", "rel_hum")
    for clone in (pickle.loads(pickle.dumps(exc)), copy.copy(exc)):
        assert type(clone) is type(exc)
        assert (clone.kind, clone.input) == ("out_of_range", "rel_hum")
        assert str(clone) == str(exc)


def test_no_value_is_returned_for_a_bad_input() -> None:
    # The binding never returns NaN for an error: it raises.
    for fn in (si.sat_vap_pres, si.dry_air_enthalpy, ip.dry_air_enthalpy):
        with pytest.raises(errors.PsychroError):
            fn(math.nan)
