"""Reference gradients of the eleven functions of the uncertain part, at 50 digits.

Each partial derivative is taken with mpmath at 50 digits from the mpmath function of the
same integral (numerical differentiation at that precision, so the error is far below the
tolerance of the test). It reads no Rust code. Output: tests/data/uncertain_reference.tsv.

Columns: name, four inputs (`-` when unused), four partial derivatives (`-` when unused).
Inputs are binary doubles, so the Rust test parses the same numbers.

Tolerance of the Rust test: relative 1e-9 on each std_dev for f64 (the closed forms agree
to about 1e-13; the margin covers the quadrature used where two arguments are almost equal).
"""

import sys
from collections.abc import Callable
from pathlib import Path

import mpmath as mp

F = {
    "ellipk": (mp.ellipk, [[-2.0], [-0.5], [0.1], [0.5], [0.8], [0.95]]),
    "ellipe": (mp.ellipe, [[-2.0], [-0.5], [0.1], [0.5], [0.8], [0.95]]),
    "ellipf": (
        mp.ellipf,
        [[0.3, -0.5], [1.0, 0.5], [1.4, 0.8], [0.7, 0.1]],
    ),
    "ellipe_incomplete": (
        mp.ellipe,
        [[0.3, -0.5], [1.0, 0.5], [1.4, 0.8], [0.7, 0.1]],
    ),
    "ellippi": (
        mp.ellippi,
        [[0.2, 0.5], [0.6, -0.5], [-1.0, 0.3], [0.3, 0.9]],
    ),
    "ellippi_incomplete": (
        mp.ellippi,
        [[0.2, 0.7, 0.5], [0.6, 1.0, -0.5], [-1.0, 0.3, 0.3]],
    ),
    "carlson_rf": (
        mp.elliprf,
        [[1.0, 2.0, 3.0], [0.5, 1.5, 4.0], [1.0, 1.0, 1.5], [0.01, 3.0, 7.0]],
    ),
    "carlson_rd": (
        mp.elliprd,
        [
            [1.0, 2.0, 3.0],
            [0.5, 1.5, 4.0],
            [1.0, 1.0, 1.5],
            [2.0, 3.0, 2.0005],
            [0.01, 3.0, 7.0],
        ],
    ),
    "carlson_rc": (
        mp.elliprc,
        [[1.0, 2.0], [2.0, 0.5], [0.25, 4.0], [1.0, 1.01], [3.0, 3.0]],
    ),
    "carlson_rj": (
        mp.elliprj,
        [
            [1.0, 2.0, 3.0, 4.0],
            [0.5, 1.5, 4.0, 0.7],
            [1.0, 2.0, 3.0, 1.0005],
            [2.0, 2.0, 2.0, 2.0],
        ],
    ),
    "carlson_rg": (
        mp.elliprg,
        [
            [1.0, 2.0, 3.0],
            [0.5, 1.5, 4.0],
            [2.0, 0.5, 1.0],
            [1.0, 1.0, 1.0],
            [0.01, 3.0, 7.0],
        ],
    ),
}


def _sn(u: float, m: float) -> float:
    return mp.ellipfun("sn", u, m=m)


def _cn(u: float, m: float) -> float:
    return mp.ellipfun("cn", u, m=m)


def _dn(u: float, m: float) -> float:
    return mp.ellipfun("dn", u, m=m)


def _am(u: float, m: float) -> float:
    """Amplitude from sn and cn (the points below keep it inside one period)."""
    return mp.atan2(_sn(u, m), _cn(u, m))


def _epsilon(u: float, m: float) -> float:
    return mp.ellipe(_am(u, m), m)


def _zeta(u: float, m: float) -> float:
    return _epsilon(u, m) - u * mp.ellipe(m) / mp.ellipk(m)


JACOBI_POINTS = [
    [0.3, 0.5],
    [1.2, 0.2],
    [2.0, 0.8],
    [0.7, 0.05],
    [-0.9, 0.6],
    [2.5, 0.5],
    [1.0, 0.95],
]
F.update(
    {
        "jacobi_sn": (_sn, JACOBI_POINTS),
        "jacobi_cn": (_cn, JACOBI_POINTS),
        "jacobi_dn": (_dn, JACOBI_POINTS),
        "jacobi_am": (_am, JACOBI_POINTS),
        "jacobi_epsilon": (_epsilon, JACOBI_POINTS),
        "jacobi_zeta": (_zeta, JACOBI_POINTS),
    }
)


def _any_sn(u: float, m: float) -> float:
    """Jacobi sn for any real m (DLMF 22.7: reciprocal and imaginary modulus)."""
    if m > 1:
        return _sn(u * mp.sqrt(m), 1 / m) / mp.sqrt(m)
    if m < 0:
        n = 1 - m
        return _sn(u * mp.sqrt(n), -m / n) / (_dn(u * mp.sqrt(n), -m / n) * mp.sqrt(n))
    return _sn(u, m)


def _any_cn(u: float, m: float) -> float:
    """Jacobi cn for any real m (DLMF 22.7)."""
    if m > 1:
        return _dn(u * mp.sqrt(m), 1 / m)
    if m < 0:
        n = 1 - m
        return _cn(u * mp.sqrt(n), -m / n) / _dn(u * mp.sqrt(n), -m / n)
    return _cn(u, m)


def _any_dn(u: float, m: float) -> float:
    """Jacobi dn for any real m (DLMF 22.7)."""
    if m > 1:
        return _cn(u * mp.sqrt(m), 1 / m)
    if m < 0:
        n = 1 - m
        return 1 / _dn(u * mp.sqrt(n), -m / n)
    return _dn(u, m)


def _arcsn(x: float, m: float) -> float:
    return mp.ellipf(mp.asin(x), m)


def _arccn(x: float, m: float) -> float:
    return mp.ellipf(mp.acos(x), m)


def _arcdn(x: float, m: float) -> float:
    return mp.ellipf(mp.asin(mp.sqrt((1 - x * x) / m)), m)


ANY_M_POINTS = [
    [0.3, 2.5],
    [1.2, 1.5],
    [0.7, 4.0],
    [0.5, -0.5],
    [1.1, -2.0],
    [-0.8, -6.0],
    [0.9, 1.0001],
    [0.6, -0.0001],
]
F.update(
    {
        "jacobi_sn_any_m": (_any_sn, ANY_M_POINTS),
        "jacobi_cn_any_m": (_any_cn, ANY_M_POINTS),
        "jacobi_dn_any_m": (_any_dn, ANY_M_POINTS),
        "jacobi_arcsn": (_arcsn, [[0.3, 0.5], [-0.7, 0.2], [0.9, 0.9], [0.1, 0.0]]),
        "jacobi_arccn": (_arccn, [[0.3, 0.5], [-0.7, 0.2], [0.9, 0.9], [0.1, 0.0]]),
        "jacobi_arcdn": (_arcdn, [[0.9, 0.5], [0.8, 0.9], [0.95, 0.3], [0.7, 0.6]]),
    }
)


def _nome(m: float) -> float:
    """The nome from its definition q = exp(-pi K(1 - m) / K(m)) (spec/nome.yaml)."""
    return mp.exp(-mp.pi * mp.ellipk(1 - m) / mp.ellipk(m))


def _param(q: float) -> float:
    """The parameter from the theta nulls, m = (theta2 / theta3)^4 (spec/parameter_from_nome.yaml)."""
    return (mp.jtheta(2, 0, q) / mp.jtheta(3, 0, q)) ** 4


F.update(
    {
        "nome": (_nome, [[0.001], [0.2], [0.45], [0.55], [0.8], [0.99]]),
        "parameter_from_nome": (_param, [[0.001], [0.05], [0.2], [0.5], [0.8], [0.85]]),
    }
)


def fmt(v: object) -> str:
    """Write a value with 25 digits."""
    return str(mp.nstr(v, 25))


def partial(f: Callable[..., object], args: list[float], i: int) -> object:
    """Partial derivative of `f` at `args` in the input `i`, at 50 digits."""

    def one(t: float) -> object:
        a = args.copy()
        a[i] = t
        return f(*a)

    return mp.diff(one, args[i], h=float(10) ** -20)


def main(out: str) -> None:
    """Write the reference table to `out`."""
    head = f"# generated by tools/oracle/uncertain_reference.py, mpmath {mp.__version__}, 50 digits"
    lines = [head]
    with mp.workdps(50):
        for name, (f, rows) in F.items():
            for r in rows:
                args = list(r)
                grads = [partial(f, args, i) for i in range(len(r))]
                pad = ["-"] * (4 - len(r))
                cols = [
                    name,
                    *[repr(v) for v in r],
                    *pad,
                    *[fmt(g) for g in grads],
                    *pad,
                ]
                lines.append("\t".join(cols))
    Path(out).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "tests/data/uncertain_reference.tsv")
