"""C layouts, ordered prototypes and shared-library discovery."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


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


def _record(name: str, fields: list) -> type:
    return type(name, (ct.Structure,), {"_fields_": fields})


def _types(real: type) -> dict:
    c = _record("Complex", [(n, real) for n in ("re", "im")])
    t = _record("Triple", [(n, real) for n in ("sn", "cn", "dn")])
    j = _record("ComplexTriple", [(n, c) for n in ("sn", "cn", "dn")])
    fields = [("tau", c)] + [(n, ct.c_int64) for n in ("a", "b", "c", "d")]
    d = _record("Reduced", [*fields, ("eta_root", ct.c_uint8)])
    return {
        "real": real,
        "complex": c,
        "triple": t,
        "complex_triple": j,
        "reduced": d,
        "r": ct.POINTER(d),
    }


TYPES = {"": _types(ct.c_double), "_f32": _types(ct.c_float)}

# C export order; inputs precede the output pointer and optional detail pointer.
_EXPORT_ROWS = """
ellipk:real:real;ellipe:real:real;nome:real:real;parameter_from_nome:real:real;
jacobi_sn:real,real:real;jacobi_cn:real,real:real;jacobi_dn:real,real:real;
jacobi_am:real,real:real;jacobi_sn_cn_dn:real,real:triple;
jacobi_sn_complex:complex,real:complex;jacobi_cn_complex:complex,real:complex;
jacobi_dn_complex:complex,real:complex;jacobi_sn_cn_dn_complex:complex,real:complex_triple;
theta1:complex,complex:complex;theta2:complex,complex:complex;theta3:complex,complex:complex;
theta4:complex,complex:complex;dedekind_eta:complex:complex;eisenstein_e4:complex:complex;
eisenstein_e6:complex:complex;modular_discriminant:complex:complex;klein_j:complex:complex;
weierstrass_g2:complex:complex;weierstrass_g3:complex:complex;
weierstrass_p:complex,complex:complex;weierstrass_p_prime:complex,complex:complex;
reduce_tau:complex:reduced;automorphy_factor:r,complex:complex;carlson_rf:real,real,real:real;
carlson_rd:real,real,real:real;carlson_rc:real,real:real;ellipf:real,real:real;
ellipe_incomplete:real,real:real;carlson_rj:real,real,real,real:real;
carlson_rg:real,real,real:real;ellippi:real,real:real;ellippi_incomplete:real,real,real:real;
jacobi_sn_cn_dn_any_m:real,real:triple;jacobi_sn_any_m:real,real:real;
jacobi_cn_any_m:real,real:real;jacobi_dn_any_m:real,real:real;jacobi_arcsn:real,real:real;
jacobi_arccn:real,real:real;jacobi_arcdn:real,real:real;jacobi_epsilon:real,real:real;
jacobi_zeta:real,real:real;
"""
_EXPORTS = tuple(
    (name, inputs.replace(",", " "), output)
    for entry in _EXPORT_ROWS.split(";")
    if entry.strip()
    for name, inputs, output in (entry.strip().split(":"),)
)
PROTOTYPES = [
    (
        "rm_elliptic_" + name + suffix,
        ct.c_int32,
        [types[k] for k in inputs.split()] + [ct.POINTER(types[output]), ct.POINTER(ErrorDetail)],
    )
    for name, inputs, output in _EXPORTS
    for suffix, types in TYPES.items()
] + [
    ("rm_elliptic_" + name, result, args)
    for name, result, args in (
        ("theta_q_max", ct.c_double, []),
        ("reduce_max_steps", ct.c_size_t, []),
        ("error_kind", ct.c_int32, [ct.c_int32]),
        ("error_kind_name", ct.c_char_p, [ct.c_int32]),
        ("version", ct.c_char_p, []),
    )
]


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load the explicit path, else ``_lib``, else the repository build, else the pyo3 module file.

    An explicit ``RICEMATH_ELLIPTIC_MODULAR_LIB`` replaces the defaults. Without it, the library
    in ``_lib/`` beside this module (installed wheel) comes first, then ``target/release/``
    beneath the repository root. The last step is the file of the pyo3 module, which keeps the
    C functions (a source package has no ``_lib/``); it is found without an import.
    """
    filename = {
        "darwin": "libricemath_elliptic_modular_capi.dylib",
        "win32": "ricemath_elliptic_modular_capi.dll",
    }.get(sys.platform, "libricemath_elliptic_modular_capi.so")
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    fallback = Path(__file__).resolve().parents[2] / "target/release" / filename
    module = _module_file()
    configured = os.environ.get("RICEMATH_ELLIPTIC_MODULAR_LIB")
    if configured:
        candidates = [Path(configured).resolve()]
    else:
        found = [
            path for path in (bundled, fallback, module) if path is not None and path.is_file()
        ]
        candidates = found or [fallback]
    try:
        library = ct.CDLL(str(candidates[0]))
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_ELLIPTIC_MODULAR_LIB={configured!r}; "
            f"installed wheel library: {bundled}; repository default: {fallback}; "
            f"pyo3 module file: {module}"
        )
        raise LibraryNotFoundError(message) from error
    for name, result, args in PROTOTYPES:
        function = getattr(library, name)
        function.restype, function.argtypes = result, args
    return library


LIB = load()
