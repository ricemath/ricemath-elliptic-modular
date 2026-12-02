"""Oracle of the fixtures: every function of the plan in mpmath (route O) and route S.

Route S is an independent second calculation. Nothing here calls the crate.

Route O uses the mpmath functions where they exist (ellipk, ellipe, qfrom, ellipfun, jtheta,
kleinj, eta). Route S is a second calculation that does not use the same mpmath function:
the AGM in mpmath, the theta series summed directly at a higher precision, the theta-null
formulas of E4 and E6, the product of eta, and identities. The generator stops when O and S
differ.
"""

from collections.abc import Sequence

import mpmath
from mpmath import mp, mpc, mpf

Num = mpf | mpc | int
PI = None


def setup(dps: int) -> None:
    """Set the working precision and the constant PI."""
    global PI  # noqa: PLW0603
    mp.dps = dps
    PI = +mp.pi


# --- complete elliptic integrals -------------------------------------------------------

def ellipk_o(m: Num) -> Num | None:
    """Return K(m) by mpmath, or None at m = 1."""
    if m == 1:
        return None
    return mpmath.ellipk(m)


def ellipe_o(m: Num) -> Num:
    """Return E(m) by mpmath."""
    return mpmath.ellipe(m)


def agm_ke_s(m: Num) -> tuple[Num | None, Num]:
    """Return K and E by the AGM in mpmath at a higher precision (route S)."""
    with mp.workdps(mp.dps + 40):
        if m == 1:
            return None, mpf(1)
        a, b = mpf(1), mp.sqrt(1 - m)
        csq, s, p = mpf(m), mpf(m) / 2, mpf(1) / 2
        for _ in range(200):
            a1 = (a + b) / 2
            c1 = csq / (4 * a1)
            b = mp.sqrt(a * b)
            a = a1
            csq = c1 * c1
            p *= 2
            s += p * csq
            if abs(c1) < mpf(10) ** (-mp.dps - 5) * a:
                break
        k = PI / (2 * a)
        return +k, +(k * (1 - s))


# --- nome ------------------------------------------------------------------------------

def nome_o(m: Num) -> Num:
    """Return the nome of the parameter m by mpmath qfrom."""
    if m == 0:
        return mpf(0)
    if m == 1:
        return mpf(1)
    with mp.workdps(mp.dps + 340):
        v = mpmath.qfrom(m=m)
    return +v


def nome_s(m: Num) -> Num:
    """Return the nome of the parameter m by the AGM ratio."""
    if m == 0:
        return mpf(0)
    if m == 1:
        return mpf(1)
    with mp.workdps(mp.dps + 40):
        ratio = mp.agm(1, mp.sqrt(1 - mpf(m))) / mp.agm(1, mp.sqrt(mpf(m)))
        return mp.exp(-PI * ratio)


def theta_null_series(q: Num, extra: int = 40) -> tuple[Num, Num]:
    """Return theta2(0, q) / (2 q^(1/4)) and theta3(0, q) for real q in [0, 1), direct sums."""
    with mp.workdps(mp.dps + extra):
        s2, s3 = mpf(0), mpf(1)
        n = 0
        while True:
            t2 = q ** (n * (n + 1))
            t3 = q ** ((n + 1) ** 2)
            s2 += t2
            s3 += 2 * t3
            n += 1
            if t2 < mpf(10) ** (-mp.dps - 10):
                break
        return s2, s3


def parameter_from_nome_o(q: Num) -> Num:
    """Return the parameter of the nome q by mpmath mfrom."""
    if q == 1:
        return mpf(1)
    if q == 0:
        return mpf(0)
    with mp.workdps(mp.dps + 40):
        v = mpmath.mfrom(q=q)
    return +v


def parameter_from_nome_s(q: Num) -> Num:
    """Return the parameter of the nome q by the theta-null series."""
    if q == 1:
        return mpf(1)
    if q == 0:
        return mpf(0)
    s2, s3 = theta_null_series(q)
    return 16 * q * (s2 / s3) ** 4


# --- Jacobi functions of a real argument ------------------------------------------------

def jacobi_o(u: Num, m: Num) -> list[Num]:
    """Return (sn, cn, dn, am) at real u and m in [0, 1] (mpmath ellipfun)."""
    if u == 0:
        return [mpf(0), mpf(1), mpf(1), mpf(0)]
    sn = mpmath.ellipfun("sn", u, m)
    cn = mpmath.ellipfun("cn", u, m)
    dn = mpmath.ellipfun("dn", u, m)
    if m == 1:
        am = mp.atan(mp.sinh(u))
    elif m == 0:
        am = mpf(u)
    else:
        k = mpmath.ellipk(m)
        base = mp.atan2(sn, cn)
        j = mp.nint((PI * u / (2 * k) - base) / (2 * PI))
        am = base + 2 * PI * j
    return [mpf(mp.re(v)) for v in (sn, cn, dn)] + [am]


def jacobi_s_check(u: Num, m: Num, vals: Sequence[Num]) -> Num:
    """Return route S: sn^2 + cn^2 = 1, dn^2 + m sn^2 = 1, F(am | m) = u, sn = sin(am)."""
    sn, cn, dn, am = vals
    d = [abs(sn * sn + cn * cn - 1), abs(dn * dn + m * sn * sn - 1), abs(mp.sin(am) - sn)]
    if m < 1:
        d.append(abs(mpmath.ellipf(am, m) - u) / (1 + abs(u)))
    return max(d)


def jacobi_d(u: Num, m: Num, vals: Sequence[Num]) -> list[Num]:
    """Return d/du of sn, cn, dn, am."""
    del u
    sn, cn, dn, _ = vals
    return [cn * dn, -sn * dn, -m * sn * cn, dn]


# --- Jacobi functions of a complex argument ---------------------------------------------

def jacobi_complex_o(z: Num, m: Num) -> list[Num] | None:
    """Return (sn, cn, dn) at complex z by mpmath, or None at a pole."""
    if z == 0:
        return [mpc(0), mpc(1), mpc(1)]
    out = []
    for name in ("sn", "cn", "dn"):
        try:
            v = mpmath.ellipfun(name, z, m)
        except ZeroDivisionError:
            return None
        out.append(mpc(v))
    return out


def jacobi_complex_s(z: Num, m: Num) -> list[Num] | None:
    """Apply the addition formulas of the real functions (mpmath ellipfun of real arguments)."""
    x, y = mp.re(z), mp.im(z)
    s, c, d, _ = jacobi_o(x, m)
    s1, c1, d1, _ = jacobi_o(y, 1 - m)
    den = c1 * c1 + m * s * s * s1 * s1
    if den == 0:
        return None
    return [mpc(s * d1, c * d * s1 * c1) / den, mpc(c * c1, -s * d * s1 * d1) / den,
            mpc(d * c1 * d1, -m * s * c * s1) / den]


def jacobi_complex_d(z: Num, m: Num, vals: Sequence[Num]) -> list[Num]:
    """Return the derivatives of sn, cn, dn."""
    del z
    sn, cn, dn = vals
    return [cn * dn, -sn * dn, -m * sn * cn]


# --- theta functions ---------------------------------------------------------------------

def theta_o(n: int, z: Num, q: Num) -> Num:
    """Return theta_n(z, q) by mpmath jtheta."""
    if q == 0:
        return [mpc(0), mpc(0), mpc(1), mpc(1)][n - 1]
    if n == 1 and z == 0:
        return mpc(0)
    return mpc(mpmath.jtheta(n, z, q))


def theta_s(n: int, z: Num, q: Num) -> Num:
    """Sum the series directly (no reduction) at a higher precision.

    The principal branch is q^(1/4) = exp(ln(q) / 4).
    """
    if q == 0:
        return [mpc(0), mpc(0), mpc(1), mpc(1)][n - 1]
    with mp.workdps(mp.dps + 60):
        z, q = mpc(z), mpc(q)
        lq = mp.log(q)
        total = mpc(0) if n in (1, 2) else mpc(1)
        biggest = mpf(0)
        k = 0
        while True:
            if n in (1, 2):
                e = (k + mpf(1) / 2) ** 2 * lq
                a, b = mp.exp(e + 1j * (2 * k + 1) * z), mp.exp(e - 1j * (2 * k + 1) * z)
                t = (-1j) * (-1) ** k * (a - b) if n == 1 else a + b
            else:
                kk = k + 1
                e = kk * kk * lq
                a, b = mp.exp(e + 2j * kk * z), mp.exp(e - 2j * kk * z)
                t = (a + b) * ((-1) ** kk if n == 4 else 1)
            total += t
            biggest = max(biggest, abs(t))
            k += 1
            if k > 5 and abs(t) < mpf(10) ** (-mp.dps - 10) * max(biggest, abs(total), mpf(1)):
                break
            if k > 100000:
                msg = "theta_s: no convergence"
                raise SystemExit(msg)
        return total


def theta_scale(n: int, z: Num, q: Num, o: Num) -> Num:
    """Return |o| + |z| |d theta / dz| + |ln q| |d theta / d ln q|."""
    if q == 0:
        return abs(o)
    dz = mpmath.jtheta(n, z, q, 1)
    lq = mp.log(mpc(q))
    dl = mpmath.diff(lambda t: mpmath.jtheta(n, z, mp.exp(lq + t)), 0)
    return abs(o) + abs(z) * abs(dz) + abs(lq) * abs(dl)


# --- the modular group -------------------------------------------------------------------

def reduce_tau(tau: Num) -> tuple[Num, int, int, int, int, int, Num]:
    """Apply the reduction rule of the crate (src/modular_group.rs) in mpmath.

    Returns (tau', a, b, c, d, r, margin): the integer matrix with tau' = (a tau + b) / (c tau + d),
    c > 0 or (c = 0 and d = 1), the 24th root index r of eta, and the smallest distance of
    a decision of the rule to its threshold (relative).
    """
    a, b, c, d = 1, 0, 0, 1
    nmod = 0
    phs = mpf(0)
    margin = mpf(1)

    def cur() -> Num:
        return (a * tau + b) / (c * tau + d)

    for _ in range(1000):
        t = cur()
        x = mp.re(t)
        n = int(mp.floor(abs(x) + mpf(1) / 2)) * (1 if x >= 0 else -1)
        frac = abs(abs(x) - mp.floor(abs(x)) - mpf(1) / 2)
        margin = min(margin, frac)
        if n != 0:
            a, b = a - n * c, b - n * d
            nmod = (nmod - n) % 24
            t = cur()
        r2 = mp.re(t) ** 2 + mp.im(t) ** 2
        margin = min(margin, abs(r2 - 1))
        if r2 < 1 - mpf(10) ** -40:
            phs += (mp.arg(t) - PI / 2) / 2
            a, b, c, d = -c, -d, a, b
            continue
        break
    else:
        msg = "reduce_tau: no stop"
        raise SystemExit(msg)
    if c < 0 or (c == 0 and d < 0):
        a, b, c, d = -a, -b, -c, -d
    s = c * tau + d
    half = mp.arg(s) / 2
    rr = (phs - half) * 12 / PI
    r = (nmod + int(mp.nint(rr))) % 24
    if abs(rr - mp.nint(rr)) > mpf(10) ** -20:
        msg = f"reduce_tau: eta phase not a 24th root: {rr}"
        raise SystemExit(msg)
    return cur(), a, b, c, d, r, margin


def q_of(tau: Num, factor: int = 2) -> Num:
    """Return exp(factor pi i tau)."""
    return mp.exp(factor * PI * 1j * tau)


def divisor_sum(n: int, k: int) -> int:
    """Return the sum of the k-th powers of the divisors of n."""
    return sum(dd ** k for dd in range(1, n + 1) if n % dd == 0)


def eisenstein_reduced(tp: Num, k: int) -> Num:
    """Return E_k by the divisor series at the reduced point."""
    q = q_of(tp)
    c = 240 if k == 4 else -504
    total, n = mpc(1), 1
    while True:
        t = c * divisor_sum(n, k - 1) * q ** n
        total += t
        if abs(q) ** n * n ** k * 1000 < mpf(10) ** (-mp.dps - 5):
            break
        n += 1
    return total


def eta_reduced(tp: Num) -> Num:
    """Return eta at the reduced point by the product."""
    q = q_of(tp)
    prod, n = mpc(1), 1
    while True:
        qn = q ** n
        prod *= 1 - qn
        if abs(qn) < mpf(10) ** (-mp.dps - 5):
            break
        n += 1
    return mp.exp(PI * 1j * tp / 12) * prod


def eta_o(tau: Num) -> Num:
    """Return mpmath eta.

    Near the real axis (Im tau < 1e-3) use mpmath eta at the reduced point with the
    multiplier of the reduction (mpmath eta is slow there).
    """
    if mp.im(tau) >= mpf(10) ** -3:
        return mpc(mpmath.eta(tau))
    tp, _a, _b, c, d, r, _ = reduce_tau(tau)
    return mpc(mpmath.eta(tp)) / (mp.exp(PI * 1j * r / 12) * mp.sqrt(c * tau + d))


def modular_o(name: str, tau: Num) -> Num:
    """Return route O: kleinj and eta of mpmath; E4, E6 by the divisor series."""
    if name == "klein_j":
        tp = reduce_tau(tau)[0]
        return 1728 * mpc(mpmath.kleinj(tp))
    if name == "dedekind_eta":
        return eta_o(tau)
    if name == "modular_discriminant":
        return eta_o(tau) ** 24
    tp, _a, _b, c, d, _r, _ = reduce_tau(tau)
    s = c * tau + d
    k = 4 if name == "eisenstein_e4" else 6
    return eisenstein_reduced(tp, k) / s ** k


def modular_s(name: str, tau: Num) -> Num:
    """Return route S: theta-null forms of E4 and E6 and the eta product with the multiplier.

    Also Delta = (E4^3 - E6^2) / 1728, and j = E4^3 / Delta.
    """
    tp, _a, _b, c, d, r, _ = reduce_tau(tau)
    s = c * tau + d
    qh = q_of(tp, 1)
    t2, t3, t4 = [mpc(mpmath.jtheta(n, 0, qh)) for n in (2, 3, 4)]
    e4 = (t2 ** 8 + t3 ** 8 + t4 ** 8) / 2
    e6 = (t2 ** 4 + t3 ** 4) * (t3 ** 4 + t4 ** 4) * (t4 ** 4 - t2 ** 4) / 2
    eta_p = eta_reduced(tp)
    eta = eta_p / (mp.exp(PI * 1j * r / 12) * mp.sqrt(s))
    if name == "eisenstein_e4":
        return e4 / s ** 4
    if name == "eisenstein_e6":
        return e6 / s ** 6
    if name == "dedekind_eta":
        return eta
    if name == "modular_discriminant":
        return (e4 ** 3 - e6 ** 2) / 1728 / s ** 12
    if name == "klein_j":
        return e4 ** 3 / eta_p ** 24
    raise KeyError(name)


def modular_scale(name: str, tau: Num, o: Num) -> Num:
    """Return the scale |o| + |tau| |d/dtau| of the function."""
    d = mpmath.diff(lambda t: modular_o(name, tau + t), 0)
    return abs(o) + abs(tau) * abs(d)
