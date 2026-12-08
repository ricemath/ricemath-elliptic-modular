"""Table-driven elliptic and modular wrappers over the C library."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter as Param
from inspect import Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES, ErrorDetail
from ._records import Reduced, SnCnDn, SnCnDnComplex, Theta
from ._table import EXTRA_ROWS, FUNCTIONS

__all__ = ["EXPORTED", "FUNCTIONS", "Reduced", "SnCnDn", "SnCnDnComplex", "Theta"]


# Append prototypes for the C exports added after the initial binding table.

for _suffix, _types in TYPES.items():
    _types["theta_quad"] = type(
        "Theta",
        (ct.Structure,),
        {"_fields_": [(f"theta{i}", _types["complex"]) for i in range(1, 5)]},
    )
    for _entry in EXTRA_ROWS.split(";"):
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
        # The real arguments convert first, then the complex ones, as in the pyo3 module; t(v)
        # raises TypeError for a non-number, as pyo3 does (not ctypes.ArgumentError).
        pairs = list(zip(bound.arguments.values(), inputs, strict=True))
        is_complex = [t is TYPES[suffix]["complex"] for _, t in pairs]
        reals = [None if c else t(v) for (v, t), c in zip(pairs, is_complex, strict=True)]
        values = [
            t(complex(v).real, complex(v).imag) if c else real
            for (v, t), c, real in zip(pairs, is_complex, reals, strict=True)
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
