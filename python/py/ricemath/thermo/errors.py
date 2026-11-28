"""Exceptions of ricemath.thermo.

The Rust core reports four kinds of error (the kinds named in the function specifications).
Each one is a subclass of :class:`PsychroError`, which is a :class:`ValueError`, so code that
catches ``ValueError`` (as PsychroLib users do) keeps working. Every exception has two
attributes: ``kind``, the kind as the specification spells it, and ``input``, the name of the
parameter that caused the error.
"""

from __future__ import annotations

__all__ = [
    "InconsistentInputsError",
    "NoConvergenceError",
    "NonFiniteError",
    "OutOfRangeError",
    "PsychroError",
    "make_error",
]

_REASON = {
    "out_of_range": "is out of range",
    "inconsistent_inputs": "is inconsistent with the other inputs",
    "no_convergence": "did not give a converged solution",
    "non_finite": "is not a finite number",
}


class PsychroError(ValueError):
    """A psychrometric function could not return a value.

    Attributes:
        kind: One of ``"out_of_range"``, ``"inconsistent_inputs"``, ``"no_convergence"``,
            ``"non_finite"``.
        input: The name of the parameter that caused the error.
    """

    kind: str
    input: str

    def __init__(self, kind: str, input: str) -> None:  # noqa: A002 - the attribute is named "input"
        super().__init__(f"input `{input}` {_REASON.get(kind, kind)}")
        self.kind = kind
        self.input = input

    def __reduce__(self) -> tuple[type[PsychroError], tuple[str, str]]:
        return (type(self), (self.kind, self.input))


class OutOfRangeError(PsychroError):
    """An input is outside the range in which the function is defined."""


class InconsistentInputsError(PsychroError):
    """Each input is valid alone, but together they are not possible."""


class NoConvergenceError(PsychroError):
    """An iterative solver ended without meeting its tolerance."""


class NonFiniteError(PsychroError):
    """An input is NaN or infinite."""


_BY_KIND: dict[str, type[PsychroError]] = {
    "out_of_range": OutOfRangeError,
    "inconsistent_inputs": InconsistentInputsError,
    "no_convergence": NoConvergenceError,
    "non_finite": NonFiniteError,
}


def make_error(kind: str, input: str) -> PsychroError:  # noqa: A002
    """Return the exception for an error kind (called by the native module)."""
    return _BY_KIND.get(kind, PsychroError)(kind, input)
