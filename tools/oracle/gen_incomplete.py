"""Generate incomplete integral references and measured numpy duplication bounds."""

from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy import special

Scalar = np.float64 | np.float32


def series(d: list[Scalar], *, rd: bool) -> Scalar:
    """Integrate the degree-five binomial expansion at equal arguments."""
    T = type(d[0])
    p = [T(1), *[T(0) for _ in range(5)]]
    for i, delta in enumerate(d):
        result = [T(0) for _ in range(6)]
        coefficient = T(1)
        for k in range(6):
            for n in range(k, 6):
                result[n] += p[n-k]*coefficient
            coefficient *= delta*T(k + (1.5 if rd and i == 2 else 0.5))/T(k+1)
        p = result
    return sum((c*T(3 if rd else 1)/T(2*n+(3 if rd else 1))
                for n, c in enumerate(p)), start=T(0))


def symmetric(a: list[Scalar], *, rd: bool) -> Scalar:
    """Mirror duplication in the requested floating-point type."""
    T = type(a[0])
    q, total, weight = T(0.25), T(0), T(1)
    tolerance = np.sqrt(np.sqrt(T(np.finfo(T).eps)))*q
    for _ in range(1000):
        mean = a[0]/T(3)+a[1]/T(3)+a[2]/T(3)
        d = [(mean-v)/mean for v in a]
        if max(map(abs, d)) <= tolerance:
            tail = series(d, rd=rd)/np.sqrt(mean)
            return T(3)*total+weight*(tail/mean) if rd else tail
        r = [np.sqrt(v) for v in a]
        lam = (r[0]*q)*r[1]+(r[1]*q)*r[2]+(r[2]*q)*r[0]
        if rd:
            total += (weight/r[2])*q/(a[2]*q+lam)
            weight *= q
        a = [v*q+lam for v in a]
    msg = "mirror duplication failed"
    raise ArithmeticError(msg)


def rc(x: Scalar, y: Scalar) -> Scalar:
    """Mirror RC including the principal-value transformation."""
    T = type(x)
    if y < 0:
        if x == 0:
            return T(0)
        scale = T(0.5) if max(x, -y) > T(np.finfo(T).max)*T(0.5) else T(1)
        d = x*scale-y*scale
        return (np.sqrt(x)/np.sqrt(d))*rc(d, -y*scale)*scale
    q = T(0.25)
    for _ in range(1000):
        mean = x/T(3)+(y/T(3))*T(2)
        dx, dy = (mean-x)/mean, (mean-y)/mean
        if max(abs(dx), abs(dy)) <= np.sqrt(np.sqrt(T(np.finfo(T).eps)))*q:
            return series([dx, dy, dy], rd=False)/np.sqrt(mean)
        lam = (np.sqrt(x)*T(0.5))*np.sqrt(y)+y*q
        x, y = x*q+lam, y*q+lam
    msg = "RC mirror failed"
    raise ArithmeticError(msg)


def measured(key: str, a: list[Scalar]) -> Scalar:
    """Evaluate the float mirror without calling the Rust library."""
    x, y, _ = a
    T = type(x)
    if key in {"carlson_rf", "carlson_rd"}:
        return symmetric(a, rd=key == "carlson_rd")
    if key == "carlson_rc":
        return rc(x, y)
    if y == 0:
        return x
    pi = T(math.pi)
    j = T(math.copysign(math.floor(abs(float(x/pi))+0.5), float(x)))
    t = x-j*pi
    s, c = T(np.sin(t)), T(np.cos(t))
    second = key == "ellipe_incomplete"
    if y == 1 and second:
        return s+T(2)*j
    v = (T(1)-y)+y*c*c if y > 0 else T(1)-y*s*s
    local = s*symmetric([c*c, v, T(1)], rd=False)
    if second:
        local -= y*s*s*s*symmetric([c*c, v, T(1)], rd=True)/T(3)
    if j == 0:
        return local
    mirror = importlib.import_module("mirror").Mirror(T)
    return local+T(2)*j*(mirror.ellipe(y) if second else mirror.ellipk(y))


def inputs(key: str, T: type[Scalar]) -> list[tuple[float, float, float]]:
    """Cover ordinary values, zeros, unequal scales, and extreme magnitudes."""
    if key.startswith("ellip"):
        return [(p, m, 0.0) for p in (-20.0, -3.0, -0.2, 0.0, 0.3, 1.2, math.pi/2, 1.7, 7.0)
                for m in (-1e6, -2.0, 0.0, 0.5, 0.99, 1-2**-40, 1.0)]
    limit = 300 if T is np.float64 else 30
    values = [(10.0**e, 10.0**e, 10.0**e) for e in
              (-limit, -limit//2, -3, 0, 3, limit//2, limit)]
    values += [(float(i)/7, float(i+1)/3, float(i+2)/5) for i in range(1, 51)]
    values += [(0.0, 1.0, 2.0), (1.0, 0.0, 2.0), (0.0, 10.0**-limit, 10.0**limit)]
    if key == "carlson_rc":
        values = [(x, y or 1.0, z) for x, y, z in values]
        values += [(x, -y, z) for x, y, z in values[:10]]
        values += [(0.0, -1.0, 0.0), (10.0**-limit, -(10.0**(limit//3)), 0.0)]
    return values


def row(key: str, raw: tuple[float, float, float], T: type[Scalar]) -> str:
    """Produce exact-input O and X values, and a mirror-derived bound."""
    a = [T(v) for v in raw]
    x, y, _ = [mp.mpf(float(v)) for v in a]
    prefix = [key, *[repr(float(v)) for v in a]]
    if key == "ellipf" and y == 1 and abs(x) >= float(T(math.pi/2)):
        return "\t".join([*prefix, "NoValue"])
    funcs = {"carlson_rf": mp.elliprf, "carlson_rd": mp.elliprd,
             "carlson_rc": mp.elliprc, "ellipf": mp.ellipf, "ellipe_incomplete": mp.ellipe}
    arity = 3 if key in {"carlson_rf", "carlson_rd"} else 2
    args = [mp.mpf(float(v)) for v in a[:arity]]
    value = mp.re(funcs[key](*args))
    if abs(value) > float(np.finfo(T).max):
        return "\t".join([*prefix, "NoValue"])
    scale = abs(value)
    if key.startswith("ellip") and y != 1:
        j = mp.nint(x/mp.pi)
        scale += 2*abs(j)*mp.ellipk(y)
    approximation = measured(key, a)
    error = abs(mp.mpf(float(approximation))-value)/(float(np.finfo(T).eps)*scale) if scale else 0
    k = 2**max(4, math.ceil(math.log2(max(1, float(4*error)))))
    scipy_funcs = {"carlson_rf": special.elliprf, "carlson_rd": special.elliprd,
                   "carlson_rc": special.elliprc, "ellipf": special.ellipkinc,
                   "ellipe_incomplete": special.ellipeinc}
    cross = scipy_funcs[key](*[float(v) for v in a[:arity]])
    if not math.isfinite(cross) or abs(mp.mpf(float(cross))-value) > mp.mpf("1e-9")*scale:
        cross = math.nan
    return "\t".join([*prefix, "ok", mp.nstr(value, 25), mp.nstr(scale, 25), str(k),
                      repr(float(cross))])


def main() -> None:
    """Write both reference files with reproducible metadata and domain errors."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    root = Path(__file__).resolve().parents[2]
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    for T, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# gen_incomplete.py v1; Python {platform.python_version()}; "
                 f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                 f"{date}; 60 digits; key a b c status o scale k x; bound=k*eps*scale; "
                 "eps=2^-52 or 2^-23; k=2^j>=4*mirror_error,>=16; "
                 "scale=|o| for Carlson, |o|+2|j|K for F/E (|o| at m=1)")]
        with np.errstate(over="ignore", under="ignore", invalid="raise"):
            for key in ("carlson_rf", "carlson_rd", "carlson_rc", "ellipf", "ellipe_incomplete"):
                lines.extend(row(key, a, T) for a in inputs(key, T))
                bad = [("nan", "1", "1", "phi" if key.startswith("ellip") else "x"),
                       ("1", "inf", "1", "m" if key.startswith("ellip") else "y")]
                if key.startswith("ellip"):
                    bad += [("1", "2", "0", "m")]
                else:
                    name = {"carlson_rc": "y", "carlson_rd": "z", "carlson_rf": "x"}[key]
                    bad += [("-1", "1", "1", "x"), ("1", "0", "0", name)]
                lines.extend("\t".join((key, *a)) for a in bad)
        (root / "tests" / "data" / f"incomplete{suffix}.tsv").write_text(
            "\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
