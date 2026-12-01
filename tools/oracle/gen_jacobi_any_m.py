"""Write tests/data/jacobi_any_m.tsv and its _f32 twin (sn, cn, dn for any finite m).

Run from the repository root with the oracle Python (needs mpmath, numpy and scipy):

    nice -n 10 python3 -I tools/oracle/gen_jacobi_any_m.py --date YYYY-MM-DD

Route O: mpmath ellipfun at 60 digits. Route S: the reciprocal and imaginary modulus
transformations with ellipfun at a parameter in [0, 1], at 100 digits. The factor k comes from
a numpy mirror of the same transformations on mirror.py. Nothing here calls the crate.
"""

import argparse
import math
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

import mirror
import mpmath
import numpy as np
import oracle
import scipy
from gen_fixtures import fmt, pow2ceil
from mpmath import mp, mpf

MS = [-1e6, -1.0, -1e-8, 1 + 1e-12, 2.0, 1e4]
US = [1e-3, 0.3, 2.5, 100.0]
BAD = [(0.5, math.nan), (0.5, math.inf), (math.nan, 2.0), (math.inf, -1.0)]
NumericFunction = Callable[..., Any]

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    data = Path(__file__).resolve().parents[2] / "tests" / "data"
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}; date {args.date}"
    )
    columns = [n + c for n in ("sn", "cn", "dn") for c in ("", "_scale", "_k")]
    oracle.setup(60)
    for suffix, num, eps in (("", np.float64, 2.0**-52), ("_f32", np.float32, 2.0**-23)):
        mir = mirror.Mirror(num)
        rows = []
        for m in (float(num(v)) for v in MS):
            group, worst = [], [0.0] * 3
            for u in (float(num(v)) for v in US):
                # Route S and the float mirror apply the same mathematical transformations.
                with mp.workdps(100), np.errstate(all="ignore"):
                    transformed = []
                    routes: tuple[tuple[NumericFunction, NumericFunction, NumericFunction], ...] = (
                        (mpf, oracle.jacobi_o, mp.sqrt), (num, mir.jacobi, np.sqrt)
                    )
                    for cast, jacobi, sqrt in routes:
                        uu, mm, one = cast(u), cast(m), cast(1)
                        if mm > one:
                            r = sqrt(mm)
                            sn, cn, dn = jacobi(uu * r, one / mm)[:3]
                            triple = [sn / r, dn, cn]
                        elif mm < 0:
                            r = sqrt(one - mm)
                            sn, cn, dn = jacobi(uu * r, -mm / (one - mm))[:3]
                            triple = [sn / (dn * r), cn / dn, one / dn]
                        else:
                            triple = jacobi(uu, mm)[:3]
                        transformed.append(triple)
                    s, y = transformed
                with mp.workdps(60):
                    values = [mpmath.ellipfun(n, mpf(u), mpf(m)) for n in ("sn", "cn", "dn")]
                    if any(abs(v.imag) > mpf(10) ** -35 * (1 + abs(v)) for v in values):
                        sys.exit(f"route O: not real at u={u} m={m}")
                    o = [v.real for v in values]
                    du = oracle.jacobi_d(mpf(u), mpf(m), [*o, None])[:3]
                    sc = [abs(v) + abs(mpf(u) * d) for v, d in zip(o, du, strict=True)]
                    if any(
                        abs(a - b) > mpf(10) ** -35 * w
                        for a, b, w in zip(o, s, sc, strict=True)
                    ):
                        sys.exit(f"routes O and S differ at u={u} m={m}")
                    err = [
                        float(abs(mpf(float(a)) - b) / (eps * w))
                        for a, b, w in zip(y, o, sc, strict=True)
                    ]
                worst = [max(pair) for pair in zip(worst, err, strict=True)]
                group.append((u, o, sc))
            ks = [max(16, pow2ceil(4 * e)) for e in worst]
            for u, o, sc in group:
                cells = [
                    cell
                    for v, w, k in zip(o, sc, ks, strict=True)
                    for cell in (fmt(v), fmt(w), str(k))
                ]
                rows.append([repr(u), repr(m), *cells, "-"])
            print(f"{num.__name__} m={m}: mirror error {[f'{e:.3g}' for e in worst]}, k {ks}")
        for u, m in BAD:
            name = "u" if math.isfinite(m) else "m"
            rows.append([repr(u), repr(m), *["-"] * 9, f"InvalidInput:{name}"])
        head = [
            f"# generator: tools/oracle/gen_jacobi_any_m.py 1.0; {versions}",
            f"# file: {num.__name__} Jacobi sn, cn, dn for any finite m; {len(rows)} rows",
            (
                f"# eps = {'2^-52' if num is np.float64 else '2^-23'}; inputs are rounded to the "
                "type; route O: mpmath ellipfun at 60 digits; route S: the transformations at "
                "100 digits"
            ),
            "# route O check: |y - o| <= k * eps * scale, scale = |o| + |u| |d o / d u|",
            (
                "# k (per function and m): smallest power of two >= 4 * (largest error of the "
                "numpy mirror of the method in units of eps * scale), at least 16"
            ),
            "# error: '-' or the error that the function must return",
            "\t".join(["key", "u", "m", *columns, "error"]),
        ]
        lines = head + ["\t".join(["jacobi_sn_any_m", *r]) for r in rows]
        data.mkdir(exist_ok=True, parents=True)
        with (data / f"jacobi_any_m{suffix}.tsv").open("w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(lines) + "\n")
