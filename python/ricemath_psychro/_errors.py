# Copyright (c) 2026 ricemath contributors
"""Structured C and dispatch errors."""


class PsychroError(Exception):
    """A failed call, with the native status and the offending input."""

    def __init__(self, status: int, kind: str, input_name: str, name: str, variant: str) -> None:
        """Retain the native and portable error metadata."""
        self.status, self.code, self.kind = status, status % 256, kind
        self.input = input_name
        self.function, self.variant = name, variant
        message = f"{self.function} ({self.variant}): {kind}"
        super().__init__(message + (f" on input {input_name}" if input_name else ""))


class OutOfRangeError(PsychroError, ValueError):
    """An input lies outside its domain."""


class InconsistentInputsError(PsychroError, ValueError):
    """Inputs describe incompatible states."""


class NoConvergenceError(PsychroError, ArithmeticError):
    """The numerical iteration did not converge."""


class NonFiniteError(PsychroError, ValueError):
    """An input is not finite."""


class UnknownFunctionError(PsychroError, KeyError):
    """The requested function does not exist."""


class UnknownVariantError(PsychroError, ValueError):
    """The requested unit system is unavailable."""
