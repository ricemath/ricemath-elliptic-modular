//! The Jacobi theta functions `theta1` to `theta4` of a complex argument `z` and a complex
//! nome `q` with `|q| <= 0.6`.
//!
//! Implemented with the reduced series of design point C9; replay and identity tests
//! are in `tests/theta.rs`.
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
//! The z derivatives use the same input checks and reduction. The differentiated
//! terms are `(a+b) * 2h` for theta1 and `(a-b) * 2ih` for theta2 to theta4,
//! with the same alternating signs. The stop bound additionally includes `ln(1+2h)`.
//! With `S` the value series and `S'` its derivative, the reduced result is
//! `sign * f * (S' - 2ik S)`. At `q = 0` every derivative is exactly zero.
//! Derivative replay and property tests are in `tests/theta_prime.rs`.
//!
//! Above `|q| = 0.6` the terms of the series cancel too much near the real axis (the value
//! can be `1e-20` of the terms at `|q| = 0.95`): a later release adds the modular
//! transformation of theta and raises the limit.

use crate::complex::Complex;
use crate::error::{Error, check_finite_c, value_c};
use crate::float::Float;

/// Largest supported nome modulus (design point C9).
///
/// Beyond this limit cancellation in the series requires a modular transformation.
pub const THETA_Q_MAX: f64 = 0.6;

fn theta<T: Float>(n: u8, z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    evaluate(n, z, q, false)
}

fn evaluate<T: Float>(
    n: u8,
    z: Complex<T>,
    q: Complex<T>,
    derivative: bool,
) -> Result<Complex<T>, Error> {
    check_finite_c("q", q)?;
    let modulus = q.abs();
    if modulus >= T::ONE {
        return Err(Error::InvalidInput {
            name: "q",
            reason: "modulus must be less than one",
        });
    }
    check_finite_c("z", z)?;
    if modulus > T::from_f64(THETA_Q_MAX) {
        return Err(Error::Unsupported {
            name: "q",
            reason: "modulus exceeds THETA_Q_MAX",
        });
    }
    if modulus == T::ZERO {
        return Ok(if derivative || n <= 2 {
            Complex::zero()
        } else {
            Complex::one()
        });
    }

    let l = q.ln();
    let lam = -l.re;
    let k = (z.im / lam).round();
    let mut w = z + Complex::new(T::ZERO, k) * l;
    let n1 = (w.re / T::PI).round();
    w.re = w.re - n1 * T::PI;
    let bound = T::from_f64(f64::from(T::MANTISSA_DIGITS + 4) * core::f64::consts::LN_2);
    let mut sum = if n <= 2 {
        Complex::zero()
    } else {
        Complex::one()
    };
    let mut prime = Complex::zero();
    let mut converged = false;
    for term in 0..200 {
        let j_int = if n <= 2 { term } else { term + 1 };
        let j = T::from_f64(f64::from(j_int));
        let h = if n <= 2 { j + T::HALF } else { j };
        let e = l.scale(h * h);
        let iw = Complex::new(T::ZERO, T::TWO * h) * w;
        let a = (e + iw).exp();
        let b = (e - iw).exp();
        let mut v = if n == 1 {
            (a - b) * Complex::new(T::ZERO, -T::ONE)
        } else {
            a + b
        };
        let mut d = if n == 1 {
            (a + b).scale(T::TWO * h)
        } else {
            (a - b) * Complex::new(T::ZERO, T::TWO * h)
        };
        if (n == 1 || n == 4) && j_int % 2 != 0 {
            v = -v;
            d = -d;
        }
        prime = prime + d;
        sum = sum + v;
        let weight = if derivative {
            (T::ONE + T::TWO * h).ln()
        } else {
            T::ZERO
        };
        if j_int >= 1 && lam * j * (j - T::ONE) >= bound + weight {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(Error::NoConvergence {
            reason: "theta series did not converge in 200 terms",
        });
    }
    let f = (l.scale(-k * k) - Complex::new(T::ZERO, T::TWO * k) * w).exp();
    if derivative {
        sum = prime - Complex::new(T::ZERO, T::TWO * k) * sum;
    }
    let odd = |v: T| v - T::TWO * (v * T::HALF).floor() != T::ZERO;
    if ((n == 1 || n == 4) && odd(k)) ^ ((n == 1 || n == 2) && odd(n1)) {
        sum = -sum;
    }
    value_c(f * sum)
}

/// `theta1(z, q) = 2 q^(1/4) sum_{j>=0} (-1)^j q^(j(j+1)) sin((2j+1)z)`.
///
/// Uses the principal fourth root of `q`. Both inputs must be finite, with
/// `|q| < 1`; computation is supported for `|q| <= THETA_Q_MAX`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::Unsupported`] above
/// the nome limit, [`Error::NoConvergence`] after 200 terms, or [`Error::NoValue`]
/// when the result is not finite in the chosen type.
///
/// # Example
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta1};
/// assert_eq!(theta1(Complex::zero(), Complex::new(0.5_f64, 0.0)), Ok(Complex::zero()));
/// ```
pub fn theta1<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(1, z, q)
}

/// `theta2(z, q) = 2 q^(1/4) sum_{j>=0} q^(j(j+1)) cos((2j+1)z)`.
///
/// Uses the principal fourth root of `q`. Both inputs must be finite, with
/// `|q| < 1`; computation is supported for `|q| <= THETA_Q_MAX`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::Unsupported`] above
/// the nome limit, [`Error::NoConvergence`] after 200 terms, or [`Error::NoValue`]
/// when the result is not finite in the chosen type.
///
/// # Example
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta2};
/// assert_eq!(theta2(Complex::new(0.2_f64, 0.0), Complex::zero()), Ok(Complex::zero()));
/// ```
pub fn theta2<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(2, z, q)
}

/// `theta3(z, q) = 1 + 2 sum_{j>=1} q^(j^2) cos(2jz)`.
///
/// Both inputs must be finite, with `|q| < 1`; computation is supported for
/// `|q| <= THETA_Q_MAX`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::Unsupported`] above
/// the nome limit, [`Error::NoConvergence`] after 200 terms, or [`Error::NoValue`]
/// when the result is not finite in the chosen type.
///
/// # Example
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta3};
/// assert_eq!(theta3(Complex::new(0.2_f64, 0.3), Complex::zero()), Ok(Complex::one()));
/// ```
pub fn theta3<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(3, z, q)
}

/// `theta4(z, q) = 1 + 2 sum_{j>=1} (-1)^j q^(j^2) cos(2jz)`.
///
/// Both inputs must be finite, with `|q| < 1`; computation is supported for
/// `|q| <= THETA_Q_MAX`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::Unsupported`] above
/// the nome limit, [`Error::NoConvergence`] after 200 terms, or [`Error::NoValue`]
/// when the result is not finite in the chosen type.
///
/// # Example
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta4};
/// assert_eq!(theta4(Complex::new(0.2_f64, 0.3), Complex::zero()), Ok(Complex::one()));
/// ```
pub fn theta4<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(4, z, q)
}

/// The z derivative of [`theta1`], with the same principal nome branch and input limits.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs or `|q| >= 1`,
/// [`Error::Unsupported`] for `|q| > THETA_Q_MAX`, [`Error::NoConvergence`]
/// after 200 terms, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta1_prime};
/// assert_eq!(theta1_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
pub fn theta1_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    evaluate(1, z, q, true)
}

/// The z derivative of [`theta2`], with the same principal nome branch and input limits.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs or `|q| >= 1`,
/// [`Error::Unsupported`] for `|q| > THETA_Q_MAX`, [`Error::NoConvergence`]
/// after 200 terms, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta2_prime};
/// assert_eq!(theta2_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
pub fn theta2_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    evaluate(2, z, q, true)
}

/// The z derivative of [`theta3`], with the same principal nome branch and input limits.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs or `|q| >= 1`,
/// [`Error::Unsupported`] for `|q| > THETA_Q_MAX`, [`Error::NoConvergence`]
/// after 200 terms, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta3_prime};
/// assert_eq!(theta3_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
pub fn theta3_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    evaluate(3, z, q, true)
}

/// The z derivative of [`theta4`], with the same principal nome branch and input limits.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs or `|q| >= 1`,
/// [`Error::Unsupported`] for `|q| > THETA_Q_MAX`, [`Error::NoConvergence`]
/// after 200 terms, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta4_prime};
/// assert_eq!(theta4_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
pub fn theta4_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    evaluate(4, z, q, true)
}
