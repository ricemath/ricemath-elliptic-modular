"""Generate independent Weierstrass references and measured float bounds."""

import argparse
import math
import platform
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mirror
import oracle
from gen_fixtures import fmt, pow2ceil, scipy
from gen_fixtures import mpmath as mp


def reference(z: mp.mpc | None, tau: mp.mpc) -> tuple[mp.mpc, mp.mpc]:
    """Evaluate theta quotients at 60 digits, independently of the Rust code."""
    if z is None:
        return (4 * mp.pi**4 / 3 * oracle.modular_o("eisenstein_e4", tau),
                8 * mp.pi**6 / 27 * oracle.modular_o("eisenstein_e6", tau))
    tp, _, _, c, d, _, _ = oracle.reduce_tau(tau)
    s = c * tau + d
    w = z / s
    w -= mp.nint(w.imag / tp.imag) * tp
    w -= mp.nint(w.real)
    q = mp.exp(mp.j * mp.pi * tp)
    t2, t3, t4 = [mp.jtheta(n, 0, q) for n in (2, 3, 4)]
    a, b, cc, dd = [mp.jtheta(n, mp.pi * w, q) for n in (1, 2, 3, 4)]
    p = mp.pi**2 * ((t2 * t3 * dd / a)**2 - (t2**4 + t3**4) / 3)
    dp = -2 * mp.pi**3 * (t2 * t3 * t4)**2 * b * cc * dd / a**3
    return p / s**2, dp / s**3


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    oracle.setup(60)
    root = Path(__file__).resolve().parents[2]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        m = mirror.Mirror(dtype)
        header = (f"# gen_weierstrass.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {scipy.__version__}; {args.date}; 60 digits")
        header += "; fields: key zr zi tr ti status (or oi scale k)x2"
        header += "; bound=k*eps*scale; eps=2^-52 or 2^-23; scale=|o|+|z dz|+|tau dt|"
        lines = [header]
        for raw in (1j, complex(-0.5, math.sqrt(3) / 2), 0.1+1.2j, -0.45+0.05j, 0.3+0.2j):
            tau = mp.mpc(complex(m.C(raw)))
            for raw_z in (None, 0.001, complex(tau / 2), 0.3+0.2j, 2.7-1.1j):
                invariant = raw_z is None
                z = mp.mpc(0 if invariant else complex(m.C(raw_z)))
                cells = ["weierstrass_g2" if invariant else "weierstrass_p",
                         *map(fmt, (z.real, z.imag, tau.real, tau.imag)), "ok"]
                if not invariant and z == tau:
                    lines.append("\t".join([*cells[:-1], "NoValue"]))
                    continue
                fun = (lambda _zz, tt: reference(None, tt)) if invariant else reference
                values = fun(z, tau)
                mz, mtau = m.C(complex(z)), m.C(complex(tau))
                T, pi = m.T, m.pi
                if invariant:
                    measured = (m.eisenstein(4, mtau) * (T(4) * pi**4 / T(3)),
                                m.eisenstein(6, mtau) * (T(8) * pi**6 / T(27)))
                else:
                    tp, _, _, _, _, _, s = m.reduce_tau(mtau)
                    w = mz / s
                    w -= m.round(T(w.imag) / T(tp.imag)) * tp
                    w = m.cx(T(w.real) - m.round(T(w.real)), T(w.imag))
                    q = m.cexp(m.cx(-pi * T(tp.imag), pi * T(tp.real)))
                    t2, t3, t4 = [m.theta(n, m.cx(0, 0), q) for n in (2, 3, 4)]
                    a, b, cc, dd = [m.theta(n, w * pi, q) for n in (1, 2, 3, 4)]
                    ratio = t2 * t3 * dd / a
                    p = (ratio * ratio - (t2**4 + t3**4) / T(3)) * (pi * pi)
                    product = t2 * t3 * t4
                    dp = product * product * b * cc * dd / (a * a * a) * (-T(2) * pi * pi * pi)
                    measured = p / (s * s), dp / (s * s * s)
                for j, value in enumerate(values):
                    dz = (0 if invariant else
                          mp.diff(lambda zz, j=j, f=fun, t=tau: f(zz, t)[j], z))
                    dt = mp.diff(lambda tt, j=j, f=fun, zz=z: f(zz, tt)[j], tau)
                    scale = abs(value) + abs(z) * abs(dz) + abs(tau) * abs(dt)
                    error = abs(mp.mpc(complex(measured[j])) - value) / (float(m.eps) * scale)
                    k = max(16, pow2ceil(float(4 * error)))
                    cells += [mp.nstr(value.real, 22), mp.nstr(value.imag, 22),
                              mp.nstr(scale, 22), str(k)]
                if not invariant:
                    g2, g3 = reference(None, tau)
                    p, dp = values
                    assert abs(dp**2 - 4 * p**3 + g2 * p + g3) < mp.mpf("1e-35") * (1 + abs(p)**3)
                    for shift in (1, tau):
                        assert all(abs(a - b) < mp.mpf("1e-35") * (1 + abs(a))
                                   for a, b in zip(values, reference(z + shift, tau), strict=True))
                lines.append("\t".join(cells))
        lines += ["weierstrass_p\t0\t0\t0\t1\tNoValue",
                  "weierstrass_p\tNaN\t0\t0\t1\tz",
                  "weierstrass_p\t0\tinf\t0\t1\tz"]
        for key in ("weierstrass_g2", "weierstrass_p"):
            for re, im in (("0", "0"), ("0", "-1"), ("NaN", "1")):
                lines.append(f"{key}\t0.2\t0.1\t{re}\t{im}\ttau")
        (root / "tests" / "data" / f"weierstrass{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8")

