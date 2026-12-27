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
//! Above `|q| = 0.6` the terms of the series cancel too much near the real axis.
//! The nome API retains its limit; [`theta_tau`] and its four scalar companions
//! instead transform the upper-half-plane parameter before evaluating the series.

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
    log_factor: Option<Complex<T>>,
) -> Result<Complex<T>, Error> {
    if log_factor.is_none() {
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
    }
    let l = if log_factor.is_some() { q } else { q.ln() };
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
        let (a, b) = ((e + iw).exp(), (e - iw).exp());
        let (mut v, mut d) = if n == 1 {
            (
                (a - b) * Complex::new(T::ZERO, -T::ONE),
                (a + b).scale(T::TWO * h),
            )
        } else {
            (a + b, (a - b) * Complex::new(T::ZERO, T::TWO * h))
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
    converged.then_some(()).ok_or(Error::NoConvergence {
        reason: "theta series did not converge in 200 terms",
    })?;
    let f = (log_factor.unwrap_or_else(Complex::zero) + l.scale(-k * k)
        - Complex::new(T::ZERO, T::TWO * k) * w)
        .exp();
    if derivative {
        sum = prime - Complex::new(T::ZERO, T::TWO * k) * sum;
    }
    let odd = |v: T| v - T::TWO * (v * T::HALF).floor() != T::ZERO;
    if ((n == 1 || n == 4) && odd(k)) ^ ((n == 1 || n == 2) && odd(n1)) {
        sum = -sum;
    }
    value_c(f * sum)
}

/// Computes the Jacobi theta function numbered 1, a repeating function built from a sum of sine or cosine terms. Use it when the input specifies a complex argument and a nome, the number that controls the sum.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta1`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta1<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(1, z, q, false, None)
}

/// Computes the Jacobi theta function numbered 2, a repeating function built from a sum of sine or cosine terms. Use it when the input specifies a complex argument and a nome, the number that controls the sum.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta2`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta2<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(2, z, q, false, None)
}

/// Computes the Jacobi theta function numbered 3, a repeating function built from a sum of sine or cosine terms. Use it when the input specifies a complex argument and a nome, the number that controls the sum.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta3`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta3<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(3, z, q, false, None)
}

/// Computes the Jacobi theta function numbered 4, a repeating function built from a sum of sine or cosine terms. Use it when the input specifies a complex argument and a nome, the number that controls the sum.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta4`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta4<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(4, z, q, false, None)
}

/// Computes how theta1 changes with its argument, holding the nome fixed. Use it for slopes or formulas that need the derivative rather than the function value.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta1_prime`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta1_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(1, z, q, true, None)
}

/// Computes how theta2 changes with its argument, holding the nome fixed. Use it for slopes or formulas that need the derivative rather than the function value.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta2_prime`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta2_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(2, z, q, true, None)
}

/// Computes how theta3 changes with its argument, holding the nome fixed. Use it for slopes or formulas that need the derivative rather than the function value.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta3_prime`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta3_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(3, z, q, true, None)
}

/// Computes how theta4 changes with its argument, holding the nome fixed. Use it for slopes or formulas that need the derivative rather than the function value.
///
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
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta4_prime`
/// - `dlmf` (formula), locator: Eqs. 20.2.1 to 20.2.4, <https://dlmf.nist.gov/20.2>; read directly.
pub fn theta4_prime<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error> {
    theta(4, z, q, true, None)
}

/// Computes all four Jacobi theta functions from a complex period ratio, which specifies two directions of repetition. Use it when you need the four values together or have a nome outside the direct series range.
///
/// The four Jacobi theta functions of an upper-half-plane parameter.
/// # Usage
/// Supply finite `z` in radians and finite `tau` with positive imaginary part.
/// Returns theta1 through theta4 in order, using `q = exp(i pi tau)` and
/// the continuous root `exp(i pi tau / 4)`, including integer-shift phases.
/// Modular transformations support nomes above [`THETA_Q_MAX`].
/// # Errors
/// [`Error::InvalidInput`] names `"tau"` for nonfinite or nonpositive-imaginary
/// tau, then `"z"` for nonfinite z. [`Error::Unsupported`] names `"tau"`
/// after 64 reduction steps. [`Error::NoValue`] reports overflow;
/// [`Error::NoConvergence`] reports failure of the final 200-term series.
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta_tau};
/// let t = theta_tau(Complex::zero(), Complex::new(0.0_f64, 0.02)).unwrap();
/// assert!(t[2].re > 1.0);
/// ```
/// # See also
/// [`theta1_tau`], [`theta2_tau`], [`theta3_tau`], [`theta4_tau`].
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Method: `docs/methods/theta.md#theta_tau`
/// - `dlmf` (formula), locator: Eqs. 20.7.26 to 20.7.33, <https://dlmf.nist.gov/20.7>; read directly.
pub fn theta_tau<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<[Complex<T>; 4], Error> {
    check_finite_c("tau", tau)?;
    if tau.im <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "tau",
            reason: "imaginary part must be positive",
        });
    }
    check_finite_c("z", z)?;
    let (mut z, mut tau) = (z, tau);
    let i = Complex::new(T::ZERO, T::ONE);
    let mut orders = [1, 2, 3, 4];
    let mut factors = [Complex::zero(); 4];
    for _ in 0..64 {
        let shift = tau.re.round();
        tau.re = tau.re - shift;
        // In exp(i*pi*tau*(j+1/2)^2), j(j+1) is even, giving
        // exp(i*pi*shift/4). Integer j^2 has parity j: odd shifts
        // exchange theta3 and theta4.
        let residue = shift - T::from_f64(8.0) * (shift / T::from_f64(8.0)).floor();
        for (order, factor) in orders.iter_mut().zip(&mut factors) {
            if *order <= 2 {
                *factor = *factor + i.scale(T::PI * residue / T::from_f64(4.0));
            } else if shift - T::TWO * (shift * T::HALF).floor() != T::ZERO {
                *order = 7 - *order;
            }
        }
        if tau.im >= T::from_f64(0.17) {
            let mut values = [Complex::zero(); 4];
            for ((value, order), factor) in values.iter_mut().zip(orders).zip(factors) {
                *value = theta(order, z, i * tau.scale(T::PI), false, Some(factor))?;
            }
            return Ok(values);
        }
        // Poisson summation of exp(i*pi*tau*x^2+2*i*z*x) gives
        // (-i*tau)^(-1/2) exp(-i*z^2/(pi*tau)). Half-shifts exchange
        // theta2 and theta4. The odd sine combination gives +i here
        // (-i for the inverse), also obtained by differentiating at zero.
        let common = -(-i * tau).ln().scale(T::HALF) - i * (z / tau) * z.scale(T::ONE / T::PI);
        for (order, factor) in orders.iter_mut().zip(&mut factors) {
            *factor = *factor + common;
            if *order == 1 {
                *factor = *factor + i.scale(T::FRAC_PI_2);
            } else if *order == 2 || *order == 4 {
                *order = 6 - *order;
            }
        }
        z = z / tau;
        tau = -Complex::one() / tau;
        if !z.is_finite() || !tau.is_finite() || factors.iter().any(|f| !f.is_finite()) {
            return Err(Error::NoValue {
                reason: "theta transformation overflow",
            });
        }
    }
    Err(Error::Unsupported {
        name: "tau",
        reason: "theta reduction exceeded 64 steps",
    })
}

// The scalar APIs share the array evaluator and differ only in their index.
macro_rules! theta_tau_component {
    ($(#[$doc:meta])* pub fn $name:ident<T: Float>(z: Complex<T>, tau: Complex<T>)
        -> Result<Complex<T>, Error>; $index:literal) => {
        $(#[$doc])*
        pub fn $name<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error> {
            theta_tau(z, tau).map(|values| values[$index])
        }
    };
}

theta_tau_component! {
/// Computes theta1 from a complex period ratio, which specifies two directions of repetition. Use it when your input is that ratio rather than a nome.
///
/// Jacobi theta1 with the continuous tau phase.
/// # Usage
/// Supply finite `z` and upper-half-plane `tau`; conventions follow [`theta_tau`].
/// # Errors
/// Same input, overflow, reduction and convergence errors as [`theta_tau`].
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta1_tau};
/// assert!(theta1_tau(Complex::zero(), Complex::new(0.0_f64, 0.02)).is_ok());
/// ```
/// # See also
/// [`theta_tau`], [`theta1`].
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Same method as [`theta_tau`]; see its references.
pub fn theta1_tau<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error>; 0
}

theta_tau_component! {
/// Computes theta2 from a complex period ratio, which specifies two directions of repetition. Use it when your input is that ratio rather than a nome.
///
/// Jacobi theta2 with the continuous tau phase.
/// # Usage
/// Supply finite `z` and upper-half-plane `tau`; conventions follow [`theta_tau`].
/// # Errors
/// Same input, overflow, reduction and convergence errors as [`theta_tau`].
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta2_tau};
/// assert!(theta2_tau(Complex::zero(), Complex::new(0.0_f64, 0.02)).is_ok());
/// ```
/// # See also
/// [`theta_tau`], [`theta2`].
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Same method as [`theta_tau`]; see its references.
pub fn theta2_tau<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error>; 1
}

theta_tau_component! {
/// Computes theta3 from a complex period ratio, which specifies two directions of repetition. Use it when your input is that ratio rather than a nome.
///
/// Jacobi theta3 with the continuous tau phase.
/// # Usage
/// Supply finite `z` and upper-half-plane `tau`; conventions follow [`theta_tau`].
/// # Errors
/// Same input, overflow, reduction and convergence errors as [`theta_tau`].
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta3_tau};
/// assert!(theta3_tau(Complex::zero(), Complex::new(0.0_f64, 0.02)).is_ok());
/// ```
/// # See also
/// [`theta_tau`], [`theta3`].
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Same method as [`theta_tau`]; see its references.
pub fn theta3_tau<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error>; 2
}

theta_tau_component! {
/// Computes theta4 from a complex period ratio, which specifies two directions of repetition. Use it when your input is that ratio rather than a nome.
///
/// Jacobi theta4 with the continuous tau phase.
/// # Usage
/// Supply finite `z` and upper-half-plane `tau`; conventions follow [`theta_tau`].
/// # Errors
/// Same input, overflow, reduction and convergence errors as [`theta_tau`].
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, theta::theta4_tau};
/// assert!(theta4_tau(Complex::zero(), Complex::new(0.0_f64, 0.02)).is_ok());
/// ```
/// # See also
/// [`theta_tau`], [`theta4`].
///
/// Reading aid: [Wikipedia: Theta function](https://en.wikipedia.org/wiki/Theta_function).
///
/// # References
///
/// - Same method as [`theta_tau`]; see its references.
pub fn theta4_tau<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error>; 3
}

#[cfg(test)]
mod mutation_tests {
    use super::{Complex, Error, theta};

    #[test]
    fn logarithmic_series_obeys_the_term_limit() {
        // Given slowly decaying logarithmic nomes, when 200 terms are allowed, then convergence is bounded.
        let eval = |lambda: f64| {
            theta(
                3,
                Complex::zero(),
                Complex::new(-lambda, 0.0_f64),
                false,
                Some(Complex::zero()),
            )
        };
        assert!(eval(0.0013).is_ok());
        // Given a derivative tail near the cap, when its weight is included, then it cannot finish.
        assert!(matches!(
            theta(
                3,
                Complex::zero(),
                Complex::new(-0.001_143_27_f64, 0.0),
                true,
                Some(Complex::zero())
            ),
            Err(Error::NoConvergence { .. })
        ));
        assert!(matches!(eval(0.0009), Err(Error::NoConvergence { .. })));
        assert!(matches!(eval(0.00099), Err(Error::NoConvergence { .. })));
    }
}
