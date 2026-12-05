"""Elliptic integrals and Jacobi functions over the stateless C library."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_elliptic_version().decode()
__all__: list[str]
_exports = (
    {
        "EllipticModularError": _errors.EllipticModularError,
        "Kind": _errors.Kind,
        "LibraryNotFoundError": _native.LibraryNotFoundError,
        "SnCnDn": _functions.SnCnDn,
        "SnCnDnComplex": _functions.SnCnDnComplex,
        "Theta": _functions.Theta,
        "Reduced": _functions.Reduced,
    }
    | {e.__name__: e for e in _errors.ERRORS}
    | _functions.EXPORTED
)
globals().update(_exports, __all__=list(_exports))
