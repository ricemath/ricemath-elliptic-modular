"""Elliptic curves over a prime field, Frobenius traces and L-series (ctypes over the C library).

A point is ``None`` (the point at infinity) or a tuple ``(x, y)`` of whole numbers.
"""

import ctypes as ct

from ._errors import check
from ._native import LIB, ErrorDetail

__all__ = [
    "curve_add", "curve_discriminant", "curve_double", "curve_is_on_curve", "curve_is_prime",
    "curve_j_invariant", "curve_j_invariant_fraction", "curve_neg", "curve_point_count",
    "curve_point_count_bsgs", "curve_point_count_legendre", "curve_point_count_work_len",
    "curve_scalar_mul", "euler_factor", "frobenius_trace", "l_coefficients", "l_series",
    "l_value_at_1", "sato_tate_angle",
]  # fmt: skip


class _I128(ct.Structure):
    _fields_ = [("lo", ct.c_uint64), ("hi", ct.c_int64)]


class _Fraction(ct.Structure):
    _fields_ = [("num", _I128), ("den", _I128)]


class _Point(ct.Structure):
    _fields_ = [("infinity", ct.c_int32), ("x", ct.c_uint64), ("y", ct.c_uint64)]


class _LValue(ct.Structure):
    _fields_ = [("value", ct.c_double), ("tail_bound", ct.c_double)]


_i64, _u64, _f64 = ct.c_int64, ct.c_uint64, ct.c_double
_P = ct.POINTER
_D = _P(ErrorDetail)
_SIGNATURES = {
    "curve_discriminant": [_i64, _i64, _P(_I128)],
    "curve_j_invariant": [_i64, _i64, _P(_f64)],
    "curve_j_invariant_fraction": [_i64, _i64, _P(_Fraction)],
    "curve_is_on_curve": [_i64, _i64, _u64, _Point, _P(ct.c_int32)],
    "curve_neg": [_i64, _i64, _u64, _Point, _P(_Point)],
    "curve_add": [_i64, _i64, _u64, _Point, _Point, _P(_Point)],
    "curve_double": [_i64, _i64, _u64, _Point, _P(_Point)],
    "curve_scalar_mul": [_i64, _i64, _u64, _Point, _u64, _P(_Point)],
    "curve_point_count": [_i64, _i64, _u64, _P(_u64), ct.c_size_t, _P(_u64)],
    "curve_point_count_legendre": [_i64, _i64, _u64, _P(_u64)],
    "curve_point_count_bsgs": [_i64, _i64, _u64, _P(_u64), ct.c_size_t, _P(_u64)],
    "frobenius_trace": [_u64, _u64, _P(_i64)],
    "sato_tate_angle": [_i64, _u64, _P(_f64)],
    "euler_factor": [_i64, _u64, ct.c_int32, _f64, _P(_f64)],
    "l_coefficients": [_P(_i64), _P(ct.c_uint8), ct.c_size_t, _P(_i64), ct.c_size_t],
    "l_series": [_P(_i64), ct.c_size_t, _f64, _P(_LValue)],
    "l_value_at_1": [_P(_i64), ct.c_size_t, _u64, ct.c_int32, _P(_LValue)],
}


def _bind(name: str, res: type, args: list) -> None:
    fn = getattr(LIB, "rm_elliptic_" + name)
    for attr, value in ("restype", res), ("argtypes", args):
        setattr(fn, attr, value)


for _name, _args in _SIGNATURES.items():
    _bind(_name, ct.c_int32, [*_args, _D])
_bind("curve_point_count_work_len", ct.c_size_t, [_u64])
_bind("curve_is_prime", ct.c_int32, [_u64])


def _call(name: str, *args: object) -> None:
    detail = ErrorDetail()
    check(getattr(LIB, "rm_elliptic_" + name)(*args, ct.byref(detail)), detail)


def _pt(point: tuple[int, int] | None) -> _Point:
    return _Point(1, 0, 0) if point is None else _Point(0, point[0], point[1])


def _from(point: _Point) -> tuple[int, int] | None:
    return None if point.infinity else (point.x, point.y)


def _i128(v: _I128) -> int:
    return v.hi * (1 << 64) + v.lo


def curve_discriminant(a: int, b: int) -> int:
    """Exact discriminant ``-16 (4 a^3 + 27 b^2)`` of ``y^2 = x^3 + a x + b``."""
    out = _I128()
    _call("curve_discriminant", a, b, ct.byref(out))
    return _i128(out)


def curve_j_invariant(a: int, b: int) -> float:
    """Return the j-invariant as a float."""
    out = ct.c_double()
    _call("curve_j_invariant", a, b, ct.byref(out))
    return out.value


def curve_j_invariant_fraction(a: int, b: int) -> tuple[int, int]:
    """Return the j-invariant as a reduced fraction ``(numerator, denominator)``."""
    out = _Fraction()
    _call("curve_j_invariant_fraction", a, b, ct.byref(out))
    return _i128(out.num), _i128(out.den)


def curve_is_on_curve(a: int, b: int, p: int, point: tuple[int, int] | None) -> bool:
    """Return True when the point is on the curve over ``F_p``."""
    out = ct.c_int32()
    _call("curve_is_on_curve", a, b, p, _pt(point), ct.byref(out))
    return bool(out.value)


def _unary(
    name: str, a: int, b: int, p: int, point: tuple[int, int] | None
) -> tuple[int, int] | None:
    out = _Point()
    _call(name, a, b, p, _pt(point), ct.byref(out))
    return _from(out)


def curve_neg(a: int, b: int, p: int, point: tuple[int, int] | None) -> tuple[int, int] | None:
    """Return the negative of a point."""
    return _unary("curve_neg", a, b, p, point)


def curve_double(a: int, b: int, p: int, point: tuple[int, int] | None) -> tuple[int, int] | None:
    """Twice a point."""
    return _unary("curve_double", a, b, p, point)


def curve_add(
    a: int, b: int, p: int, p1: tuple[int, int] | None, p2: tuple[int, int] | None
) -> tuple[int, int] | None:
    """Return the sum of two points."""
    out = _Point()
    _call("curve_add", a, b, p, _pt(p1), _pt(p2), ct.byref(out))
    return _from(out)


def curve_scalar_mul(
    a: int, b: int, p: int, point: tuple[int, int] | None, k: int
) -> tuple[int, int] | None:
    """Return the point ``k P``."""
    out = _Point()
    _call("curve_scalar_mul", a, b, p, _pt(point), k, ct.byref(out))
    return _from(out)


def curve_point_count_work_len(p: int) -> int:
    """Return the number of work values that the point count needs."""
    return int(LIB.rm_elliptic_curve_point_count_work_len(p))


def curve_is_prime(n: int) -> bool:
    """Return True when ``n`` is prime."""
    return bool(LIB.rm_elliptic_curve_is_prime(n))


def _count(name: str, a: int, b: int, p: int, *, work: bool) -> int:
    out = ct.c_uint64()
    if not work:
        _call(name, a, b, p, ct.byref(out))
        return out.value
    buffer = (ct.c_uint64 * max(curve_point_count_work_len(p), 1))()
    _call(name, a, b, p, buffer, len(buffer), ct.byref(out))
    return out.value


def curve_point_count(a: int, b: int, p: int) -> int:
    """Count the points over ``F_p`` (Legendre sum or baby steps and giant steps)."""
    return _count("curve_point_count", a, b, p, work=True)


def curve_point_count_legendre(a: int, b: int, p: int) -> int:
    """Count the points over ``F_p`` by the Legendre sum (small ``p``)."""
    return _count("curve_point_count_legendre", a, b, p, work=False)


def curve_point_count_bsgs(a: int, b: int, p: int) -> int:
    """Count the points over ``F_p`` by baby steps and giant steps."""
    return _count("curve_point_count_bsgs", a, b, p, work=True)


def frobenius_trace(p: int, count: int) -> int:
    """``p + 1 - count``, with the Hasse bound checked."""
    out = ct.c_int64()
    _call("frobenius_trace", p, count, ct.byref(out))
    return out.value


def sato_tate_angle(a_p: int, p: int) -> float:
    """``acos(a_p / (2 sqrt p))``."""
    out = ct.c_double()
    _call("sato_tate_angle", a_p, p, ct.byref(out))
    return out.value


def euler_factor(a_p: int, p: int, good: int, s: float) -> float:
    """Return the Euler factor at ``s``."""
    out = ct.c_double()
    _call("euler_factor", a_p, p, good, s, ct.byref(out))
    return out.value


def l_coefficients(ap: list[int], bad: list[bool]) -> list[int]:
    """Return the coefficients ``a(1)`` to ``a(n)``; ``ap`` and ``bad`` have one entry per ``n``."""
    n = len(ap)
    if len(bad) != n:
        msg = "ap and bad need the same length"
        raise ValueError(msg)
    out = (ct.c_int64 * n)()
    _call(
        "l_coefficients",
        (ct.c_int64 * n)(*ap),
        (ct.c_uint8 * n)(*[int(x) for x in bad]),
        n,
        out,
        n,
    )
    return list(out)


def l_series(coeffs: list[int], s: float) -> tuple[float, float]:
    """Return the sum and a bound of the rest: ``(value, tail_bound)``."""
    out = _LValue()
    n = len(coeffs)
    _call("l_series", (ct.c_int64 * n)(*coeffs), n, s, ct.byref(out))
    return out.value, out.tail_bound


def l_value_at_1(coeffs: list[int], conductor: int, root_number: int) -> tuple[float, float]:
    """Return the value at 1: ``(value, tail_bound)``."""
    out = _LValue()
    n = len(coeffs)
    _call(
        "l_value_at_1",
        (ct.c_int64 * n)(*coeffs),
        n,
        conductor,
        root_number,
        ct.byref(out),
    )
    return out.value, out.tail_bound
