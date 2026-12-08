"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath, numpy and scipy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the mpmath functions at DPS digits (oracle.py). Route S: an independent second
calculation in mpmath (oracle.py); the run stops when O and S differ by more than OS_TOL times
the scale of the row. Route X: scipy.special in float64 where scipy has the function (ellipk,
ellipe, ellipj), a coarse check. The tolerance factor k of each row comes from the float mirror
of the stated methods (mirror.py). Nothing here calls the crate.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import os
import sys
import time
import warnings
from collections.abc import Callable
from pathlib import Path
from typing import NamedTuple, TypeVar, overload

sys.path.insert(0, str(Path(__file__).resolve().parent))

import mirror
import mpmath
import numpy as np
import oracle
import scipy
from mpmath import mp, mpc, mpf
from scipy import special as sp

Sample = TypeVar("Sample")
Number = float | complex | mpf | mpc
Reference = mpf | mpc
Cell = str | tuple[str, float]
Key = tuple[str, ...]
ValueFn = Callable[..., Number | None]
SecondFn = Callable[[], Reference | tuple[str, Reference] | None]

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
# ellipe inputs between the M_GRID points where the float mirror errs most (10x denser grid run).
E_EXTRA = [0.999999999999727, -9000001000.0, -100009000000000.0, -900001000000000.0]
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


def refine(samples: list[Sample], density: int) -> list[Sample]:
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
    following = [dict(zip(g, g[1:] + g[-1:], strict=False)) for g in grids]
    result = list(samples)
    for j in range(1, density):
        t = j / density
        for point in points:
            new = tuple(v + (following[i][v] - v) * t for i, v in enumerate(point))
            result.append(new if tuples else new[0])
    return result


def fmt(v: float | mpf | None) -> str:
    """Format a cell using the fixture spellings for absent and nonfinite values."""
    if v is None:
        return "-"
    v = float(v)
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def pow2ceil(v: float) -> int:
    """Return the least power of two at least as large as v, with a floor of one."""
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


class Routes(NamedTuple):
    """Group the value, scale and independent validation callbacks for one row."""

    oracle_fn: ValueFn
    mirror_fn: ValueFn
    scale_fn: Callable[[Reference], mpf] | None = None
    s_fn: SecondFn | None = None
    x_fn: Callable[..., float | None] | None = None


class Fixture(NamedTuple):
    """Describe a fixture table and its header text."""

    title: str
    columns: list[str]
    rows: list[list[str]]
    rules: list[str]
    notes: list[str]


class Kind:
    """Collect rounded inputs, validation results and tolerance groups for one type."""

    def __init__(self, kind: str) -> None:
        """Initialize the mirror and row accumulators for the selected float type."""
        self.kind = kind
        self.T = DT[kind]
        self.eps = EPS[kind]
        self.mir = mirror.Mirror(self.T)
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

    def r(self, v: complex) -> float | complex:
        """Round an input to the type (a real or a complex number)."""
        if isinstance(v, complex):
            return complex(float(self.T(v.real)), float(self.T(v.imag)))
        return float(self.T(v))

    def mirror_value(
        self, key: Key, args: list[float | complex], mirror_fn: ValueFn
    ) -> tuple[Number | None, str | None]:
        """Evaluate the mirror and translate its domain errors to fixture cells."""
        y = None
        try:
            with np.errstate(all="ignore"):
                y = mirror_fn(*args)
            merr = None
        except mirror.Invalid as e:
            merr = f"InvalidInput:{e.args[0]}"
        except mirror.Unsupported as e:
            merr = f"Unsupported:{e.args[0]}"
        except mirror.NoValue:
            merr = "NoValue"
        except mirror.NoConvergence:
            message = f"{self.kind} {key}: the mirror does not converge"
            raise SystemExit(message) from None
        return y, merr

    @staticmethod
    def input_cells(args: list[float | complex], complex_args: list[bool]) -> list[str]:
        """Expand real and complex inputs to four fixture cells."""
        cells = []
        for a, c in zip(args, complex_args, strict=False):
            if c:
                value = complex(a)
                cells += [fmt(value.real), fmt(value.imag)]
            else:
                cells += [fmt(a), "-"]
        while len(cells) < 4:
            cells += ["-", "-"]
        return cells

    def check_second_route(self, key: Key, o: Reference, sc: mpf, s_fn: SecondFn) -> None:
        """Check the independent second route against the oracle scale."""
        s = s_fn()
        if isinstance(s, tuple):
            d = s[1]
        else:
            if s is None:
                message = f"{self.kind} {key}: route S has no value"
                raise SystemExit(message)
            d = abs(s - o) / max(sc, mpf(10) ** -45)
        self.os_max = max(self.os_max, d)
        if d > OS_TOL:
            message = f"{self.kind} {key}: routes O and S differ by {d} of the scale"
            raise SystemExit(message)

    def mirror_error(
        self, key: Key, y: Number, o: Reference, sc: mpf, *, is_complex: bool
    ) -> float:
        """Measure the mirror error in units of epsilon times the scale."""
        yv = complex(y) if is_complex else float(y)
        if sc == 0:
            if yv != 0:
                message = f"{self.kind} {key}: the oracle is 0 but the mirror gives {yv}"
                raise SystemExit(message)
            err = 0.0
        else:
            err = float(abs((mpc(yv) if is_complex else mpf(yv)) - o) / (self.eps * sc))
        return err

    def third_route(
        self,
        args: list[float | complex],
        o: Reference,
        sc: mpf,
        x_fn: Callable[..., float | None] | None,
    ) -> float | None:
        """Return a scipy value when its difference from the oracle is acceptable."""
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
        function: str,
        args: list[float | complex],
        complex_args: list[bool],
        routes: Routes,
    ) -> None:
        """Append one validated row.

        args: the rounded inputs. oracle_fn(*mp args) -> mp value or None;
        mirror_fn(*args) -> value or raises; scale_fn(o) -> mp scale; s_fn() -> route S value
        (or a residual when it returns ('res', value)).
        """
        oracle_fn, mirror_fn, scale_fn, s_fn, x_fn = routes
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
        margs = [mpc(a) if c else mpf(a) for a, c in zip(args, complex_args, strict=False)]
        o = oracle_fn(*margs)
        is_complex = isinstance(o, mpc)
        if o is not None and abs(o) > MAXV[self.kind]:
            o = None
        if o is None:
            if merr != "NoValue":
                message = f"{self.kind} {key}: the oracle has no value, the mirror gives {y}"
                raise SystemExit(message)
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
            message = f"{self.kind} {key}: the oracle is {o} but the mirror gives {merr}"
            raise SystemExit(message)
        sc = scale_fn(o) if scale_fn else abs(o)
        if s_fn is not None:
            self.check_second_route(key, o, sc, s_fn)
        assert y is not None
        err = self.mirror_error(key, y, o, sc, is_complex=is_complex)
        group = tolerance_group(function, args)
        self.kmax[group] = max(self.kmax.get(group, 0.0), err)
        x = self.third_route(args, o, sc, x_fn)
        ocells = [fmt(mp.re(o)), fmt(mp.im(o))] if is_complex else [fmt(o), "-"]
        self.rows.append([function, *cells, *ocells, fmt(sc), ("ERR", err), fmt(x), "-", group[1]])
        self.counts.setdefault(function, [0, 0])
        self.counts[function][0] += 1

    def finish(self) -> list[list[str]]:
        """Replace pending tolerance markers and return the completed fixture rows."""
        out = []
        for original in self.rows:
            row = original
            if isinstance(row[8], tuple):
                k = max(K_FLOOR, pow2ceil(4 * self.kmax[(row[0], row[-1])]))
                row = [*row[:8], str(k), *row[9:]]
                row = row[:-1]
            out.append(row)
        return out


def tolerance_group(function: str, args: list[float | complex]) -> tuple[str, str]:
    """Keep the constant E(0) endpoint independent of negative-m cancellation."""
    if function == "ellipe" and args[0] == 0:
        return function, "m=0"
    if function == "ellipe" and (args[0] > 1 - 1e-8 or args[0] <= -1e9):
        # E = K (1 - s): the sum s cancels near m = 1 and grows with -m; a separate bound.
        return function, "cancellation"
    return function, str(args[1]) if len(args) > 1 else ""


def generate_complete(K: Kind, density: int) -> None:
    """Append complete elliptic integral rows in grid order."""
    mir = K.mir

    def x1(f: Callable[[float], float]) -> Callable[[float], float]:
        def g(m: float) -> float:
            with np.errstate(all="ignore"):
                return float(f(m))

        return g

    # complete elliptic integrals (seed)
    for raw_m in refine(M_GRID, density) + M_BAD + E_EXTRA:
        m = K.r(raw_m)

        def s_k(m: float = m) -> mpf:
            return oracle.agm_ke_s(mpf(m))[0]

        def s_e(m: float = m) -> mpf:
            return oracle.agm_ke_s(mpf(m))[1]

        K.add(
            "ellipk",
            [m],
            [False],
            Routes(
                oracle.ellipk_o,
                mir.ellipk,
                s_fn=s_k,
                x_fn=x1(sp.ellipk) if m >= 0 else None,
            ),
        )
        K.add(
            "ellipe",
            [m],
            [False],
            Routes(
                oracle.ellipe_o,
                mir.ellipe,
                s_fn=s_e,
                x_fn=x1(sp.ellipe) if m >= 0 else None,
            ),
        )


def generate_nome(K: Kind, density: int) -> None:
    """Append nome and inverse nome rows in grid order."""
    mir = K.mir
    # nome and its inverse
    for raw_m in [
        *refine([v for v in M_GRID if 0 <= v <= 1], density),
        -0.1,
        1.5,
        math.nan,
        math.inf,
    ]:
        m = K.r(raw_m)
        K.add(
            "nome",
            [m],
            [False],
            Routes(oracle.nome_o, mir.nome, s_fn=lambda m=m: oracle.nome_s(mpf(m))),
        )
    for raw_q in [*refine(Q_GRID, density), -0.1, 1.1, math.nan]:
        q = K.r(raw_q)
        K.add(
            "parameter_from_nome",
            [q],
            [False],
            Routes(
                oracle.parameter_from_nome_o,
                mir.parameter_from_nome,
                s_fn=lambda q=q: oracle.parameter_from_nome_s(mpf(q)),
            ),
        )


def jacobi_pairs(K: Kind) -> list[tuple[float, float]]:
    """Build real Jacobi input pairs, including odd multiples of K."""
    pairs = []
    for raw_m in MJ_GRID:
        m = K.r(raw_m)
        pairs.extend((K.r(u), m) for u in U_GRID)
        if m < 1:
            kk = float(mpmath.ellipk(m))
            pairs.extend((K.r(f * kk), m) for f in (1, 3))
    return pairs


def generate_jacobi(K: Kind, density: int) -> None:
    """Append real Jacobi rows and their independent checks."""
    mir = K.mir
    # Jacobi functions of a real argument
    pairs = jacobi_pairs(K)
    pairs = refine(pairs, density)
    pairs += [(0.5, -0.1), (0.5, 1.1), (0.5, math.nan), (math.nan, 0.5), (math.inf, 0.5)]
    cache = {}
    for raw_u, raw_m in pairs:
        u, m = K.r(raw_u), K.r(raw_m)

        def vals(u: float, m: float) -> tuple[mpf, ...]:
            kk = (u, m)
            if kk not in cache:
                cache[kk] = oracle.jacobi_o(u, m)
            return cache[kk]

        for i, name in enumerate(JACOBI):

            def o_fn(uu: mpf, mm: mpf, i: int = i) -> Reference | None:
                return vals(uu, mm)[i]

            def m_fn(uu: mpf, mm: mpf, i: int = i) -> float | complex:
                return mir.jacobi(uu, mm)[i]

            def sc_fn(o: Reference, u: float = u, m: float = m, i: int = i) -> mpf:
                v = vals(mpf(u), mpf(m))
                return abs(o) + abs(mpf(u)) * abs(oracle.jacobi_d(mpf(u), mpf(m), v)[i])

            def s_fn(u: float = u, m: float = m) -> Reference | tuple[str, Reference] | None:
                v = vals(mpf(u), mpf(m))
                return ("res", oracle.jacobi_s_check(mpf(u), mpf(m), v))

            def x_fn(uu: mpf, mm: mpf, i: int = i) -> float:
                with np.errstate(all="ignore"):
                    return float(sp.ellipj(uu, mm)[i])

            K.add(
                name,
                [u, m],
                [False, False],
                Routes(o_fn, m_fn, scale_fn=sc_fn, s_fn=s_fn, x_fn=x_fn),
            )


def generate_jacobi_complex(K: Kind, density: int) -> None:
    """Append complex Jacobi rows, including near-pole inputs."""
    mir = K.mir
    # Jacobi functions of a complex argument
    zs = [complex(x, y) for x in ZX for y in ZY]
    cpairs = [(K.r(z), K.r(m)) for m in MC_GRID for z in zs]
    cpairs = refine(cpairs, density)
    for raw_m in (0.3, 0.7):
        m = K.r(raw_m)
        cpairs.append((K.r(complex(0, float(mpmath.ellipk(1 - mpf(m))))), m))
    cpairs += [
        (0.5 + 0.5j, -0.1),
        (0.5 + 0.5j, 1.5),
        (complex(math.nan, 0), 0.5),
        (complex(0, math.inf), 0.5),
    ]
    ccache = {}
    for raw_z, raw_m in cpairs:
        z, m = K.r(complex(raw_z)), K.r(raw_m)

        def cvals(z: complex, m: float) -> tuple[mpc, ...] | None:
            kk = (complex(z), float(m))
            if kk not in ccache:
                ccache[kk] = oracle.jacobi_complex_o(mpc(z), mpf(m))
            return ccache[kk]

        for i, name in enumerate(JACOBI_C):

            def o_fn(zz: mpc, mm: mpf, i: int = i) -> Reference | None:
                v = cvals(zz, mm)
                return None if v is None else v[i]

            def m_fn(zz: mpc, mm: mpf, i: int = i) -> float | complex:
                return mir.jacobi_complex(complex(zz), float(mm))[i]

            def sc_fn(o: Reference, z: complex = z, m: float = m, i: int = i) -> mpf:
                v = cvals(z, m)
                return abs(o) + abs(mpc(z)) * abs(oracle.jacobi_complex_d(mpc(z), mpf(m), v)[i])

            def s_fn(
                z: complex = z, m: float = m, i: int = i
            ) -> Reference | tuple[str, Reference] | None:
                v = oracle.jacobi_complex_s(mpc(z), mpf(m))
                return None if v is None else v[i]

            K.add(name, [z, m], [True, False], Routes(o_fn, m_fn, scale_fn=sc_fn, s_fn=s_fn))


def generate_theta(K: Kind, density: int) -> None:
    """Append theta rows for supported, unsupported and invalid inputs."""
    mir = K.mir
    # theta functions
    targs = [(K.r(complex(z)), K.r(complex(q))) for q in THETA_Q for z in THETA_Z]
    targs = refine(targs, density)
    targs += [
        (K.r(complex(0.5 + 0.5j)), K.r(complex(q))) for q in THETA_Q_UNSUPPORTED + THETA_Q_BAD
    ]
    targs += [(K.r(z), K.r(complex(0.5))) for z in THETA_Z_BAD]
    for raw_z, raw_q in targs:
        z, q = K.r(raw_z), K.r(raw_q)
        for n, name in enumerate(THETA, start=1):
            K.add(
                name,
                [z, q],
                [True, True],
                Routes(
                    lambda zz, qq, n=n: oracle.theta_o(n, zz, qq),
                    lambda zz, qq, n=n: mir.theta(n, complex(zz), complex(qq)),
                    scale_fn=lambda o, z=z, q=q, n=n: oracle.theta_scale(n, mpc(z), mpc(q), o),
                    s_fn=lambda z=z, q=q, n=n: oracle.theta_s(n, mpc(z), mpc(q)),
                ),
            )


def generate_modular(K: Kind, density: int) -> None:
    """Append modular function rows using the reduced oracle routes."""
    mir = K.mir
    # modular functions
    mfun = {
        "eisenstein_e4": lambda t: mir.eisenstein(4, t),
        "eisenstein_e6": lambda t: mir.eisenstein(6, t),
        "modular_discriminant": mir.modular_discriminant,
        "klein_j": mir.klein_j,
        "dedekind_eta": mir.dedekind_eta,
    }

    def modular_s(name: str, tau: complex) -> Reference:
        # Dense grids can approach cusps where E4^3 - E6^2 cancels.
        # Keep the route and its threshold, with guard digits for that subtraction.
        with mp.workdps(DPS + (400 if density > 1 and name == "modular_discriminant" else 0)):
            return oracle.modular_s(name, mpc(tau))

    for raw_tau in refine(TAU, density) + TAU_BAD:
        tau = K.r(complex(raw_tau))
        for name in MODULAR:
            K.add(
                name,
                [tau],
                [True],
                Routes(
                    lambda t, name=name: oracle.modular_o(name, t),
                    lambda t, name=name: mfun[name](complex(t)),
                    scale_fn=lambda o, tau=tau, name=name: oracle.modular_scale(name, mpc(tau), o),
                    s_fn=lambda tau=tau, name=name: modular_s(name, tau),
                ),
            )


def gen_kind(kind: str, notes: list[str], density: int = 1) -> tuple[list[list[str]], Kind]:
    """Generate value rows for one float type and append validation notes."""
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


def reduce_rows(kind: str, density: int = 1) -> tuple[list[list[str]], float]:
    """Generate reduction rows and their common tolerance factor."""
    T = DT[kind]
    mir = mirror.Mirror(T)
    eps = EPS[kind]
    rows, kmax = [], 0.0
    taus = TAU + [
        complex(x, y) for x in (-0.49, 0.03, 0.77, 3.3, -12.6) for y in (0.02, 0.3, 0.95, 2.0)
    ]
    pending = []
    seen = set()
    for raw_tau in refine(taus, density):
        tau = complex(float(T(raw_tau.real)), float(T(raw_tau.imag)))
        if tau in seen:
            continue
        seen.add(tau)
        tp, a, b, c, d, r, margin = oracle.reduce_tau(mpc(tau))
        y = mir.reduce_tau(tau)
        ty, ya, yb, yc, yd, yr, _ = y
        same = (int(ya), int(yb), int(yc), int(yd), yr) == (a, b, c, d, r)
        cond = 1 + abs(tau) / tau.imag
        exact = margin > 2**12 * eps * cond
        if exact and not same:
            message = f"{kind} reduce {tau}: the mirror matrix differs with margin {margin}"
            raise SystemExit(message)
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
    rows.extend(
        [fmt(tau.real), fmt(tau.imag)] + ["-"] * 10 + ["InvalidInput:tau"] for tau in TAU_BAD
    )
    return rows, kmax


def write(path: Path, versions: str, fixture: Fixture) -> tuple[Path, int]:
    """Write one fixture file with its unchanged header and column order."""
    title, columns, rows, rules, notes = fixture
    with path.open("w", encoding="utf-8", newline="\n") as fh:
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
    "the oracle is computed at the rounded inputs; an oracle value is the nearest binary64 "
    "value of each "
    f"part; route O: mpmath {mpmath.__version__} at {DPS} digits"
)
VALUE_RULES = [
    COMMON,
    (
        "function a a_im b b_im: the inputs in the order of the signature (a_im, b_im: the "
        "imaginary part of a "
        "complex input, '-' for a real input; b '-': the function has one input)"
    ),
    (
        "o o_im: the oracle value (o_im '-': a real value); error: '-', or the error that the "
        "function must "
        "return: 'NoValue', 'InvalidInput:<name>' or 'Unsupported:<name>' (o is then '-')"
    ),
    (
        "route O check: |y - o| <= k * eps * scale (|.| of a complex number: its modulus). "
        "scale is |o| for "
        "ellipk, ellipe, nome, parameter_from_nome (the inputs are exact: 1 - m is exact); "
        "|o| + |u| |d o / d u| for the Jacobi functions of a real argument (and |z| |d o / d "
        "z| of a complex "
        "argument), |o| + |z| |d o / d z| + |ln q| |d o / d ln q| for the theta functions, |o| "
        "+ |tau| |d o / d tau| "
        "for the modular functions: the change of the value when the argument changes by a "
        "relative eps"
    ),
    (
        "k (per function and value of the second input; per function for a function of one "
        "input): the smallest "
        "power of two >= 4 * (largest error of the float mirror of the stated "
        f"method in this type, tools/oracle/mirror.py, in units of eps * scale), at least {K_FLOOR}"
    ),
    (
        "x (route X): scipy.special (float64) ellipk, ellipe, ellipj where scipy has the "
        "function ('-': none, or "
        "dropped); check |y - x| <= k * eps * scale + |x - o|"
    ),
    (
        "route S (an independent calculation, generator only): the AGM and the theta-null "
        "series in mpmath, "
        "the theta series summed with no reduction at 120 digits, the addition formulas, the "
        "identities "
        "sn^2 + cn^2 = 1, dn^2 + m sn^2 = 1, F(am | m) = u, the theta-null forms of E4 and E6 "
        "and the eta "
        "product"
    ),
    (
        "a value above the largest finite value of the type is an error row NoValue; a value "
        "below 1e-305 "
        "(f64) or 1e-36 (f32), or above 1e300 (f64) or 1e36 (f32) up to that limit, has no row"
    ),
]
REDUCE_RULES = [
    COMMON,
    (
        "tau tau_im: the input; t t_im: the reduced point (a tau + b) / (c tau + d) of the rule of "
        "src/modular_group.rs (oracle: the same rule in mpmath on exact values); a b c d: the "
        "matrix "
        "(c > 0, or c = 0 and d = 1); r: the index of the 24th root of unity of eta"
    ),
    (
        "exact 1: every decision of the rule is farther from its threshold than 2^12 * eps * "
        "(1 + |tau| / Im tau), "
        "so a b c d r must be equal; exact 0: a point on or near the boundary of the "
        "fundamental domain: "
        "only ad - bc = 1, t in the domain and |t - (a tau + b) / (c tau + d)| are checked"
    ),
    (
        "route O check: |t_y - t| <= k * eps * scale, scale = |t| + |tau| / |c tau + d|^2; k as in "
        "values.tsv"
    ),
    "error: '-' or the error of the input (the other columns are '-')",
]


def sha256(path: Path) -> str:
    """Compute the SHA-256 digest of a fixture or generator source."""
    with path.open("rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main() -> None:
    """Generate fixtures and the manifest for the requested date and density."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out")
    ap.add_argument("--density", type=int, default=1)
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be a positive integer")
    here = Path(__file__).resolve().parent
    root = here.parent.parent
    if args.density > 1:
        if not args.out:
            ap.error("--out is required when --density is greater than 1")
        fixtures = (root / "tests" / "fixtures").resolve()
        output = Path(args.out).resolve()
        targets = [output] + [
            (output / name).resolve()
            for name in ("values.tsv", "values_f32.tsv", "reduce.tsv", "reduce_f32.tsv", "MANIFEST")
        ]
        if any(Path(os.path.commonpath([fixtures, target])) == fixtures for target in targets):
            ap.error("dense output must be outside tests/fixtures/")
    args.out = args.out or "tests/fixtures"
    Path(args.out).mkdir(parents=True, exist_ok=True)
    warnings.simplefilter("ignore")
    oracle.setup(DPS)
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
                Path(args.out) / f"values{suf}.tsv",
                versions,
                Fixture(
                    f"{kind} function values",
                    ["function", "a", "a_im", "b", "b_im", "o", "o_im", "scale", "k", "x", "error"],
                    rows,
                    VALUE_RULES,
                    notes,
                ),
            )
        )
        rrows, rk = reduce_rows(kind, args.density)
        files.append(
            write(
                Path(args.out) / f"reduce{suf}.tsv",
                versions,
                Fixture(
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
                ),
            )
        )
        counts = ", ".join(f"{n} {c[0]}/{c[1]}" for n, c in sorted(K.counts.items()))
        print(f"{kind}: {time.time() - t0:.1f} s; rows/error rows: {counts}", flush=True)
        for n in notes:
            print("  " + n, flush=True)
    tracked = files + [(here / n, 0) for n in ("oracle.py", "mirror.py", "gen_fixtures.py")]
    with (Path(args.out) / "MANIFEST").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a "
            "source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py.\n"
        )
        for path, n in tracked:
            fh.write(f"{sha256(path)}  {n}  {os.path.relpath(path.absolute(), root)}\n")


if __name__ == "__main__":
    main()
