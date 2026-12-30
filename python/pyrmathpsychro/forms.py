# Copyright (c) 2026 ricemath contributors
"""Number forms: one name for each function; the types of the numbers choose the form.

`float` gives the plain form, `int` or `Fraction` the ratio form, `numpy.float32` the f32 form.
The functions are written by tools/gen_python_forms.py in `generated/forms.py`.
"""

from .generated import forms as _generated
from .generated.forms import *

SPECS = _generated.SPECS
__all__: list[str] = []
__all__ += _generated.__all__
