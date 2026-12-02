"""Structured C and dispatch errors."""


class PsychroError(Exception):
    """A failed call, with the native status and the offending input."""

    def __init__(
        self, status: int, code: int, kind: str, input: str, function: str, variant: str
    ) -> None:
        """Retain the native and portable error metadata."""
        self.status, self.code, self.kind = status, code, kind
        self.input, self.function, self.variant = input, function, variant
        message = f"{function} ({variant}): {kind}"
        super().__init__(message + (f" on input {input}" if input else ""))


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
