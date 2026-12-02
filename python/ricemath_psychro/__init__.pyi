# Copyright (c) 2026 ricemath contributors

from collections.abc import Mapping
from dataclasses import dataclass

@dataclass(frozen=True)
class FunctionInfo:
    index: int
    name: str
    inputs: tuple[str, ...]
    outputs: tuple[str, ...]
    variants: tuple[str, ...]

class PsychroError(Exception):
    status: int
    code: int
    kind: str
    input: str
    function: str
    variant: str
    def __init__(self, status: int, kind: str, input_: str, name: str, variant: str) -> None: ...

class OutOfRangeError(PsychroError, ValueError): ...
class InconsistentInputsError(PsychroError, ValueError): ...
class NoConvergenceError(PsychroError, ArithmeticError): ...
class NonFiniteError(PsychroError, ValueError): ...
class UnknownFunctionError(PsychroError, KeyError): ...
class UnknownVariantError(PsychroError, ValueError): ...
class LibraryNotFoundError(OSError): ...

names: tuple[str, ...]
functions: Mapping[str, FunctionInfo]
__version__: str
__all__ = (
    "FunctionInfo",
    "InconsistentInputsError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NonFiniteError",
    "OutOfRangeError",
    "PsychroError",
    "UnknownFunctionError",
    "UnknownVariantError",
    "__version__",
    "call",
    "functions",
    "has",
    "names",
)

def has(name: str, variant: str) -> bool: ...
def call(name: str, variant: str, inputs: Mapping[str, object]) -> dict[str, float]: ...
