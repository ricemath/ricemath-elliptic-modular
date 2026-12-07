"""Table-driven elliptic and modular wrappers over the C library."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter as Param
from inspect import Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES, ErrorDetail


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


# Append prototypes for the C exports added after the initial binding table.
_EXTRA_ROWS = """
eisenstein_e2:tau;theta1_prime:z,q;theta2_prime:z,q;theta3_prime:z,q;
theta4_prime:z,q;theta_tau:z,tau;weierstrass_zeta:z,tau;weierstrass_sigma:z,tau;
"""
for _suffix, _types in TYPES.items():
    _types["theta_quad"] = type(
        "Theta",
        (ct.Structure,),
        {"_fields_": [(f"theta{i}", _types["complex"]) for i in range(1, 5)]},
    )
    for _entry in _EXTRA_ROWS.split(";"):
        if not _entry.strip():
            continue
        _name, _args = _entry.strip().split(":")
        _output = "theta_quad" if _name == "theta_tau" else "complex"
        _prototype = (
            "rm_elliptic_" + _name + _suffix,
            ct.c_int32,
            [_types["complex"] for _ in _args.split(",")]
            + [ct.POINTER(_types[_output]), ct.POINTER(ErrorDetail)],
        )
        PROTOTYPES.append(_prototype)
        _native = getattr(LIB, _prototype[0])
        _native.restype, _native.argtypes = _prototype[1:]


_FUNCTION_ROWS = """
ellipk:m;ellipe:m;carlson_rf:x,y,z;carlson_rd:x,y,z;carlson_rc:x,y;ellipf:phi,m;
ellipe_incomplete:phi,m;carlson_rj:x,y,z,p;carlson_rg:x,y,z;ellippi:n,m;
ellippi_incomplete:n,phi,m;jacobi_sn_cn_dn:u,m;jacobi_sn:u,m;jacobi_cn:u,m;jacobi_dn:u,m;
jacobi_sn_cn_dn_any_m:u,m;jacobi_sn_any_m:u,m;jacobi_cn_any_m:u,m;jacobi_dn_any_m:u,m;
jacobi_am:u,m;jacobi_arcsn:x,m;jacobi_arccn:x,m;jacobi_arcdn:x,m;jacobi_epsilon:u,m;
jacobi_zeta:u,m;
jacobi_sn_cn_dn_complex:z,m;jacobi_sn_complex:z,m;jacobi_cn_complex:z,m;
jacobi_dn_complex:z,m;reduce_tau:tau;dedekind_eta:tau;nome:m;parameter_from_nome:q;
theta1:z,q;theta2:z,q;theta3:z,q;theta4:z,q;eisenstein_e4:tau;eisenstein_e6:tau;
modular_discriminant:tau;klein_j:tau;weierstrass_g2:tau;weierstrass_g3:tau;
weierstrass_p:z,tau;weierstrass_p_prime:z,tau;
"""
FUNCTIONS = {
    name: args.replace(",", " ")
    for entry in (_FUNCTION_ROWS + _EXTRA_ROWS).split(";")
    if entry.strip()
    for name, args in (entry.strip().split(":"),)
}


def _make(name: str, parameters: str, suffix: str) -> Callable:
    native = getattr(LIB, "rm_elliptic_" + name + suffix)
    inputs, output = native.argtypes[:-2], native.argtypes[-2]._type_
    records = {
        "triple": SnCnDn,
        "complex_triple": SnCnDnComplex,
        "theta_quad": Theta,
        "reduced": Reduced,
    }
    kind = next(k for k, v in TYPES[suffix].items() if v is output)
    result_type = records.get(kind, complex if kind == "complex" else float)
    params = [
        Param(
            p,
            Param.POSITIONAL_OR_KEYWORD,
            annotation=complex if t is TYPES[suffix]["complex"] else float,
        )
        for p, t in zip(parameters.split(), inputs, strict=True)
    ]
    signature = Signature(params, return_annotation=result_type)

    def call(*args: complex, **kwargs: complex) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [
            t(complex(v).real, complex(v).imag) if t is TYPES[suffix]["complex"] else v
            for v, t in zip(bound.arguments.values(), inputs, strict=True)
        ]
        out, detail = output(), ErrorDetail()
        check(native(*values, ct.byref(out), ct.byref(detail)), detail)
        if kind == "real":
            return out.value
        if kind == "complex":
            return complex(out.re, out.im)
        fields = [getattr(out, field) for field, _ in out._fields_]
        return result_type(*(complex(v.re, v.im) if hasattr(v, "re") else v for v in fields))

    call.__name__ = name + suffix
    call.__doc__ = f"Compute {name}({parameters}) using the C library."
    call.__signature__ = signature
    return call


EXPORTED = {
    name + suffix: _make(name, args, suffix)
    for name, args in FUNCTIONS.items()
    for suffix in ("", "_f32")
}
globals().update(EXPORTED)
