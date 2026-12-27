"""Typed exceptions preserving the complete per-call C error record."""

from enum import IntEnum

from ._native import LIB, ErrorDetail


class Kind(IntEnum):
    """The error kinds of the C status (the low byte of the status), numbered as in the C API."""

    INVALID_INPUT = 1
    UNSUPPORTED = 2
    NO_VALUE = 3
    NO_CONVERGENCE = 4
    NULL_POINTER = 5
    PANIC = 6
    UNKNOWN_ERROR = 7


class EllipticModularError(Exception):
    """A C status, argument position and caller-owned detail record."""

    status: int
    kind: Kind
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status, self.kind = status, Kind(status & 255)
        self.kind_name = LIB.rm_elliptic_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(EllipticModularError, ValueError):
    """Invalid input to the C API."""


class UnsupportedError(EllipticModularError, ValueError):
    """Valid input outside the implemented domain."""


class NoValueError(EllipticModularError, ArithmeticError):
    """A result with no finite value."""


class NoConvergenceError(EllipticModularError, ArithmeticError):
    """A numerical iteration did not converge."""


class NullPointerError(EllipticModularError, ValueError):
    """A required C pointer is null."""


class PanicError(EllipticModularError, ArithmeticError):
    """The C boundary caught a panic."""


class UnknownError(EllipticModularError, Exception):
    """An unknown C failure."""


ERRORS = (
    InvalidInputError,
    UnsupportedError,
    NoValueError,
    NoConvergenceError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the corresponding exception on a nonzero status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
