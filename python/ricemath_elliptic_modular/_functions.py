"""Table-driven real complete-integral and Jacobi wrappers."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, TYPES, ErrorDetail


@dataclass(frozen=True)
class SnCnDn:
    """The Jacobi sn, cn and dn values of a single call."""

    sn: float
    cn: float
    dn: float


FUNCTIONS = {
    "ellipk": "m",
    "ellipe": "m",
    "carlson_rf": "x y z",
    "carlson_rd": "x y z",
    "carlson_rc": "x y",
    "ellipf": "phi m",
    "ellipe_incomplete": "phi m",
    "carlson_rj": "x y z p",
    "carlson_rg": "x y z",
    "ellippi": "n m",
    "ellippi_incomplete": "n phi m",
    "jacobi_sn_cn_dn": "u m",
    "jacobi_sn": "u m",
    "jacobi_cn": "u m",
    "jacobi_dn": "u m",
    "jacobi_sn_cn_dn_any_m": "u m",
    "jacobi_sn_any_m": "u m",
    "jacobi_cn_any_m": "u m",
    "jacobi_dn_any_m": "u m",
    "jacobi_am": "u m",
    "jacobi_arcsn": "x m",
    "jacobi_arccn": "x m",
    "jacobi_arcdn": "x m",
    "jacobi_epsilon": "u m",
    "jacobi_zeta": "u m",
}


def _make(name: str, parameters: str, suffix: str) -> Callable[..., float | SnCnDn]:
    triple = "sn_cn_dn" in name
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in parameters.split()
        ],
        return_annotation=SnCnDn if triple else float,
    )
    native = getattr(LIB, "rm_elliptic_" + name + suffix)

    def call(*args: float, **kwargs: float) -> float | SnCnDn:
        bound = signature.bind(*args, **kwargs)
        out, detail = TYPES[suffix]["triple" if triple else "real"](), ErrorDetail()
        check(native(*bound.arguments.values(), ct.byref(out), ct.byref(detail)), detail)
        return SnCnDn(out.sn, out.cn, out.dn) if triple else out.value

    call.__name__, call.__doc__ = (
        name + suffix,
        f"Compute {name}({', '.join(parameters.split())}) using the C library.",
    )
    call.__signature__ = signature
    return call


EXPORTED = {
    name + suffix: _make(name, args, suffix)
    for name, args in FUNCTIONS.items()
    for suffix in ("", "_f32")
}
globals().update(EXPORTED)
