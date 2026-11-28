"""Psychrometric functions (properties of moist air), 45 functions in two unit systems.

There is no unit state: pick the module.

    >>> from ricemath.thermo.psychro import si
    >>> round(si.t_dew_point_from_rel_hum(25.0, 0.5), 2)
    13.86

* :mod:`ricemath.thermo.psychro.si`: degC, Pa, kg, m, J.
* :mod:`ricemath.thermo.psychro.ip`: degF, psi, lb, ft, Btu.
* :mod:`ricemath.thermo.psychro.psychrolib`: PsychroLib names and its unit-system switch
  (the only module that holds state).
"""

from ricemath.thermo._core import MoistAir
from ricemath.thermo.errors import (
    InconsistentInputsError,
    NoConvergenceError,
    NonFiniteError,
    OutOfRangeError,
    PsychroError,
)
from ricemath.thermo.psychro import ip, psychrolib, si

__all__ = [
    "InconsistentInputsError",
    "MoistAir",
    "NoConvergenceError",
    "NonFiniteError",
    "OutOfRangeError",
    "PsychroError",
    "ip",
    "psychrolib",
    "si",
]
