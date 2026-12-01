//! The Jacobi elliptic functions `sn`, `cn`, `dn` of a complex argument `z = x + i y` and a
//! real parameter `m` in `[0, 1]`.
//!
//! Row `JACOBI-COMPLEX`; replay and property tests are in `tests/jacobi_complex.rs`.
//! This module uses the real functions of `jacobi` (row `JACOBI-REAL`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn jacobi_sn_cn_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<(Complex<T>, Complex<T>, Complex<T>), Error>
//! pub fn jacobi_sn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
//! pub fn jacobi_cn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
//! pub fn jacobi_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/jacobi_complex.yaml` | the four functions | `values.tsv jacobi_sn_complex` (also `jacobi_cn_complex`, `jacobi_dn_complex`) |
//!
//! Method (design point C7 of `PLAN.md`: the addition formulas with the real functions at
//! `x` with parameter `m` and at `y` with the complementary parameter `1 - m`; keep it, the
//! tolerance factors were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! Inputs, checked first: `m` finite and in `[0, 1]` (`Error::InvalidInput` `"m"`, checked
//! before `z`), both parts of `z` finite (`Error::InvalidInput` `"z"`).
//!
//! ```text
//! (s, c, d)    = crate::jacobi::jacobi_sn_cn_dn(x, m)
//! (s1, c1, d1) = crate::jacobi::jacobi_sn_cn_dn(y, 1 - m)
//! den = c1 * c1 + m * (s * s) * (s1 * s1)
//! den == 0: Error::NoValue (a pole)
//! sn = (s * d1 / den,  c * d * s1 * c1 / den)
//! cn = (c * c1 / den,  -(s * d * s1 * d1) / den)
//! dn = (d * c1 * d1 / den, -(m * s * c * s1) / den)
//! ```
//!
//! Each part is divided by `den` on its own (not a complex division). Each result goes
//! through `crate::error::value_c` (`Error::NoValue` when a part is not finite). Near a pole
//! the values are large and the fixture bound has the term `|z| |d f / d z|`.

use crate::complex::Complex;
use crate::error::{Error, check_finite, check_finite_c, check_range, value_c};
use crate::float::Float;
use crate::jacobi::jacobi_sn_cn_dn;

/// The complex Jacobi values in `(sn, cn, dn)` order.
type JacobiValues<T> = (Complex<T>, Complex<T>, Complex<T>);

/// The Jacobi functions `(sn(z | m), cn(z | m), dn(z | m))` by the addition formulas.
///
/// With `(s, c, d)` at `(Re z | m)` and `(s1, c1, d1)` at `(Im z | 1 - m)`,
/// set `den = c1^2 + m s^2 s1^2`. The results are
/// `(s d1 + i c d s1 c1) / den`, `(c c1 - i s d s1 d1) / den`, and
/// `(d c1 d1 - i m s c s1) / den`, respectively.
///
/// `m` must be finite and in `[0, 1]`, and is checked before both finite parts of `z`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `m` or `z`, [`Error::NoValue`] for
/// a zero denominator or a non-finite result, or [`Error::NoConvergence`] if the
/// real Landen iteration does not converge.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::{Complex, jacobi_complex::jacobi_sn_cn_dn_complex};
/// let v = jacobi_sn_cn_dn_complex(Complex::new(0.0_f64, 0.0), 0.0).unwrap();
/// assert_eq!(v, (Complex::zero(), Complex::one(), Complex::one()));
/// ```
pub fn jacobi_sn_cn_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<JacobiValues<T>, Error> {
    check_finite("m", m)?;
    check_range("m", m, T::ZERO, T::ONE)?;
    check_finite_c("z", z)?;
    let (s, c, d) = jacobi_sn_cn_dn(z.re, m)?;
    let (s1, c1, d1) = jacobi_sn_cn_dn(z.im, T::ONE - m)?;
    let den = c1 * c1 + m * (s * s) * (s1 * s1);
    if den == T::ZERO {
        return Err(Error::NoValue {
            reason: "a pole of the complex Jacobi functions",
        });
    }
    let sn = value_c(Complex::new(s * d1 / den, c * d * s1 * c1 / den))?;
    let cn = value_c(Complex::new(c * c1 / den, -(s * d * s1 * d1) / den))?;
    let dn = value_c(Complex::new(d * c1 * d1 / den, -(m * s * c * s1) / den))?;
    Ok((sn, cn, dn))
}

/// The Jacobi function `sn(z | m) = (s d1 + i c d s1 c1) / den`.
///
/// The real factors and `den` are defined in [`jacobi_sn_cn_dn_complex`].
/// `m` must be finite and in `[0, 1]` (checked first); both parts of `z` must be finite.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `m` or `z`, [`Error::NoValue`] for
/// a pole or a non-finite result of the triple, or [`Error::NoConvergence`] when
/// the real Landen iteration fails.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::Complex;
/// let sn = ricemath_elliptic_modular::jacobi_complex::jacobi_sn_complex(
///     Complex::new(0.0_f64, 0.0), 0.0).unwrap();
/// assert_eq!(sn, Complex::zero());
/// ```
pub fn jacobi_sn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error> {
    let (sn, _, _) = jacobi_sn_cn_dn_complex(z, m)?;
    Ok(sn)
}

/// The Jacobi function `cn(z | m) = (c c1 - i s d s1 d1) / den`.
///
/// The real factors and `den` are defined in [`jacobi_sn_cn_dn_complex`].
/// `m` must be finite and in `[0, 1]` (checked first); both parts of `z` must be finite.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `m` or `z`, [`Error::NoValue`] for
/// a pole or a non-finite result of the triple, or [`Error::NoConvergence`] when
/// the real Landen iteration fails.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::Complex;
/// let cn = ricemath_elliptic_modular::jacobi_complex::jacobi_cn_complex(
///     Complex::new(0.0_f64, 0.0), 0.0).unwrap();
/// assert_eq!(cn, Complex::one());
/// ```
pub fn jacobi_cn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error> {
    let (_, cn, _) = jacobi_sn_cn_dn_complex(z, m)?;
    Ok(cn)
}

/// The Jacobi function `dn(z | m) = (d c1 d1 - i m s c s1) / den`.
///
/// The real factors and `den` are defined in [`jacobi_sn_cn_dn_complex`].
/// `m` must be finite and in `[0, 1]` (checked first); both parts of `z` must be finite.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `m` or `z`, [`Error::NoValue`] for
/// a pole or a non-finite result of the triple, or [`Error::NoConvergence`] when
/// the real Landen iteration fails.
///
/// # Example
///
/// ```
/// use ricemath_elliptic_modular::Complex;
/// let dn = ricemath_elliptic_modular::jacobi_complex::jacobi_dn_complex(
///     Complex::new(0.0_f64, 0.0), 0.0).unwrap();
/// assert_eq!(dn, Complex::one());
/// ```
pub fn jacobi_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error> {
    let (_, _, dn) = jacobi_sn_cn_dn_complex(z, m)?;
    Ok(dn)
}
