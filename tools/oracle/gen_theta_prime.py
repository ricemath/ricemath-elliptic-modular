"""Generate theta derivative references, independent series checks and mirror bounds."""

from __future__ import annotations

import argparse
import importlib
import math
import platform
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
# Isolated Python omits the script directory; load the shared generator helpers explicitly.
sys.path.insert(0, str(Path(__file__).resolve().parent))
reference = importlib.import_module("gen_fixtures")
oracle = importlib.import_module("oracle")
mp = oracle.mpmath


def mirror(
    n: int, z_input: complex, q_input: complex, dtype: type[np.complex64 | np.complex128],
) -> complex:
    """Evaluate the reduced series with numpy arithmetic of the chosen precision."""
    t: type[np.float32 | np.float64] = (
        np.float32 if dtype == np.complex64 else np.float64
    )
    z, q = dtype(z_input), dtype(q_input)
    logq = dtype(complex(np.log(t(np.hypot(q.real, q.imag))), np.arctan2(q.imag, q.real)))
    lam = -logq.real
    k = t(np.copysign(np.floor(abs(z.imag / lam) + t(0.5)), z.imag))
    w = z + dtype(complex(0, k)) * logq
    shift = t(np.copysign(np.floor(abs(w.real / t(math.pi)) + t(0.5)), w.real))
    w = dtype(complex(t(w.real - shift * t(math.pi)), w.imag))
    value, prime = dtype(0 if n <= 2 else 1), dtype(0)
    for j in range(200):
        index = j if n <= 2 else j + 1
        h = t(index) + t(0.5) if n <= 2 else t(index)
        weight = t(2) * h
        e, iw = logq * t(h * h), dtype(complex(0, weight)) * w
        a, b = dtype(np.exp(e + iw)), dtype(np.exp(e - iw))
        v = (a - b) * dtype(-1j) if n == 1 else a + b
        d = (a + b) * weight if n == 1 else (a - b) * dtype(complex(0, weight))
        sign = -1 if n in (1, 4) and index % 2 else 1
        value, prime = value + t(sign) * v, prime + t(sign) * d
        digits = np.finfo("float32" if dtype == np.complex64 else "float64").nmant + 5
        bound = t(digits * math.log(2)) + np.log(t(1) + weight)
        if index >= 1 and lam * t(index) * t(index - 1) >= bound:
            break
    factor = dtype(np.exp(logq * t(-k * k) - dtype(complex(0, t(2) * k)) * w))
    sign = (-1) ** ((int(k) if n in (1, 4) else 0)
                    + (int(shift) if n <= 2 else 0))
    return complex(t(sign) * factor * (prime - dtype(complex(0, t(2) * k)) * value))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    oracle.setup(60)
    for dtype, suffix in ((np.complex128, ""), (np.complex64, "_f32")):
        header = (f"# gen_theta_prime.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {reference.scipy.__version__}; "
                  f"{args.date}; O 60 digits; S 120 digits\n"
                  "# key z.re z.im q.re q.im status; then four groups: o.re o.im scale k; "
                  "# |y-o| <= k eps scale; k power of two >= max(16,4*mirror error); "
                  "scale=|o|+|z||do/dz|+|ln(q)||do/dln(q)|\n")
        rows = []
        for q in (0.1, -0.3, 0.4j, 0.3 + 0.3j, 0.6, 0.6j):
            for z in (0, 0.5 + 0.5j, 1e3, 3 - 2j):
                zc, qc = complex(dtype(z)), complex(dtype(q))
                cells = [reference.fmt(x) for x in (zc.real, zc.imag, qc.real, qc.imag)]
                cells = ["theta1_prime", *cells, "ok"]
                zz, qq = mp.mpc(zc), mp.mpc(qc)
                eps = float(np.finfo("float32" if dtype == np.complex64 else "float64").eps)
                for n in range(1, 5):
                    o = mp.jtheta(n, zz, qq, 1)
                    scale = abs(o) + abs(zz) * abs(mp.jtheta(n, zz, qq, 2))
                    dq = mp.diff(lambda x, order=n, point=zz: mp.jtheta(order, point, x, 1), qq)
                    scale += abs(mp.log(qq)) * abs(qq * dq)
                    with mp.workdps(120):
                        # Route S: sum the unreduced derivative series independently.
                        total = mp.mpc(0)
                        for j in range(200):
                            h = mp.mpf(j) + mp.mpf("0.5") if n <= 2 else mp.mpf(j + 1)
                            weight = 2 * h
                            power = mp.exp(mp.log(qq) * h * h)
                            trig = mp.cos(weight * zz) if n == 1 else -mp.sin(weight * zz)
                            term = 2 * weight * power * trig
                            if n in (1, 4) and int(h) % 2:
                                term = -term
                            total += term
                            if j > 30 and abs(term) < mp.mpf("1e-110"):
                                break
                        else:
                            message = "independent series failed to converge"
                            raise ArithmeticError(message)
                        assert abs(total - o) <= mp.mpf("1e-35") * max(scale, 1)
                    error = (float(abs(mp.mpc(mirror(n, zc, qc, dtype)) - o) / (eps * scale))
                             if scale else 0)
                    k = reference.pow2ceil(max(16, 4 * error))
                    cells.extend(mp.nstr(v, 22) for v in (o.real, o.imag, scale))
                    cells.append(str(k))
                rows.append("\t".join(cells))
        for z, q, error in ((0j, complex("nan"), "InvalidInput:q"),
                            (0j, 1 + 0j, "InvalidInput:q"),
                            (complex("inf"), 0.1 + 0j, "InvalidInput:z"),
                            (0j, 0.7 + 0j, "Unsupported:q"),
                            (100j, 0.5 + 0j, "NoValue")):
            cells = [reference.fmt(x) for x in (z.real, z.imag, q.real, q.imag)]
            rows.append("\t".join(["theta1_prime", *cells, error]))
        (ROOT / "tests" / "data" / f"theta_prime{suffix}.tsv").write_text(
            header + "\n".join(rows) + "\n", encoding="utf-8")
