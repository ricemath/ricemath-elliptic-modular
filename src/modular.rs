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
//!    `sum = sum + qn.scale(c * sigma_{k-1}(n))` (`sigma` summed in `u32` over the divisors,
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
use crate::error::{Error, check_finite_c, value_c};
use crate::float::Float;
use crate::modular_group::reduce_tau;
use crate::theta::{theta1, theta2, theta3, theta4};

fn reduced_nome<T: Float>(tp: Complex<T>) -> Complex<T> {
    let two_pi = T::TWO * T::PI;
    Complex::new(-(two_pi * tp.im), two_pi * tp.re).exp()
}

fn eisenstein_series<T: Float>(q: Complex<T>, k: u32, c: f64) -> Result<Complex<T>, Error> {
    let mut sum = Complex::one();
    let mut qn = Complex::one();
    let mut an = T::ONE;
    let aq = q.abs();
    for n in 1_u32..=64 {
        qn = qn * q;
        an = an * aq;
        // For k = 4 or 6 and n <= 64, sigma fits in u32 exactly.
        let mut sigma = 0_u32;
        for d in 1..=n {
            if n % d == 0 {
                sigma += d.pow(k - 1);
            }
        }
        sum = sum + qn.scale(T::from_f64(c) * T::from_f64(f64::from(sigma)));
        let nt = T::from_f64(f64::from(n));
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

/// Computes the Eisenstein series of weight four, a sum associated with a repeating grid in the complex plane. Use it to build the grid constants or the Klein invariant.
///
/// The normalized Eisenstein series `E4 = 1 + 240 sum sigma_3(n) q^n`,
/// where `q = exp(2 pi i tau)`. Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Usage
///
/// Use for the normalized weight-4 Eisenstein series; use [`eisenstein_e6`]
/// for weight 6.
/// The period ratio `tau` is dimensionless, with finite real and imaginary parts
/// and `Im tau > 0`. Pass `tau`, not the nome `q = exp(2 pi i tau)`.
/// Reduction requires matrix entries below `2^24` for `f32`, `2^53` for `f64`;
/// prefer `f64` for large shifts or points close to the real axis.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"tau"`: either part is nonfinite, or `Im tau <= 0`.
/// - [`Error::Unsupported`] `"tau"`: a reduction matrix entry reaches
///   `2^MANTISSA_DIGITS`, so it cannot be kept exact in the chosen type.
/// - [`Error::NoConvergence`]: reduction exceeds 1000 steps, or the series does
///   not satisfy its stopping bound within 64 terms.
/// - [`Error::NoValue`]: the reduced point or final result has a nonfinite part.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{eisenstein_e4, Complex};
/// let rho = Complex::new(-0.5_f64, 3.0_f64.sqrt() / 2.0);
/// assert!(eisenstein_e4(rho).unwrap().abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`eisenstein_e6`] has weight 6; [`modular_discriminant`] has weight 12;
/// [`klein_j`] is invariant under modular transformations.
///
/// Reading aid: [Wikipedia: Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series).
///
/// # References
///
/// - Method: `docs/methods/modular.md#eisenstein_e4`
/// - `dlmf` (see-also), locator: missing; not read yet.
pub fn eisenstein_e4<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let s = r.automorphy_factor(tau);
    let s2 = s * s;
    let s4 = s2 * s2;
    value_c(eisenstein_series(reduced_nome(r.tau), 4, 240.0)? / s4)
}

/// Computes the Eisenstein series of weight six, a sum associated with a repeating grid in the complex plane. Use it to build the grid constants alongside the weight-four series.
///
/// The normalized Eisenstein series `E6 = 1 - 504 sum sigma_5(n) q^n`,
/// where `q = exp(2 pi i tau)`. Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Usage
///
/// Use for the normalized weight-6 Eisenstein series; use [`eisenstein_e4`]
/// for weight 4.
/// The period ratio `tau` is dimensionless, with finite real and imaginary parts
/// and `Im tau > 0`. Pass `tau`, not the nome `q = exp(2 pi i tau)`.
/// Reduction requires matrix entries below `2^24` for `f32`, `2^53` for `f64`;
/// prefer `f64` for large shifts or points close to the real axis.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"tau"`: either part is nonfinite, or `Im tau <= 0`.
/// - [`Error::Unsupported`] `"tau"`: a reduction matrix entry reaches
///   `2^MANTISSA_DIGITS`, so it cannot be kept exact in the chosen type.
/// - [`Error::NoConvergence`]: reduction exceeds 1000 steps, or the series does
///   not satisfy its stopping bound within 64 terms.
/// - [`Error::NoValue`]: the reduced point or final result has a nonfinite part.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{eisenstein_e6, Complex};
/// assert!(eisenstein_e6(Complex::new(0.0_f64, 1.0)).unwrap().abs()
///     <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`eisenstein_e4`] has weight 4; [`modular_discriminant`] has weight 12;
/// [`klein_j`] is invariant under modular transformations.
///
/// Reading aid: [Wikipedia: Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series).
///
/// # References
///
/// - Method: `docs/methods/modular.md#eisenstein_e6`
/// - `dlmf` (see-also), locator: missing; not read yet.
pub fn eisenstein_e6<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let s = r.automorphy_factor(tau);
    let s2 = s * s;
    value_c(eisenstein_series(reduced_nome(r.tau), 6, -504.0)? / (s2 * s2 * s2))
}

/// Computes the modular discriminant, the twenty-fourth power of Dedekind eta. Use it as the denominator in the Klein invariant or when you need this power directly.
///
/// The modular discriminant `Delta = q prod (1 - q^n)^24`, with `q = exp(2 pi i tau)`.
/// Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Usage
///
/// Use for `Delta = eta^24`, evaluated by a product to avoid the cancellation
/// in `(E4^3 - E6^2) / 1728`; use [`klein_j`] for the invariant ratio.
/// The period ratio `tau` is dimensionless, with finite real and imaginary parts
/// and `Im tau > 0`. Pass `tau`, not the nome `q = exp(2 pi i tau)`.
/// Reduction requires matrix entries below `2^24` for `f32`, `2^53` for `f64`;
/// prefer `f64` for large shifts or points close to the real axis.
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
/// use ricemath_elliptic_modular::{modular_discriminant, Complex};
/// let delta = modular_discriminant(Complex::new(0.0_f64, 1.0)).unwrap();
/// assert!(delta.re > 0.0 && delta.re < 1.0);
/// assert!(delta.im.abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`crate::dedekind_eta`] returns eta itself; [`eisenstein_e4`] and
/// [`eisenstein_e6`] give the related series; [`klein_j`] computes `E4^3 / Delta`.
///
/// Reading aid: [Wikipedia: Modular discriminant](https://en.wikipedia.org/wiki/Modular_discriminant).
///
/// # References
///
/// - Method: `docs/methods/modular.md#modular_discriminant`
/// - `dlmf` (see-also), locator: missing; not read yet.
pub fn modular_discriminant<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let s = r.automorphy_factor(tau);
    let s2 = s * s;
    let s4 = s2 * s2;
    value_c(discriminant_product(reduced_nome(r.tau))? / (s4 * s4 * s4))
}

/// Computes the Klein invariant, a number that identifies the shape of a repeating complex grid under changes of basis. Use it to compare shapes represented by different period ratios.
///
/// The Klein invariant `j = E4^3 / Delta`, normalized so that `j(i) = 1728`.
/// Both parts of `tau` must be finite and `Im tau > 0`.
///
/// # Usage
///
/// Use for the modular invariant normalized by `j(i) = 1728`;
/// use [`modular_discriminant`] for the weight-12 form instead.
/// The period ratio `tau` is dimensionless, with finite real and imaginary parts
/// and `Im tau > 0`. Pass `tau`, not the nome `q = exp(2 pi i tau)`.
/// Reduction requires matrix entries below `2^24` for `f32`, `2^53` for `f64`;
/// prefer `f64` for large shifts or points close to the real axis.
/// At `Im tau = 40`, `j` exceeds the `f32` range; use `f64` there.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"tau"`: either part is nonfinite, or `Im tau <= 0`.
/// - [`Error::Unsupported`] `"tau"`: a reduction matrix entry reaches
///   `2^MANTISSA_DIGITS`, so it cannot be kept exact in the chosen type.
/// - [`Error::NoConvergence`]: reduction exceeds 1000 steps, or the series or product
///   does not satisfy its stopping bound within 64 terms or factors.
/// - [`Error::NoValue`]: the reduced point or final result has a nonfinite part.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{klein_j, Complex};
/// let j = klein_j(Complex::new(0.0_f64, 1.0)).unwrap();
/// assert!((j - Complex::from_real(1728.0)).abs()
///     <= 64.0 * f64::EPSILON * 1728.0);
/// ```
///
/// # See also
///
/// [`eisenstein_e4`] and [`modular_discriminant`] form `j = E4^3 / Delta`;
/// [`crate::reduce_tau`] exposes the equivalent point in the fundamental domain.
///
/// Reading aid: [Wikipedia: J-invariant](https://en.wikipedia.org/wiki/J-invariant).
///
/// # References
///
/// - Method: `docs/methods/modular.md#klein_j`
/// - `dlmf` (formula), locator: Eqs. 23.15.7, 23.17.5, 23.18.4, <https://dlmf.nist.gov/23.15>; read directly.
pub fn klein_j<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    let q = reduced_nome(r.tau);
    let e4 = eisenstein_series(q, 4, 240.0)?;
    value_c(e4 * e4 * e4 / discriminant_product(q)?)
}

/// Computes the first constant in the differential equation for the Weierstrass function of a repeating complex grid. Use it with the second constant to describe that equation.
///
/// The invariant `g2 = (4 pi^4 / 3) E4` of the lattice `Z + Z tau`.
/// # Usage
/// Use a finite lattice parameter `tau` with positive imaginary part.
/// # Errors
/// Returns the errors of [`eisenstein_e4`], or [`Error::NoValue`] on overflow.
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::weierstrass_g2};
/// assert!(weierstrass_g2(Complex::new(0.0_f64, 1.0)).unwrap().re > 0.0);
/// ```
/// # See also
/// [`eisenstein_e4`].
///
/// Reading aid: [Wikipedia: Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function).
///
/// # References
///
/// - Method: `docs/methods/modular.md#weierstrass_g2`
/// - `dlmf` (see-also), locator: missing; not read yet.
pub fn weierstrass_g2<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let pi2 = T::PI * T::PI;
    value_c(eisenstein_e4(tau)?.scale(T::from_f64(4.0) * pi2 * pi2 / T::from_f64(3.0)))
}
/// Computes the second constant in the differential equation for the Weierstrass function of a repeating complex grid. Use it with the first constant to describe that equation.
///
/// The invariant `g3 = (8 pi^6 / 27) E6` of the lattice `Z + Z tau`.
/// # Usage
/// Use a finite lattice parameter `tau` with positive imaginary part.
/// # Errors
/// Returns the errors of [`eisenstein_e6`], or [`Error::NoValue`] on overflow.
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::weierstrass_g3};
/// assert!(weierstrass_g3(Complex::new(0.0_f64, 1.0)).unwrap().abs() < 1e-10);
/// ```
/// # See also
/// [`eisenstein_e6`].
///
/// Reading aid: [Wikipedia: Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function).
///
/// # References
///
/// - Method: `docs/methods/modular.md#weierstrass_g3`
/// - `dlmf` (see-also), locator: missing; not read yet.
pub fn weierstrass_g3<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error> {
    let pi2 = T::PI * T::PI;
    value_c(eisenstein_e6(tau)?.scale(T::from_f64(8.0) * pi2 * pi2 * pi2 / T::from_f64(27.0)))
}
fn weierstrass<T: Float>(
    z: Complex<T>,
    tau: Complex<T>,
    derivative: bool,
) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    check_finite_c("z", z)?;
    if T::MANTISSA_DIGITS < f64::MANTISSA_DIGITS {
        // Guard digits protect theta1's subtraction near lattice poles.
        let lift = |v: Complex<T>| Complex::new(v.re.to_f64(), v.im.to_f64());
        let v = weierstrass(lift(z), lift(tau), derivative)?;
        return value_c(Complex::new(T::from_f64(v.re), T::from_f64(v.im)));
    }
    let s = r.automorphy_factor(tau);
    let mut w = value_c(z / s)?;
    // Both lattice periods may be removed before taking the theta quotients.
    w = w - r.tau.scale((w.im / r.tau.im).round());
    w.re = w.re - w.re.round();
    let q = Complex::new(-T::PI * r.tau.im, T::PI * r.tau.re).exp();
    let v = w.scale(T::PI);
    let a = theta1(v, q)?;
    let n = (z.im / tau.im).round();
    let x = (-n).mul_add(tau.re, z.re);
    if a == Complex::zero() || ((-n).mul_add(tau.im, z.im) == T::ZERO && x == x.round()) {
        return Err(Error::NoValue {
            reason: "a pole of the Weierstrass function",
        });
    }
    let t2 = theta2(Complex::zero(), q)?;
    let t3 = theta3(Complex::zero(), q)?;
    let d = theta4(v, q)?;
    let pi2 = T::PI * T::PI;
    let s2 = s * s;
    if derivative {
        let product = t2 * t3 * theta4(Complex::zero(), q)?;
        value_c(
            (product * product * theta2(v, q)? * theta3(v, q)? * d / (a * a * a))
                .scale(-T::TWO * pi2 * T::PI)
                / (s2 * s),
        )
    } else {
        let ratio = t2 * t3 * d / a;
        let t22 = t2 * t2;
        let t32 = t3 * t3;
        value_c(
            (ratio * ratio - (t22 * t22 + t32 * t32).scale(T::ONE / T::from_f64(3.0))).scale(pi2)
                / s2,
        )
    }
}
/// Computes the Weierstrass function, which repeats along two independent directions in the complex plane. Use it to evaluate an elliptic function specified by a grid rather than a real shape parameter.
///
/// The Weierstrass `p(z; tau)` of the lattice `Z + Z tau`, with periods `1` and `tau`.
/// # Usage
/// Use finite `tau` with positive imaginary part and finite `z` away from lattice poles.
/// # Errors
/// Returns reduction or theta errors, [`Error::InvalidInput`] for nonfinite `z`,
/// or [`Error::NoValue`] at poles or when the result is not finite.
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::weierstrass_p};
/// assert!(weierstrass_p(Complex::from_real(0.1_f64), Complex::new(0.0, 1.0)).is_ok());
/// ```
/// # See also
/// [`weierstrass_p_prime`].
///
/// Reading aid: [Wikipedia: Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function).
///
/// # References
///
/// - Method: `docs/methods/modular.md#weierstrass_p`
/// - `dlmf` (formula), locator: Eqs. 23.2.8, 23.6.5 to 23.6.9, 23.6.13, 23.10.17 to 23.10.19, <https://dlmf.nist.gov/23.6>; read directly.
pub fn weierstrass_p<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error> {
    weierstrass(z, tau, false)
}
/// Computes the rate of change of the Weierstrass function with respect to its argument. Use it for slopes or differential equations involving that function.
///
/// The derivative of [`weierstrass_p`] with respect to `z`.
/// # Usage
/// Use finite `tau` with positive imaginary part and finite `z` away from lattice poles.
/// # Errors
/// Returns the same input, pole, convergence and overflow errors as [`weierstrass_p`].
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::weierstrass_p_prime};
/// assert!(weierstrass_p_prime(Complex::from_real(0.1_f64), Complex::new(0.0, 1.0)).is_ok());
/// ```
/// # See also
/// [`weierstrass_p`].
///
/// Reading aid: [Wikipedia: Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function).
///
/// # References
///
/// - Method: `docs/methods/modular.md#weierstrass_p_prime`
/// - `dlmf` (formula), locator: Eqs. 23.2.8, 23.6.5 to 23.6.9, 23.6.13, 23.10.17 to 23.10.19, <https://dlmf.nist.gov/23.6>; read directly.
pub fn weierstrass_p_prime<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error> {
    weierstrass(z, tau, true)
}

fn weierstrass_zeta_sigma<T: Float>(
    z: Complex<T>,
    tau: Complex<T>,
    sigma: bool,
) -> Result<Complex<T>, Error> {
    let r = reduce_tau(tau)?;
    check_finite_c("z", z)?;
    if T::MANTISSA_DIGITS < f64::MANTISSA_DIGITS {
        let lift = |v: Complex<T>| Complex::new(v.re.to_f64(), v.im.to_f64());
        let v = weierstrass_zeta_sigma(lift(z), lift(tau), sigma)?;
        return value_c(Complex::new(T::from_f64(v.re), T::from_f64(v.im)));
    }
    let n = (z.im / tau.im).round();
    let x = (-n).mul_add(tau.re, z.re);
    if (-n).mul_add(tau.im, z.im) == T::ZERO && x == x.round() {
        return if sigma {
            Ok(Complex::zero())
        } else {
            Err(Error::NoValue {
                reason: "a pole of the Weierstrass zeta function",
            })
        };
    }
    let s = r.automorphy_factor(tau);
    let w = value_c(z / s)?;
    let q = Complex::new(-T::PI * r.tau.im, T::PI * r.tau.re).exp();
    let e = crate::eta::eisenstein_e2(r.tau)?.scale(T::PI * T::PI / T::from_f64(3.0));
    let v = w.scale(T::PI);
    let a = theta1(v, q)?;
    if sigma {
        let d = crate::theta::theta1_prime(Complex::zero(), q)?.scale(T::PI);
        value_c(s * (e * w * w).scale(T::HALF).exp() * a / d)
    } else {
        let d = crate::theta::theta1_prime(v, q)?;
        value_c((e * w + (d / a).scale(T::PI)) / s)
    }
}

/// Computes Weierstrass zeta, whose derivative is the negative of the Weierstrass function. Use it when working with antiderivatives on a repeating complex grid.
///
/// Weierstrass zeta of the lattice `Z + Z tau`, with periods `1` and `tau`.
/// # Usage
/// Pass finite `z` and finite `tau` with positive imaginary part. Zeta is quasi-periodic.
/// # Errors
/// Returns reduction or theta errors, [`Error::InvalidInput`] for nonfinite `z`,
/// and [`Error::NoValue`] at lattice poles or on overflow.
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::weierstrass_zeta};
/// assert!(weierstrass_zeta(Complex::from_real(0.1_f64), Complex::new(0.0, 1.0)).is_ok());
/// ```
/// # See also
/// [`weierstrass_sigma`], [`weierstrass_p`].
///
/// Reading aid: [Wikipedia: Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function).
///
/// # References
///
/// - Method: `docs/methods/modular.md#weierstrass_zeta`
/// - `dlmf` (formula), locator: Eqs. 23.2.8, 23.6.5 to 23.6.9, 23.6.13, 23.10.17 to 23.10.19, <https://dlmf.nist.gov/23.6>; read directly.
pub fn weierstrass_zeta<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error> {
    weierstrass_zeta_sigma(z, tau, false)
}

/// Computes Weierstrass sigma, a function whose zeros lie at the points of a repeating complex grid. Use it when a formula is expressed through those zeros or through Weierstrass zeta.
///
/// Weierstrass sigma of the lattice `Z + Z tau`, normalized by `sigma(z) ~ z`.
/// # Usage
/// Pass finite `z` and finite `tau` with positive imaginary part. Lattice points are zeros.
/// # Errors
/// Returns reduction or theta errors, [`Error::InvalidInput`] for nonfinite `z`,
/// and [`Error::NoValue`] on overflow.
/// # Examples
/// ```
/// use ricemath_elliptic_modular::{Complex, modular::weierstrass_sigma};
/// assert_eq!(weierstrass_sigma(Complex::zero(), Complex::new(0.0_f64, 1.0)).unwrap(), Complex::zero());
/// ```
/// # See also
/// [`weierstrass_zeta`].
///
/// Reading aid: [Wikipedia: Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function).
///
/// # References
///
/// - Method: `docs/methods/modular.md#weierstrass_sigma`
/// - `dlmf` (formula), locator: Eqs. 23.2.8, 23.6.5 to 23.6.9, 23.6.13, 23.10.17 to 23.10.19, <https://dlmf.nist.gov/23.6>; read directly.
pub fn weierstrass_sigma<T: Float>(z: Complex<T>, tau: Complex<T>) -> Result<Complex<T>, Error> {
    weierstrass_zeta_sigma(z, tau, true)
}

#[cfg(test)]
mod mutation_tests {
    use super::{Complex, Error, discriminant_product, eisenstein_series};

    #[test]
    fn eisenstein_tail_bound_rejects_a_slow_nome() {
        // Given a slow nome, when the 64-term bound is exhausted, then it reports nonconvergence.
        assert!(matches!(
            eisenstein_series(Complex::from_real(0.45_f64), 6, -504.0),
            Err(Error::NoConvergence { .. })
        ));
    }

    #[test]
    fn discriminant_agrees_with_the_independent_eta_identity() {
        // Given a slow nome, when Delta and eta^24 are evaluated independently, then they agree.
        let q = Complex::from_real(0.5_f64);
        let tau = Complex::new(0.0, -libm::log(0.5) / (2.0 * core::f64::consts::PI));
        let eta = crate::dedekind_eta(tau).unwrap();
        let mut expected = Complex::one();
        for _ in 0..24 {
            expected = expected * eta;
        }
        let actual = discriminant_product(q).unwrap();
        assert!((actual - expected).abs() <= 128.0 * f64::EPSILON * actual.abs());
    }
}
