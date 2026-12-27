"""Vulture whitelist: public API names that are used by users and by the C status mapping, not dead code.

Each name below is a public member of python/pyrmathellipticmodular/_errors.py that no code in the
package reads by name. They are kept because removing or renaming them would change the public API.
"""

import sys

sys.path.insert(0, "python")

# pyright cannot see the sys.path insert above; the package is found at run time.
from pyrmathellipticmodular._errors import EllipticModularError, Kind  # pyright: ignore[reportMissingImports]

# Kind members: the error kinds numbered as in the C API (public enum members).
# Status low byte 1 .. 7, in order.
KIND_MEMBERS = (
    Kind.INVALID_INPUT,
    Kind.UNSUPPORTED,
    Kind.NO_VALUE,
    Kind.NO_CONVERGENCE,
    Kind.NULL_POINTER,
    Kind.PANIC,
    Kind.UNKNOWN_ERROR,
)

# Public attributes of every exception: the argument position, or None when the status has none.
EXCEPTION_ATTRIBUTES = (
    EllipticModularError.position,  # public attribute, set in __init__
    EllipticModularError.kind,  # public attribute, set in __init__
)
