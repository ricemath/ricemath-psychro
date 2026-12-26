# Copyright (c) 2026 ricemath contributors
"""UNO component: the psychro Calc add-in. The methods come from psychro_methods.py."""

import os
import sys

import unohelper  # pyright: ignore[reportMissingImports]

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from com.ricemath.psychro import XPsychro  # pyright: ignore[reportMissingImports]
from psychro_methods import METHODS, Methods  # pyright: ignore[reportMissingImports]


class AddIn(unohelper.Base, XPsychro):
    """Implementation of com.ricemath.psychro.XPsychro."""

    def __init__(self, ctx=None):
        """Take the component context that the implementation helper passes."""
        super().__init__()
        self.ctx = ctx


# The methods go on the class itself, not through a base class: Calc finds them by name there.
def _typed(method):
    """Wrap a method so that it returns a sequence of rows, the form Calc reads.

    The IDL declares the result as sequence< sequence< any > >: Calc reads a range result only
    from that type, and shows a one-cell result as its single value.
    """
    def call(self, *args):
        result = method(self, *args)
        if not isinstance(result, tuple):
            return ((result,),)
        return result

    return call


for _name, _id in METHODS:
    setattr(AddIn, _name, _typed(Methods.__dict__[_name]))


g_ImplementationHelper = unohelper.ImplementationHelper()
g_ImplementationHelper.addImplementation(
    AddIn, "com.ricemath.psychro.AddIn",
    ("com.sun.star.sheet.AddIn", "com.ricemath.psychro.AddIn"))
