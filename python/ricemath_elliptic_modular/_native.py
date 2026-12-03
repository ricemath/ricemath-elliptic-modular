"""C layouts, ordered prototypes and repository-local library discovery."""

import ctypes as ct
import os
import sys
from pathlib import Path

Real32 = ct.c_float


class LibraryNotFoundError(OSError):
    """The configured or repository-local shared library could not be loaded."""


class ErrorDetail(ct.Structure):
    """Caller-owned C error detail; valid number fields are selected by set."""

    _fields_ = (
        [("code", ct.c_int32), ("set", ct.c_uint32)]
        + [(n, ct.c_uint64) for n in ("expected", "found", "index")]
        + [(n, ct.c_double) for n in ("expected_value", "found_value")]
        + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]
    )


def _types(real: type) -> dict:
    complex_type = type("Complex", (ct.Structure,), {"_fields_": [(n, real) for n in ("re", "im")]})
    triple = type("Triple", (ct.Structure,), {"_fields_": [(n, real) for n in ("sn", "cn", "dn")]})
    complex_triple = type(
        "ComplexTriple",
        (ct.Structure,),
        {"_fields_": [(n, complex_type) for n in ("sn", "cn", "dn")]},
    )
    reduced = type(
        "Reduced",
        (ct.Structure,),
        {
            "_fields_": [("tau", complex_type)]
            + [(n, ct.c_int64) for n in ("a", "b", "c", "d")]
            + [("eta_root", ct.c_uint8)]
        },
    )
    return {
        "real": real,
        "complex": complex_type,
        "triple": triple,
        "complex_triple": complex_triple,
        "reduced": reduced,
        "r": ct.POINTER(reduced),
    }


TYPES = {"": _types(ct.c_double), "_f32": _types(ct.c_float)}

# C export order; inputs precede the output pointer and optional detail pointer.
PROTOTYPES = (
    ("ellipk", "real", "real"),
    ("ellipe", "real", "real"),
    ("nome", "real", "real"),
    ("parameter_from_nome", "real", "real"),
    ("jacobi_sn", "real real", "real"),
    ("jacobi_cn", "real real", "real"),
    ("jacobi_dn", "real real", "real"),
    ("jacobi_am", "real real", "real"),
    ("jacobi_sn_cn_dn", "real real", "triple"),
    ("jacobi_sn_complex", "complex real", "complex"),
    ("jacobi_cn_complex", "complex real", "complex"),
    ("jacobi_dn_complex", "complex real", "complex"),
    ("jacobi_sn_cn_dn_complex", "complex real", "complex_triple"),
    ("theta1", "complex complex", "complex"),
    ("theta2", "complex complex", "complex"),
    ("theta3", "complex complex", "complex"),
    ("theta4", "complex complex", "complex"),
    ("dedekind_eta", "complex", "complex"),
    ("eisenstein_e4", "complex", "complex"),
    ("eisenstein_e6", "complex", "complex"),
    ("modular_discriminant", "complex", "complex"),
    ("klein_j", "complex", "complex"),
    ("weierstrass_g2", "complex", "complex"),
    ("weierstrass_g3", "complex", "complex"),
    ("weierstrass_p", "complex complex", "complex"),
    ("weierstrass_p_prime", "complex complex", "complex"),
    ("reduce_tau", "complex", "reduced"),
    ("automorphy_factor", "r complex", "complex"),
    ("carlson_rf", "real real real", "real"),
    ("carlson_rd", "real real real", "real"),
    ("carlson_rc", "real real", "real"),
    ("ellipf", "real real", "real"),
    ("ellipe_incomplete", "real real", "real"),
    ("carlson_rj", "real real real real", "real"),
    ("carlson_rg", "real real real", "real"),
    ("ellippi", "real real", "real"),
    ("ellippi_incomplete", "real real real", "real"),
    ("jacobi_sn_cn_dn_any_m", "real real", "triple"),
    ("jacobi_sn_any_m", "real real", "real"),
    ("jacobi_cn_any_m", "real real", "real"),
    ("jacobi_dn_any_m", "real real", "real"),
    ("jacobi_arcsn", "real real", "real"),
    ("jacobi_arccn", "real real", "real"),
    ("jacobi_arcdn", "real real", "real"),
    ("jacobi_epsilon", "real real", "real"),
    ("jacobi_zeta", "real real", "real"),
)
FIXED = {
    "theta_q_max": (ct.c_double, []),
    "reduce_max_steps": (ct.c_size_t, []),
    "error_kind": (ct.c_int32, [ct.c_int32]),
    "error_kind_name": (ct.c_char_p, [ct.c_int32]),
    "version": (ct.c_char_p, []),
}


def load() -> ct.CDLL:
    """Load the explicit path, or the platform library beneath the repository root."""
    filename = {
        "darwin": "libricemath_elliptic_modular_capi.dylib",
        "win32": "ricemath_elliptic_modular_capi.dll",
    }.get(sys.platform, "libricemath_elliptic_modular_capi.so")
    fallback = Path(__file__).resolve().parents[2] / "target/release" / filename
    configured = os.environ.get("RICEMATH_ELLIPTIC_MODULAR_LIB")
    try:
        library = ct.CDLL(str(Path(configured).resolve() if configured else fallback))
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_ELLIPTIC_MODULAR_LIB={configured!r}; "
            f"repository default: {fallback}"
        )
        raise LibraryNotFoundError(message) from error
    for name, inputs, output in PROTOTYPES:
        for suffix, types in TYPES.items():
            function = getattr(library, "rm_elliptic_" + name + suffix)
            function.restype = ct.c_int32
            function.argtypes = [types[k] for k in inputs.split()] + [
                ct.POINTER(types[output]),
                ct.POINTER(ErrorDetail),
            ]
    for name, (result, args) in FIXED.items():
        function = getattr(library, "rm_elliptic_" + name)
        function.restype, function.argtypes = result, args
    return library


LIB = load()
