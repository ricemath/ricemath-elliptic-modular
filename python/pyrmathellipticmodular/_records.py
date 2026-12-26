"""Result records of the multi-value functions; shared by the ctypes layer and the pyo3 module."""

from dataclasses import dataclass, field


@dataclass(frozen=True)
class SnCnDn:
    """The Jacobi sn, cn and dn values of a single call."""

    sn: float
    cn: float
    dn: float


@dataclass(frozen=True)
class SnCnDnComplex:
    """The complex Jacobi sn, cn and dn values of a single call."""

    sn: complex
    cn: complex
    dn: complex


@dataclass(frozen=True)
class Theta:
    """The four Jacobi theta values of a single call."""

    theta1: complex
    theta2: complex
    theta3: complex
    theta4: complex


@dataclass(frozen=True)
class Reduced:
    """A reduced period ratio, its integer matrix, and the eta root exponent."""

    tau: complex
    a: int
    b: int
    c: int
    d: int
    eta_root: int


@dataclass(frozen=True)
class SnCnDnUncertain(SnCnDn):
    """The Jacobi sn, cn and dn of a call with uncertain inputs.

    A field is an uncertain number, or None when it is unavailable; ``unavailable`` maps the
    field name to the reason.
    """

    unavailable: dict[str, str] = field(default_factory=dict)
