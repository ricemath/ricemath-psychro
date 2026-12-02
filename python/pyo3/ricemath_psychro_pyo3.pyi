# Copyright (c) 2026 ricemath contributors

from collections.abc import Mapping
from typing import SupportsFloat

__all__ = [
    "FunctionInfo",
    "PsychroError",
    "OutOfRangeError",
    "InconsistentInputsError",
    "NoConvergenceError",
    "NonFiniteError",
    "UnknownFunctionError",
    "UnknownVariantError",
    "has",
    "call",
    "call32",
]

class FunctionInfo:
    index: int
    name: str
    inputs: tuple[str, ...]
    outputs: tuple[str, ...]
    variants: tuple[str, ...]
    def __init__(
        self,
        index: int,
        name: str,
        inputs: tuple[str, ...],
        outputs: tuple[str, ...],
        variants: tuple[str, ...],
    ) -> None: ...

class PsychroError(Exception):
    status: int
    code: int
    kind: str
    input: str
    function: str
    variant: str

class OutOfRangeError(PsychroError, ValueError): ...
class InconsistentInputsError(PsychroError, ValueError): ...
class NoConvergenceError(PsychroError, ArithmeticError): ...
class NonFiniteError(PsychroError, ValueError): ...
class UnknownFunctionError(PsychroError, KeyError): ...
class UnknownVariantError(PsychroError, ValueError): ...

names: tuple[str, ...]
functions: Mapping[str, FunctionInfo]
__version__: str

def has(name: str, variant: str) -> bool: ...
def call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]: ...
def call32(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]: ...
