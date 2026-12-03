"""Typed exceptions preserving the complete per-call C error record."""

from enum import IntEnum

from ._native import LIB, ErrorDetail

Kind = IntEnum(
    "Kind", "INVALID_INPUT UNSUPPORTED NO_VALUE NO_CONVERGENCE NULL_POINTER PANIC UNKNOWN_ERROR"
)


class EllipticModularError(Exception):
    """A C status, argument position and caller-owned detail record."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        self.status, self.kind = status, Kind(status & 255)
        self.kind_name = LIB.rm_elliptic_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


InvalidInputError = type(
    "InvalidInputError", (EllipticModularError, ValueError), {"__doc__": "Invalid input."}
)
UnsupportedError = type(
    "UnsupportedError", (EllipticModularError, ValueError), {"__doc__": "Unsupported input."}
)
NoValueError = type(
    "NoValueError", (EllipticModularError, ArithmeticError), {"__doc__": "No finite value."}
)
NoConvergenceError = type(
    "NoConvergenceError", (EllipticModularError, ArithmeticError), {"__doc__": "Iteration failed."}
)
NullPointerError = type(
    "NullPointerError", (EllipticModularError, ValueError), {"__doc__": "Null C pointer."}
)
PanicError = type(
    "PanicError", (EllipticModularError, ArithmeticError), {"__doc__": "C boundary panic."}
)
UnknownError = type("UnknownError", (EllipticModularError,), {"__doc__": "Unknown C error."})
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
