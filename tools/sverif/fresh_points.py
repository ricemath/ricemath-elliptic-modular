"""Fresh oracle points for SVERIF (route O, mpmath).  Never types a reference value.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] > tests/sverif/generated/fresh_points.tsv
Inputs are exact binary32 values, so the same row serves f64 and f32.  Rows that equal a
row of tests/fixtures/ (after rounding to f64 or f32) are drawn again.
"""

import argparse
import datetime
import os
import random
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ap = argparse.ArgumentParser()
ap.add_argument("--upstream-src", default=None)
args = ap.parse_args()
if args.upstream_src:
    sys.path.insert(0, args.upstream_src)
import mpmath
from mpmath import mp, mpc, mpf

mp.dps = 60
up = None
try:
    if args.upstream_src:
        import scipy
        import scipy.special as up

        UPV = scipy.__version__
except ImportError:
    up = None
if up is None:
    UPV = "none"


def f32(x: float) -> float:
    """Round to binary32."""
    return struct.unpack("f", struct.pack("f", x))[0]


def fixture_keys() -> set:
    """The inputs of the fixture files."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        with open(os.path.join(ROOT, "tests", "fixtures", name)) as fh:
            rows = [l.rstrip("\n").split("\t") for l in fh if not l.startswith("#")]
        for r in rows[1:]:
            vals = []
            for v in r[1:5]:
                try:
                    vals.append(float(v))
                except ValueError:
                    vals.append(None)
            keys.add((r[0], *[None if v is None else (v, f32(v)) for v in vals]))
    return keys


FIX = fixture_keys()


def in_fixture(fn: str, vals: list) -> bool:
    """True when the input row is in a fixture file after rounding."""
    for k in FIX:
        if k[0] != fn:
            continue
        ok = True
        for want, have in zip(vals, k[1:], strict=True):
            if have is None:
                ok = ok and want is None
            else:
                ok = (
                    ok
                    and want is not None
                    and (want == have[0] or f32(want) == have[1])
                )
        if ok:
            return True
    return False


rng = random.Random(20261206)


# (function, number of inputs, list of generators of inputs); each generator draws one tuple
def uni(lo: float, hi: float):
    """A generator of binary32 values in a range."""
    return lambda: f32(rng.uniform(lo, hi))


REAL1 = {
    "ellipk": [
        uni(0.1, 0.9),
        lambda: f32(1 - 2.0 ** -rng.randint(10, 20)),
        lambda: f32(2.0 ** -rng.randint(10, 20)),
        uni(-30, -0.5),
    ],
    "ellipe": [
        uni(0.1, 0.9),
        lambda: f32(1 - 2.0 ** -rng.randint(10, 20)),
        lambda: f32(2.0 ** -rng.randint(10, 20)),
        uni(-30, -0.5),
    ],
    "nome": [
        uni(0.1, 0.9),
        lambda: f32(1 - 2.0 ** -rng.randint(10, 20)),
        lambda: f32(2.0 ** -rng.randint(10, 20)),
    ],
    "parameter_from_nome": [
        uni(0.05, 0.5),
        uni(0.6, 0.9),
        lambda: f32(2.0 ** -rng.randint(10, 20)),
    ],
}
JAC = ("jacobi_sn", "jacobi_cn", "jacobi_dn", "jacobi_am")
CPLX = {
    "dedekind_eta": lambda: (f32(rng.uniform(-0.5, 0.5)), f32(rng.uniform(0.3, 2.5))),
    "klein_j": lambda: (f32(rng.uniform(-0.5, 0.5)), f32(rng.uniform(0.9, 2.5))),
}


def real_value(fn: str, a: float, b: float | None) -> tuple:
    """The oracle value, the derivative term of the scale and the upstream value."""
    if fn == "ellipk":
        return mpmath.ellipk(mpf(a)), None, (up.ellipk(a) if up else None)
    if fn == "ellipe":
        return mpmath.ellipe(mpf(a)), None, (up.ellipe(a) if up else None)
    if fn == "nome":
        return mpmath.qfrom(m=mpf(a)), None, None
    if fn == "parameter_from_nome":
        return mpmath.kfrom(q=mpf(a)) ** 2, None, None
    m, u = mpf(b), mpf(a)
    sn, cn, dn, am = (
        mpmath.ellipfun("sn", u, m=m),
        mpmath.ellipfun("cn", u, m=m),
        mpmath.ellipfun("dn", u, m=m),
        None,
    )
    am = mpmath.asin(sn) if abs(u) < mpmath.ellipk(m) else None
    if fn == "jacobi_am":
        # am(u) = u-continuous angle: integrate dn
        am = mpmath.quad(lambda t: mpmath.ellipfun("dn", t, m=m), [0, u])
    o = {"jacobi_sn": sn, "jacobi_cn": cn, "jacobi_dn": dn, "jacobi_am": am}[fn]
    d = {
        "jacobi_sn": cn * dn,
        "jacobi_cn": -sn * dn,
        "jacobi_dn": -m * sn * cn,
        "jacobi_am": dn,
    }[fn]
    x = None
    if up:
        s, c, dd, ph = up.ellipj(a, b)
        x = {"jacobi_sn": s, "jacobi_cn": c, "jacobi_dn": dd, "jacobi_am": ph}[fn]
    return o, abs(u * d), x


out = []
today = datetime.datetime.now(datetime.UTC).date().isoformat()
out.append(
    f"# generator: tools/sverif/fresh_points.py {today} mpmath {mpmath.__version__} upstream {UPV}"
)
out.append(
    "# function\ta\ta_im\tb\to\to_im\tscale\tx   (inputs exact binary32 values; o: 17 significant digits; x: upstream value or '-')"
)
out.append("function\ta\ta_im\tb\to\to_im\tscale\tx")


def fmt(v: object) -> str:
    """17 significant digits."""
    return mpmath.nstr(v, 17, min_fixed=1, max_fixed=0) if v is not None else "-"


for fn, gens in REAL1.items():
    for g in gens:
        a = g()
        if in_fixture(fn, [a, None, None, None]):
            continue
        o, ex, x = real_value(fn, a, None)
        out.append("\t".join([fn, repr(a), "-", "-", fmt(o), "-", fmt(abs(o)), fmt(x)]))
# Jacobi: (u, m) in the main range, near m = 0, near m = 1 (not closer than 1e-3), large u
JPTS = [(0.7, 0.3), (1.3, 0.55), (2.9, 0.8), (0.25, 1e-4), (1.1, 0.995), (7.5, 0.4)]
for fn in JAC:
    for u, m in JPTS:
        a, b = f32(u + rng.uniform(0, 0.01)), f32(m)
        if in_fixture(fn, [a, None, b, None]):
            continue
        o, ex, x = real_value(fn, a, b)
        out.append(
            "\t".join(
                [fn, repr(a), "-", repr(b), fmt(o), "-", fmt(abs(o) + ex), fmt(x)]
            )
        )
for fn, g in CPLX.items():
    for _ in range(5):
        re, im = g()
        if in_fixture(fn, [re, im, None, None]):
            continue
        tau = mpc(re, im)
        f = (
            (lambda t: mpmath.eta(t))
            if fn == "dedekind_eta"
            else (lambda t: mpmath.kleinj(t) * 1728)
        )
        o = f(tau)
        d = mpmath.diff(f, tau)
        sc = abs(o) + abs(tau) * abs(d)
        out.append(
            "\t".join(
                [fn, repr(re), repr(im), "-", fmt(o.real), fmt(o.imag), fmt(sc), "-"]
            )
        )
print("\n".join(out))
