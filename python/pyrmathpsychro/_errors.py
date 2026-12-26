# Copyright (c) 2026 ricemath contributors
"""Exception classes that the compiled module and the ctypes layer both raise."""


class LibraryNotFoundError(OSError):
    """The C library is in none of the places that the package looks."""


class PsychroError(Exception):
    """A failed call, with the native status and the offending input."""

    def __init__(
        self, status: int, kind: str, input_: str, name: str, variant: str
    ) -> None:
        """Retain the native and portable error metadata."""
        self.status, self.code, self.kind = status, status % 256, kind
        self.input = input_
        self.function, self.variant = name, variant
        message = f"{self.function} ({self.variant}): {kind}"
        super().__init__(message + (f" on input {input_}" if input_ else ""))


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

    __str__ = PsychroError.__str__


class UnknownVariantError(PsychroError, ValueError):
    """The requested unit system is unavailable."""


class LengthMismatchError(PsychroError, ValueError):
    """The buffers of a batch call do not have the same length."""

    def __init__(
        self, name: str, variant: str, argument: str, expected: int, found: int
    ) -> None:
        """Name the buffer, its length and the length of the first buffer."""
        super().__init__(102, "length_mismatch", "", name, variant)
        self.argument, self.expected, self.found = argument, expected, found
        self.args = (f"length of `{argument}` is {found}, expected {expected}",)


ERROR_TYPES = {
    "out_of_range": OutOfRangeError,
    "inconsistent_inputs": InconsistentInputsError,
    "no_convergence": NoConvergenceError,
    "non_finite": NonFiniteError,
}
