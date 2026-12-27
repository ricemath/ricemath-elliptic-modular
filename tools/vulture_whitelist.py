"""Vulture whitelist: public API names that are used by users and by the C status mapping, not dead code.

Each line names a public member of python/pyrmathellipticmodular/_errors.py that no code in the
package reads by name. They are kept because removing or renaming them would change the public API.
"""

from pyrmathellipticmodular._errors import EllipticModularError, Kind

# Kind members: the error kinds numbered as in the C API (public enum members).
Kind.INVALID_INPUT  # the status low byte 1
Kind.UNSUPPORTED  # the status low byte 2
Kind.NO_VALUE  # the status low byte 3
Kind.NO_CONVERGENCE  # the status low byte 4
Kind.NULL_POINTER  # the status low byte 5
Kind.PANIC  # the status low byte 6
Kind.UNKNOWN_ERROR  # the status low byte 7

# Public attribute of every exception: the argument position, or None when the status has none.
EllipticModularError.position  # public attribute, set in __init__
EllipticModularError.kind  # public attribute, set in __init__
