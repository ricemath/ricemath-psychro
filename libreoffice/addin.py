# Copyright (c) 2026 ricemath contributors
"""UNO component: the psychro Calc add-in. The methods come from psychro_methods.py."""

import os
import sys

import unohelper

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from com.ricemath.psychro import XPsychro  # noqa: E402  (found through the type library)
from psychro_methods import Methods  # noqa: E402


class AddIn(unohelper.Base, XPsychro, Methods):
    """Implementation of com.ricemath.psychro.XPsychro."""


g_ImplementationHelper = unohelper.ImplementationHelper()
g_ImplementationHelper.addImplementation(
    AddIn, "com.ricemath.psychro.AddIn",
    ("com.sun.star.sheet.AddIn", "com.ricemath.psychro.AddIn"))
