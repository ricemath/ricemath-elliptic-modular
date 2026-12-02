"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath, numpy and scipy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the mpmath functions at DPS digits (oracle.py). Route S: an independent second
calculation in mpmath (oracle.py); the run stops when O and S differ by more than OS_TOL times
the scale of the row. Route X: scipy.special in float64 where scipy has the function (ellipk,
ellipe, ellipj), a coarse check. The tolerance factor k of each row comes from the float mirror
of the stated methods (mirror.py). Nothing here calls the crate.
"""

import argparse
import hashlib
import math
import os
import sys
import time
import warnings
from pathlib import Path
from typing import overload

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import mirror as M
import mpmath
import numpy as np
import oracle as O
import scipy
from mpmath import mp, mpc, mpf
from scipy import special as sp

GENERATOR_VERSION = "1.0"
DPS = 60
OS_TOL = mpf(10) ** -35
X_DROP = 1e-9
K_FLOOR = 16
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
DT = {"f64": np.float64, "f32": np.float32}
RANGE = {"f64": (1e-305, 1e300), "f32": (1e-36, 1e36)}
MAXV = {"f64": 1.7976931348623157e308, "f32": 3.4028234663852886e38}

M_GRID = [
    0.0,
    1e-300,
    1e-20,
    1e-8,
    1e-4,
    0.01,
    0.1,
    0.25,
    0.5,
    0.7,
    0.9,
    0.99,
    1 - 1e-4,
    1 - 1e-8,
    1 - 2.0**-30,
    1 - 2.0**-40,
    1 - 2.0**-52,
    1.0,
    -1e-8,
    -0.5,
    -1.0,
    -10.0,
    -1e4,
    -1e10,
    -1e15,
]
M_BAD = [math.nan, math.inf, -math.inf, 1.5, 2.0]
Q_GRID = [
    0.0,
    1e-300,
    1e-30,
    1e-10,
    1e-4,
    0.01,
    0.05,
    0.1,
    0.2,
    0.3,
    0.5,
    0.7,
    0.8,
    0.85,
    0.89,
    0.8999,
    0.9,
    0.95,
    0.99,
    1.0,
]
U_GRID = [0.0, 1e-10, 0.1, 0.5, 1.0, 2.0, 5.0, 10.0, 100.0, 1e4, -0.7, -50.0]
MJ_GRID = [0.0, 1e-12, 0.1, 0.5, 0.9, 0.99, 1 - 1e-6, 1 - 1e-12, 1.0]
ZX = [0.0, 0.3, 1.5, -2.2, 10.0]
ZY = [0.0, 0.2, 1.0, -1.5, 3.0]
MC_GRID = [0.0, 0.3, 0.7, 0.99, 1.0]
THETA_Q = [0, 1e-8, 0.1, 0.5, -0.5, 0.3 + 0.4j, -0.2 + 0.55j, 0.6, 0.6j, -0.45 - 0.35j]
THETA_Q_UNSUPPORTED = [0.61, 0.5 + 0.4j, 0.95]
THETA_Q_BAD = [1.0, -1.2, complex(math.nan, 0), complex(math.inf, 0)]
THETA_Z = [
    0,
    0.5,
    math.pi / 2,
    math.pi,
    2 + 1j,
    -3.5 + 0.25j,
    0.1 - 2j,
    10 + 5j,
    1e3 + 0.5j,
    1e5,
    0.3 + 12j,
]
THETA_Z_BAD = [complex(math.nan, 0), complex(0, math.inf)]
SQ3 = math.sqrt(3) / 2
TAU = [
    1j,
    2j,
    0.5j,
    complex(-0.5, SQ3),
    complex(0.5, SQ3),
    0.1 + 0.8j,
    0.3 + 1e-3j,
    complex(1 / 3, 1e-5),
    7.25 + 0.5j,
    1e6 + 1j,
    -0.5 + 1j,
    0.17 + 3j,
    0.02 + 10j,
    0.25 + 40j,
    -0.4 + 0.05j,
    0.999 + 0.01j,
    0.4 + 0.9j,
    -0.123 + 0.456j,
    2.5 + 0.001j,
]
TAU_BAD = [
    complex(0.3, 0),
    complex(0.3, -1),
    complex(math.nan, 1),
    complex(math.inf, 1),
    complex(0.1, math.inf),
]
MODULAR = ["eisenstein_e4", "eisenstein_e6", "modular_discriminant", "klein_j", "dedekind_eta"]
JACOBI = ["jacobi_sn", "jacobi_cn", "jacobi_dn", "jacobi_am"]
JACOBI_C = ["jacobi_sn_complex", "jacobi_cn_complex", "jacobi_dn_complex"]
THETA = ["theta1", "theta2", "theta3", "theta4"]


def refine(samples, density):
    """Keep the original samples and add interior points on each coordinate grid.

    Refine tuple coordinates together: a Cartesian family grows linearly in
    density, rather than density raised to the number of coordinates. Endpoints
    with no following grid value stay fixed; type rounding may merge samples.
    Error cases are discrete samples and are passed separately by the caller.
    """
    if density == 1:
        return samples
    if not samples:
        return []
    tuples = isinstance(samples[0], tuple)
    points = samples if tuples else [(v,) for v in samples]
    grids = [list(dict.fromkeys(p[i] for p in points)) for i in range(len(points[0]))]
    for grid in grids:
        if not any(isinstance(v, complex) for v in grid):
            grid.sort()
    following = [dict(zip(g, g[1:] + g[-1:])) for g in grids]
    result = list(samples)
    for j in range(1, density):
        t = j / density
        for point in points:
            new = tuple(v + (following[i][v] - v) * t for i, v in enumerate(point))
            result.append(new if tuples else new[0])
    return result


def fmt(v):
    if v is None:
        return "-"
    v = float(v)
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def pow2ceil(v):
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


class Kind:
    def __init__(self, kind):
        self.kind = kind
        self.T = DT[kind]
        self.eps = EPS[kind]
        self.mir = M.Mirror(self.T)
        self.rows = []
        self.keys = set()
        self.kmax = {}
        self.os_max = mpf(0)
        self.dropped = 0
        self.x_dropped = 0
        self.counts = {}

    @overload
    def r(self, v: float) -> float: ...

    @overload
    def r(self, v: complex) -> complex: ...

    def r(self, v):
        """An input rounded to the type (a real or a complex number)."""
        if isinstance(v, complex):
            return complex(float(self.T(v.real)), float(self.T(v.imag)))
        return float(self.T(v))

    def mirror_value(self, key, args, mirror_fn):
        y = None
        try:
            with np.errstate(all="ignore"):
                y = mirror_fn(*args)
            merr = None
        except M.Invalid as e:
            merr = f"InvalidInput:{e.args[0]}"
        except M.Unsupported as e:
            merr = f"Unsupported:{e.args[0]}"
        except M.NoValue:
            merr = "NoValue"
        except M.NoConvergence:
            raise SystemExit(f"{self.kind} {key}: the mirror does not converge")
        return y, merr

    @staticmethod
    def input_cells(args, complex_args) -> list[str]:
        cells = []
        for a, c in zip(args, complex_args):
            if c:
                a = complex(a)
                cells += [fmt(a.real), fmt(a.imag)]
            else:
                cells += [fmt(a), "-"]
        while len(cells) < 4:
            cells += ["-", "-"]
        return cells

    def check_second_route(self, key, o, sc, s_fn):
        s = s_fn()
        if isinstance(s, tuple):
            d = s[1]
        else:
            if s is None:
                raise SystemExit(f"{self.kind} {key}: route S has no value")
            d = abs(s - o) / max(sc, mpf(10) ** -45)
        self.os_max = max(self.os_max, d)
        if d > OS_TOL:
            raise SystemExit(f"{self.kind} {key}: routes O and S differ by {d} of the scale")

    def mirror_error(self, key, y, o, sc, is_complex):
        yv = complex(y) if is_complex else float(y)
        if sc == 0:
            if yv != 0:
                raise SystemExit(f"{self.kind} {key}: the oracle is 0 but the mirror gives {yv}")
            err = 0.0
        else:
            err = float(abs((mpc(yv) if is_complex else mpf(yv)) - o) / (self.eps * sc))
        return err

    def third_route(self, args, o, sc, x_fn):
        x = None
        if x_fn is not None:
            x = x_fn(*args)
            if x is not None and (
                not math.isfinite(x) or abs(mpf(x) - o) > X_DROP * max(sc, mpf(1e-300))
            ):
                x = None
                self.x_dropped += 1
        return x

    def add(
        self,
        function,
        args,
        complex_args,
        oracle_fn,
        mirror_fn,
        scale_fn=None,
        s_fn=None,
        x_fn=None,
    ):
        """One row. args: the rounded inputs. oracle_fn(*mp args) -> mp value or None;
        mirror_fn(*args) -> value or raises; scale_fn(o) -> mp scale; s_fn() -> route S value
        (or a residual when it returns ('res', value)).
        """
        key = (function, *tuple(str(a) for a in args))
        if key in self.keys:
            return
        if os.environ.get("GEN_TRACE"):
            print(self.kind, key, f"{time.time():.2f}", file=sys.stderr, flush=True)
        self.keys.add(key)
        y, merr = self.mirror_value(key, args, mirror_fn)
        cells = self.input_cells(args, complex_args)
        if merr not in (None, "NoValue"):
            self.rows.append([function, *cells, "-", "-", "-", "-", "-", merr])
            self.counts.setdefault(function, [0, 0])
            self.counts[function][0] += 1
            self.counts[function][1] += 1
            return
        margs = [mpc(a) if c else mpf(a) for a, c in zip(args, complex_args)]
        o = oracle_fn(*margs)
        is_complex = isinstance(o, mpc)
        if o is not None and abs(o) > MAXV[self.kind]:
            o = None
        if o is None:
            if merr != "NoValue":
                raise SystemExit(
                    f"{self.kind} {key}: the oracle has no value, the mirror gives {y}"
                )
            self.rows.append([function, *cells, "-", "-", "-", "-", "-", "NoValue"])
            self.counts.setdefault(function, [0, 0])
            self.counts[function][0] += 1
            self.counts[function][1] += 1
            return
        lo, hi = RANGE[self.kind]
        if o != 0 and not lo < abs(o) < hi:
            self.dropped += 1
            return
        if merr is not None:
            raise SystemExit(f"{self.kind} {key}: the oracle is {o} but the mirror gives {merr}")
        sc = scale_fn(o) if scale_fn else abs(o)
        if s_fn is not None:
            self.check_second_route(key, o, sc, s_fn)
        assert y is not None
        err = self.mirror_error(key, y, o, sc, is_complex)
        group = (function, str(args[1]) if len(args) > 1 else "")
        self.kmax[group] = max(self.kmax.get(group, 0.0), err)
        x = self.third_route(args, o, sc, x_fn)
        ocells = [fmt(mp.re(o)), fmt(mp.im(o))] if is_complex else [fmt(o), "-"]
        self.rows.append([function, *cells, *ocells, fmt(sc), ("ERR", err), fmt(x), "-", group[1]])
        self.counts.setdefault(function, [0, 0])
        self.counts[function][0] += 1

    def finish(self):
        out = []
        for row in self.rows:
            if isinstance(row[8], tuple):
                k = max(K_FLOOR, pow2ceil(4 * self.kmax[(row[0], row[-1])]))
                row = [*row[:8], str(k), *row[9:]]
                row = row[:-1]
            out.append(row)
        return out


def generate_complete(K, density):
    mir = K.mir

    def x1(f):
        def g(m):
            with np.errstate(all="ignore"):
                return float(f(m))

        return g

    # complete elliptic integrals (seed)
    for m in refine(M_GRID, density) + M_BAD:
        m = K.r(m)

        def s_k(m=m):
            return O.agm_ke_s(mpf(m))[0]

        def s_e(m=m):
            return O.agm_ke_s(mpf(m))[1]

        K.add(
            "ellipk",
            [m],
            [False],
            O.ellipk_o,
            mir.ellipk,
            s_fn=s_k,
            x_fn=x1(sp.ellipk) if m >= 0 else None,
        )
        K.add(
            "ellipe",
            [m],
            [False],
            O.ellipe_o,
            mir.ellipe,
            s_fn=s_e,
            x_fn=x1(sp.ellipe) if m >= 0 else None,
        )


def generate_nome(K, density):
    mir = K.mir
    # nome and its inverse
    for m in [*refine([v for v in M_GRID if 0 <= v <= 1], density), -0.1, 1.5, math.nan, math.inf]:
        m = K.r(m)
        K.add("nome", [m], [False], O.nome_o, mir.nome, s_fn=lambda m=m: O.nome_s(mpf(m)))
    for q in [*refine(Q_GRID, density), -0.1, 1.1, math.nan]:
        q = K.r(q)
        K.add(
            "parameter_from_nome",
            [q],
            [False],
            O.parameter_from_nome_o,
            mir.parameter_from_nome,
            s_fn=lambda q=q: O.parameter_from_nome_s(mpf(q)),
        )


def jacobi_pairs(K):
    pairs = []
    for m in MJ_GRID:
        m = K.r(m)
        for u in U_GRID:
            pairs.append((K.r(u), m))
        if m < 1:
            kk = float(mpmath.ellipk(m))
            for f in (1, 3):
                pairs.append((K.r(f * kk), m))
    return pairs


def generate_jacobi(K, density):
    mir = K.mir
    # Jacobi functions of a real argument
    pairs = jacobi_pairs(K)
    pairs = refine(pairs, density)
    pairs += [(0.5, -0.1), (0.5, 1.1), (0.5, math.nan), (math.nan, 0.5), (math.inf, 0.5)]
    cache = {}
    for u, m in pairs:
        u, m = K.r(u), K.r(m)

        def vals(u, m):
            kk = (u, m)
            if kk not in cache:
                cache[kk] = O.jacobi_o(u, m)
            return cache[kk]

        for i, name in enumerate(JACOBI):

            def o_fn(uu, mm, i=i):
                return vals(uu, mm)[i]

            def m_fn(uu, mm, i=i):
                return mir.jacobi(uu, mm)[i]

            def sc_fn(o, u=u, m=m, i=i):
                v = vals(mpf(u), mpf(m))
                return abs(o) + abs(mpf(u)) * abs(O.jacobi_d(mpf(u), mpf(m), v)[i])

            def s_fn(u=u, m=m):
                v = vals(mpf(u), mpf(m))
                return ("res", O.jacobi_s_check(mpf(u), mpf(m), v))

            def x_fn(uu, mm, i=i):
                with np.errstate(all="ignore"):
                    return float(sp.ellipj(uu, mm)[i])

            K.add(name, [u, m], [False, False], o_fn, m_fn, sc_fn, s_fn, x_fn)


def generate_jacobi_complex(K, density):
    mir = K.mir
    # Jacobi functions of a complex argument
    zs = [complex(x, y) for x in ZX for y in ZY]
    cpairs = [(K.r(z), K.r(m)) for m in MC_GRID for z in zs]
    cpairs = refine(cpairs, density)
    for m in (0.3, 0.7):
        m = K.r(m)
        cpairs.append((K.r(complex(0, float(mpmath.ellipk(1 - mpf(m))))), m))
    cpairs += [
        (0.5 + 0.5j, -0.1),
        (0.5 + 0.5j, 1.5),
        (complex(math.nan, 0), 0.5),
        (complex(0, math.inf), 0.5),
    ]
    ccache = {}
    for z, m in cpairs:
        z, m = K.r(complex(z)), K.r(m)

        def cvals(z, m):
            kk = (complex(z), float(m))
            if kk not in ccache:
                ccache[kk] = O.jacobi_complex_o(mpc(z), mpf(m))
            return ccache[kk]

        for i, name in enumerate(JACOBI_C):

            def o_fn(zz, mm, i=i):
                v = cvals(zz, mm)
                return None if v is None else v[i]

            def m_fn(zz, mm, i=i):
                return mir.jacobi_complex(complex(zz), float(mm))[i]

            def sc_fn(o, z=z, m=m, i=i):
                v = cvals(z, m)
                return abs(o) + abs(mpc(z)) * abs(O.jacobi_complex_d(mpc(z), mpf(m), v)[i])

            def s_fn(z=z, m=m, i=i):
                v = O.jacobi_complex_s(mpc(z), mpf(m))
                return None if v is None else v[i]

            K.add(name, [z, m], [True, False], o_fn, m_fn, sc_fn, s_fn)


def generate_theta(K, density):
    mir = K.mir
    # theta functions
    targs = [(K.r(complex(z)), K.r(complex(q))) for q in THETA_Q for z in THETA_Z]
    targs = refine(targs, density)
    targs += [
        (K.r(complex(0.5 + 0.5j)), K.r(complex(q))) for q in THETA_Q_UNSUPPORTED + THETA_Q_BAD
    ]
    targs += [(K.r(z), K.r(complex(0.5))) for z in THETA_Z_BAD]
    for z, q in targs:
        z, q = K.r(z), K.r(q)
        for n, name in enumerate(THETA, start=1):
            K.add(
                name,
                [z, q],
                [True, True],
                lambda zz, qq, n=n: O.theta_o(n, zz, qq),
                lambda zz, qq, n=n: mir.theta(n, complex(zz), complex(qq)),
                lambda o, z=z, q=q, n=n: O.theta_scale(n, mpc(z), mpc(q), o),
                lambda z=z, q=q, n=n: O.theta_s(n, mpc(z), mpc(q)),
            )


def generate_modular(K, density):
    mir = K.mir
    # modular functions
    mfun = {
        "eisenstein_e4": lambda t: mir.eisenstein(4, t),
        "eisenstein_e6": lambda t: mir.eisenstein(6, t),
        "modular_discriminant": mir.modular_discriminant,
        "klein_j": mir.klein_j,
        "dedekind_eta": mir.dedekind_eta,
    }

    def modular_s(name, tau):
        # Dense grids can approach cusps where E4^3 - E6^2 cancels.
        # Keep the route and its threshold, with guard digits for that subtraction.
        with mp.workdps(DPS + (400 if density > 1 and name == "modular_discriminant" else 0)):
            return O.modular_s(name, mpc(tau))

    for tau in refine(TAU, density) + TAU_BAD:
        tau = K.r(complex(tau))
        for name in MODULAR:
            K.add(
                name,
                [tau],
                [True],
                lambda t, name=name: O.modular_o(name, t),
                lambda t, name=name: mfun[name](complex(t)),
                lambda o, tau=tau, name=name: O.modular_scale(name, mpc(tau), o),
                lambda tau=tau, name=name: modular_s(name, tau),
            )


def gen_kind(kind, notes, density=1):
    K = Kind(kind)
    for generate in (
        generate_complete,
        generate_nome,
        generate_jacobi,
        generate_jacobi_complex,
        generate_theta,
        generate_modular,
    ):
        generate(K, density)
    rows = K.finish()
    notes.append(
        f"largest difference of routes O and S in units of the scale: {mpmath.nstr(K.os_max, 3)}"
    )
    worst = {}
    for (n, g), e in K.kmax.items():
        if e >= worst.get(n, (-1.0, ""))[0]:
            worst[n] = (e, g)
    notes.append(
        "largest error of the float mirror per function (units of eps * scale; at the second "
        "input): " + ", ".join(f"{n} {e:.2f} ({g or '-'})" for n, (e, g) in sorted(worst.items()))
    )
    notes.append(
        f"rows not written because the value is outside the range of the file: {K.dropped}; "
        f"x values dropped (more than {X_DROP} of the scale from o): {K.x_dropped}"
    )
    return rows, K


def reduce_rows(kind, density=1):
    T = DT[kind]
    mir = M.Mirror(T)
    eps = EPS[kind]
    rows, kmax = [], 0.0
    taus = TAU + [
        complex(x, y) for x in (-0.49, 0.03, 0.77, 3.3, -12.6) for y in (0.02, 0.3, 0.95, 2.0)
    ]
    pending = []
    seen = set()
    for tau in refine(taus, density):
        tau = complex(float(T(tau.real)), float(T(tau.imag)))
        if tau in seen:
            continue
        seen.add(tau)
        tp, a, b, c, d, r, margin = O.reduce_tau(mpc(tau))
        y = mir.reduce_tau(tau)
        ty, ya, yb, yc, yd, yr, _ = y
        same = (int(ya), int(yb), int(yc), int(yd), yr) == (a, b, c, d, r)
        cond = 1 + abs(tau) / tau.imag
        exact = margin > 2**12 * eps * cond
        if exact and not same:
            raise SystemExit(f"{kind} reduce {tau}: the mirror matrix differs with margin {margin}")
        s = c * mpc(tau) + d
        sc = abs(tp) + abs(mpc(tau)) / abs(s) ** 2
        if same:
            err = float(abs(mpc(complex(ty)) - tp) / (eps * sc))
            kmax = max(kmax, err)
        pending.append(
            [
                fmt(tau.real),
                fmt(tau.imag),
                fmt(mp.re(tp)),
                fmt(mp.im(tp)),
                str(a),
                str(b),
                str(c),
                str(d),
                str(r),
                fmt(sc),
                None,
                "1" if exact else "0",
                "-",
            ]
        )
    k = max(K_FLOOR, pow2ceil(4 * kmax))
    for p in pending:
        p[10] = str(k)
        rows.append(p)
    for tau in TAU_BAD:
        rows.append([fmt(tau.real), fmt(tau.imag)] + ["-"] * 10 + ["InvalidInput:tau"])
    return rows, kmax


def write(path, versions, title, columns, rows, rules, notes):
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
        fh.write(f"# file: {title}; {len(rows)} rows\n")
        fh.writelines(f"# {line}\n" for line in rules + notes)
        fh.write("\t".join(columns) + "\n")
        for r in rows:
            assert len(r) == len(columns), (path, r)
            fh.write("\t".join(r) + "\n")
    return path, len(rows)


COMMON = (
    "eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are rounded to f32 and "
    "the oracle is computed at the rounded inputs; an oracle value is the nearest binary64 value of each "
    f"part; route O: mpmath {mpmath.__version__} at {DPS} digits"
)
VALUE_RULES = [
    COMMON,
    (
        "function a a_im b b_im: the inputs in the order of the signature (a_im, b_im: the imaginary part of a "
        "complex input, '-' for a real input; b '-': the function has one input)"
    ),
    (
        "o o_im: the oracle value (o_im '-': a real value); error: '-', or the error that the function must "
        "return: 'NoValue', 'InvalidInput:<name>' or 'Unsupported:<name>' (o is then '-')"
    ),
    (
        "route O check: |y - o| <= k * eps * scale (|.| of a complex number: its modulus). scale is |o| for "
        "ellipk, ellipe, nome, parameter_from_nome (the inputs are exact: 1 - m is exact); "
        "|o| + |u| |d o / d u| for the Jacobi functions of a real argument (and |z| |d o / d z| of a complex "
        "argument), |o| + |z| |d o / d z| + |ln q| |d o / d ln q| for the theta functions, |o| + |tau| |d o / d tau| "
        "for the modular functions: the change of the value when the argument changes by a relative eps"
    ),
    (
        "k (per function and value of the second input; per function for a function of one input): the smallest "
        "power of two >= 4 * (largest error of the float mirror of the stated "
        f"method in this type, tools/oracle/mirror.py, in units of eps * scale), at least {K_FLOOR}"
    ),
    (
        "x (route X): scipy.special (float64) ellipk, ellipe, ellipj where scipy has the function ('-': none, or "
        "dropped); check |y - x| <= k * eps * scale + |x - o|"
    ),
    (
        "route S (an independent calculation, generator only): the AGM and the theta-null series in mpmath, "
        "the theta series summed with no reduction at 120 digits, the addition formulas, the identities "
        "sn^2 + cn^2 = 1, dn^2 + m sn^2 = 1, F(am | m) = u, the theta-null forms of E4 and E6 and the eta "
        "product"
    ),
    (
        "a value above the largest finite value of the type is an error row NoValue; a value below 1e-305 "
        "(f64) or 1e-36 (f32), or above 1e300 (f64) or 1e36 (f32) up to that limit, has no row"
    ),
]
REDUCE_RULES = [
    COMMON,
    (
        "tau tau_im: the input; t t_im: the reduced point (a tau + b) / (c tau + d) of the rule of "
        "src/modular_group.rs (oracle: the same rule in mpmath on exact values); a b c d: the matrix "
        "(c > 0, or c = 0 and d = 1); r: the index of the 24th root of unity of eta"
    ),
    (
        "exact 1: every decision of the rule is farther from its threshold than 2^12 * eps * (1 + |tau| / Im tau), "
        "so a b c d r must be equal; exact 0: a point on or near the boundary of the fundamental domain: "
        "only ad - bc = 1, t in the domain and |t - (a tau + b) / (c tau + d)| are checked"
    ),
    "route O check: |t_y - t| <= k * eps * scale, scale = |t| + |tau| / |c tau + d|^2; k as in values.tsv",
    "error: '-' or the error of the input (the other columns are '-')",
]


def sha256(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out")
    ap.add_argument("--density", type=int, default=1)
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be a positive integer")
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.abspath(os.path.join(here, "..", ".."))
    if args.density > 1:
        if not args.out:
            ap.error("--out is required when --density is greater than 1")
        fixtures = os.path.realpath(os.path.join(root, "tests", "fixtures"))
        output = os.path.realpath(args.out)
        targets = [output] + [
            os.path.realpath(os.path.join(output, name))
            for name in ("values.tsv", "values_f32.tsv", "reduce.tsv", "reduce_f32.tsv", "MANIFEST")
        ]
        if any(os.path.commonpath([fixtures, target]) == fixtures for target in targets):
            ap.error("dense output must be outside tests/fixtures/")
    args.out = args.out or "tests/fixtures"
    Path(args.out).mkdir(parents=True, exist_ok=True)
    warnings.simplefilter("ignore")
    O.setup(DPS)
    t0 = time.time()
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {args.date}"
    )
    if args.density > 1:
        versions += f"; density {args.density}"
    files = []
    for kind in ("f64", "f32"):
        suf = "" if kind == "f64" else "_f32"
        notes = []
        rows, K = gen_kind(kind, notes, args.density)
        files.append(
            write(
                os.path.join(args.out, f"values{suf}.tsv"),
                versions,
                f"{kind} function values",
                ["function", "a", "a_im", "b", "b_im", "o", "o_im", "scale", "k", "x", "error"],
                rows,
                VALUE_RULES,
                notes,
            )
        )
        rrows, rk = reduce_rows(kind, args.density)
        files.append(
            write(
                os.path.join(args.out, f"reduce{suf}.tsv"),
                versions,
                f"{kind} reduction to the fundamental domain",
                [
                    "tau",
                    "tau_im",
                    "t",
                    "t_im",
                    "a",
                    "b",
                    "c",
                    "d",
                    "r",
                    "scale",
                    "k",
                    "exact",
                    "error",
                ],
                rrows,
                REDUCE_RULES,
                [f"largest error of the float mirror (units of eps * scale): {rk:.2f}"],
            )
        )
        counts = ", ".join(f"{n} {c[0]}/{c[1]}" for n, c in sorted(K.counts.items()))
        print(f"{kind}: {time.time() - t0:.1f} s; rows/error rows: {counts}", flush=True)
        for n in notes:
            print("  " + n, flush=True)
    tracked = files + [
        (os.path.join(here, n), 0) for n in ("oracle.py", "mirror.py", "gen_fixtures.py")
    ]
    with open(os.path.join(args.out, "MANIFEST"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a "
            "source file). Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py.\n"
        )
        for path, n in tracked:
            fh.write(f"{sha256(path)}  {n}  {os.path.relpath(os.path.abspath(path), root)}\n")


if __name__ == "__main__":
    main()
