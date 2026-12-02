"""Generate tau-theta references and precision-specific numpy mirror bounds."""

from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from pathlib import Path

import numpy as np

# Isolated Python omits the script directory; reuse the shared oracle helpers.
sys.path.insert(0, str(Path(__file__).resolve().parent))
reference = importlib.import_module("gen_fixtures")
oracle = importlib.import_module("oracle")
mp = oracle.mpmath


def mirror(
    n: int, z_input: complex, tau_input: complex, dtype: type[np.complex64 | np.complex128],
) -> tuple[complex, float]:
    """Transform independently in numpy; return value and absolute term scale."""
    t: type[np.float32 | np.float64] = (
        np.float32 if dtype == np.complex64 else np.float64
    )
    z, tau, factor = dtype(z_input), dtype(tau_input), dtype(0)
    pi, imaginary = t(math.pi), dtype(1j)
    for _ in range(64):
        shift = t(np.copysign(np.floor(abs(tau.real) + t(0.5)), tau.real))
        tau = dtype(complex(tau.real - shift, tau.imag))
        if n <= 2:
            factor += imaginary * t(pi * t(shift % t(8)) / t(4))
        elif int(shift) % 2:
            n = 7 - n
        if tau.imag >= t(0.17):
            break
        factor -= dtype(np.log(-imaginary * tau)) * t(0.5)
        factor -= imaginary * (z / tau) * (z * t(t(1) / pi))
        if n == 1:
            factor += imaginary * t(pi / t(2))
        elif n in (2, 4):
            n = 6 - n
        z, tau = z / tau, -dtype(1) / tau
    else:
        message = "mirror reduction exceeded 64 steps"
        raise ArithmeticError(message)
    logq = imaginary * (tau * pi)
    lam = -logq.real
    k = t(np.copysign(np.floor(abs(z.imag / lam) + t(0.5)), z.imag))
    w = z + dtype(complex(0, k)) * logq
    shift = t(np.copysign(np.floor(abs(w.real / pi) + t(0.5)), w.real))
    w = dtype(complex(w.real - shift * pi, w.imag))
    total = dtype(0 if n <= 2 else 1)
    scale = float(abs(total))
    for j in range(200):
        index = j if n <= 2 else j + 1
        h = t(index) + t(0.5) if n <= 2 else t(index)
        e, iw = logq * t(h * h), imaginary * t(t(2) * h) * w
        a, b = dtype(np.exp(e + iw)), dtype(np.exp(e - iw))
        term = (a - b) * -imaginary if n == 1 else a + b
        total += t(-1 if n in (1, 4) and index % 2 else 1) * term
        scale += float(abs(a)) + float(abs(b))
        digits = np.finfo("float32" if dtype == np.complex64 else "float64").nmant + 5
        bound = t(digits * math.log(2))
        if index >= 1 and lam * t(index) * t(index - 1) >= bound:
            break
    factor = dtype(np.exp(factor + logq * t(-k * k)
                          - dtype(complex(0, t(2) * k)) * w))
    sign = (-1) ** ((int(k) if n in (1, 4) else 0)
                    + (int(shift) if n <= 2 else 0))
    return complex(t(sign) * factor * total), float(abs(factor)) * scale


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    oracle.setup(60)
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    taus = [0.02j, 0.3 + 0.02j, -2.7 + 0.08j, 0.5 + 0.02j,
            -0.5 + 0.17j, 1 + 0.3j, -3 + 0.5j, 3 + 1j, 0.4 + 3j,
            0.41 + 0.021j]
    for dtype, suffix in ((np.complex128, ""), (np.complex64, "_f32")):
        eps = np.finfo("float32" if suffix else "float64").eps
        header = (f"# gen_theta_tau.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {reference.scipy.__version__}; {args.date}; O 60 digits\n"
                  "# key z.re z.im tau.re tau.im status; four groups o.re o.im scale k\n"
                  "# |y-o| <= k eps scale; scale=|factor| sum |terms|; "
                  "k=2^j >= max(16,4*mirror error/(eps*scale)); "
                  "tau root exp(i*pi*tau/4), principal-nome phase restored\n")
        rows = []
        for tau in taus:
            for z in (0, 0.2 - 0.1j, 1.3 + 0.7j, -2.4 + 1.2j, 3):
                zc, tc = complex(dtype(z)), complex(dtype(tau))
                cells = ["theta1_tau", *(reference.fmt(x) for x in
                         (zc.real, zc.imag, tc.real, tc.imag)), "ok"]
                zz, tt = mp.mpc(zc), mp.mpc(tc)
                q = mp.exp(mp.j * mp.pi * tt)
                for n in range(1, 5):
                    o = mp.jtheta(n, zz, q)
                    if n <= 2:
                        o *= mp.exp((mp.j * mp.pi * tt - mp.log(q)) / 4)
                    value, scale = mirror(n, zc, tc, dtype)
                    error = float(abs(mp.mpc(value) - o) / (float(eps) * scale))
                    k = reference.pow2ceil(max(16, 4 * error))
                    cells.extend([mp.nstr(o.real, 22), mp.nstr(o.imag, 22),
                                  reference.fmt(scale), str(k)])
                rows.append("\t".join(cells))
        for z, tau, error in ((0j, 0j, "InvalidInput:tau"),
                              (0j, -1j, "InvalidInput:tau"),
                              (0j, complex("nan"), "InvalidInput:tau"),
                              (0j, complex(0, math.inf), "InvalidInput:tau"),
                              (complex("nan"), 1j, "InvalidInput:z"),
                              (complex("inf"), 1j, "InvalidInput:z"),
                              (100j, 1j, "NoValue")):
            rows.append("\t".join(["theta1_tau", *(reference.fmt(x) for x in
                        (z.real, z.imag, tau.real, tau.imag)), error]))
        (root / f"theta_tau{suffix}.tsv").write_text(
            header + "\n".join(rows) + "\n", encoding="utf-8")
