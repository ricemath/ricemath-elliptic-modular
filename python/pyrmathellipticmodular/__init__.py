"""Elliptic integrals and Jacobi functions over the stateless Rust library.

The functions come from the pyo3 module ``_native_pyo3`` when it is importable, else from the
ctypes layer over the C library. Both have the same names, signatures and error classes.
"""

import importlib
from collections.abc import Callable

from . import _batch, _curve, _records, _table, _uncertain
from ._number_forms import _install

_RECORDS = {
    "SnCnDn": _records.SnCnDn,
    "SnCnDnComplex": _records.SnCnDnComplex,
    "Theta": _records.Theta,
    "Reduced": _records.Reduced,
    "SnCnDnUncertain": _records.SnCnDnUncertain,
    "NearLimitWarning": _uncertain.NearLimitWarning,
    "UncertainError": _uncertain.UncertainError,
    "BadStdDevError": _uncertain.BadStdDevError,
    "BadCorrelationError": _uncertain.BadCorrelationError,
    "UnavailableError": _uncertain.UnavailableError,
}
__all__: list[str]
_exports: dict[str, Callable]
try:
    _backend = importlib.import_module("._native_pyo3", __name__)
except ImportError:
    _backend = None

if _backend is not None:

    class LibraryNotFoundError(OSError):
        """The C library could not be found or loaded (not raised by the pyo3 module)."""

    from ._table import FUNCTIONS as _FUNCTIONS

    __version__ = _backend.__version__
    _exports = (
        {
            "EllipticModularError": _backend.EllipticModularError,
            "Kind": _backend.Kind,
            "LibraryNotFoundError": LibraryNotFoundError,
        }
        | _RECORDS
        | {e.__name__: e for e in _backend.ERRORS}
        | {
            name + suffix: getattr(_backend, name + suffix)
            for name in _FUNCTIONS
            for suffix in ("", "_f32")
        }
    )
else:
    from . import _errors, _functions, _native

    __version__ = _native.LIB.rm_elliptic_version().decode()
    _exports = (
        {
            "EllipticModularError": _errors.EllipticModularError,
            "Kind": _errors.Kind,
            "LibraryNotFoundError": _native.LibraryNotFoundError,
        }
        | _RECORDS
        | {e.__name__: e for e in _errors.ERRORS}
        | _functions.EXPORTED
    )
_exports = _exports | {name: getattr(_curve, name) for name in _curve.__all__}
_install(_exports)
for _name in _uncertain.SCOPE:  # the uncertain path runs only after the plain call raised TypeError
    for _suffix in ("",):
        _exports[_name] = _uncertain.wrap(_name, _exports[_name], _table.FUNCTIONS[_name].split())

_exports |= {name: getattr(_batch, name) for name in _batch.__all__}
globals().update(_exports, __all__=list(_exports))
