"""Generate the reference data of the curve module: python3 tools/oracle/gen_curve.py [date].

Writes tests/data/curve.tsv. Shares no code with the crate. Routes: exact integer and
fraction arithmetic (brute-force point counts, an affine group law written here), mpmath at
50 digits for angles, Euler factors and sums, and the eta product for the coefficients of
curve 11a1. Offline; needs mpmath only.
"""

import platform
import sys
from fractions import Fraction
from pathlib import Path

import mpmath as mp


def is_prime(n):
    """Trial division; the primes used here are small except the ones from big_prime."""
    if n < 2:
        return False
    for q in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        if n % q == 0:
            return n == q
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for a in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def primes_upto(n):
    """The primes up to n."""
    return [q for q in range(2, n + 1) if is_prime(q)]


def count_points(a, b, p):
    """Brute force: infinity plus, for each x, the number of y with y^2 = rhs."""
    roots = {}
    for y in range(p):
        roots[y * y % p] = roots.get(y * y % p, 0) + 1
    return 1 + sum(roots.get((x**3 + a * x + b) % p, 0) for x in range(p))


def add(a, p, P, Q):
    """Affine group law with None as infinity."""
    if P is None:
        return Q
    if Q is None:
        return P
    (x1, y1), (x2, y2) = P, Q
    if x1 == x2 and (y1 + y2) % p == 0:
        return None
    if P == Q:
        lam = (3 * x1 * x1 + a) * pow(2 * y1, -1, p) % p
    else:
        lam = (y2 - y1) * pow(x2 - x1, -1, p) % p
    x3 = (lam * lam - x1 - x2) % p
    return (x3, (lam * (x1 - x3) - y1) % p)


def mul(a, p, P, k):
    """k P by repeated addition (small k only)."""
    R = None
    for _ in range(k):
        R = add(a, p, R, P)
    return R


def find_point(a, b, p):
    """The first affine point with the least x."""
    for x in range(p):
        for y in range(p):
            if (y * y - (x**3 + a * x + b)) % p == 0:
                return (x, y)
    return None


def sqrt_mod(n, p):
    """Tonelli and Shanks; None when n is not a square."""
    n %= p
    if n == 0:
        return 0
    if pow(n, (p - 1) // 2, p) != 1:
        return None
    q, s = p - 1, 0
    while q % 2 == 0:
        q //= 2
        s += 1
    z = 2
    while pow(z, (p - 1) // 2, p) != p - 1:
        z += 1
    m, c, t, r = s, pow(z, q, p), pow(n, q, p), pow(n, (q + 1) // 2, p)
    while t != 1:
        i, t2 = 0, t
        while t2 != 1:
            t2 = t2 * t2 % p
            i += 1
        b = pow(c, 1 << (m - i - 1), p)
        m, c = i, b * b % p
        t, r = t * c % p, r * b % p
    return r


def some_points(a, b, p, how_many):
    """Affine points with the least x that has a square right side."""
    pts, x = [], 2
    while len(pts) < how_many:
        y = sqrt_mod(x**3 + a * x + b, p)
        if y is not None and y != 0:
            pts += [x, y]
        x += 1
    return pts


def big_prime(below):
    """The largest prime below the number."""
    n = below - 1
    while not is_prime(n):
        n -= 1
    return n


def eta_coefficients(count):
    """a_n of 11a1 from q prod (1 - q^n)^2 (1 - q^(11 n))^2, as a power series."""
    series = [0] * (count + 1)
    series[0] = 1
    for n in range(1, count + 1):
        for k in (n, 11 * n):
            if k > count:
                continue
            for _ in range(2):
                for i in range(count, k - 1, -1):
                    series[i] -= series[i - k]
    return [0, *series[:count]]  # index n holds the coefficient of q^n


CURVES = {"37a1": (-16, 16), "11a1": (-13392, -1080432)}
SMALL = ((-16, 16), (-13392, -1080432), (0, 1), (1, 1), (3, 7), (-1, 0), (2, -3))


def disc_part(a, b):
    """4 a^3 + 27 b^2."""
    return 4 * a**3 + 27 * b * b


def curve_rows():
    """Curve rows and the point counts of small and medium primes."""
    rows = []
    for a, b in SMALL:
        s = disc_part(a, b)
        j = Fraction(6912 * a**3, s)
        rows.append(("curve", a, b, -16 * s, j.numerator, j.denominator))
    primes = primes_upto(1999)
    for a, b in (*SMALL, (5, 5)):
        rows += [("count", a, b, p, count_points(a, b, p))
                 for p in primes if p >= 5 and disc_part(a, b) % p]
    for p in (4099, 10007, 65537, 1000003):
        rows += [("count", a, b, p, count_points(a, b, p)) for a, b in CURVES.values()]
    for p in (1000003, 10**12 + 39, big_prime(2**61), big_prime(2**62)):
        rows += [("big", a, b, p, *some_points(a, b, p, 6)) for a, b in CURVES.values()]
    return rows


def mul_rows():
    """Scalar multiples of one point per curve."""
    rows = []
    for a, b, p in ((1, 1, 101), (3, 7, 1009), (-16, 16, 10007)):
        pt = find_point(a, b, p)
        assert pt is not None
        for k in (1, 2, 3, 7, 50):
            r = mul(a, p, pt, k)
            rows.append(("mul", a, b, p, pt[0], pt[1], k, *(r or ("inf", "inf"))))
    return rows


def trace_rows():
    """Traces of both curves at the good primes up to 40, checked against the task text."""
    traces = {}
    for name, (a, b) in CURVES.items():
        for p in primes_upto(40):
            if p >= 5 and disc_part(a, b) % p:
                traces[(name, p)] = p + 1 - count_points(a, b, p)
    expected = {("37a1", 5): -2, ("37a1", 7): -1, ("37a1", 11): -5, ("37a1", 13): -2,
                ("37a1", 17): 0, ("37a1", 19): 0, ("37a1", 23): 2, ("11a1", 5): 1,
                ("11a1", 7): -2, ("11a1", 13): 4, ("11a1", 17): -2, ("11a1", 19): 0,
                ("11a1", 23): -1}
    for key, t in expected.items():
        assert traces[key] == t, (key, traces[key], t)
    return traces, [("trace", name, p, t) for (name, p), t in sorted(traces.items())]


def series_rows(traces):
    """Coefficients of 11a1, partial sums, and L(1)."""
    given = {2: -2, 3: -1, 11: 1}  # 11a1 at p = 2, 3 and the bad prime 11: from the task text
    coeffs = eta_coefficients(120)[1:]  # coeffs[i] is a_(i+1)
    rows = [("coef11a1", n, a_n) for n, a_n in enumerate(coeffs, 1)]
    for p, t in given.items():
        assert coeffs[p - 1] == t
    for p in primes_upto(120):
        if p not in given:
            assert coeffs[p - 1] == traces.get(("11a1", p), coeffs[p - 1]), p
    for s in (2, 3, 5):
        v = sum(mp.mpf(coeffs[n - 1]) / mp.mpf(n) ** s for n in range(1, 121))
        rows.append(("lseries", s, 120, mp.nstr(v, 20)))
    c = 2 * mp.pi / mp.sqrt(11)
    v = 2 * sum(mp.mpf(coeffs[n - 1]) / n * mp.exp(-c * n) for n in range(1, 121))
    assert abs(v - mp.mpf("0.2538418608559107")) < mp.mpf("1e-15"), v
    rows.append(("lvalue11a1", 11, 1, 120, mp.nstr(v, 20)))
    return rows


def analytic_rows():
    """Angles and Euler factors."""
    rows = []
    for a_p, p in ((-2, 5), (0, 17), (4, 13), (-5, 11), (7, 23), (1, 1000003)):
        rows.append(("angle", a_p, p, mp.nstr(mp.acos(mp.mpf(a_p) / (2 * mp.sqrt(p))), 20)))
    for a_p, p, good, s in ((-2, 5, 1, 2), (4, 13, 1, 1), (1, 11, 0, 3), (-1, 7, 1, 0.75),
                            (0, 17, 1, 2.5), (-1, 11, 0, 1)):
        ps = mp.mpf(p) ** (-mp.mpf(s))
        den = 1 - a_p * ps + (mp.mpf(p) ** (1 - 2 * mp.mpf(s)) if good else 0)
        rows.append(("euler", a_p, p, good, s, mp.nstr(1 / den, 20)))
    return rows


def main(date):
    """Write the data file."""
    with mp.workdps(50):
        traces, trows = trace_rows()
        rows = [*curve_rows(), *mul_rows(), *trows, *series_rows(traces), *analytic_rows()]
    head = [
        (f"# generator: tools/oracle/gen_curve.py 1.0; python {platform.python_version()}; "
         f"mpmath {mp.__version__}; date {date}; precision 50 digits"),
        "# rows by first column: curve a b disc jnum jden | count a b p n |",
        "# big a b p x y x y ... (large p: points, no count) |",
        "# mul a b p x y k rx ry | trace curve p a_p | coef11a1 n a_n | lseries s M value |",
        "# lvalue11a1 N w M value | angle a_p p theta | euler a_p p good s factor",
        "# 11a1 coefficients: eta product; counts: brute force; a_2, a_3, a_11 are inputs",
    ]
    out = Path(__file__).resolve().parents[2] / "tests" / "data" / "curve.tsv"
    body = ["\t".join(map(str, r)) for r in rows]
    out.write_text("\n".join([*head, *body]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "2026-12-25")
