//! The Dedekind eta function `eta(tau) = q^(1/24) prod (1 - q^n)`, `q = exp(2 pi i tau)`, for
//! `tau` in the upper half plane.
//!
//! Row `DEDEKIND-ETA` implements this module, with replay and property tests in `tests/eta.rs`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn dedekind_eta<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/dedekind_eta.yaml` | `dedekind_eta` | `values.tsv dedekind_eta` |
//!
//! Method (design point C8 of `PLAN.md`; keep it, the tolerance factors of the fixture rows
//! were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! 1. `let r = crate::modular_group::reduce_tau(tau)?;` (its errors pass through).
//!    `tp = r.tau`, `s = r.automorphy_factor(tau)`.
//! 2. `q = Complex::new(-(2 * PI * tp.im), 2 * PI * tp.re).exp()`.
//! 3. The product at `tp`: `p = 1`, `qn = 1`; for `n = 1, 2, ...`: `qn = qn * q`,
//!    `p = p * (1 - qn)`; stop after the factor `n` when `|qn| <= EPSILON / 64`; after 64
//!    factors `Error::NoConvergence`.
//! 4. `pre = Complex::new(-(PI * tp.im / 12), PI * tp.re / 12).exp()` (`= q^(1/24)`),
//!    `root = Complex::new(0, PI * r.eta_root / 12).exp()`.
//! 5. `eta = pre * p / (root * s.sqrt())` (principal square root), through
//!    `crate::error::value_c`.
//!
//! The transformation `eta(tau') = root * sqrt(c tau + d) * eta(tau)` with
//! `root = exp(i pi r / 12)` is the one that `reduce_tau` documents for `eta_root`.

use crate::complex::Complex;
use crate::error::{Error, value_c};
use crate::float::Float;

/// Computes Dedekind eta, a function of the two directions of a repeating grid in the complex plane. Use it to build modular expressions involving its product or its transformation factor.
///
/// Computes `eta(tau) = exp(pi i tau / 12) prod (1 - exp(2 pi i n tau))`.
///
/// Both parts of `tau` must be finite and `Im tau > 0`. The product is evaluated
/// after reduction to the fundamental domain, then transformed back with the
/// reduction's root of unity and the principal square root of `c tau + d`.
///
/// # Usage
///
/// Use for the Dedekind eta value, including its complex phase;
/// use [`crate::modular_discriminant`] for `Delta = eta^24`.
/// The period ratio `tau` is dimensionless, with finite real and imaginary parts
/// and `Im tau > 0`. Pass `tau`, not the nome `q = exp(2 pi i tau)`.
/// Reduction requires matrix entries below `2^24` for `f32`, `2^53` for `f64`;
/// prefer `f64` for large shifts or points close to the real axis.
/// Near a cusp, eta may underflow to zero.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"tau"`: either part is nonfinite, or `Im tau <= 0`.
/// - [`Error::Unsupported`] `"tau"`: a reduction matrix entry reaches
///   `2^MANTISSA_DIGITS`, so it cannot be kept exact in the chosen type.
/// - [`Error::NoConvergence`]: reduction exceeds 1000 steps, or the product
///   does not reach `|q^n| <= EPSILON / 64` within 64 factors.
/// - [`Error::NoValue`]: the reduced point or final result has a nonfinite part.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{dedekind_eta, Complex};
/// let eta = dedekind_eta(Complex::new(0.0_f64, 1.0)).unwrap();
/// assert!(eta.re > 0.0 && eta.re < 1.0);
/// assert!(eta.im.abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`crate::modular_discriminant`] computes `eta^24` directly;
/// [`crate::reduce_tau`] exposes the reduction matrix and eta root.
///
/// Reading aid: [Wikipedia: Dedekind eta function](https://en.wikipedia.org/wiki/Dedekind_eta_function).
///
/// # References
///
/// - Method: `docs/methods/eta.md#dedekind_eta`
/// - `dlmf` (formula), locator: Eqs. 23.15.3 to 23.15.5, 23.15.9, 23.17.8, 23.18.5 to 23.18.7, <https://dlmf.nist.gov/23.18>; read directly.
pub fn dedekind_eta<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = crate::modular_group::reduce_tau(tau)?;
    let tp = r.tau;
    let s = r.automorphy_factor(tau);
    let q = Complex::new(-(T::TWO * T::PI * tp.im), T::TWO * T::PI * tp.re).exp();
    let mut p = Complex::one();
    let mut qn = Complex::one();
    let mut stopped = false;
    for _ in 0..64 {
        qn = qn * q;
        p = p * (Complex::one() - qn);
        if qn.abs() <= T::EPSILON / T::from_f64(64.0) {
            stopped = true;
            break;
        }
    }
    if !stopped {
        return Err(Error::NoConvergence {
            reason: "the Dedekind eta product",
        });
    }
    let twelve = T::from_f64(12.0);
    let pre = Complex::new(-(T::PI * tp.im / twelve), T::PI * tp.re / twelve).exp();
    let root = Complex::new(T::ZERO, T::PI * T::from_f64(f64::from(r.eta_root)) / twelve).exp();
    value_c(pre * p / (root * s.sqrt()))
}

/// Computes the Eisenstein series of weight two, a sum that follows a corrected transformation rule when the grid basis changes. Use it when this correction matters in a modular calculation.
///
/// Computes the quasi-modular Eisenstein series `E2(tau)` in the upper half plane.
///
/// Evaluates `1 - 24 sum n q^n / (1 - q^n)` after reduction, where
/// `q = exp(2 pi i tau)`, and applies the weight-two transformation with its
/// additive correction. Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Usage
///
/// Use for the weight-two quasi-modular series at a period ratio `tau`.
/// Pass `tau` in the upper half plane, not the nome `q`; reduction is automatic.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"tau"`: a part is nonfinite or `Im tau <= 0`.
/// - [`Error::Unsupported`] `"tau"`: the reduction matrix is not exact in the type.
/// - [`Error::NoConvergence`]: reduction fails, or the series does not reach
///   `n |q^n| <= EPSILON / 64` within 64 terms.
/// - [`Error::NoValue`]: the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{Complex, eta::eisenstein_e2};
/// let e2 = eisenstein_e2(Complex::new(0.0_f64, 1.0)).unwrap();
/// assert!((e2.re - 3.0 / core::f64::consts::PI).abs() < 1e-14);
/// assert!(e2.im.abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`crate::modular::eisenstein_e4`] and [`crate::modular::eisenstein_e6`]
/// evaluate the modular series of weights four and six; [`dedekind_eta`]
/// evaluates eta at the same period ratio.
///
/// Reading aid: [Wikipedia: Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series).
///
/// # References
///
/// - Method: `docs/methods/eta.md#eisenstein_e2`
/// - `dlmf` (see-also), locator: missing; not read yet.
pub fn eisenstein_e2<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = crate::modular_group::reduce_tau(tau)?;
    let s = r.automorphy_factor(tau);
    // At i the imaginary part of c*i + d is the exact matrix coefficient c.
    let c = r.automorphy_factor(Complex::new(T::ZERO, T::ONE)).im;
    let q = Complex::new(-(T::TWO * T::PI * r.tau.im), T::TWO * T::PI * r.tau.re).exp();
    let mut e = Complex::one();
    let mut qn = Complex::one();
    for n in 1..=64 {
        let nt = T::from_f64(f64::from(n));
        qn = qn * q;
        e = e - (qn.scale(nt) / (Complex::one() - qn)).scale(T::from_f64(24.0));
        if nt * qn.abs() <= T::EPSILON / T::from_f64(64.0) {
            let correction = Complex::new(T::ZERO, T::from_f64(6.0) * c / T::PI) * s;
            return value_c((e + correction) / (s * s));
        }
    }
    Err(Error::NoConvergence {
        reason: "the Eisenstein E2 series",
    })
}
