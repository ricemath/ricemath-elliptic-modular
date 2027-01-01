"""Select number forms without importing numpy or changing plain float calls."""

import ctypes as ct
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps

from ._errors import check
from ._native import LIB, ErrorDetail
from ._number_forms_data import FORMS


def _is_float32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _rounded(value: int | Fraction) -> float:
    if isinstance(value, int) and abs(value) > 2**53:
        message = "integer above 2^53 cannot enter a rounded ratio form exactly"
        raise ValueError(message)
    if isinstance(value, Fraction) and value.denominator == 1 and abs(value.numerator) > 2**53:
        message = "whole fraction above 2^53 cannot enter a rounded ratio form exactly"
        raise ValueError(message)
    return float(value)


def _wrap(plain: Callable, single: Callable | None, reals: tuple[str, ...]) -> Callable:
    signature = inspect.signature(plain)

    @wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [bound.arguments[name] for name in reals]
        if any(isinstance(v, bool) for v in values):
            message = "bool is not a real number argument"
            raise TypeError(message)
        if single is not None and values and all(_is_float32(v) for v in values):
            return single(*bound.args, **bound.kwargs)
        for name, value in zip(reals, values, strict=True):
            if isinstance(value, (int, Fraction)):
                bound.arguments[name] = _rounded(value)
        return plain(*bound.args, **bound.kwargs)

    dispatch.__signature__ = signature
    return dispatch


def _single(plain: Callable, reals: tuple[str, ...]) -> Callable:
    signature = inspect.signature(plain)

    @wraps(plain)
    def checked(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        for name in reals:
            value = bound.arguments[name]
            if isinstance(value, bool):
                message = "bool is not a real number argument"
                raise TypeError(message)
            if isinstance(value, (int, Fraction)):
                value = _rounded(value)
            if isinstance(value, (int, float)) or _is_float32(value):
                value = float(value)
                if math.isfinite(value) and abs(value) > float.fromhex("0x1.fffffep127"):
                    message = "real argument exceeds the finite f32 range"
                    raise OverflowError(message)
            bound.arguments[name] = value
        return plain(*bound.args, **bound.kwargs)

    checked.__signature__ = signature
    return checked


def _install(exports: dict[str, object]) -> None:
    for name, form in FORMS.items():
        if not form["real"]:
            continue
        single = exports.get(name + "_f32") if form["f32"] != "-" else None
        if name == "euler_factor":
            single = _euler_single
        if single is not None:
            single = _single(single, form["real"])
            if name + "_f32" in exports:
                exports[name + "_f32"] = single
        exports[name] = _wrap(exports[name], single, form["real"])


def _euler_single(a_p: int, p: int, good: int, s: float) -> float:
    native = LIB.rm_elliptic_euler_factor_f32
    native.restype = ct.c_int32
    native.argtypes = [
        ct.c_int64,
        ct.c_uint64,
        ct.c_int32,
        ct.c_float,
        ct.POINTER(ct.c_float),
        ct.POINTER(ErrorDetail),
    ]
    out = ct.c_float()
    detail = ErrorDetail()
    check(native(a_p, p, good, s, ct.byref(out), ct.byref(detail)), detail)
    return out.value
