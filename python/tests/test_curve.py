"""Curve functions of the Python package against tests/data/curve.tsv (read in place)."""

import math
from pathlib import Path

import pytest
from pyrmathellipticmodular import _curve as m

ROWS = [
    line.split("\t")
    for line in (Path(__file__).resolve().parents[2] / "tests/data/curve.tsv")
    .read_text()
    .splitlines()
    if line and not line.startswith("#")
]


def rows(kind: str) -> list[list[str]]:
    """Return the rows of one kind."""
    return [r[1:] for r in ROWS if r[0] == kind]


def test_discriminant_and_j_invariant() -> None:
    """Discriminant and j-invariant match the reference file."""
    for a, b, disc, num, den in rows("curve"):
        assert m.curve_discriminant(int(a), int(b)) == int(disc)
        assert m.curve_j_invariant_fraction(int(a), int(b)) == (int(num), int(den))
        assert abs(m.curve_j_invariant(int(a), int(b)) - int(num) / int(den)) <= 1e-9 * max(
            1.0, abs(int(num) / int(den))
        )


def test_point_counts_and_traces() -> None:
    """Point counts and traces match the reference file."""
    for row in rows("count"):
        a, b, p, n = (int(x) for x in row)
        assert m.curve_point_count(a, b, p) == n
        if p >= 101:  # as in tests/curve.rs
            assert m.curve_point_count_bsgs(a, b, p) == n
        assert m.curve_point_count_legendre(a, b, p) == n
        assert m.frobenius_trace(p, n) == p + 1 - n


def test_scalar_multiplication() -> None:
    """Group law results match the reference file."""
    for a, b, p, x, y, k, rx, ry in (list(map(int, r)) for r in rows("mul")):
        assert m.curve_is_on_curve(a, b, p, (x, y))
        assert m.curve_scalar_mul(a, b, p, (x, y), k) == (rx, ry)
    assert m.curve_add(1, 1, 101, (0, 1), (0, 1)) == m.curve_double(1, 1, 101, (0, 1))
    assert m.curve_add(1, 1, 101, (0, 1), m.curve_neg(1, 1, 101, (0, 1))) is None


def test_l_functions() -> None:
    """L-series results match the reference file."""
    for a_p, p, theta in (list(map(float, r)) for r in rows("angle")):
        assert abs(m.sato_tate_angle(int(a_p), int(p)) - theta) <= 1e-14
    for a_p, p, good, s, f in rows("euler"):
        got = m.euler_factor(int(a_p), int(p), good == "1", float(s))
        assert abs(got - float(f)) <= 1e-14 * abs(float(f))
    for s, M, value in rows("lseries"):
        coeffs = [int(r[1]) for r in rows("coef11a1")][: int(M)]
        got, tail = m.l_series(coeffs, float(s))
        assert abs(got - float(value)) <= 4e-15 * max(1.0, abs(float(value)))
        assert tail >= 0.0 or math.isinf(tail)
    for N, w, M, value in rows("lvalue11a1"):
        coeffs = [int(r[1]) for r in rows("coef11a1")][: int(M)]
        assert abs(m.l_value_at_1(coeffs, int(N), int(w))[0] - float(value)) < 1e-15


def test_invalid_input() -> None:
    """A composite modulus raises ValueError."""
    with pytest.raises(ValueError, match="prime"):
        m.curve_point_count(1, 1, 15)
