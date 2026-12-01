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
//! Derivatives use the same checks, reduction and signs, with terms `(a+b)*2h` for
//! theta1, `(a-b)*2ih` otherwise, and stop bound increased by `ln(1+2h)`.
//! For value series `S`, return `sign * f * (S' - 2ik S)`; at `q = 0` return zero.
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

fn theta<T: Float>(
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
    let mut sum = Complex::from_real(if n <= 2 { T::ZERO } else { T::ONE });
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
/// # Usage
///
/// Evaluate the odd Jacobi theta function; use [`theta2`] for its cosine counterpart.
/// Supply finite complex `z` in radians and a finite dimensionless nome `q` with
/// `|q| <= 0.6` ([`THETA_Q_MAX`]). Use `q = exp(i pi tau)`, rather than the
/// modular-series convention `exp(2 pi i tau)`; pass the nome, not `tau`.
/// Uses the principal fourth root of `q`; `q = 0` gives exactly 0.
/// Prefer `f64` for large imaginary arguments: values may exceed the `f32` range.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `"q"` for nonfinite `q` or `|q| >= 1`,
///   or name `"z"` for nonfinite `z`.
/// - [`Error::Unsupported`] with name `"q"` when `0.6 < |q| < 1`.
/// - [`Error::NoConvergence`] if the series does not converge within 200 terms.
/// - [`Error::NoValue`] if evaluation produces a nonfinite result, including
///   overflow for large imaginary arguments in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{Complex, theta1};
/// let value = theta1(Complex::zero(), Complex::new(0.5_f64, 0.0)).unwrap();
/// assert_eq!(value, Complex::zero()); // Odd function at the origin.
/// ```
///
/// # See also
///
/// - [`theta2`]: the half-integer cosine series.
/// - [`theta3`]: the integer cosine series.
/// - [`theta4`]: the alternating integer cosine series.
pub fn theta1<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(1, z, q, false)
}

/// `theta2(z, q) = 2 q^(1/4) sum_{j>=0} q^(j(j+1)) cos((2j+1)z)`.
///
/// # Usage
///
/// Evaluate the half-integer cosine series; use [`theta1`] for its sine counterpart.
/// Supply finite complex `z` in radians and a finite dimensionless nome `q` with
/// `|q| <= 0.6` ([`THETA_Q_MAX`]). Use `q = exp(i pi tau)`, rather than the
/// modular-series convention `exp(2 pi i tau)`; pass the nome, not `tau`.
/// Uses the principal fourth root of `q`; `q = 0` gives exactly 0.
/// Prefer `f64` for large imaginary arguments: values may exceed the `f32` range.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `"q"` for nonfinite `q` or `|q| >= 1`,
///   or name `"z"` for nonfinite `z`.
/// - [`Error::Unsupported`] with name `"q"` when `0.6 < |q| < 1`.
/// - [`Error::NoConvergence`] if the series does not converge within 200 terms.
/// - [`Error::NoValue`] if evaluation produces a nonfinite result, including
///   overflow for large imaginary arguments in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{Complex, theta2};
/// let value = theta2(Complex::zero(), Complex::new(0.5_f64, 0.0)).unwrap();
/// assert_eq!(value.im, 0.0); // Real argument and positive real nome.
/// assert!(value.re > 0.0);
/// ```
///
/// # See also
///
/// - [`theta1`]: the half-integer sine series.
/// - [`theta3`]: the integer cosine series.
/// - [`crate::parameter_from_nome`]: recover the real parameter using theta-null sums.
pub fn theta2<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(2, z, q, false)
}

/// `theta3(z, q) = 1 + 2 sum_{j>=1} q^(j^2) cos(2jz)`.
///
/// # Usage
///
/// Evaluate the integer cosine series; use [`theta4`] for alternating signs.
/// Supply finite complex `z` in radians and a finite dimensionless nome `q` with
/// `|q| <= 0.6` ([`THETA_Q_MAX`]). Use `q = exp(i pi tau)`, rather than the
/// modular-series convention `exp(2 pi i tau)`; pass the nome, not `tau`.
/// `q = 0` gives exactly 1.
/// Prefer `f64` for large imaginary arguments: values may exceed the `f32` range.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `"q"` for nonfinite `q` or `|q| >= 1`,
///   or name `"z"` for nonfinite `z`.
/// - [`Error::Unsupported`] with name `"q"` when `0.6 < |q| < 1`.
/// - [`Error::NoConvergence`] if the series does not converge within 200 terms.
/// - [`Error::NoValue`] if evaluation produces a nonfinite result, including
///   overflow for large imaginary arguments in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{Complex, theta3};
/// let value = theta3(Complex::zero(), Complex::new(0.5_f64, 0.0)).unwrap();
/// assert_eq!(value.im, 0.0); // Real argument and positive real nome.
/// assert!(value.re > 0.0);
/// ```
///
/// # See also
///
/// - [`theta2`]: the half-integer cosine series.
/// - [`theta4`]: the alternating integer cosine series.
/// - [`crate::nome()`]: obtain a real nome from an elliptic parameter.
pub fn theta3<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(3, z, q, false)
}

/// `theta4(z, q) = 1 + 2 sum_{j>=1} (-1)^j q^(j^2) cos(2jz)`.
///
/// # Usage
///
/// Evaluate the alternating integer cosine series; use [`theta3`] without alternating signs.
/// Supply finite complex `z` in radians and a finite dimensionless nome `q` with
/// `|q| <= 0.6` ([`THETA_Q_MAX`]). Use `q = exp(i pi tau)`, rather than the
/// modular-series convention `exp(2 pi i tau)`; pass the nome, not `tau`.
/// `q = 0` gives exactly 1.
/// Prefer `f64` for large imaginary arguments: values may exceed the `f32` range.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `"q"` for nonfinite `q` or `|q| >= 1`,
///   or name `"z"` for nonfinite `z`.
/// - [`Error::Unsupported`] with name `"q"` when `0.6 < |q| < 1`.
/// - [`Error::NoConvergence`] if the series does not converge within 200 terms.
/// - [`Error::NoValue`] if evaluation produces a nonfinite result, including
///   overflow for large imaginary arguments in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{Complex, theta4};
/// let value = theta4(Complex::zero(), Complex::new(0.5_f64, 0.0)).unwrap();
/// assert_eq!(value.im, 0.0); // Real argument and positive real nome.
/// assert!(value.re > 0.0);
/// ```
///
/// # See also
///
/// - [`theta3`]: the integer cosine series without alternating signs.
/// - [`theta1`]: the half-integer sine series.
/// - [`theta2`]: the half-integer cosine series.
pub fn theta4<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(4, z, q, false)
}

/// The z derivative of [`theta1`], with the same principal nome branch and input limits.
///
/// # Usage
/// Differentiate [`theta1`] with respect to `z`; use finite `z` and `|q| <= 0.6`.
/// # Errors
/// Returns the same input, convergence and overflow errors as the corresponding theta function.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta1_prime};
/// assert_eq!(theta1_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
/// # See also
/// [`theta1`].
pub fn theta1_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(1, z, q, true)
}

/// The z derivative of [`theta2`], with the same principal nome branch and input limits.
///
/// # Usage
/// Differentiate [`theta2`] with respect to `z`; use finite `z` and `|q| <= 0.6`.
/// # Errors
/// Returns the same input, convergence and overflow errors as the corresponding theta function.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta2_prime};
/// assert_eq!(theta2_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
/// # See also
/// [`theta2`].
pub fn theta2_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(2, z, q, true)
}

/// The z derivative of [`theta3`], with the same principal nome branch and input limits.
///
/// # Usage
/// Differentiate [`theta3`] with respect to `z`; use finite `z` and `|q| <= 0.6`.
/// # Errors
/// Returns the same input, convergence and overflow errors as the corresponding theta function.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta3_prime};
/// assert_eq!(theta3_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
/// # See also
/// [`theta3`].
pub fn theta3_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(3, z, q, true)
}

/// The z derivative of [`theta4`], with the same principal nome branch and input limits.
///
/// # Usage
/// Differentiate [`theta4`] with respect to `z`; use finite `z` and `|q| <= 0.6`.
/// # Errors
/// Returns the same input, convergence and overflow errors as the corresponding theta function.
///
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta4_prime};
/// assert_eq!(theta4_prime(Complex::new(0.5_f64, 0.2), Complex::zero()), Ok(Complex::zero()));
/// ```
/// # See also
/// [`theta4`].
pub fn theta4_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(4, z, q, true)
}
