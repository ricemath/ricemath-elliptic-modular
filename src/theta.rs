//! The Jacobi theta functions `theta1` to `theta4` of a complex argument `z` and a complex
//! nome `q` with `|q| <= 0.6`.
//!
//! Status: planned. Row `THETA-FUNCTIONS` writes this module and its test file
//! `tests/theta.rs`, and sets `status: implemented` in the spec file named below. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub const THETA_Q_MAX: f64 = 0.6;
//! pub fn theta1<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn theta2<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn theta3<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn theta4<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/theta.yaml` | `theta1`, `theta2`, `theta3`, `theta4` | `values.tsv theta1` (also `theta2`, `theta3`, `theta4`) |
//!
//! The convention is the one of mpmath `jtheta` (nome `q = exp(i pi tau)`, principal branch
//! `q^(1/4) = exp(ln(q) / 4)`):
//! `theta1 = 2 q^(1/4) sum (-1)^n q^(n(n+1)) sin((2n+1) z)`,
//! `theta2 = 2 q^(1/4) sum q^(n(n+1)) cos((2n+1) z)` (n >= 0),
//! `theta3 = 1 + 2 sum q^(n^2) cos(2 n z)`, `theta4 = 1 + 2 sum (-1)^n q^(n^2) cos(2 n z)`
//! (n >= 1).
//!
//! Method (design point C9 of `PLAN.md`; keep it, the tolerance factors of the fixture rows
//! were measured for it with a float mirror in `tools/oracle/mirror.py`). One private
//! function `theta(n, z, q)` does the work; the four public functions call it.
//!
//! 1. Inputs, in this order: `q` finite with `q.abs() < 1`, else `Error::InvalidInput` `"q"`;
//!    `z` finite, else `Error::InvalidInput` `"z"`; `q.abs() > T::from_f64(THETA_Q_MAX)`:
//!    `Error::Unsupported` `"q"` (no modular transformation in release 0.1). `q == 0`:
//!    return `0, 0, 1, 1` (exact).
//! 2. Reduction of `z`. `l = q.ln()` (principal), `lam = -l.re` (> 0).
//!    `k = round(z.im / lam)`; `w = z + (0, k) * l` (so `z = w + k pi tau`, `|Im w| <= lam / 2`).
//!    `n1 = round(w.re / PI)`; `w.re = w.re - n1 * PI`.
//! 3. The series at `w`, each term one complex `exp` (no recurrence):
//!    - theta1, theta2, `j = 0, 1, ...`: `e = l.scale(h * h)` with `h = j + 1/2`,
//!      `iw = (0, 2j + 1) * w`, `a = (e + iw).exp()`, `b = (e - iw).exp()`;
//!      theta1 term `(a - b) * (0, -1)` times `(-1)^j`; theta2 term `a + b`. Start sum 0.
//!    - theta3, theta4, `j = 1, 2, ...`: `e = l.scale(j * j)`, `iw = (0, 2j) * w`, term
//!      `(e + iw).exp() + (e - iw).exp()`, for theta4 times `(-1)^j`. Start sum 1.
//!    - Stop after the term `j` when `j >= 1` and
//!      `lam * j * (j - 1) >= (MANTISSA_DIGITS + 4) * ln 2`. After 200 terms:
//!      `Error::NoConvergence`.
//! 4. The factor of the reduction: `f = (l.scale(-k * k) - (0, 2k) * w).exp()`; the sign is
//!    `(-1)^k` for theta1 and theta4, times `(-1)^n1` for theta1 and theta2. Result
//!    `f * sum` with the sign, through `crate::error::value_c` (`Error::NoValue` when a part
//!    is not finite: the value is above the largest value of the type).
//!
//! Above `|q| = 0.6` the terms of the series cancel too much near the real axis (the value
//! can be `1e-20` of the terms at `|q| = 0.95`): a later release adds the modular
//! transformation of theta and raises the limit.
