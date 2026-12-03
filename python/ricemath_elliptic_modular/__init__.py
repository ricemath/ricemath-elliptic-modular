"""Elliptic integrals and Jacobi functions over the stateless C library."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_elliptic_version().decode()
_public_names = (
    ["EllipticModularError", "Kind", "LibraryNotFoundError", "SnCnDn"]
    + [e.__name__ for e in _errors.ERRORS]
    + list(_functions.EXPORTED)
)
globals().update(
    {n: getattr(_errors, n) for n in _public_names[:2]}
    | {e.__name__: e for e in _errors.ERRORS}
    | _functions.EXPORTED
)
LibraryNotFoundError = _native.LibraryNotFoundError
SnCnDn = _functions.SnCnDn

__all__ = _public_names
