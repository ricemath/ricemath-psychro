"""ricemath.thermo: verified thermodynamic functions with a Rust core.

The first shelf is :mod:`ricemath.thermo.psychro` (psychrometrics, 45 functions in SI and IP
units). Errors are in :mod:`ricemath.thermo.errors`.
"""

from ricemath.thermo import errors, psychro
from ricemath.thermo.errors import PsychroError

__all__ = ["PsychroError", "errors", "psychro"]
