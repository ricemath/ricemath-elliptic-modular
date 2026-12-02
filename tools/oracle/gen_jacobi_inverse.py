"""Generate references for the inverse Jacobi functions, Jacobi epsilon and Jacobi zeta."""

from __future__ import annotations

import argparse
import math
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy import special

KEYS = ("jacobi_arcsn", "jacobi_arccn", "jacobi_arcdn", "jacobi_epsilon", "jacobi_zeta")
MS = (0.0, 0.3, 0.9, 1 - 1e-9, 1.0)


def amplitude(u: mp.mpf, m: mp.mpf) -> mp.mpf:
    """Amplitude of u at 60 digits, continued past K by am(u + 2K) = am(u) + pi."""
    if m == 1:
        return mp.atan(mp.sinh(u))
    j = mp.nint(u / (2 * mp.ellipk(m)))
    return mp.asin(mp.ellipfun("sn", u - 2 * j * mp.ellipk(m), m=m)) + j * mp.pi


def oracle(key: str, a: mp.mpf, m: mp.mpf) -> mp.mpf:
    """Route O value."""
    if key == "jacobi_arcsn":
        return mp.ellipf(mp.asin(a), m)
    if key == "jacobi_arccn":
        return mp.ellipf(mp.acos(a), m)
    if key == "jacobi_arcdn":
        return mp.ellipf(mp.asin(mp.sqrt((1 - a * a) / m)), m)
    eps = mp.ellipe(amplitude(a, m), m)
    if key == "jacobi_epsilon" or m == 1:
        return eps
    return eps - a * mp.ellipe(m) / mp.ellipk(m)


def cross(key: str, a: float, m: float) -> float:
    """Route X: scipy in float64."""
    if key == "jacobi_arcsn":
        return float(special.ellipkinc(math.asin(a), m))
    if key == "jacobi_arccn":
        return float(special.ellipkinc(math.acos(a), m))
    if key == "jacobi_arcdn":
        return float(special.ellipkinc(math.asin(math.sqrt((1 - a) * (1 + a) / m)), m))
    eps = float(special.ellipeinc(special.ellipj(a, m)[3], m))
    if key == "jacobi_epsilon" or m == 1:
        return eps
    return eps - a * float(special.ellipe(m)) / float(special.ellipk(m))


def mirror(key: str, a: float, m: float, t: type) -> float:
    """Float mirror: elementary parts in the file type, the integral in float64."""
    x = t(a)
    if key == "jacobi_arcsn":
        return float(t(special.ellipkinc(float(np.arcsin(x)), m)))
    if key == "jacobi_arccn":
        phi = np.arctan2(np.sqrt((t(1) - x) * (t(1) + x)), x)
        return float(t(special.ellipkinc(float(phi), m)))
    if key == "jacobi_arcdn":
        s = np.arcsin(min(t(1), np.sqrt((t(1) - x) * (t(1) + x) / t(m))))
        return float(t(special.ellipkinc(float(s), m)))
    return float(t(cross(key, a, m)))


def row(key: str, a: float, m: float, t: type) -> str:
    """One file row with the exact-input value, scale, factor k and scipy value."""
    a, m = float(t(a)), float(t(m))
    prefix = [key, repr(a), repr(m)]
    if key == "jacobi_arccn" and m == 1 and a <= 0:
        return "\t".join([*prefix, "NoValue"])
    if key == "jacobi_arcsn" and m == 1 and abs(a) == 1:
        return "\t".join([*prefix, "NoValue"])
    ma, mm = mp.mpf(a), mp.mpf(m)
    value = oracle(key, ma, mm)
    slope = mp.diff(lambda v: oracle(key, v, mm), ma)
    scale = abs(value) + abs(ma) * abs(slope)
    eps = float(np.finfo(t).eps)
    mir = mirror(key, a, m, t)
    if not math.isfinite(mir):
        return "\t".join([*prefix, "NoValue"])
    error = abs(mp.mpf(mir) - value) / (eps * scale) if scale else 0
    k = 2 ** max(6, math.ceil(math.log2(max(1.0, float(4 * error)))))
    x = cross(key, a, m)
    if not math.isfinite(x) or abs(mp.mpf(x) - value) > mp.mpf("1e-9") * scale:
        x = math.nan
    return "\t".join([*prefix, "ok", mp.nstr(value, 25), mp.nstr(scale, 25), str(k), repr(x)])


def inputs(key: str) -> list[tuple[float, float]]:
    """Ordinary rows, rows near the end points of x, and long arguments u."""
    if key in {"jacobi_arcsn", "jacobi_arccn"}:
        return [(x, m) for m in MS for x in (-0.9999, 0.3, 0.9999)]
    if key == "jacobi_arcdn":
        rows = []
        for m in MS[1:]:
            lo = math.sqrt(1 - m)
            rows += [(lo + (1 - lo) * s, m) for s in (1e-4, 0.5, 1 - 1e-4)]
        return rows
    return [(u, m) for m in MS for u in (0.3, 50.0)]


ERRORS = (
    ("jacobi_arcsn", "2", "0.5", "x"), ("jacobi_arcsn", "0.5", "2", "m"),
    ("jacobi_arccn", "0.5", "-1", "m"), ("jacobi_arcdn", "0.5", "0", "m"),
    ("jacobi_arcdn", "0.1", "0.5", "x"), ("jacobi_epsilon", "1", "2", "m"),
    ("jacobi_epsilon", "inf", "0.5", "u"), ("jacobi_zeta", "1", "-0.5", "m"),
)


def main() -> None:
    """Write both reference files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    root = Path(__file__).resolve().parents[2]
    for t, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# gen_jacobi_inverse.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                  f"{date}; 60 digits; key a m status o scale k x; bound=k*eps*scale; "
                  "eps=2^-52 or 2^-23; scale=|o|+|a||do/da|; k=2^j>=4*mirror error,>=64; "
                  "inputs rounded to the type; X scipy float64")]
        with np.errstate(all="ignore"):
            for key in KEYS:
                lines.extend(row(key, a, m, t) for a, m in inputs(key))
        lines.extend("\t".join(e) for e in ERRORS)
        (root / "tests" / "data" / f"jacobi_inverse{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
