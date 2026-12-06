"""Fresh oracle points for SVERIF (route O, mpmath). No reference value is typed by hand.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
> tests/sverif/generated/fresh_points.tsv
Inputs are exact binary32 values, so one row serves f64 and f32. A row that equals a fixture
row after rounding is dropped.
"""

import argparse
import datetime as dt
import importlib
import struct
import sys
from collections.abc import Callable
from pathlib import Path

import mpmath
from mpmath import mp, mpc, mpf

ROOT = Path(__file__).resolve().parent.parent.parent
mp.dps = 60


class Rng:
    """A small linear congruential generator: a fixed seed gives a reproducible file."""

    def __init__(self, seed: int) -> None:
        """Set the seed."""
        self.state = seed

    def uniform(self, lo: float, hi: float) -> float:
        """Return a value in [lo, hi)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return lo + (hi - lo) * (self.state >> 11) / 2**53

    def randint(self, lo: int, hi: int) -> int:
        """Return an integer in [lo, hi]."""
        return min(hi, int(self.uniform(lo, hi + 1)))


rng = Rng(20261206)


def f32(x: float) -> float:
    """Round to binary32."""
    return struct.unpack("f", struct.pack("f", x))[0]


def fixture_keys() -> list[tuple]:
    """Return the input rows of the fixture files as (function, [(f64, f32) or None])."""
    keys = []
    for name in ("values.tsv", "values_f32.tsv"):
        text = (ROOT / "tests" / "fixtures" / name).read_text()
        rows = [x.split("\t") for x in text.splitlines() if not x.startswith("#")]
        for r in rows[1:]:
            vals = []
            for v in r[1:5]:
                try:
                    vals.append((float(v), f32(float(v))))
                except ValueError:
                    vals.append(None)
            keys.append((r[0], vals))
    return keys


FIX = fixture_keys()


def in_fixture(fn: str, vals: list) -> bool:
    """Tell whether an input row is in a fixture file after rounding."""
    for name, have in FIX:
        if name != fn:
            continue
        ok = True
        for want, h in zip(vals, have, strict=True):
            if h is None:
                ok = ok and want is None
            else:
                ok = ok and want is not None and (want == h[0] or f32(want) == h[1])
        if ok:
            return True
    return False


def uni(lo: float, hi: float) -> Callable[[], float]:
    """Return a generator of binary32 values in a range."""
    return lambda: f32(rng.uniform(lo, hi))


def near1() -> float:
    """Return a value just below 1."""
    return f32(1 - 2.0 ** -rng.randint(10, 20))


def tiny() -> float:
    """Return a small positive value."""
    return f32(2.0 ** -rng.randint(10, 20))


REAL1 = {
    "ellipk": [uni(0.1, 0.9), near1, tiny, uni(-30, -0.5)],
    "ellipe": [uni(0.1, 0.9), near1, tiny, uni(-30, -0.5)],
    "nome": [uni(0.1, 0.9), near1, tiny],
    "parameter_from_nome": [uni(0.05, 0.5), uni(0.6, 0.9), tiny],
}
JAC = ("jacobi_sn", "jacobi_cn", "jacobi_dn", "jacobi_am")
JPTS = [(0.7, 0.3), (1.3, 0.55), (2.9, 0.8), (0.25, 1e-4), (1.1, 0.995), (7.5, 0.4)]
CPLX = {"dedekind_eta": (0.3, 2.5), "klein_j": (0.9, 2.5)}


def upstream(up: object, fn: str, a: float, b: float | None) -> float | None:
    """Return the upstream (scipy) value, or None."""
    if up is None:
        return None
    if fn == "ellipk":
        return up.ellipk(a)
    if fn == "ellipe":
        return up.ellipe(a)
    if fn.startswith("jacobi_"):
        s, c, d, ph = up.ellipj(a, b)
        return {"jacobi_sn": s, "jacobi_cn": c, "jacobi_dn": d, "jacobi_am": ph}[fn]
    return None


def oracle(fn: str, a: float, b: float | None) -> tuple[mpf, mpf]:
    """Return the oracle value and its scale."""
    if fn in {"ellipk", "ellipe", "nome", "parameter_from_nome"}:
        o = {
            "ellipk": lambda: mpmath.ellipk(mpf(a)),
            "ellipe": lambda: mpmath.ellipe(mpf(a)),
            "nome": lambda: mpmath.qfrom(m=mpf(a)),
            "parameter_from_nome": lambda: mpmath.kfrom(q=mpf(a)) ** 2,
        }[fn]()
        return o, abs(o)
    m, u = mpf(b), mpf(a)
    sn = mpmath.ellipfun("sn", u, m=m)
    cn = mpmath.ellipfun("cn", u, m=m)
    dn = mpmath.ellipfun("dn", u, m=m)
    am = mpmath.quad(lambda t: mpmath.ellipfun("dn", t, m=m), [0, u])
    o = {"jacobi_sn": sn, "jacobi_cn": cn, "jacobi_dn": dn, "jacobi_am": am}[fn]
    d = {"jacobi_sn": cn * dn, "jacobi_cn": -sn * dn, "jacobi_dn": -m * sn * cn}.get(fn, dn)
    return o, abs(o) + abs(u * d)


def fmt(v: object) -> str:
    """Format with 17 significant digits."""
    return "-" if v is None else mpmath.nstr(v, 17, min_fixed=1, max_fixed=0)


def load_upstream(path: str | None) -> tuple[object, str]:
    """Import scipy.special from a path; return the module (or None) and its version."""
    if not path:
        return None, "none"
    sys.path.insert(0, path)
    try:
        up = importlib.import_module("scipy.special")
        version = importlib.import_module("scipy").__version__
    except ImportError:
        return None, "none"
    return up, version


def real_rows(up: object) -> list[str]:
    """Return the rows of the functions of one or two real inputs."""
    out = []
    for fn, gens in REAL1.items():
        for g in gens:
            a = g()
            if not in_fixture(fn, [a, None, None, None]):
                o, sc = oracle(fn, a, None)
                row = [fn, repr(a), "-", "-", fmt(o), "-", fmt(sc), fmt(upstream(up, fn, a, None))]
                out.append("\t".join(row))
    for fn in JAC:
        for u, m in JPTS:
            a, b = f32(u + rng.uniform(0, 0.01)), f32(m)
            if not in_fixture(fn, [a, None, b, None]):
                o, sc = oracle(fn, a, b)
                x = fmt(upstream(up, fn, a, b))
                out.append("\t".join([fn, repr(a), "-", repr(b), fmt(o), "-", fmt(sc), x]))
    return out


def complex_rows() -> list[str]:
    """Return the rows of the functions of a complex tau."""
    out = []
    for fn, (lo, hi) in CPLX.items():
        f = mpmath.eta if fn == "dedekind_eta" else (lambda t: mpmath.kleinj(t) * 1728)
        for _ in range(5):
            re, im = f32(rng.uniform(-0.5, 0.5)), f32(rng.uniform(lo, hi))
            if in_fixture(fn, [re, im, None, None]):
                continue
            tau = mpc(re, im)
            o = f(tau)
            sc = abs(o) + abs(tau) * abs(mpmath.diff(f, tau))
            row = [fn, repr(re), repr(im), "-", fmt(o.real), fmt(o.imag), fmt(sc), "-"]
            out.append("\t".join(row))
    return out


def main() -> None:
    """Write the file to standard output."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    up, upv = load_upstream(ap.parse_args().upstream_src)
    today = dt.datetime.now(dt.UTC).date().isoformat()
    head = f"# generator: tools/sverif/fresh_points.py {today} mpmath {mpmath.__version__}"
    out = [
        f"{head} upstream {upv}",
        "# inputs are exact binary32 values; o: 17 significant digits; x: upstream value or '-'",
        "function\ta\ta_im\tb\to\to_im\tscale\tx",
        *real_rows(up),
        *complex_rows(),
    ]
    sys.stdout.write("\n".join(out) + "\n")


main()
