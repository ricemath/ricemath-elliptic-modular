"""Generate independent Weierstrass references and measured float bounds."""

import argparse
import math
import platform
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mirror
import oracle


def reference(z: mp.mpc, tau: mp.mpc) -> tuple[mp.mpc, mp.mpc]:
    """Evaluate theta quotients at 60 digits, independently of the Rust code."""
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


def invariants(tau: mp.mpc) -> tuple[mp.mpc, mp.mpc]:
    """Use the independent Eisenstein divisor series."""
    return (4 * mp.pi**4 / 3 * oracle.modular_o("eisenstein_e4", tau),
            8 * mp.pi**6 / 27 * oracle.modular_o("eisenstein_e6", tau))


def mirrored(m: mirror.Mirror, z: complex, tau: complex, *,
             invariant: bool) -> tuple[complex, complex]:
    """Mirror the specified arithmetic with numpy in the target precision."""
    T = m.T
    pi = m.pi
    if invariant:
        return (m.eisenstein(4, tau) * (T(4) * pi**4 / T(3)),
                m.eisenstein(6, tau) * (T(8) * pi**6 / T(27)))
    tp, _, _, _, _, _, s = m.reduce_tau(tau)
    w = z / s
    w -= m.round(T(w.imag) / T(tp.imag)) * tp
    w = m.cx(T(w.real) - m.round(T(w.real)), T(w.imag))
    q = m.cexp(m.cx(-pi * T(tp.imag), pi * T(tp.real)))
    t2, t3, t4 = [m.theta(n, m.cx(0, 0), q) for n in (2, 3, 4)]
    a, b, cc, dd = [m.theta(n, w * pi, q) for n in (1, 2, 3, 4)]
    ratio = t2 * t3 * dd / a
    p = (ratio * ratio - (t2**4 + t3**4) / T(3)) * (pi * pi)
    product = t2 * t3 * t4
    dp = product * product * b * cc * dd / (a * a * a) * (-T(2) * pi * pi * pi)
    return p / (s * s), dp / (s * s * s)


def row(m: mirror.Mirror, z: mp.mpc, tau: mp.mpc, *, invariant: bool) -> str:
    """Build one pair of values with conditioning scales and measured factors."""
    if not invariant and z == tau:
        return (f"weierstrass_p\t{float(z.real)}\t{float(z.imag)}\t"
                f"{float(tau.real)}\t{float(tau.imag)}\tNoValue")
    fun = (lambda _zz, tt: invariants(tt)) if invariant else reference
    values = fun(z, tau)
    measured = mirrored(m, m.C(complex(z)), m.C(complex(tau)), invariant=invariant)
    cells = ["weierstrass_g2" if invariant else "weierstrass_p",
             str(float(z.real)), str(float(z.imag)), str(float(tau.real)),
             str(float(tau.imag)), "ok"]
    for j, value in enumerate(values):
        dz = 0 if invariant else mp.diff(lambda zz, j=j: fun(zz, tau)[j], z)
        dt = mp.diff(lambda tt, j=j: fun(z, tt)[j], tau)
        scale = abs(value) + abs(z) * abs(dz) + abs(tau) * abs(dt)
        error = abs(mp.mpc(complex(measured[j])) - value) / (float(m.eps) * scale)
        k = 2 ** max(4, math.ceil(math.log2(max(1, float(4 * error)))))
        cells += [mp.nstr(value.real, 22), mp.nstr(value.imag, 22), mp.nstr(scale, 22), str(k)]
    if not invariant:
        g2, g3 = invariants(tau)
        p, dp = values
        assert abs(dp**2 - 4 * p**3 + g2 * p + g3) < mp.mpf("1e-35") * (1 + abs(p)**3)
        for shift in (1, tau):
            assert all(abs(a - b) < mp.mpf("1e-35") * (1 + abs(a))
                       for a, b in zip(values, reference(z + shift, tau), strict=True))
    return "\t".join(cells)


def main() -> None:
    """Write both precision files; all numeric references originate here."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    oracle.setup(60)
    root = Path(__file__).resolve().parents[2]
    for T, suffix in ((np.float64, ""), (np.float32, "_f32")):
        m = mirror.Mirror(T)
        header = (f"# gen_weierstrass.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {scipy.__version__}; {args.date}; 60 digits")
        columns = "# key z.re z.im tau.re tau.im status (value.re value.im scale k) x2; bound=k*eps*scale"
        lines = [header, columns]
        for raw in (1j, complex(-0.5, math.sqrt(3) / 2), 0.1+1.2j, -0.45+0.05j, 0.3+0.2j):
            tau = mp.mpc(complex(m.C(raw)))
            lines.append(row(m, mp.mpc(0), tau, invariant=True))
            lines.extend(row(m, mp.mpc(complex(m.C(raw_z))), tau, invariant=False)
                         for raw_z in (0.001, complex(tau / 2), 0.3+0.2j, 2.7-1.1j))
        lines += ["weierstrass_p\t0\t0\t0\t1\tNoValue",
                  "weierstrass_p\tNaN\t0\t0\t1\tz",
                  "weierstrass_p\t0\tinf\t0\t1\tz"]
        for key in ("weierstrass_g2", "weierstrass_p"):
            for re, im in (("0", "0"), ("0", "-1"), ("NaN", "1")):
                lines.append(f"{key}\t0.2\t0.1\t{re}\t{im}\ttau")
        (root / "tests" / "data" / f"weierstrass{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
