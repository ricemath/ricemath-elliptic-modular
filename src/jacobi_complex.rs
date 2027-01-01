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

/// Computes all three Jacobi functions for an argument with real and imaginary parts. Use it when your argument lies off the real number line and you need the three values together.
///
/// The Jacobi functions `(sn(z | m), cn(z | m), dn(z | m))` by the addition formulas.
///
/// With `(s, c, d)` at `(Re z | m)` and `(s1, c1, d1)` at `(Im z | 1 - m)`,
/// set `den = c1^2 + m s^2 s1^2`. The results are
/// `(s d1 + i c d s1 c1) / den`, `(c c1 - i s d s1 d1) / den`, and
/// `(d c1 d1 - i m s c s1) / den`, respectively.
///
/// `m` must be finite and in `[0, 1]`, and is checked before both finite parts of `z`.
///
/// # Usage
///
/// Use for all three functions of a complex argument in one call;
/// use [`crate::jacobi_sn_cn_dn`] for a real argument.
/// Both parts of the dimensionless argument `z` must be finite; the real parameter
/// `m = k^2` must be finite in `[0, 1]`. Pass `m`, not the modulus `k`.
/// Values near the pole `i K(1 - m)` can be large and sensitive to rounding.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"z"`: either part is NaN or infinite.
/// - [`Error::NoValue`]: the addition denominator is zero (a pole), or any
///   value of the computed triple has a nonfinite part.
/// - [`Error::NoConvergence`]: a real Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{jacobi_sn_cn_dn_complex, Complex};
/// let v = jacobi_sn_cn_dn_complex(Complex::new(0.0_f64, 0.0), 0.3).unwrap();
/// assert_eq!(v, (Complex::zero(), Complex::one(), Complex::one()));
/// ```
///
/// # See also
///
/// [`jacobi_sn_complex`], [`jacobi_cn_complex`] and [`jacobi_dn_complex`] select
/// one value; [`crate::jacobi_sn_cn_dn`] accepts a real argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
///
/// # References
///
/// - Method: `docs/methods/jacobi_complex.md#jacobi_sn_cn_dn_complex`
/// - `dlmf` (formula), locator: Eqs. 22.8.1 to 22.8.3, <https://dlmf.nist.gov/22.8>; read directly.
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

/// Computes the Jacobi sine for an argument with real and imaginary parts. Use it when you need only the sine-like value away from the real number line.
///
/// The Jacobi function `sn(z | m) = (s d1 + i c d s1 c1) / den`.
///
/// The real factors and `den` are defined in [`jacobi_sn_cn_dn_complex`].
/// `m` must be finite and in `[0, 1]` (checked first); both parts of `z` must be finite.
///
/// # Usage
///
/// Use for complex `sn` alone; use [`jacobi_sn_cn_dn_complex`] for all three.
/// Both parts of the dimensionless argument `z` must be finite; the real parameter
/// `m = k^2` must be finite in `[0, 1]`. Pass `m`, not the modulus `k`.
/// Values near the pole `i K(1 - m)` can be large and sensitive to rounding.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"z"`: either part is NaN or infinite.
/// - [`Error::NoValue`]: the addition denominator is zero (a pole), or any
///   value of the computed triple has a nonfinite part.
/// - [`Error::NoConvergence`]: a real Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{jacobi_sn_complex, Complex};
/// let value = jacobi_sn_complex(Complex::new(0.0_f64, 0.0), 0.3).unwrap();
/// assert_eq!(value, Complex::zero());
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_complex`] returns all three values;
/// [`crate::jacobi_sn`] accepts a real argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
///
/// # References
///
/// - Method: `docs/methods/jacobi_complex.md#jacobi_sn_complex`
/// - `dlmf` (formula), locator: Eqs. 22.8.1 to 22.8.3, <https://dlmf.nist.gov/22.8>; read directly.
pub fn jacobi_sn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error> {
    let (sn, _, _) = jacobi_sn_cn_dn_complex(z, m)?;
    Ok(sn)
}

/// Computes the Jacobi cosine for an argument with real and imaginary parts. Use it when you need only the cosine-like value away from the real number line.
///
/// The Jacobi function `cn(z | m) = (c c1 - i s d s1 d1) / den`.
///
/// The real factors and `den` are defined in [`jacobi_sn_cn_dn_complex`].
/// `m` must be finite and in `[0, 1]` (checked first); both parts of `z` must be finite.
///
/// # Usage
///
/// Use for complex `cn` alone; use [`jacobi_sn_cn_dn_complex`] for all three.
/// Both parts of the dimensionless argument `z` must be finite; the real parameter
/// `m = k^2` must be finite in `[0, 1]`. Pass `m`, not the modulus `k`.
/// Values near the pole `i K(1 - m)` can be large and sensitive to rounding.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"z"`: either part is NaN or infinite.
/// - [`Error::NoValue`]: the addition denominator is zero (a pole), or any
///   value of the computed triple has a nonfinite part.
/// - [`Error::NoConvergence`]: a real Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{jacobi_cn_complex, Complex};
/// let value = jacobi_cn_complex(Complex::new(0.0_f64, 0.0), 0.3).unwrap();
/// assert_eq!(value, Complex::one());
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_complex`] returns all three values;
/// [`crate::jacobi_cn`] accepts a real argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
///
/// # References
///
/// - Method: `docs/methods/jacobi_complex.md#jacobi_cn_complex`
/// - `dlmf` (formula), locator: Eqs. 22.8.1 to 22.8.3, <https://dlmf.nist.gov/22.8>; read directly.
pub fn jacobi_cn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error> {
    let (_, cn, _) = jacobi_sn_cn_dn_complex(z, m)?;
    Ok(cn)
}

/// Computes the Jacobi delta function for an argument with real and imaginary parts. Use it when you need only this member of the complex Jacobi family.
///
/// The Jacobi function `dn(z | m) = (d c1 d1 - i m s c s1) / den`.
///
/// The real factors and `den` are defined in [`jacobi_sn_cn_dn_complex`].
/// `m` must be finite and in `[0, 1]` (checked first); both parts of `z` must be finite.
///
/// # Usage
///
/// Use for complex `dn` alone; use [`jacobi_sn_cn_dn_complex`] for all three.
/// Both parts of the dimensionless argument `z` must be finite; the real parameter
/// `m = k^2` must be finite in `[0, 1]`. Pass `m`, not the modulus `k`.
/// Values near the pole `i K(1 - m)` can be large and sensitive to rounding.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"z"`: either part is NaN or infinite.
/// - [`Error::NoValue`]: the addition denominator is zero (a pole), or any
///   value of the computed triple has a nonfinite part.
/// - [`Error::NoConvergence`]: a real Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{jacobi_dn_complex, Complex};
/// let value = jacobi_dn_complex(Complex::new(0.0_f64, 0.0), 0.3).unwrap();
/// assert_eq!(value, Complex::one());
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_complex`] returns all three values;
/// [`crate::jacobi_dn`] accepts a real argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
///
/// # References
///
/// - Method: `docs/methods/jacobi_complex.md#jacobi_dn_complex`
/// - `dlmf` (formula), locator: Eqs. 22.8.1 to 22.8.3, <https://dlmf.nist.gov/22.8>; read directly.
pub fn jacobi_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error> {
    let (_, _, dn) = jacobi_sn_cn_dn_complex(z, m)?;
    Ok(dn)
}

/// Computes all three complex Jacobi values with field standard deviations. Use it for independent measured real fields.
///
/// # Usage
///
/// Pass `z_re`, `z_im`, and `m` with independent standard deviations. The six outputs
/// are `[sn.re, sn.im, cn.re, cn.im, dn.re, dn.im]`. These are marginal standard
/// deviations; the output fields can be correlated and must not be treated as independent.
/// Slopes use central differences, or one-sided differences at a parameter endpoint.
/// Precision: values have the bits of the plain call in `T`; slopes are computed in f64
/// and rounded once. This is first-order propagation, not a bound on nonlinear effects.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_complex::jacobi_sn_cn_dn_complex_u;
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = jacobi_sn_cn_dn_complex_u(Measured::new(0.2_f64, 0.001).unwrap(),
///     Measured::new(0.1, 0.001).unwrap(), Measured::new(0.3, 0.001).unwrap()).unwrap();
/// assert!(r.iter().all(|v| v.std_dev.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_complex`]; [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// The plain error, or unavailable uncertainty when a measured input has no finite single slope.
///
/// # References
///
/// - Same method as [`jacobi_sn_cn_dn_complex`]; see its references.
pub fn jacobi_sn_cn_dn_complex_u<T: Float>(
    z_re: crate::uncertain::Measured<T>,
    z_im: crate::uncertain::Measured<T>,
    m: crate::uncertain::Measured<T>,
) -> Result<[crate::uncertain::Uncertain<T>; 6], crate::uncertain::UncertainError> {
    use crate::uncertain::Uncertain;
    let (sn, cn, dn) =
        jacobi_sn_cn_dn_complex(Complex::new(z_re.value(), z_im.value()), m.value())?;
    let x = [
        crate::uncertain::as_f64(z_re.value()),
        crate::uncertain::as_f64(z_im.value()),
        crate::uncertain::as_f64(m.value()),
    ];
    let u = [
        crate::uncertain::as_f64(z_re.std_dev()),
        crate::uncertain::as_f64(z_im.std_dev()),
        crate::uncertain::as_f64(m.std_dev()),
    ];
    let f = |x: &[f64; 3]| {
        let [re, im, m] = *x;
        jacobi_sn_cn_dn_complex(Complex::new(re, im), m)
            .ok()
            .map(|(sn, cn, dn)| [sn.re, sn.im, cn.re, cn.im, dn.re, dn.im])
    };
    let (std_dev, warning) = crate::numeric_slope::std_devs(f, &["z.re", "z.im", "m"], &x, &u)?;
    let values = [sn.re, sn.im, cn.re, cn.im, dn.re, dn.im];
    Ok(core::array::from_fn(|i| Uncertain {
        value: *values.get(i).unwrap_or(&T::ZERO),
        std_dev: T::from_f64(*std_dev.get(i).unwrap_or(&0.0)),
        warning,
    }))
}

/// Computes the complex Jacobi sn with field standard deviations. Use it for a measured complex argument.
///
/// # Usage
///
/// Inputs are independent measured `z.re`, `z.im`, and `m`; outputs are `[re, im]`.
/// The marginal output deviations do not describe their correlation.
/// Precision: values have the bits of [`jacobi_sn_complex`]; f64 finite differences
/// give the first-order standard deviations, rounded once to `T`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_complex::jacobi_sn_complex_u;
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = jacobi_sn_complex_u(Measured::new(0.2_f64, 0.001).unwrap(),
///     Measured::new(0.1, 0.001).unwrap(), Measured::new(0.3, 0.001).unwrap()).unwrap();
/// assert!(r.iter().all(|v| v.std_dev.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_complex_u`]; [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// The plain error, or unavailable uncertainty when a measured input has no finite single slope.
///
/// # References
///
/// - Same method as [`jacobi_sn_complex`]; see its references.
pub fn jacobi_sn_complex_u<T: Float>(
    z_re: crate::uncertain::Measured<T>,
    z_im: crate::uncertain::Measured<T>,
    m: crate::uncertain::Measured<T>,
) -> Result<[crate::uncertain::Uncertain<T>; 2], crate::uncertain::UncertainError> {
    let [v0, v1, _, _, _, _] = jacobi_sn_cn_dn_complex_u(z_re, z_im, m)?;
    Ok([v0, v1])
}

/// Computes the complex Jacobi cn with field standard deviations. Use it for a measured complex argument.
///
/// # Usage
///
/// Inputs are independent measured `z.re`, `z.im`, and `m`; outputs are `[re, im]`.
/// The marginal output deviations do not describe their correlation.
/// Precision: values have the bits of [`jacobi_cn_complex`]; f64 finite differences
/// give the first-order standard deviations, rounded once to `T`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_complex::jacobi_cn_complex_u;
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = jacobi_cn_complex_u(Measured::new(0.2_f64, 0.001).unwrap(),
///     Measured::new(0.1, 0.001).unwrap(), Measured::new(0.3, 0.001).unwrap()).unwrap();
/// assert!(r.iter().all(|v| v.std_dev.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_complex_u`]; [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// The plain error, or unavailable uncertainty when a measured input has no finite single slope.
///
/// # References
///
/// - Same method as [`jacobi_cn_complex`]; see its references.
pub fn jacobi_cn_complex_u<T: Float>(
    z_re: crate::uncertain::Measured<T>,
    z_im: crate::uncertain::Measured<T>,
    m: crate::uncertain::Measured<T>,
) -> Result<[crate::uncertain::Uncertain<T>; 2], crate::uncertain::UncertainError> {
    let [_, _, v2, v3, _, _] = jacobi_sn_cn_dn_complex_u(z_re, z_im, m)?;
    Ok([v2, v3])
}

/// Computes the complex Jacobi dn with field standard deviations. Use it for a measured complex argument.
///
/// # Usage
///
/// Inputs are independent measured `z.re`, `z.im`, and `m`; outputs are `[re, im]`.
/// The marginal output deviations do not describe their correlation.
/// Precision: values have the bits of [`jacobi_dn_complex`]; f64 finite differences
/// give the first-order standard deviations, rounded once to `T`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_complex::jacobi_dn_complex_u;
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = jacobi_dn_complex_u(Measured::new(0.2_f64, 0.001).unwrap(),
///     Measured::new(0.1, 0.001).unwrap(), Measured::new(0.3, 0.001).unwrap()).unwrap();
/// assert!(r.iter().all(|v| v.std_dev.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_complex_u`]; [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// The plain error, or unavailable uncertainty when a measured input has no finite single slope.
///
/// # References
///
/// - Same method as [`jacobi_dn_complex`]; see its references.
pub fn jacobi_dn_complex_u<T: Float>(
    z_re: crate::uncertain::Measured<T>,
    z_im: crate::uncertain::Measured<T>,
    m: crate::uncertain::Measured<T>,
) -> Result<[crate::uncertain::Uncertain<T>; 2], crate::uncertain::UncertainError> {
    let [_, _, _, _, v4, v5] = jacobi_sn_cn_dn_complex_u(z_re, z_im, m)?;
    Ok([v4, v5])
}

#[rustfmt::skip]
#[path = "generated/jacobi_complex.rs"]
mod forms;
pub use forms::*;
