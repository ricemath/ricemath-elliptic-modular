"""Generate E2 references from a divisor series and an independent eta derivative."""

import argparse
import platform
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mirror
import oracle
from gen_fixtures import fmt, pow2ceil, scipy
from gen_fixtures import mpmath as mp


def reference(tau: mp.mpc) -> mp.mpc:
    """Route O: exact reduction, divisor series, quasi-modular transformation."""
    tp, _, _, c, d, _, _ = oracle.reduce_tau(tau)
    q = oracle.q_of(tp)
    total = mp.mpc(1)
    for n in range(1, 1000):
        total -= 24 * oracle.divisor_sum(n, 1) * q**n
        if n * abs(q)**n < mp.mpf("1e-65"):
            s = c * tau + d
            return (total + 6j * c * s / mp.pi) / s**2
    message = "E2 reference did not converge"
    raise RuntimeError(message)


def measured(m: mirror.Mirror, tau: np.complexfloating) -> np.complexfloating:
    """Numpy mirror of the specified finite-precision method, independent of Rust."""
    T = m.T
    tp, _, _, c, _, _, s = m.reduce_tau(tau)
    q = m.q_reduced(tp)
    total, qn = m.cx(1, 0), m.cx(1, 0)
    for n in range(1, 65):
        qn = qn * q
        total = total - (qn * T(n) / (m.cx(1, 0) - qn)) * T(24)
        if T(n) * m.cabs(qn) <= m.eps / T(64):
            correction = m.cx(0, T(6) * T(c) / m.pi) * s
            return m.finite(m.C((total + correction) / (s * s)))
    raise mirror.NoConvergence


def generate(date: str) -> None:
    """Write both fixture types after checking independent high-precision routes."""
    oracle.setup(60)
    root = Path(__file__).resolve().parents[2]
    base = (root / "tests/fixtures/values.tsv").read_text(encoding="utf-8")
    rows = [line.split("\t") for line in base.splitlines()
            if line.startswith("eisenstein_e4\t")]
    points = [(row[1], row[2]) for row in rows if row[10] == "-"]
    for point in (("0", "1"), ("1000000", "1"), ("0", "40")):
        if tuple(map(float, point)) not in [tuple(map(float, p)) for p in points]:
            points.append(point)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        m = mirror.Mirror(dtype)
        lines = [
            (f"# generator: tools/oracle/gen_e2.py 1.0; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            f"date {date}; precision 60 digits"),
            "# function a a_im b b_im o o_im scale k x error (as values.tsv)",
            ("# Inputs rounded to the file type; oracle parts rounded to binary64; "
            "bound=k*eps*scale; eps=2^-52 (f64), 2^-23 (f32)"),
            "# scale=|o|+|tau|*|do/dtau|; k=power of two >=4*mirror error/(eps*scale), >=16",
            ("# O: reduced divisor series; S: (12/(pi i))*mpmath.diff(log(eta)); "
            "O/S agreement <=1e-35*scale; X absent; errors follow reduce_tau"),
        ]
        for re, im in points:
            tau = mp.mpc(complex(m.cx(m.T(re), m.T(im))))
            value = reference(tau)
            # Freeze the reduction matrix locally: eta's transformation gives
            # eta(t) up to a constant root of unity, which drops out of d log eta.
            _, a, b, c, d, _, _ = oracle.reduce_tau(tau)
            def log_eta(t: mp.mpc, a: int = a, b: int = b,
                        c: int = c, d: int = d) -> mp.mpc:
                return mp.log(mp.eta((a*t+b)/(c*t+d)) / mp.sqrt(c*t+d))

            factor = 12 / (mp.pi * mp.j)
            second = factor * mp.diff(log_eta, tau)
            derivative = factor * mp.diff(log_eta, tau, 2)
            scale = abs(value) + abs(tau) * abs(derivative)
            if abs(value - second) > mp.mpf("1e-35") * scale:
                message = f"E2 O/S disagreement at {tau}"
                raise RuntimeError(message)
            approx = measured(m, m.C(complex(tau)))
            error = abs(mp.mpc(complex(approx)) - value) / (float(m.eps) * scale)
            k = max(16, pow2ceil(float(4 * error)))
            cells = ["eisenstein_e2", fmt(tau.real), fmt(tau.imag), "-", "-",
                     fmt(value.real), fmt(value.imag), fmt(scale), str(k), "-", "-"]
            lines.append("\t".join(cells))
        lines.extend("\t".join(["eisenstein_e2", *row[1:]])
                     for row in rows if row[10] != "-")
        (root / "tests/data" / f"e2{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
