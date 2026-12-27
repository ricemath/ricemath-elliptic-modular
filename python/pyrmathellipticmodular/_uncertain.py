"""Numbers with an uncertainty for the real-input functions (duck typing, no dependency).

An uncertain number is any object with the attributes ``nominal`` and ``std_dev``. The plain
call is tried first; this module runs only after the plain call raised ``TypeError``. The value
has the bits of the plain call; the uncertainty is added with the operators of the caller's
objects: ``value + sum(g[i] * (x[i] - x[i].nominal))``. The C library gives the gradient g, the
warnings and the unavailable outputs (the ``_propagate`` functions).
"""

import ctypes as ct
import functools
import importlib
import math
import warnings
from collections.abc import Callable
from typing import Any, cast

from ._records import SnCnDn, SnCnDnUncertain

# Functions of docs/uncertainty-scope.md that are in scope, with the number of outputs.
SCOPE = [
    "ellipk",
    "ellipe",
    "nome",
    "parameter_from_nome",
    "jacobi_sn",
    "jacobi_cn",
    "jacobi_dn",
    "jacobi_am",
    "jacobi_sn_cn_dn",
    "carlson_rf",
    "carlson_rd",
    "carlson_rc",
    "ellipf",
    "ellipe_incomplete",
    "carlson_rj",
    "carlson_rg",
    "ellippi",
    "ellippi_incomplete",
    "jacobi_sn_cn_dn_any_m",
    "jacobi_sn_any_m",
    "jacobi_cn_any_m",
    "jacobi_dn_any_m",
    "jacobi_arcsn",
    "jacobi_arccn",
    "jacobi_arcdn",
    "jacobi_epsilon",
    "jacobi_zeta",
]
_FIELDS = ("sn", "cn", "dn")
_NEAR_LIMIT, _UNAVAILABLE = 1, 2
_BAD_STD_DEV, _BAD_CORRELATION, _NO_OUTPUT = 8, 9, 10


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of the end of its range (result is valid)."""


class UncertainError(ValueError):
    """An error of an uncertain call: bad std_dev, bad correlation or no available output."""

    kind_name: str
    name: str
    reason: str

    def __init__(self, kind_name: str, name: str, reason: str) -> None:
        self.kind_name, self.name, self.reason = kind_name, name, reason
        super().__init__(f"{kind_name}: {name}: {reason}")


class BadStdDevError(UncertainError):
    """A std_dev that is negative, infinite or NaN."""


class BadCorrelationError(UncertainError):
    """A correlation matrix that is not valid."""


class UnavailableError(UncertainError, ArithmeticError):
    """No output has an uncertain value (a jump of every output)."""


def is_uncertain(x: object) -> bool:
    """Return True when x has the number attributes ``nominal`` and ``std_dev``."""
    return hasattr(x, "nominal") and hasattr(x, "std_dev")


def _correlation(xs: list, sds: list[float]) -> list[float] | None:
    """Return the row-major correlation matrix, or None for the identity."""
    n = len(xs)
    corr = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    linked = False
    for i in range(n):
        for j in range(i + 1, n):
            if not (is_uncertain(xs[i]) and is_uncertain(xs[j])) or sds[i] * sds[j] == 0.0:
                continue
            r = 0.0
            if xs[i] is xs[j]:
                r = 1.0
            else:
                cov = getattr(type(xs[i]), "covariance", None)
                if callable(cov):
                    r = max(
                        -1.0, min(1.0, float(cast("Any", cov(xs[i], xs[j]))) / (sds[i] * sds[j]))
                    )
            if r != 0.0:
                corr[i * n + j] = corr[j * n + i] = r
                linked = True
    return corr if linked else None


def _propagate(
    name: str, nominals: list[float], sds: list[float], corr: list[float] | None, k: int
) -> tuple[list[float], list[int], list[list[float]]]:
    """Call rm_elliptic_<name>_propagate; return (std_dev, note, grad) lists."""
    native_module = importlib.import_module("._native", __package__)
    LIB, ErrorDetail = native_module.LIB, native_module.ErrorDetail

    n = len(nominals)
    dbl = ct.POINTER(ct.c_double)
    proto = ct.CFUNCTYPE(
        ct.c_int32,
        dbl,
        dbl,
        dbl,
        dbl,
        dbl,
        ct.POINTER(ct.c_int32),
        dbl,
        ct.POINTER(ErrorDetail),
    )
    native = proto((f"rm_elliptic_{name}_propagate", LIB))
    value, std, cor = (ct.c_double * n)(*nominals), (ct.c_double * n)(*sds), None
    if corr is not None:
        cor = (ct.c_double * (n * n))(*corr)
    out_v, out_s, out_g = (
        (ct.c_double * k)(),
        (ct.c_double * k)(),
        (ct.c_double * (k * n))(),
    )
    out_n, detail = (ct.c_int32 * k)(), ErrorDetail()
    status = native(value, std, cor, out_v, out_s, out_n, out_g, ct.byref(detail))
    if status:
        kind = status & 255
        field, reason = detail.field.decode(), detail.reason.decode()
        if kind in (_BAD_STD_DEV, _BAD_CORRELATION, _NO_OUTPUT):
            cls, text = {
                _BAD_STD_DEV: (BadStdDevError, "bad_std_dev"),
                _BAD_CORRELATION: (BadCorrelationError, "bad_correlation"),
                _NO_OUTPUT: (UnavailableError, "unavailable"),
            }[kind]
            raise cls(text, field or "std_dev", reason)
        importlib.import_module("._errors", __package__).check(status, detail)
    return (
        list(out_s),
        list(out_n),
        [out_g[j * n : (j + 1) * n] for j in range(k)],
    )


def _warn(notes: list[int], names: list[str]) -> None:
    seen: set[int] = set()
    for note in notes:
        if note & 255 == _NEAR_LIMIT and note >> 8 and (note >> 8) - 1 not in seen:
            seen.add((note >> 8) - 1)
            where = names[(note >> 8) - 1]
            warnings.warn(
                NearLimitWarning(
                    f"near_limit: input {where}: nominal +/- 2 standard deviations leaves its range"
                ),
                stacklevel=4,
            )


def _output(value: float, grad: list[float], xs: list) -> object:
    """Return value + sum of g[i] * (x[i] - x[i].nominal) with the operators of the objects."""
    result: Any = value
    for g, x in zip(grad, xs, strict=True):
        if is_uncertain(x) and g != 0.0 and math.isfinite(g):
            result = result + g * (x - x.nominal)
    return result


def call(
    spec: tuple[str, Callable, list[str]], args: tuple, kwargs: dict, error: TypeError
) -> object:
    """Run the uncertain call of ``spec`` (name, plain function, parameter names).

    Re-raise ``error`` when no argument is uncertain.
    """
    name, plain, names = spec
    if len(args) > len(names) or set(kwargs) - set(names):
        raise error
    given = dict(zip(names, args, strict=False)) | kwargs
    if len(given) != len(names) or len(given) != len(args) + len(kwargs):
        raise error
    xs = [given[p] for p in names]
    if not any(is_uncertain(x) for x in xs):
        raise error
    nominals: list[Any] = []
    sds: list[Any] = []
    for _p, x in zip(names, xs, strict=True):
        if is_uncertain(x):
            nominals.append(x.nominal)
            sds.append(x.std_dev)
        else:
            nominals.append(x)
            sds.append(0.0)
    try:
        nominals = [float(v) for v in nominals]
        sds = [float(v) for v in sds]
    except (TypeError, ValueError):
        raise error from None
    plain_result = plain(*nominals)  # same errors and same value bits as the plain call
    k = 3 if isinstance(plain_result, SnCnDn) else 1
    std, notes, grad = _propagate(name, nominals, sds, _correlation(xs, sds), k)
    _warn(notes, names)
    if k == 1:
        return _output(cast("float", plain_result), grad[0], xs)
    values, unavailable = [], {}
    for j, field in enumerate(_FIELDS):
        if notes[j] & 255 == _UNAVAILABLE or math.isnan(std[j]):
            values.append(None)
            unavailable[field] = "jump: the value is not continuous within 2 std_dev of the inputs"
        else:
            values.append(_output(getattr(plain_result, field), grad[j], xs))
    return SnCnDnUncertain(*values, unavailable=unavailable)


def wrap(name: str, plain: Callable, names: list[str]) -> Callable:
    """Return ``plain`` with the uncertain path behind the plain path."""

    @functools.wraps(plain)
    def wrapper(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except TypeError as error:
            return call((name, plain, names), args, kwargs, error)

    return wrapper
