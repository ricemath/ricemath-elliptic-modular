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


_NAMES = (
    "InvalidInputError UnsupportedError NoValueError NoConvergenceError "
    "NullPointerError PanicError UnknownError"
)
_BASES = (
    ValueError,
    ValueError,
    ArithmeticError,
    ArithmeticError,
    ValueError,
    ArithmeticError,
    Exception,
)
ERRORS = tuple(
    type(n, (EllipticModularError, b), {"__doc__": n})
    for n, b in zip(_NAMES.split(), _BASES, strict=True)
)
globals().update({e.__name__: e for e in ERRORS})


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the corresponding exception on a nonzero status."""
    if code:
        raise ERRORS[(code & 255) - 1](code, detail)
