//! The Eisenstein series `E4` and `E6`, the modular discriminant `Delta` and the Klein
//! j-invariant, for `tau` in the upper half plane.
//!
//! Implemented by the reduced-point series and product below, with replay and property
//! tests in `tests/modular.rs`. The specs hold the input rules, citations and routes.
//!
//! Public signatures:
//!
//! ```text
//! pub fn eisenstein_e4<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn eisenstein_e6<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn modular_discriminant<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn klein_j<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/eisenstein.yaml` | `eisenstein_e4`, `eisenstein_e6` | `values.tsv eisenstein_e4` (also `eisenstein_e6`) |
//! | `spec/klein_j.yaml` | `modular_discriminant`, `klein_j` | `values.tsv klein_j` (also `modular_discriminant`) |
//!
//! Normalization: `E4 = 1 + 240 sum sigma_3(n) q^n`, `E6 = 1 - 504 sum sigma_5(n) q^n`,
//! `Delta = q prod (1 - q^n)^24 = eta^24`, `j = E4^3 / Delta` (so `j(i) = 1728`, `j(rho) = 0`),
//! with `q = exp(2 pi i tau)` and `sigma_k(n)` the sum of the k-th powers of the divisors of
//! `n`.
//!
//! Method (design point C8 of `PLAN.md`; keep it, the tolerance factors of the fixture rows
//! were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! 1. `let r = crate::modular_group::reduce_tau(tau)?;` (its errors pass through: the input
//!    rules are the ones of `reduce_tau`). `tp = r.tau`, `s = r.automorphy_factor(tau)`.
//! 2. `q = Complex::new(-(2 * PI * tp.im), 2 * PI * tp.re).exp()` (here `|q| < 0.0044`).
//! 3. The series of `E4` (`k = 4`, `c = 240`) and `E6` (`k = 6`, `c = -504`) at `tp`:
//!    `sum = 1`, `qn = 1`, `an = 1`; for `n = 1, 2, ...`: `qn = qn * q`, `an = an * |q|`,
//!    `sum = sum + qn.scale(c * sigma_{k-1}(n))` (`sigma` summed in `u64` over the divisors,
//!    then converted: exact); stop after the term `n` when
//!    `an * n^k * 1024 <= EPSILON`; after 64 terms `Error::NoConvergence`.
//! 4. The product at `tp`: `p = 1`, `qn = 1`; for `n = 1, 2, ...`: `qn = qn * q`,
//!    `p = p * (1 - qn)`; stop after the factor `n` when `|qn| <= EPSILON / 64`; after 64
//!    factors `Error::NoConvergence`. `p24 = p16 * p8` by squaring (`p2 = p * p`, `p4`,
//!    `p8`, `p16`), `delta_tp = q * p24`.
//! 5. With `s2 = s * s`, `s4 = s2 * s2`:
//!    `eisenstein_e4 = E4(tp) / s4`, `eisenstein_e6 = E6(tp) / (s2 * s2 * s2)`,
//!    `modular_discriminant = delta_tp / (s4 * s4 * s4)`,
//!    `klein_j = E4(tp) * E4(tp) * E4(tp) / delta_tp` (j is invariant: no factor).
//!    Each result through `crate::error::value_c`.
//!
//! `Delta` comes from the product, not from `(E4^3 - E6^2) / 1728`, which cancels by the
//! factor `1 / |q|` (more than 200).

use crate::complex::Complex;
use crate::error::{Error, value_c};
use crate::float::Float;
use crate::modular_group::reduce_tau;

fn reduced_nome<T: Float>(tp: Complex<T>) -> Complex<T> {
    let two_pi = T::TWO * T::PI;
    Complex::new(-(two_pi * tp.im), two_pi * tp.re).exp()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]
fn eisenstein_series<T: Float>(q: Complex<T>, k: u32, c: f64) -> Result<Complex<T>, Error> {
    let mut sum = Complex::one();
    let mut qn = Complex::one();
    let mut an = T::ONE;
    let aq = q.abs();
    for n in 1_u64..=64 {
        qn = qn * q;
        an = an * aq;
        let mut sigma = 0_u64;
        for d in 1..=n {
            if n % d == 0 {
                sigma += d.pow(k - 1);
            }
        }
        sum = sum + qn.scale(T::from_f64(c) * T::from_f64(sigma as f64));
        let nt = T::from_f64(n as f64);
        let mut nk = T::ONE;
        for _ in 0..k {
            nk = nk * nt;
        }
        if an * nk * T::from_f64(1024.0) <= T::EPSILON {
            return Ok(sum);
        }
    }
    Err(Error::NoConvergence {
        reason: "the Eisenstein series at the reduced point",
    })
}

fn discriminant_product<T: Float>(q: Complex<T>) -> Result<Complex<T>, Error> {
    let mut p = Complex::one();
    let mut qn = Complex::one();
    for _ in 1..=64 {
        qn = qn * q;
        p = p * (Complex::one() - qn);
        if qn.abs() <= T::EPSILON / T::from_f64(64.0) {
            let p2 = p * p;
            let p4 = p2 * p2;
            let p8 = p4 * p4;
            let p16 = p8 * p8;
            return Ok(q * (p16 * p8));
        }
    }
    Err(Error::NoConvergence {
        reason: "the discriminant product at the reduced point",
    })
}

/// The normalized Eisenstein series `E4 = 1 + 240 sum sigma_3(n) q^n`,
/// where `q = exp(2 pi i tau)`. Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Errors
///
/// Returns the errors of [`reduce_tau`] for invalid or unsupported inputs or failed
/// reduction, [`Error::NoConvergence`] if the series does not stop within 64 terms,
/// and [`Error::NoValue`] if the result is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::eisenstein_e4};
/// let rho = Complex::new(-0.5_f64, 3.0_f64.sqrt() / 2.0);
/// assert!(eisenstein_e4(rho).unwrap().abs() < 1e-13);
/// ```
pub fn eisenstein_e4<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let s = r.automorphy_factor(tau);
    let s2 = s * s;
    let s4 = s2 * s2;
    value_c(eisenstein_series(reduced_nome(r.tau), 4, 240.0)? / s4)
}

/// The normalized Eisenstein series `E6 = 1 - 504 sum sigma_5(n) q^n`,
/// where `q = exp(2 pi i tau)`. Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Errors
///
/// Returns the errors of [`reduce_tau`] for invalid or unsupported inputs or failed
/// reduction, [`Error::NoConvergence`] if the series does not stop within 64 terms,
/// and [`Error::NoValue`] if the result is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::eisenstein_e6};
/// assert!(eisenstein_e6(Complex::new(0.0_f64, 1.0)).unwrap().abs() < 1e-13);
/// ```
pub fn eisenstein_e6<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let s = r.automorphy_factor(tau);
    let s2 = s * s;
    value_c(eisenstein_series(reduced_nome(r.tau), 6, -504.0)? / (s2 * s2 * s2))
}

/// The modular discriminant `Delta = q prod (1 - q^n)^24`, with `q = exp(2 pi i tau)`.
/// Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Errors
///
/// Returns the errors of [`reduce_tau`] for invalid or unsupported inputs or failed
/// reduction, [`Error::NoConvergence`] if the product does not stop within 64 factors,
/// and [`Error::NoValue`] if the result is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::modular_discriminant};
/// let delta = modular_discriminant(Complex::new(0.0_f64, 1.0)).unwrap();
/// assert!(delta.re > 0.0 && delta.re < 0.002 && delta.im.abs() < 1e-15);
/// ```
pub fn modular_discriminant<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let s = r.automorphy_factor(tau);
    let s2 = s * s;
    let s4 = s2 * s2;
    value_c(discriminant_product(reduced_nome(r.tau))? / (s4 * s4 * s4))
}

/// The Klein invariant `j = E4^3 / Delta`, normalized so that `j(i) = 1728`.
/// Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Errors
///
/// Returns the errors of [`reduce_tau`] for invalid or unsupported inputs or failed
/// reduction, [`Error::NoConvergence`] if the series or product does not stop within
/// 64 terms, and [`Error::NoValue`] if the result is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::klein_j};
/// let j = klein_j(Complex::new(0.0_f64, 1.0)).unwrap();
/// assert!((j - Complex::from_real(1728.0)).abs() < 1e-10);
/// ```
pub fn klein_j<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let q = reduced_nome(r.tau);
    let e4 = eisenstein_series(q, 4, 240.0)?;
    value_c(e4 * e4 * e4 / discriminant_product(q)?)
}
