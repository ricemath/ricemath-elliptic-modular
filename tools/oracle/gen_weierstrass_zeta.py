"""Generate zeta and sigma references, independent integrals and numpy bounds."""

from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
base = importlib.import_module("gen_fixtures")
oracle = importlib.import_module("oracle")
e2 = importlib.import_module("gen_e2")
wp = importlib.import_module("gen_weierstrass")
prime = importlib.import_module("gen_theta_prime")
mirror = importlib.import_module("mirror")
mp = oracle.mpmath


def reference(z: mp.mpc, tau: mp.mpc) -> tuple[mp.mpc, mp.mpc]:
    """Route O: reduced theta forms at 60 digits."""
    tp, _, _, c, d, _, _ = oracle.reduce_tau(tau)
    s = c*tau+d
    w, q = z/s, mp.exp(mp.j*mp.pi*tp)
    e = mp.pi**2/3*e2.reference(tp)
    a = mp.jtheta(1, mp.pi*w, q)
    return ((e*w+mp.pi*mp.jtheta(1, mp.pi*w, q, 1)/a)/s,
            s*mp.exp(e*w*w/2)*a/(mp.pi*mp.jtheta(1, 0, q, 1)))


def independent(z: mp.mpc, tau: mp.mpc) -> tuple[mp.mpc, mp.mpc]:
    """Route X: integrate p; exchange the nested log-sigma integrals by Fubini."""
    with mp.workdps(90):
        g2, g3 = wp.reference(None, tau)
        def regular(t: mp.mpc) -> mp.mpc:
            # Local Laurent terms avoid subtraction at quadrature endpoints.
            if abs(t) < mp.mpf("1e-20"):
                return g2*t*t/20+g3*t**4/28
            return wp.reference(t, tau)[0]-1/t**2
        parts = 32 if abs(z) > 1 and tau.imag < 0.1 else 4
        points = [mp.mpf(n)/parts for n in range(parts+1)]
        a = mp.quad(lambda u: regular(z*u), points)
        b = mp.quad(lambda u: (1-u)*regular(z*u), points)
        return 1/z-z*a, z*mp.exp(-z*z*b)


def measured(z: complex, tau: complex) -> tuple[complex, complex]:
    """Mirror the lifted f64 method using numpy, independently of Rust."""
    m = mirror.Mirror(np.float64)
    tp, _, _, _, _, _, s = m.reduce_tau(m.C(tau))
    w = m.C(z)/s
    q = m.cexp(m.cx(-m.pi*tp.imag, m.pi*tp.real))
    e = e2.measured(m, tp)*(m.pi*m.pi/3)
    v = w*m.pi
    a = m.theta(1, v, q)
    d = prime.mirror(1, complex(v), complex(q), np.complex128)
    d0 = prime.mirror(1, 0j, complex(q), np.complex128)
    return complex((e*w+m.pi*d/a)/s), complex(s*m.cexp(e*w*w/2)*a/(m.pi*d0))


def generate(date: str) -> None:
    """Write both types only after the independent routes agree."""
    oracle.setup(60)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        eps = float(np.finfo(dtype).eps)
        header = (f"# gen_weierstrass_zeta.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {base.scipy.__version__}; {date}; O 60 digits; X integrals 90 digits")
        lines = [header, ("# key zr zi tr ti status (o.re o.im scale k x.re x.im)x2; "
                 "bound=k*eps*scale; scale=|o|+|z||dz|; eps=2^-52 or 2^-23; "
                 "k=power of two >= max(16,4*mirror error/(eps*scale)); X agrees to 1e-35*scale")]
        for raw_tau in (1j, complex(-0.5, math.sqrt(3)/2), 0.3+0.8j, 2j, 0.01+0.05j):
            tau = mp.mpc(complex(float(dtype(raw_tau.real)), float(dtype(raw_tau.imag))))
            for raw_z in (1e-6+0j, 0.5+0j, complex(tau/2), 1.17+0.11j):
                z = mp.mpc(complex(float(dtype(raw_z.real)), float(dtype(raw_z.imag))))
                values, checks = reference(z, tau), independent(z, tau)
                approx = measured(complex(z), complex(tau))
                approx = tuple(complex(float(dtype(v.real)), float(dtype(v.imag))) for v in approx)
                cells = ["weierstrass_zeta",
                         *map(base.fmt, (z.real, z.imag, tau.real, tau.imag)), "ok"]
                for j, (value, check) in enumerate(zip(values, checks, strict=True)):
                    dz = mp.diff(lambda zz, j=j, t=tau: reference(zz, t)[j], z)
                    scale = abs(value)+abs(z)*abs(dz)
                    if abs(value-check) > mp.mpf("1e-35")*scale:
                        message = (f"O/X disagreement: z={z}, tau={tau}, component={j}, "
                                   f"error/scale={abs(value-check)/scale}")
                        raise ArithmeticError(message)
                    error = abs(mp.mpc(approx[j])-value)/(eps*scale)
                    k = base.pow2ceil(max(16, float(4*error)))
                    cells.extend(mp.nstr(v, 22) for v in (value.real, value.imag, scale))
                    cells += [str(k), mp.nstr(check.real, 22), mp.nstr(check.imag, 22)]
                lines.append("\t".join(cells))
                print(f"{suffix or 'f64'} tau={complex(tau)} z={complex(z)}: O/X agree", flush=True)
        for zr, zi, tr, ti, status in (("NaN", "0", "0", "1", "z"),
                                      ("0", "inf", "0", "1", "z"),
                                      ("0.2", "0.1", "0", "0", "tau"),
                                      ("0.2", "0.1", "0", "-1", "tau"),
                                      ("0.2", "0.1", "NaN", "1", "tau")):
            lines.append(f"weierstrass_zeta\t{zr}\t{zi}\t{tr}\t{ti}\t{status}")
        path = Path(__file__).resolve().parents[2]/"tests/data"/f"weierstrass_zeta{suffix}.tsv"
        path.write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
