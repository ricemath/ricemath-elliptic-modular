"""Fresh oracle points for SVERIF (route O, mpmath). No reference value is typed by hand.

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
> tests/sverif/generated/fresh_points.tsv
Inputs are exact binary32 values, so one row serves f64 and f32. A row that equals a fixture
row after rounding is dropped. Trailing optional cells may be omitted (equivalent to "-").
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
    for name in ("reduce.tsv", "reduce_f32.tsv"):
        lines = (ROOT / "tests" / "fixtures" / name).read_text().splitlines()
        for r in [line.split("\t") for line in lines if not line.startswith("#")][1:]:
            vals = [(float(v), f32(float(v))) for v in r[:2]]
            keys.append(("reduce_tau", [*vals, None, None]))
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


def reference_row(fn: str, z: mpc, b: mpc | None, f: Callable) -> str | None:
    """Evaluate a binary32 input and the C10 argument-conditioned scale at 60 digits."""
    vals = [float(z.real), float(z.imag), None, None]
    if b is not None:
        vals[2:] = [float(b.real), float(b.imag)]
    if in_fixture(fn, vals):
        return None
    o = f(z)
    scale = abs(o) + abs(z) * abs(mpmath.diff(f, z))
    return "\t".join(
        [
            fn,
            repr(vals[0]),
            repr(vals[1]),
            "-" if b is None else repr(vals[2]),
            fmt(o.real),
            fmt(o.imag),
            fmt(scale),
            "-",
            "-" if b is None else repr(vals[3]),
        ]
    )


def eisenstein(weight: int, tau: mpc) -> mpc:
    """Sum the defining Lambert series at the original point, without reduction."""
    q = mp.exp(2j * mp.pi * tau)
    total, qn = mpc(0), q
    for n in range(1, 10000):
        term = n ** (weight - 1) * qn / (1 - qn)
        total += term
        if abs(term) < mpf("1e-65"):
            return 1 + (240 if weight == 4 else -504) * total
        qn *= q
    msg = "Eisenstein reference series did not converge"
    raise ArithmeticError(msg)


def added_complex_rows() -> list[str]:
    """Fresh interiors, cuts, reduction boundaries, cusps and Jacobi pole approaches."""
    out = []
    for n in range(1, 5):
        fn = f"theta{n}"
        points = [
            (0.37, -0.23, 0.21, 0.17),
            (1.1, 0.4, -0.31, 0.0),
            (-0.8, 1.3, 0.0, 0.42),
            (0.49, -0.7, 0.35, -0.47),
            (31.7, 0.2, 0.29, 0.13),
            (0.0013, 0.0, 0.17, 0.0),
            (0.4, 0.2, -0.37, 2**-20),
            (0.4, 0.2, -0.37, -(2**-20)),
        ]
        # Both sides of period and quasi-period rounding boundaries.
        for delta in (-(2**-18), 2**-18):
            points.extend(
                (
                    (float(mp.pi / 2) + delta, 0.2, 0.27, 0.0),
                    (0.4, float(-mp.log(mpf(f32(0.27))) / 2) + delta, 0.27, 0.0),
                )
            )
        for x, y, qr, qi in points:
            z, q = mpc(f32(x), f32(y)), mpc(f32(qr), f32(qi))
            row = reference_row(fn, z, q, lambda w, n=n, q=q: mpmath.jtheta(n, w, q))
            if row is not None:
                out.append(row)
    return out


def modular_and_jacobi_rows() -> list[str]:
    """Return fresh modular and complex Jacobi reference rows."""
    out = []
    for fn in ("eisenstein_e4", "eisenstein_e6", "modular_discriminant"):
        f = {
            "eisenstein_e4": lambda t: eisenstein(4, t),
            "eisenstein_e6": lambda t: eisenstein(6, t),
            "modular_discriminant": lambda t: mpmath.eta(t) ** 24,
        }[fn]
        for x, y in (
            (0.23, 1.17),
            (-0.41, 0.37),
            (7.31, 0.21),
            (0.500003, 0.86603),
            (0.499997, 0.86603),
            (0.13, 8.0),
        ):
            row = reference_row(fn, mpc(f32(x), f32(y)), None, f)
            if row is not None:
                out.append(row)
    for kind in ("sn", "cn", "dn"):
        fn = f"jacobi_{kind}_complex"
        points = [
            (0.43, 0.27, 0.37),
            (-1.27, -0.51, 0.63),
            (2.13, 0.83, 0.91),
            (0.61, -0.39, 0.0),
            (-0.73, 0.41, 1.0),
            (0.83, 0.71, 1 - 2**-18),
        ]
        m = f32(0.43)
        pole = mpmath.ellipk(1 - mpf(m))
        for delta in (2**-7, 2**-10):
            points.extend([(delta, float(pole), m), (0.0, float(pole) - delta, m)])
        for x, y, parameter in points:
            z, m_value = mpc(f32(x), f32(y)), mpf(f32(parameter))
            row = reference_row(
                fn,
                z,
                mpc(m_value, 0),
                lambda w, kind=kind, m=m_value: mpmath.ellipfun(kind, w, m=m),
            )
            if row is not None:
                out.append(row)
    return out


def reduction_rows() -> list[str]:
    """Reduce exact inputs in mpmath; obtain the eta root independently from eta values."""
    out = []
    for x, y in (
        (0.27, 1.31),
        (3.27, 0.19),
        (-5.13, 0.07),
        (0.37, 0.0013),
        (0.5, 1.23),
        (-0.5, 1.23),
        (0.5 - 2**-24, 1.23),
        (0.5 + 2**-23, 1.23),
        (0.0, 1 - 2**-18),
        (0.0, 1 + 2**-18),
    ):
        z = mpc(f32(x), f32(y))
        if in_fixture("reduce_tau", [float(z.real), float(z.imag), None, None]):
            continue
        t, a, b, c, d = z, 1, 0, 0, 1
        for _ in range(1000):
            n = int(mp.sign(t.real) * mp.floor(abs(t.real) + mpf("0.5")))
            a, b = a - n * c, b - n * d
            t = (a * z + b) / (c * z + d)
            if abs(t) >= 1:
                break
            a, b, c, d = -c, -d, a, b
            t = (a * z + b) / (c * z + d)
        else:
            msg = "reference reduction did not converge"
            raise ArithmeticError(msg)
        if c < 0 or (c == 0 and d < 0):
            a, b, c, d = -a, -b, -c, -d
        root = mpmath.eta(t) / (mp.sqrt(c * z + d) * mpmath.eta(z))
        r = int(mp.nint(mp.arg(root) * 12 / mp.pi)) % 24
        assert abs(root - mp.exp(1j * mp.pi * r / 12)) < mpf("1e-50")
        out.append(
            "\t".join(
                [
                    "reduce_tau",
                    repr(float(z.real)),
                    repr(float(z.imag)),
                    "-",
                    fmt(t.real),
                    fmt(t.imag),
                    fmt(abs(t) + abs(z) / abs(c * z + d) ** 2),
                    "-",
                    "-",
                    *map(str, [a, b, c, d, r]),
                ]
            )
        )
    return out


def main() -> None:
    """Write the file to standard output."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument(
        "--extra-seed",
        type=int,
        default=None,
        help="append another independently generated real-input batch",
    )
    args = ap.parse_args()
    up, upv = load_upstream(args.upstream_src)
    today = dt.datetime.now(dt.UTC).date().isoformat()
    head = f"# generator: tools/sverif/fresh_points.py {today} mpmath {mpmath.__version__}"
    out = [
        f"{head} upstream {upv}",
        "# inputs are exact binary32 values; o: 17 significant digits; x: upstream value or '-'",
        "# route O at 60 digits; scale = |o| + |z| |df/dz| for complex values",
        "# b_im holds the second complex coordinate; reduction appends a,b,c,d,eta_root",
        "function\ta\ta_im\tb\to\to_im\tscale\tx\tb_im\tmat_a\tmat_b\tmat_c\tmat_d\teta_root",
        *real_rows(up),
        *complex_rows(),
        *[r + "\t-" * 5 for r in added_complex_rows() + modular_and_jacobi_rows()],
        *reduction_rows(),
    ]
    if args.extra_seed is not None:
        rng.state = args.extra_seed
        extra = real_rows(up)
        keys = {tuple(row.split("\t")[:4]) for row in out if not row.startswith("#")}
        for row in extra:
            key = tuple(row.split("\t")[:4])
            if key not in keys:
                out.append(row)
                keys.add(key)
        out.insert(1, f"# additional real-input seed: {args.extra_seed}")
    sys.stdout.write("\n".join(out) + "\n")


main()
