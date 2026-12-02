"""Mirror the crate methods and stub module docs in numpy float64 and float32.

It sets the tolerance factor k of each fixture row: k is the smallest power of two at
least 4 times the largest error of the mirror (in units of eps * scale), at least 16. It is not
code under test, and it does not call the crate.

Each function returns a value, or raises Invalid(name), Unsupported(name), NoValue or
NoConvergence: the error that the crate function must return.
"""

from __future__ import annotations

import math
from typing import TypeVar

import numpy as np

Real = float | np.float32 | np.float64
Complex = complex | np.complex64 | np.complex128
Number = Real | Complex
Value = TypeVar("Value", bound=Number)
Reduced = tuple[Complex, Real, Real, Real, Real, int, Complex]


class InvalidError(Exception):
    """An input is outside the supported mathematical domain."""


class UnsupportedError(Exception):
    """A valid input exceeds the supported implementation range."""


class NoValueError(Exception):
    """The result has no finite representable value."""


class NoConvergenceError(Exception):
    """An iteration did not converge within its limit."""


# Preserve the exception names used by the fixture generator.
Invalid = InvalidError
Unsupported = UnsupportedError
NoValue = NoValueError
NoConvergence = NoConvergenceError

THETA_Q_MAX = 0.6
NOME_Q_ONE = 0.9
MAX_ITER = 40


class Mirror:
    """Evaluate the crate methods at a selected numpy scalar precision."""

    def __init__(self, t: type[np.float32 | np.float64]) -> None:
        """Select the real and complex scalar types and their constants."""
        self.T = t
        self.C = np.complex64 if t == np.float32 else np.complex128
        self.eps = t(np.finfo(t).eps)
        self.digits = np.finfo(t).nmant + 1
        self.pi = t(math.pi)
        self.half_pi = t(math.pi / 2)

    # --- helpers ---------------------------------------------------------------------
    def fma(self, a: Real, b: Real, c: Real) -> Real:
        """Mirror the fused multiply-add at the selected precision."""
        if np.float64 == self.T:
            return np.float64(math.fma(float(a), float(b), float(c)))
        return np.float32(float(a) * float(b) + float(c))

    def finite(self, v: Value) -> Value:
        """Return a finite value or raise the no-value error."""
        if isinstance(v, (complex, np.complexfloating)):
            ok = np.isfinite(v.real) and np.isfinite(v.imag)
        else:
            ok = np.isfinite(v)
        if not ok:
            raise NoValue
        return v

    def cx(self, re: Real, im: Real) -> Complex:
        """Construct a complex scalar at the selected precision."""
        return self.C(complex(float(re), float(im)))

    def cexp(self, z: Complex) -> Complex:
        """Evaluate the complex exponential using real scalar operations."""
        e = np.exp(self.T(z.real))
        return self.cx(e * np.cos(self.T(z.imag)), e * np.sin(self.T(z.imag)))

    def cabs(self, z: Complex) -> Real:
        """Return the modulus of a complex scalar."""
        return self.T(np.hypot(self.T(z.real), self.T(z.imag)))

    def carg(self, z: Complex) -> Real:
        """Return the principal argument of a complex scalar."""
        return self.T(np.arctan2(self.T(z.imag), self.T(z.real)))

    def cln(self, z: Complex) -> Complex:
        """Return the principal complex logarithm."""
        return self.cx(np.log(self.cabs(z)), self.carg(z))

    def csqrt(self, z: Complex) -> Complex:
        """Return the principal complex square root."""
        with np.errstate(all="ignore"):
            return self.C(np.sqrt(self.C(z)))

    def round(self, v: Real) -> Real:
        """Round half away from zero (libm round)."""
        v = self.T(v)
        av = np.abs(v)
        r = self.T(np.floor(av))
        if av - r >= self.T(0.5):
            r = r + self.T(1)
        return r if v >= 0 else -r

    # --- complete elliptic integrals (seed) -------------------------------------------
    def check_m_le_1(self, m: Real) -> None:
        """Reject a nonfinite parameter or a parameter greater than one."""
        if not np.isfinite(m) or m > 1:
            name = "m"
            raise Invalid(name)

    def agm(self, a: Real, b: Real) -> Real:
        """Compute the arithmetic-geometric mean."""
        T = self.T
        a, b = T(a), T(b)
        for _ in range(MAX_ITER):
            if np.abs(a - b) <= self.eps * a:
                return (a + b) / T(2)
            a, b = (a + b) / T(2), T(np.sqrt(a * b))
        raise NoConvergence

    def ellipk(self, m: Real) -> Real:
        """Compute the complete elliptic integral of the first kind."""
        T = self.T
        m = T(m)
        self.check_m_le_1(m)
        if m == 1:
            raise NoValue
        return self.finite(self.half_pi / self.agm(T(1), T(np.sqrt(T(1) - m))))

    def ellipe(self, m: Real) -> Real:
        """Compute the complete elliptic integral of the second kind."""
        T = self.T
        m = T(m)
        self.check_m_le_1(m)
        if m == 1:
            return T(1)
        a, b = T(1), T(np.sqrt(T(1) - m))
        csq, s, p = m, m / T(2), T(0.5)
        for _ in range(MAX_ITER):
            a1 = (a + b) / T(2)
            c1 = csq / (T(4) * a1)
            b = T(np.sqrt(a * b))
            a = a1
            csq = c1 * c1
            p = p * T(2)
            s = s + p * csq
            if np.abs(c1) <= self.eps * a:
                k = self.half_pi / a
                return self.finite(k * (T(1) - s))
        raise NoConvergence

    # --- nome --------------------------------------------------------------------------
    def nome(self, m: Real) -> Real:
        """Compute the elliptic nome from the parameter."""
        T = self.T
        m = T(m)
        if not np.isfinite(m) or m < 0 or m > 1:
            name = "m"
            raise Invalid(name)
        if m == 0:
            return T(0)
        if m == 1:
            return T(1)
        if m <= T(0.5):
            kp = T(np.sqrt(T(1) - m))
            r = T(np.sqrt(kp))
            one_r = T(1) + r
            lam = m / (T(2) * (T(1) + kp) * (one_r * one_r))
            l4 = lam * lam
            l4 = l4 * l4
            return lam * (T(1) + l4 * (T(2) + l4 * (T(15) + l4 * (T(150) + l4 * T(1707)))))
        ratio = self.agm(T(1), T(np.sqrt(T(1) - m))) / self.agm(T(1), T(np.sqrt(m)))
        return self.finite(T(np.exp(-self.pi * ratio)))

    def parameter_from_nome(self, q: Real) -> Real:
        """Compute the elliptic parameter from its nome."""
        T = self.T
        q = T(q)
        if not np.isfinite(q) or q < 0 or q > 1:
            name = "q"
            raise Invalid(name)
        if q == 0:
            return T(0)
        if q >= T(NOME_Q_ONE):
            return T(1)
        q2 = q * q
        s2, s3 = T(1), T(1)
        t2, t3 = T(1), T(1)
        p = q
        for _ in range(60):
            t3 = t3 * p
            t2 = t2 * p * q
            s2 = s2 + t2
            s3 = s3 + T(2) * t3
            if t3 < self.eps / T(8):
                r = s2 / s3
                r2 = r * r
                return T(16) * q * (r2 * r2)
            p = p * q2
        raise NoConvergence

    # --- Jacobi functions of a real argument --------------------------------------------
    def jacobi(self, u: Real, m: Real) -> list[Real]:
        """(sn, cn, dn, am)."""
        T = self.T
        u, m = T(u), T(m)
        if not np.isfinite(m) or m < 0 or m > 1:
            name = "m"
            raise Invalid(name)
        if not np.isfinite(u):
            name = "u"
            raise Invalid(name)
        if m == 1:
            with np.errstate(all="ignore"):
                sech = T(1) / T(np.cosh(u))
                return [T(np.tanh(u)), sech, sech, T(np.arctan(T(np.sinh(u))))]
        m1 = T(1) - m
        a = [T(1)]
        c = [T(np.sqrt(m))]
        b = T(np.sqrt(m1))
        n = 0
        while np.abs(c[n]) > self.eps * a[n]:
            n += 1
            if n == 30:
                raise NoConvergence
            a.append((a[n - 1] + b) / T(2))
            c.append(c[n - 1] * c[n - 1] / (T(4) * a[n]))
            b = T(np.sqrt(a[n - 1] * b))
        phi = T(np.ldexp(u * a[n], n))
        for j in range(n, 0, -1):
            phi = (phi + T(np.arcsin(c[j] / a[j] * T(np.sin(phi))))) / T(2)
        sn, cn = T(np.sin(phi)), T(np.cos(phi))
        dn = T(np.sqrt(m1 + m * cn * cn))
        return [sn, cn, dn, phi]

    # --- Jacobi functions of a complex argument ----------------------------------------
    def jacobi_complex(self, z: Complex, m: Real) -> list[Complex]:
        """Compute sn, cn and dn of a complex argument."""
        T = self.T
        x, y, m = T(z.real), T(z.imag), T(m)
        if not np.isfinite(m) or m < 0 or m > 1:
            name = "m"
            raise Invalid(name)
        if not (np.isfinite(x) and np.isfinite(y)):
            name = "z"
            raise Invalid(name)
        s, c, d, _ = self.jacobi(x, m)
        s1, c1, d1, _ = self.jacobi(y, T(1) - m)
        den = c1 * c1 + m * (s * s) * (s1 * s1)
        if den == 0:
            raise NoValue
        out = [self.cx(s * d1 / den, c * d * s1 * c1 / den),
               self.cx(c * c1 / den, -(s * d * s1 * d1) / den),
               self.cx(d * c1 * d1 / den, -(m * s * c * s1) / den)]
        return [self.finite(v) for v in out]

    # --- theta functions ----------------------------------------------------------------
    def _theta_term(self, n: int, j: int, L: Complex, w: Complex) -> Complex:
        """Evaluate one term of the theta series in its original operation order."""
        T = self.T
        if n in (1, 2):
            h = T(j) + T(0.5)
            e = L * self.cx(h * h, 0)
            iw = self.cx(0, 2 * j + 1) * w
            a, b = self.cexp(e + iw), self.cexp(e - iw)
            if n == 1:
                t = (a - b) * self.cx(0, -1)
                if j % 2 == 1:
                    t = -t
            else:
                t = a + b
        else:
            jj = j + 1
            e = L * self.cx(T(jj * jj), 0)
            iw = self.cx(0, 2 * jj) * w
            t = self.cexp(e + iw) + self.cexp(e - iw)
            if n == 4 and jj % 2 == 1:
                t = -t
        return t

    def _theta_series(self, n: int, L: Complex, lam: Real, w: Complex) -> Complex:
        """Sum theta terms until the original tail bound is satisfied."""
        T = self.T
        stop = T((self.digits + 4) * math.log(2))
        total = self.cx(0, 0) if n in (1, 2) else self.cx(1, 0)
        j = 0
        while True:
            t = self._theta_term(n, j, L, w)
            total = total + t
            jt = T(j + (0 if n in (1, 2) else 1))
            j += 1
            if jt >= 1 and lam * jt * (jt - T(1)) >= stop:
                break
            if j > 200:
                raise NoConvergence
        return total

    def theta(self, n: int, z: Complex, q: Complex) -> Complex:
        """Compute the Jacobi theta function of order n."""
        T = self.T
        z, q = self.C(z), self.C(q)
        if not (np.isfinite(q.real) and np.isfinite(q.imag)) or self.cabs(q) >= 1:
            name = "q"
            raise Invalid(name)
        if not (np.isfinite(z.real) and np.isfinite(z.imag)):
            name = "z"
            raise Invalid(name)
        if self.cabs(q) > T(THETA_Q_MAX):
            name = "q"
            raise Unsupported(name)
        if q == 0:
            return self.cx([0, 0, 1, 1][n - 1], 0)
        L = self.cln(q)
        lam = -T(L.real)
        k = self.round(T(z.imag) / lam)
        w = z + self.cx(0, k) * L
        n1 = self.round(T(w.real) / self.pi)
        w = self.cx(T(w.real) - n1 * self.pi, T(w.imag))
        total = self._theta_series(n, L, lam, w)
        ex = self.cx(-k * k, 0) * L - self.cx(0, 2 * k) * w
        f = self.cexp(ex)
        sign = 1
        if n in (1, 4) and int(k) % 2 != 0:
            sign = -sign
        if n in (1, 2) and int(n1) % 2 != 0:
            sign = -sign
        r = f * total
        if sign < 0:
            r = -r
        return self.finite(r)

    # --- the modular group --------------------------------------------------------------
    def reduce_tau(self, tau: Complex) -> Reduced:
        """Reduce tau and return its matrix, eta phase and automorphy factor."""
        T = self.T
        x, y = T(tau.real), T(tau.imag)
        if not (np.isfinite(x) and np.isfinite(y)) or not y > 0:
            name = "tau"
            raise Invalid(name)
        a, b, c, d = T(1), T(0), T(0), T(1)
        limit = T(2.0 ** self.digits)
        nmod = 0
        phs = T(0)

        def cur() -> Complex:
            p = self.cx(self.fma(a, x, b), a * y)
            s = self.cx(self.fma(c, x, d), c * y)
            return self.C(p / s)

        for _ in range(1000):
            t = cur()
            n = self.round(T(t.real))
            if n != 0:
                a, b = a - n * c, b - n * d
                nmod = (nmod - int(n)) % 24
                if max(abs(a), abs(b)) >= limit:
                    name = "tau"
                    raise Unsupported(name)
                t = cur()
            if T(t.real) * T(t.real) + T(t.imag) * T(t.imag) < T(1) - T(8) * self.eps:
                phs = phs + (self.carg(t) - self.half_pi) / T(2)
                a, b, c, d = -c, -d, a, b
                continue
            break
        else:
            raise NoConvergence
        if c < 0 or (c == 0 and d < 0):
            a, b, c, d = -a, -b, -c, -d
        s = self.cx(self.fma(c, x, d), c * y)
        rr = (phs - self.carg(s) / T(2)) * T(12) / self.pi
        r = (nmod + int(self.round(rr))) % 24
        return cur(), a, b, c, d, r, s

    def q_reduced(self, tp: Complex) -> Complex:
        """Compute the modular nome at a reduced point."""
        T = self.T
        return self.cexp(self.cx(-T(2) * self.pi * T(tp.imag), T(2) * self.pi * T(tp.real)))

    def eisenstein(self, k: int, tau: Complex) -> Complex:
        """Compute the Eisenstein series of weight four or six."""
        tp, _a, _b, _c, _d, _r, s = self.reduce_tau(tau)
        total = self.eisenstein_reduced(k, tp)
        s2 = s * s
        sk = s2 * s2 if k == 4 else s2 * s2 * s2
        return self.finite(self.C(total / sk))

    def eisenstein_reduced(self, k: int, tp: Complex) -> Complex:
        """Sum the Eisenstein series at a reduced point."""
        T = self.T
        q = self.q_reduced(tp)
        aq = self.cabs(q)
        coef = T(240) if k == 4 else T(-504)
        total = self.cx(1, 0)
        qn = self.cx(1, 0)
        an = T(1)
        for n in range(1, 65):
            qn = qn * q
            an = an * aq
            sig = T(sum(dd ** (k - 1) for dd in range(1, n + 1) if n % dd == 0))
            total = total + qn * self.cx(coef * sig, 0)
            if an * T(float(n) ** k) * T(1024) <= self.eps:
                return total
        raise NoConvergence

    def eta_product(self, tp: Complex) -> tuple[Complex, Complex]:
        """Return prod (1 - q^n) at the reduced point, and q."""
        q = self.q_reduced(tp)
        prod = self.cx(1, 0)
        qn = self.cx(1, 0)
        for _ in range(1, 65):
            qn = qn * q
            prod = prod * (self.cx(1, 0) - qn)
            if self.cabs(qn) <= self.eps / self.T(64):
                return prod, q
        raise NoConvergence

    def delta_reduced(self, tp: Complex) -> Complex:
        """Compute the modular discriminant at a reduced point."""
        prod, q = self.eta_product(tp)
        p2 = prod * prod
        p4 = p2 * p2
        p8 = p4 * p4
        p16 = p8 * p8
        return q * (p16 * p8)

    def modular_discriminant(self, tau: Complex) -> Complex:
        """Compute the modular discriminant using reduction."""
        tp, _a, _b, _c, _d, _r, s = self.reduce_tau(tau)
        s2 = s * s
        s4 = s2 * s2
        s12 = s4 * s4 * s4
        return self.finite(self.C(self.delta_reduced(tp) / s12))

    def klein_j(self, tau: Complex) -> Complex:
        """Compute the Klein j-invariant using reduction."""
        tp, *_ = self.reduce_tau(tau)
        e4 = self.eisenstein_reduced(4, tp)
        dl = self.delta_reduced(tp)
        with np.errstate(all="ignore"):
            return self.finite(self.C(e4 * e4 * e4 / dl))

    def dedekind_eta(self, tau: Complex) -> Complex:
        """Compute the Dedekind eta function using reduction."""
        T = self.T
        tp, _a, _b, _c, _d, r, s = self.reduce_tau(tau)
        prod, _ = self.eta_product(tp)
        pre = self.cexp(self.cx(-self.pi * T(tp.imag) / T(12), self.pi * T(tp.real) / T(12)))
        root = self.cexp(self.cx(0, self.pi * T(r) / T(12)))
        return self.finite(self.C(pre * prod / (root * self.csqrt(s))))
