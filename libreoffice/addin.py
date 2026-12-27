# Copyright (c) 2026 ricemath contributors
"""UNO component: the psychro Calc add-in. The methods come from psychro_methods.py."""

import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

import unohelper  # pyright: ignore[reportMissingImports]

sys.path.insert(0, str(Path(__file__).resolve().parent))

from com.ricemath.psychro import XPsychro  # pyright: ignore[reportMissingImports]
from psychro_methods import METHODS, Methods  # pyright: ignore[reportMissingImports]


class AddIn(unohelper.Base, XPsychro):
    """Implementation of com.ricemath.psychro.XPsychro."""

    def __init__(self, ctx: object = None) -> None:
        """Take the component context that the implementation helper passes."""
        super().__init__()
        self.ctx = ctx


# The methods go on the class itself, not through a base class: Calc finds them by name there.
def _typed(method: Callable[..., Any]) -> Callable[..., Any]:
    """Wrap a method so that it returns a sequence of rows, the form Calc reads.

    The IDL declares the result as sequence< sequence< any > >: Calc reads a range result only
    from that type, and shows a one-cell result as its single value.
    """
    def call(self: object, *args: Any) -> Any:  # noqa: ANN401 - UNO passes any value
        result = method(self, *args)
        if not isinstance(result, tuple):
            return ((result,),)
        return result

    return call


for _name, _id in METHODS:
    setattr(AddIn, _name, _typed(Methods.__dict__[_name]))


# UNO looks this module-level name up by this exact spelling.
g_ImplementationHelper = unohelper.ImplementationHelper()  # noqa: N816
g_ImplementationHelper.addImplementation(
    AddIn, "com.ricemath.psychro.AddIn",
    ("com.sun.star.sheet.AddIn", "com.ricemath.psychro.AddIn"))
