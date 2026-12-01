"""Write tests/data/jacobi_any_m.tsv and its _f32 twin (sn, cn, dn for any finite m).

Run from the repository root (needs mpmath and numpy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_jacobi_any_m.py --date YYYY-MM-DD

Route O: mpmath ellipfun at 60 digits. Route S: the reciprocal and imaginary modulus
transformations with ellipfun at a parameter in [0, 1], at 100 digits. The factor k comes from
a numpy mirror of the same transformations on mirror.py. Nothing here calls the crate.
"""

import argparse
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import mpmath
import numpy as np
from mpmath import mp, mpf

import mirror as M
import oracle as O

NAMES = ("sn", "cn", "dn")
MS = [-1e6, -1.0, -1e-8, 1 + 1e-12, 2.0, 1e4]
US = [1e-3, 0.3, 2.5, 100.0]
BAD = [(0.5, math.nan), (0.5, math.inf), (math.nan, 2.0), (math.inf, -1.0)]


def route_o(u, m):
    with mp.workdps(60):
        values = [mpmath.ellipfun(n, u, m) for n in NAMES]
        if any(abs(mp.im(v)) > mpf(10) ** -35 * (1 + abs(v)) for v in values):
            raise SystemExit(f"route O: not real at u={u} m={m}")
        return [+mp.re(v) for v in values]


def route_s(u, m):
    with mp.workdps(100):
        u, m = mpf(u), mpf(m)
        scale, param = mpf(1), m
        if m > 1:
            scale, param = mp.sqrt(m), 1 / m
        elif m < 0:
            scale, param = mp.sqrt(1 - m), -m / (1 - m)
        s, c, d = [mp.re(mpmath.ellipfun(n, u * scale, param)) for n in NAMES]
        if m > 1:
            return [s / scale, d, c]
        if m < 0:
            return [s / (d * scale), c / d, 1 / d]
        return [s, c, d]


def mirror_any(mir, u, m):
    T = mir.T
    u, m = T(u), T(m)
    if not np.isfinite(m):
        return "InvalidInput:m"
    if not np.isfinite(u):
        return "InvalidInput:u"
    if m > 1:
        r = T(np.sqrt(m))
        s, c, d, _ = mir.jacobi(u * r, T(1) / m)
        return [s / r, d, c]
    if m < 0:
        n = T(1) - m
        r = T(np.sqrt(n))
        s, c, d, _ = mir.jacobi(u * r, -m / n)
        return [s / (d * r), c / d, T(1) / d]
    return mir.jacobi(u, m)[:3]


def rows_of(T, eps):
    mir = M.Mirror(T)
    rows = []
    for m in MS:
        m = float(T(m))
        group, worst = [], [0.0] * 3
        for u in US:
            u = float(T(u))
            o = route_o(mpf(u), mpf(m))
            with mp.workdps(60):
                du = O.jacobi_d(mpf(u), mpf(m), o + [None])[:3]
                sc = [abs(v) + abs(mpf(u) * d) for v, d in zip(o, du)]
                if any(abs(a - b) > mpf(10) ** -35 * w for a, b, w in zip(o, route_s(u, m), sc)):
                    raise SystemExit(f"routes O and S differ at u={u} m={m}")
                with np.errstate(all="ignore"):
                    y = mirror_any(mir, u, m)
                err = [float(abs(mpf(float(a)) - b) / (eps * w)) for a, b, w in zip(y, o, sc)]
            worst = [max(a, b) for a, b in zip(worst, err)]
            group.append((u, o, sc))
        ks = [max(16, 2 ** math.ceil(math.log2(max(1.0, 4 * e)))) for e in worst]
        for u, o, sc in group:
            cells = [c for v, w, k in zip(o, sc, ks) for c in (repr(float(v)), repr(float(w)), str(k))]
            rows.append([repr(u), repr(m)] + cells + ["-"])
        print(f"{T.__name__} m={m}: mirror error {[f'{e:.3g}' for e in worst]}, k {ks}")
    for u, m in BAD:
        rows.append([repr(u), repr(m)] + ["-"] * 9 + [mirror_any(mir, u, m)])
    return rows


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    root = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    versions = (f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
                f"numpy {np.__version__}; date {args.date}")
    O.setup(60)
    for suffix, T, eps in (("", np.float64, 2.0 ** -52), ("_f32", np.float32, 2.0 ** -23)):
        rows = rows_of(T, eps)
        head = [
            f"# generator: tools/oracle/gen_jacobi_any_m.py 1.0; {versions}",
            f"# file: {T.__name__} Jacobi sn, cn, dn for any finite m; {len(rows)} rows",
            f"# eps = {'2^-52' if T is np.float64 else '2^-23'}; inputs are rounded to the type; "
            "route O: mpmath ellipfun at 60 digits; route S: the transformations at 100 digits",
            "# route O check: |y - o| <= k * eps * scale, scale = |o| + |u| |d o / d u|",
            "# k (per function and m): smallest power of two >= 4 * (largest error of the numpy "
            "mirror of the method in units of eps * scale), at least 16",
            "# error: '-' or the error that the function must return",
            "\t".join(["key", "u", "m"] + [n + s for n in NAMES for s in ("", "_scale", "_k")]
                      + ["error"]),
        ]
        path = os.path.join(root, "tests", "data", f"jacobi_any_m{suffix}.tsv")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(head + ["\t".join(["jacobi_sn_any_m"] + r) for r in rows]) + "\n")


if __name__ == "__main__":
    main()
