//! The Jacobi elliptic functions `sn`, `cn`, `dn` and the amplitude `am` of a real argument
//! `u` and a parameter `m` in `[0, 1]`.
//!
//! Row `JACOBI-REAL`. The specs are `spec/jacobi.yaml` and `spec/jacobi_am.yaml`.
//!
//! Functions (the spec file holds the formula, the input rules, the citations and the
//! routes):
//!
//! ```text
//! pub fn jacobi_sn_cn_dn<T: Float>(u: T, m: T) -> Result<(T, T, T), Error>
//! pub fn jacobi_sn<T: Float>(u: T, m: T) -> Result<T, Error>
//! pub fn jacobi_cn<T: Float>(u: T, m: T) -> Result<T, Error>
//! pub fn jacobi_dn<T: Float>(u: T, m: T) -> Result<T, Error>
//! pub fn jacobi_am<T: Float>(u: T, m: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/jacobi.yaml` | `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn` | `values.tsv jacobi_sn` (also `jacobi_cn`, `jacobi_dn`) |
//! | `spec/jacobi_am.yaml` | `jacobi_am` | `values.tsv jacobi_am` |
//!
//! Method (design point C7 of `PLAN.md`: the descending Landen transformation, also called
//! the AGM method; keep it, the tolerance factors of the fixture rows were measured for it
//! with a float mirror in `tools/oracle/mirror.py`). One private function computes the
//! amplitude `phi` and `(sn, cn, dn)`; the five public functions call it.
//!
//! Inputs, checked first: `m` finite and in `[0, 1]` (`Error::InvalidInput` `"m"`, checked
//! before `u`), `u` finite (`Error::InvalidInput` `"u"`).
//!
//! `m == 1`: `sn = tanh(u)`, `cn = dn = 1 / cosh(u)`, `am = atan(sinh(u))`.
//!
//! Else, with fixed arrays of 30 values on the stack (no allocation):
//!
//! ```text
//! m1 = 1 - m                               (exact for m in [1/2, 1])
//! a[0] = 1; c[0] = sqrt(m); b = sqrt(m1); n = 0
//! while |c[n]| > EPSILON * a[n]:
//!     n = n + 1; when n == 30: Error::NoConvergence
//!     a[n] = (a[n-1] + b) / 2
//!     c[n] = c[n-1]^2 / (4 a[n])           (not (a - b) / 2: no cancellation)
//!     b = sqrt(a[n-1] * b)
//! phi = scalbn(u * a[n], n)                (= 2^n a[n] u, exact scaling)
//! for j = n down to 1:
//!     phi = (phi + asin(c[j] / a[j] * sin(phi))) / 2
//! am = phi; sn = sin(phi); cn = cos(phi)
//! dn = sqrt(m1 + m * cn * cn)              (not sqrt(1 - m sn^2): no cancellation near m = 1)
//! ```
//!
//! `m == 0` needs no special case (no step: `sn = sin u`, `cn = cos u`, `dn = 1`, `am = u`).
//! The results are bounded, so no result check is needed. Accuracy: for a large `|u|` the
//! phase `phi` holds the rounding error of `u` times `2^n a[n]`; the fixture bound has the
//! term `|u| |d f / d u|` for that (the header of `values.tsv`). Near `m = 1` and `u` near
//! an odd multiple of `K(m)` the value of `cn` is small and the absolute rounding of
//! `cos(phi)` dominates: the fixture rows of that `m` have a larger factor `k` (measured).

use crate::error::{Error, check_finite, check_range};
use crate::float::Float;

/// The step limit of the descending Landen iteration. The convergence is quadratic, so a
/// parameter in `[0, 1)` stops after a few steps; 30 does not occur for a finite input.
const LANDEN_STEPS: usize = 30;

/// `(sn, cn, dn, am)` by the descending Landen transformation.
///
/// `m` (finite, in `[0, 1]`) is checked before `u` (finite). The iteration is the one in
/// the module doc: `c[n] = c[n - 1]^2 / (4 a[n])`, then `phi = scalbn(u * a[n], n)`, then
/// the ascending `asin` loop. `dn = sqrt(1 - m + m cn^2)`.
fn sn_cn_dn_am<T: Float>(u: T, m: T) -> Result<(T, T, T, T), Error> {
    check_finite("m", m)?;
    check_range("m", m, T::ZERO, T::ONE)?;
    check_finite("u", u)?;
    if m == T::ONE {
        // `am = atan(sinh u)`, `sn = sin(am)` (the value `tanh u`), `cn = dn = 1 / cosh u`.
        // The sine of the amplitude is the same bits as `sn`.
        let am = u.sinh().atan();
        let cn = T::ONE / u.cosh();
        return Ok((am.sin(), cn, cn, am));
    }
    let m1 = T::ONE - m;
    let mut a = [T::ZERO; LANDEN_STEPS];
    let mut c = [T::ZERO; LANDEN_STEPS];
    a[0] = T::ONE;
    c[0] = m.sqrt();
    let mut b = m1.sqrt();
    let exhausted = Error::NoConvergence {
        reason: "the descending Landen transformation",
    };
    let mut n = 0usize;
    let mut a_prev = T::ONE;
    let mut c_prev = c[0];
    while c_prev.abs() > T::EPSILON * a_prev {
        n += 1;
        let a_slot = a.get_mut(n).ok_or(exhausted)?;
        let c_slot = c.get_mut(n).ok_or(exhausted)?;
        let a_n = (a_prev + b) * T::HALF;
        // `c' = c^2 / (4 a')`, not `(a - b) / 2`: the difference cancels.
        *c_slot = (c_prev * c_prev) / ((T::TWO * T::TWO) * a_n);
        b = (a_prev * b).sqrt();
        *a_slot = a_n;
        a_prev = a_n;
        c_prev = *c_slot;
    }
    // `n` is at most 29 here, so the shift to `i32` is exact.
    let shift = i32::try_from(n).map_err(|_| exhausted)?;
    let mut phi = (u * a_prev).scalbn(shift);
    for (&cj, &aj) in c.iter().zip(a.iter()).take(n + 1).skip(1).rev() {
        phi = (phi + (cj / aj * phi.sin()).asin()) * T::HALF;
    }
    let sn = phi.sin();
    let cn = phi.cos();
    // Not `sqrt(1 - m sn^2)`: that form cancels near `m = 1`.
    let dn = (m1 + m * cn * cn).sqrt();
    Ok((sn, cn, dn, phi))
}

/// Computes the three real Jacobi functions, relatives of sine and cosine whose shape depends on a parameter. Use it when a calculation needs all three values at the same argument.
///
/// The Jacobi elliptic functions `sn(u | m)`, `cn(u | m)` and `dn(u | m)`.
///
/// `sn = sin(phi)`, `cn = cos(phi)` and `dn = sqrt(1 - m + m cn^2)`, where
/// `phi = am(u | m)` is the amplitude from the descending Landen transformation.
/// For `m = 1`, `sn = tanh(u)` and `cn = dn = 1 / cosh(u)`. For `m = 0`,
/// `sn = sin(u)`, `cn = cos(u)` and `dn = 1`.
///
/// `m` is checked first: finite and in `[0, 1]`. Then `u` must be finite.
///
/// # Usage
///
/// Use when all three values are needed, avoiding repeated Landen iterations;
/// use [`jacobi_sn`] when only `sn` is needed.
/// The argument `u` is finite and dimensionless; `m = k^2` is finite in `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`; negative `m` is unsupported here.
/// Large `|u|` loses phase accuracy; near `m = 1`, `cn` near odd multiples of `K(m)`
/// needs extra care because its value is small.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"u"`: NaN or infinite.
/// - [`Error::NoConvergence`]: the Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_sn_cn_dn;
/// let (sn, cn, dn) = jacobi_sn_cn_dn(0.0_f64, 0.3).unwrap();
/// assert_eq!((sn, cn, dn), (0.0, 1.0, 1.0));
/// ```
///
/// # See also
///
/// [`jacobi_sn`], [`jacobi_cn`] and [`jacobi_dn`] select one value;
/// [`jacobi_am`] returns the amplitude in radians;
/// [`crate::jacobi_sn_cn_dn_complex`] accepts a complex argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_sn_cn_dn<T: Float>(u: T, m: T) -> Result<(T, T, T), Error> {
    let (sn, cn, dn, _) = sn_cn_dn_am(u, m)?;
    Ok((sn, cn, dn))
}

/// Computes the real Jacobi sine, a version of sine whose shape depends on a parameter. Use it when you need only the sine-like value.
///
/// The Jacobi elliptic function `sn(u | m)`.
///
/// `sn = sin(am(u | m))`. For `m = 1`, `sn = tanh(u)`. For `m = 0`, `sn = sin(u)`.
///
/// `m` is checked first: finite and in `[0, 1]`. Then `u` must be finite.
///
/// # Usage
///
/// Use for the Jacobi sine alone; use [`jacobi_sn_cn_dn`] for all three.
/// The argument `u` is finite and dimensionless; `m = k^2` is finite in `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`; negative `m` is unsupported here.
/// Large `|u|` loses phase accuracy; near `m = 1`, `cn` near odd multiples of `K(m)`
/// needs extra care because its value is small.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"u"`: NaN or infinite.
/// - [`Error::NoConvergence`]: the Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_sn;
/// assert_eq!(jacobi_sn(0.0_f64, 0.5).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn`] returns all three values; [`jacobi_am`] returns radians;
/// [`crate::jacobi_sn_complex`] accepts a complex argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_sn<T: Float>(u: T, m: T) -> Result<T, Error> {
    let (sn, _, _, _) = sn_cn_dn_am(u, m)?;
    Ok(sn)
}

/// Computes the real Jacobi cosine, a version of cosine whose shape depends on a parameter. Use it when you need only the cosine-like value.
///
/// The Jacobi elliptic function `cn(u | m)`.
///
/// `cn = cos(am(u | m))`. For `m = 1`, `cn = 1 / cosh(u)`. For `m = 0`, `cn = cos(u)`.
///
/// `m` is checked first: finite and in `[0, 1]`. Then `u` must be finite.
///
/// # Usage
///
/// Use for the Jacobi cosine alone; use [`jacobi_sn_cn_dn`] for all three.
/// The argument `u` is finite and dimensionless; `m = k^2` is finite in `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`; negative `m` is unsupported here.
/// Large `|u|` loses phase accuracy; near `m = 1`, `cn` near odd multiples of `K(m)`
/// needs extra care because its value is small.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"u"`: NaN or infinite.
/// - [`Error::NoConvergence`]: the Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_cn;
/// assert_eq!(jacobi_cn(0.0_f64, 0.5).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn`] returns all three values; [`jacobi_am`] returns radians;
/// [`crate::jacobi_cn_complex`] accepts a complex argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_cn<T: Float>(u: T, m: T) -> Result<T, Error> {
    let (_, cn, _, _) = sn_cn_dn_am(u, m)?;
    Ok(cn)
}

/// Computes the real Jacobi delta function, which describes how the Jacobi angle changes with the argument. Use it when you need this rate rather than the sine-like or cosine-like value.
///
/// The Jacobi elliptic function `dn(u | m)`.
///
/// `dn = sqrt(1 - m + m cn(u | m)^2)`. For `m = 1`, `dn = 1 / cosh(u)`. For `m = 0`,
/// `dn = 1`.
///
/// `m` is checked first: finite and in `[0, 1]`. Then `u` must be finite.
///
/// # Usage
///
/// Use for the Jacobi delta amplitude alone; use [`jacobi_sn_cn_dn`] for all three.
/// The argument `u` is finite and dimensionless; `m = k^2` is finite in `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`; negative `m` is unsupported here.
/// Large `|u|` loses phase accuracy; near `m = 1`, `cn` near odd multiples of `K(m)`
/// needs extra care because its value is small.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"u"`: NaN or infinite.
/// - [`Error::NoConvergence`]: the Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_dn;
/// assert_eq!(jacobi_dn(1.25_f64, 0.0).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn`] returns all three values; [`jacobi_am`] returns radians;
/// [`crate::jacobi_dn_complex`] accepts a complex argument.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_dn<T: Float>(u: T, m: T) -> Result<T, Error> {
    let (_, _, dn, _) = sn_cn_dn_am(u, m)?;
    Ok(dn)
}

/// Computes all three real Jacobi functions for a shape parameter that can lie outside the usual interval. Use it when the restricted real functions do not accept your parameter.
///
/// `(sn, cn, dn)` of `u` for every finite parameter `m`.
///
/// For `m` in `[0, 1]` the result is that of [`jacobi_sn_cn_dn`]. Else the parameter is moved
/// into `[0, 1]`:
///
/// - `m > 1` (reciprocal modulus): with `(s, c, d)` at `(u sqrt(m) | 1 / m)`,
///   `sn = s / sqrt(m)`, `cn = d`, `dn = c`.
/// - `m < 0` (imaginary modulus): with `mu = -m / (1 - m)` and `(s, c, d)` at
///   `(u sqrt(1 - m) | mu)`, `sn = s / (d sqrt(1 - m))`, `cn = c / d`, `dn = 1 / d`.
///
/// For a large negative `m`, `mu` is near 1 and `1 - mu` loses relative accuracy. When `mu`
/// rounds to 1 (`-m` of the order of `1 / EPSILON` or larger), the result is not accurate.
///
/// # Usage
///
/// Use when the parameter `m = k^2` can be negative or greater than 1 and all three values
/// are needed. The argument `u` is finite and dimensionless; `m` is any finite value.
/// Pass the parameter `m`, not the modulus `k`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: `m` is NaN or infinite (checked first).
/// - [`Error::InvalidInput`] `"u"`: `u` is NaN or infinite, or the scaled argument
///   `u sqrt(m)` or `u sqrt(1 - m)` overflows.
/// - [`Error::NoConvergence`]: the Landen iteration did not stop in 30 steps.
///
/// # Examples
///
/// ```
/// let v = ricemath_elliptic_modular::jacobi::jacobi_sn_cn_dn_any_m(0.0_f64, 2.0).unwrap();
/// assert_eq!(v, (0.0, 1.0, 1.0));
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn`] accepts only `m` in `[0, 1]`; [`jacobi_sn_any_m`], [`jacobi_cn_any_m`]
/// and [`jacobi_dn_any_m`] return one value.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_sn_cn_dn_any_m<T: Float>(u: T, m: T) -> Result<(T, T, T), Error> {
    check_finite("m", m)?;
    check_finite("u", u)?;
    if m > T::ONE {
        let r = m.sqrt();
        let (s, c, d) = jacobi_sn_cn_dn(u * r, T::ONE / m)?;
        Ok((s / r, d, c))
    } else if m < T::ZERO {
        let n = T::ONE - m;
        let r = n.sqrt();
        let (s, c, d) = jacobi_sn_cn_dn(u * r, -m / n)?;
        Ok((s / (d * r), c / d, T::ONE / d))
    } else {
        jacobi_sn_cn_dn(u, m)
    }
}

/// Computes the real Jacobi sine for a shape parameter that can lie outside the usual interval. Use it when you need only the sine-like value for such a parameter.
///
/// `sn(u | m)` for every finite parameter `m`; see [`jacobi_sn_cn_dn_any_m`].
///
/// # Usage
///
/// Use when only `sn` is needed and `m = k^2` can lie outside `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`.
///
/// # Errors
///
/// As [`jacobi_sn_cn_dn_any_m`].
///
/// # Examples
///
/// ```
/// let sn = ricemath_elliptic_modular::jacobi::jacobi_sn_any_m(0.0_f64, -2.0).unwrap();
/// assert_eq!(sn, 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_sn`] accepts only `m` in `[0, 1]`; [`jacobi_sn_cn_dn_any_m`] returns all three values.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_sn_any_m<T: Float>(u: T, m: T) -> Result<T, Error> {
    let (sn, _, _) = jacobi_sn_cn_dn_any_m(u, m)?;
    Ok(sn)
}

/// Computes the real Jacobi cosine for a shape parameter that can lie outside the usual interval. Use it when you need only the cosine-like value for such a parameter.
///
/// `cn(u | m)` for every finite parameter `m`; see [`jacobi_sn_cn_dn_any_m`].
///
/// # Usage
///
/// Use when only `cn` is needed and `m = k^2` can lie outside `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`.
///
/// # Errors
///
/// As [`jacobi_sn_cn_dn_any_m`].
///
/// # Examples
///
/// ```
/// let cn = ricemath_elliptic_modular::jacobi::jacobi_cn_any_m(0.0_f64, -2.0).unwrap();
/// assert_eq!(cn, 1.0);
/// ```
///
/// # See also
///
/// [`jacobi_cn`] accepts only `m` in `[0, 1]`; [`jacobi_sn_cn_dn_any_m`] returns all three values.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_cn_any_m<T: Float>(u: T, m: T) -> Result<T, Error> {
    let (_, cn, _) = jacobi_sn_cn_dn_any_m(u, m)?;
    Ok(cn)
}

/// Computes the real Jacobi delta function for a shape parameter that can lie outside the usual interval. Use it when you need only this member of the Jacobi family.
///
/// `dn(u | m)` for every finite parameter `m`; see [`jacobi_sn_cn_dn_any_m`].
///
/// # Usage
///
/// Use when only `dn` is needed and `m = k^2` can lie outside `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`.
///
/// # Errors
///
/// As [`jacobi_sn_cn_dn_any_m`].
///
/// # Examples
///
/// ```
/// let dn = ricemath_elliptic_modular::jacobi::jacobi_dn_any_m(0.0_f64, -2.0).unwrap();
/// assert_eq!(dn, 1.0);
/// ```
///
/// # See also
///
/// [`jacobi_dn`] accepts only `m` in `[0, 1]`; [`jacobi_sn_cn_dn_any_m`] returns all three values.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_dn_any_m<T: Float>(u: T, m: T) -> Result<T, Error> {
    let (_, _, dn) = jacobi_sn_cn_dn_any_m(u, m)?;
    Ok(dn)
}

/// Computes the Jacobi amplitude, the angle whose sine and cosine give the Jacobi sine and cosine. Use it to recover an angle from the argument of an elliptic function.
///
/// The Jacobi amplitude `am(u | m)`, continuous in `u` (`am(u + 2 K(m)) = am(u) + pi`).
///
/// `phi = am(u | m)` is the inverse of the incomplete elliptic integral of the first kind,
/// `F(phi | m) = u`, computed by the descending Landen transformation. For `m = 1`,
/// `am = atan(sinh u)`. For `m = 0`, `am = u`.
///
/// `m` is checked first: finite and in `[0, 1]`. Then `u` must be finite.
///
/// # Usage
///
/// Use for the continuous amplitude in radians; use [`jacobi_sn`] for its sine.
/// The argument `u` is finite and dimensionless; `m = k^2` is finite in `[0, 1]`.
/// Pass the parameter `m`, not the modulus `k`; negative `m` is unsupported here.
/// Large `|u|` loses phase accuracy; near `m = 1`, `cn` near odd multiples of `K(m)`
/// needs extra care because its value is small.
/// The amplitude is not restricted to the principal inverse-sine range.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or outside `[0, 1]` (checked first).
/// - [`Error::InvalidInput`] `"u"`: NaN or infinite.
/// - [`Error::NoConvergence`]: the Landen iteration reaches its 30-entry limit.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi_am;
/// assert_eq!(jacobi_am(0.3_f64, 0.0).unwrap(), 0.3);
/// ```
///
/// # See also
///
/// [`jacobi_sn`] and [`jacobi_cn`] give its sine and cosine;
/// [`jacobi_sn_cn_dn`] returns the three elliptic functions.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_am<T: Float>(u: T, m: T) -> Result<T, Error> {
    let (_, _, _, am) = sn_cn_dn_am(u, m)?;
    Ok(am)
}

/// The checks of `x` (finite) and `m` (finite, in `[0, 1]`) shared by the inverse functions.
fn check_inverse<T: Float>(x: T, m: T) -> Result<(), Error> {
    check_finite("x", x)?;
    check_finite("m", m)?;
    check_range("m", m, T::ZERO, T::ONE)
}

/// Recovers an argument from a real Jacobi sine value on the selected inverse branch. Use it to undo the sine-like function within that branch.
///
/// The inverse of [`jacobi_sn`]: `F(asin x | m)`, a value in `[-K, K]`.
///
/// `x` in `[-1, 1]` (else `Error::InvalidInput` `"x"`, checked first), `m` finite in
/// `[0, 1]` (else `"m"`). A value at `m = 1` past the singularity of `F` is
/// `Error::NoValue`.
///
/// # Usage
///
/// Pass the parameter `m = k^2`, not the modulus `k`; the result is a real argument `u`.
/// Use the matching forward function to check a round trip.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` or `"m"`: outside the stated range, or not finite.
/// - [`Error::NoValue`]: `m = 1` and the value lies past the singularity of `F`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_arcsn;
/// assert_eq!(jacobi_arcsn(0.0_f64, 0.5).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_sn`] is the inverse of this function.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_arcsn<T: Float>(x: T, m: T) -> Result<T, Error> {
    check_finite("x", x)?;
    check_range("x", x, -T::ONE, T::ONE)?;
    check_inverse(x, m)?;
    crate::complete::ellipf(x.asin(), m)
}

/// Recovers an argument from a real Jacobi cosine value on the selected inverse branch. Use it to undo the cosine-like function within that branch.
///
/// The inverse of [`jacobi_cn`]: `F(acos x | m)`, a value in `[0, 2K]`.
///
/// `x` in `[-1, 1]` (else `Error::InvalidInput` `"x"`, checked first), `m` finite in
/// `[0, 1]` (else `"m"`). The angle is `atan2(sqrt((1 - x)(1 + x)), x)`.
///
/// # Usage
///
/// Pass the parameter `m = k^2`, not the modulus `k`; the result is a real argument `u`.
/// Use the matching forward function to check a round trip.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` or `"m"`: outside the stated range, or not finite.
/// - [`Error::NoValue`]: `m = 1` and the value lies past the singularity of `F`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_arccn;
/// assert_eq!(jacobi_arccn(1.0_f64, 0.5).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_cn`] is the inverse of this function.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_arccn<T: Float>(x: T, m: T) -> Result<T, Error> {
    check_finite("x", x)?;
    check_range("x", x, -T::ONE, T::ONE)?;
    check_inverse(x, m)?;
    let phi = ((T::ONE - x) * (T::ONE + x)).sqrt().atan2(x);
    crate::complete::ellipf(phi, m)
}

/// Recovers an argument from a real Jacobi delta value on the selected inverse branch. Use it to undo the delta function within that branch.
///
/// The inverse of [`jacobi_dn`]: `F(asin(sqrt((1 - x)(1 + x) / m)) | m)`, in `[0, K]`.
///
/// `m` in `(0, 1]` (else `Error::InvalidInput` `"m"`), `x` in `[sqrt(1 - m), 1]` (else
/// `"x"`, checked first for a non-finite `x`).
///
/// # Usage
///
/// Pass the parameter `m = k^2`, not the modulus `k`; the result is a real argument `u`.
/// Use the matching forward function to check a round trip.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"` or `"m"`: outside the stated range, or not finite.
/// - [`Error::NoValue`]: `m = 1` and the value lies past the singularity of `F`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_arcdn;
/// assert_eq!(jacobi_arcdn(1.0_f64, 0.5).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_dn`] is the inverse of this function.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_arcdn<T: Float>(x: T, m: T) -> Result<T, Error> {
    check_inverse(x, m)?;
    if m <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "m",
            reason: "m must be greater than 0",
        });
    }
    check_range("x", x, (T::ONE - m).sqrt(), T::ONE)?;
    let s = ((T::ONE - x) * (T::ONE + x) / m).sqrt().min(T::ONE);
    crate::complete::ellipf(s.asin(), m)
}

/// Computes the second-kind elliptic integral at the angle supplied by the Jacobi amplitude. Use it when your input is a Jacobi argument rather than an angle.
///
/// The Jacobi epsilon function `E(am(u | m) | m)` of a real `u` and `m` in `[0, 1]`.
///
/// The inputs follow [`jacobi_am`] (`m` first, then `u`).
///
/// # Usage
///
/// Pass the parameter `m = k^2`, not the modulus `k`; the argument `u` is a finite real number.
/// Use the matching forward function to check a round trip.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"u"` or `"m"`: outside the stated range, or not finite.
/// - [`Error::NoValue`]: `m = 1` and the value lies past the singularity of `F`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_epsilon;
/// assert_eq!(jacobi_epsilon(0.0_f64, 0.5).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_zeta`] subtracts the linear part.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_epsilon<T: Float>(u: T, m: T) -> Result<T, Error> {
    let am = jacobi_am(u, m)?;
    crate::complete::ellipe_incomplete(am, m)
}

/// Computes the part of Jacobi epsilon left after subtracting its linear trend. Use it when you need the repeating correction rather than the accumulated integral.
///
/// The Jacobi zeta function `epsilon(u) - u E(m) / K(m)`.
///
/// The inputs follow [`jacobi_am`]. At `m = 1` the ratio `E / K` is taken as 0, so
/// `zeta = epsilon`.
///
/// # Usage
///
/// Pass the parameter `m = k^2`, not the modulus `k`; the argument `u` is a finite real number.
/// Use the matching forward function to check a round trip.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"u"` or `"m"`: outside the stated range, or not finite.
/// - [`Error::NoValue`]: `m = 1` and the value lies past the singularity of `F`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_zeta;
/// assert_eq!(jacobi_zeta(0.0_f64, 0.5).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_epsilon`] is the first term.
///
/// Reading aid: [Wikipedia: Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).
pub fn jacobi_zeta<T: Float>(u: T, m: T) -> Result<T, Error> {
    let eps = jacobi_epsilon(u, m)?;
    if m == T::ONE {
        return Ok(eps);
    }
    let ratio = crate::complete::ellipe(m)? / crate::complete::ellipk(m)?;
    Ok(eps - u * ratio)
}

// ---------------------------------------------------------------------------
// Uncertain forms (`_u` and `_propagate`). The value is the plain result; the partial
// derivatives are exact closed forms (the Carlson forms of `complete.rs` for the
// derivative in `m` of the incomplete integrals), computed in f64.
//
// With phi = am(u | m), sn = sin phi, cn = cos phi, dn = sqrt(1 - m sn^2):
//   d phi / d u = dn,   d phi / d m = -dn dF/dm(phi | m)   (implicit derivative of F(phi | m) = u)
//   d sn = cn d phi,  d cn = -sn d phi,  d dn / du = -m sn cn,
//   d dn / d m = -sn^2 / (2 dn) - m sn cn (d phi / d m) / dn,
//   d epsilon / d u = dn^2,  d epsilon / d m = dE/dm(phi | m) + dn (d phi / d m),
//   d zeta / d u = dn^2 - E/K,  d zeta / d m = d epsilon / d m - u d(E/K)/dm.
// Seam: the plain code switches to closed forms at m = 1. They are the continuous limit of
// the general branch (step about 1e-42), so there is no jump; m = 1 is the limit of the
// range, and the near_limit warning of `m` covers every nominal point within 2 standard
// deviations of it. `jacobi_zeta` at m = 1 has an infinite slope in `m` (E/K tends to 0 like
// 1/ln): that output is unavailable when `m` has a standard deviation.
// ---------------------------------------------------------------------------

use crate::complete::{complete_deriv, incomplete_grad};
pub use crate::uncertain::Measured;
use crate::uncertain::{
    Propagated, Unavailable, Uncertain, UncertainError, Warning, as_f64, check_correlation,
    near_limit, propagate_std_dev, round_once, seam, Seam, WarningKind,
};

/// Index of each function in the table of partial derivatives.
const D_AM: usize = 0;
const D_SN: usize = 1;
const D_CN: usize = 2;
const D_DN: usize = 3;
const D_EPS: usize = 4;
const D_ZETA: usize = 5;

/// Partial derivatives `[d/du, d/dm]` of `[am, sn, cn, dn, epsilon, zeta]` at `(u, m)`, in f64.
/// Shared by the later children (the `_any_m` and inverse forms). Not finite where the slope is not.
pub(crate) fn jacobi_partials(u: f64, m: f64) -> Result<[[f64; 2]; 6], Error> {
    let (sn, cn, dn, phi) = sn_cn_dn_am::<f64>(u, m)?;
    let fm = incomplete_grad(phi, m, false)[1];
    let em = incomplete_grad(phi, m, true)[1];
    let phi_m = -dn * fm;
    let dn_m = -sn * sn / (2.0 * dn) - m * sn * cn * phi_m / dn;
    let eps_m = em + dn * phi_m;
    let (zeta_u, zeta_m) = if m >= 1.0 {
        // E/K -> 0 at m = 1 (the plain call returns epsilon); its slope in m is -infinity.
        let zm = if u == 0.0 {
            0.0
        } else {
            f64::INFINITY.copysign(u)
        };
        (dn * dn, zm)
    } else {
        let e = crate::complete::ellipe(m)?;
        let k = crate::complete::ellipk(m)?;
        let (dk, de) = complete_deriv(m);
        let ratio_m = (de * k - e * dk) / (k * k);
        let zm = if u == 0.0 { 0.0 } else { eps_m - u * ratio_m };
        (dn * dn - e / k, zm)
    };
    let mut d = [[0.0_f64; 2]; 6];
    d[D_AM] = [dn, phi_m];
    d[D_SN] = [cn * dn, cn * phi_m];
    d[D_CN] = [-sn * dn, -sn * phi_m];
    d[D_DN] = [-m * sn * cn, dn_m];
    d[D_EPS] = [dn * dn, eps_m];
    d[D_ZETA] = [zeta_u, zeta_m];
    Ok(d)
}

/// Inputs of an uncertain call after the checks: standard deviations and matrix in f64, and the warning.
struct Prepared {
    u: [f64; 2],
    r: Option<[[f64; 2]; 2]>,
    warning: Option<Warning>,
}

/// Checks the standard deviations and the matrix of a two-input call; `names` name the inputs.
fn prep_common<T: Float>(
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    names: [&'static str; 2],
) -> Result<([f64; 2], Option<[[f64; 2]; 2]>), UncertainError> {
    let mut u = [0.0_f64; 2];
    for ((x, sd), name) in u.iter_mut().zip(s.iter()).zip(names) {
        let d = as_f64(*sd);
        if !(d >= 0.0 && d.is_finite()) {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *x = d;
    }
    let r64 = r.map(|m| {
        let mut a = [[0.0_f64; 2]; 2];
        for (ra, rm) in a.iter_mut().zip(m.iter()) {
            for (x, y) in ra.iter_mut().zip(rm.iter()) {
                *x = as_f64(*y);
            }
        }
        a
    });
    if let Some(a) = &r64 {
        check_correlation(a)?;
    }
    Ok((u, r64))
}

/// Checks the standard deviations, the matrix and the range of `m`, in the order of the plain call.
fn prepare<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Prepared, UncertainError> {
    let (u, r64) = prep_common(s, r, ["u", "m"])?;
    // The plain checks come first (m before u); the warning needs m in range.
    let [uu, mm] = v;
    check_finite("m", mm)?;
    check_range("m", mm, T::ZERO, T::ONE)?;
    check_finite("u", uu)?;
    let warning = near_limit("m", mm, s[1], T::ZERO, T::ONE)?;
    Ok(Prepared { u, r: r64, warning })
}

/// Builds the output of one function from its value and its derivatives.
fn finish<T: Float>(
    value: T,
    g: [f64; 2],
    p: &Prepared,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    finish_named(value, g, p, strict, REASONS_UM, None)
}

const REASONS_UM: [&str; 2] = [
    "input `u` has no finite single derivative",
    "input `m` has no finite single derivative",
];
const REASONS_XM: [&str; 2] = [
    "input `x` has no finite single derivative",
    "input `m` has no finite single derivative",
];

/// As `finish`, with the reason text of each input and the step of the value across a seam
/// that lies within 2 standard deviations of the nominal point (`None` when no seam is near).
fn finish_named<T: Float>(
    value: T,
    g: [f64; 2],
    p: &Prepared,
    strict: bool,
    reasons: [&'static str; 2],
    step: Option<f64>,
) -> Result<Propagated<T, 2>, UncertainError> {
    for ((gi, ui), reason) in g.iter().zip(p.u.iter()).zip(reasons) {
        if !gi.is_finite() && (strict || *ui > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable { reason }));
        }
    }
    let sd = propagate_std_dev::<f64, 2>(&g, &p.u, p.r.as_ref())?;
    let (sd, scale, warning) = match step {
        None => (sd, 1.0, p.warning),
        Some(s) => match seam::<f64>("m", s, sd) {
            Seam::Corner {
                std_dev,
                scale,
                warning,
            } => (std_dev, scale, Some(warning)),
            Seam::Jump(a) => return Err(UncertainError::Unavailable(a)),
        },
    };
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: round_once::<T>(sd),
            warning,
        },
        gradient: [round_once::<T>(g[0] * scale), round_once::<T>(g[1] * scale)],
    })
}

/// Core of the one-output forms.
fn one_output<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    strict: bool,
    which: usize,
    plain: fn(T, T) -> Result<T, Error>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let p = prepare(v, s, r)?;
    let value = plain(v[0], v[1])?;
    let d = jacobi_partials(as_f64(v[0]), as_f64(v[1]))?;
    finish(
        value,
        d.get(which).copied().unwrap_or([f64::NAN; 2]),
        &p,
        strict,
    )
}

/// Core of the three-output forms: an unavailable output does not stop the others.
fn three_outputs<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<[Result<Propagated<T, 2>, Unavailable>; 3], UncertainError> {
    let p = prepare(v, s, r)?;
    let (sn, cn, dn) = jacobi_sn_cn_dn(v[0], v[1])?;
    let d = jacobi_partials(as_f64(v[0]), as_f64(v[1]))?;
    let mut out = [
        Err(Unavailable { reason: "" }),
        Err(Unavailable { reason: "" }),
        Err(Unavailable { reason: "" }),
    ];
    for ((slot, value), which) in out.iter_mut().zip([sn, cn, dn]).zip([D_SN, D_CN, D_DN]) {
        let g = d.get(which).copied().unwrap_or([f64::NAN; 2]);
        *slot = match finish(value, g, &p, strict) {
            Ok(x) => Ok(x),
            Err(UncertainError::Unavailable(a)) => Err(a),
            Err(e) => return Err(e),
        };
    }
    Ok(out)
}

/// The three `Field` outputs of `jacobi_sn_cn_dn_u`.
pub type JacobiFields<T> = (
    Result<Uncertain<T>, Unavailable>,
    Result<Uncertain<T>, Unavailable>,
    Result<Uncertain<T>, Unavailable>,
);

/// Computes the Jacobi functions sn, cn and dn with their standard deviations. Use it when `u` or `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`jacobi_sn_cn_dn`]. Each value has the
/// bits of the plain result; each standard deviation comes from the exact partial derivatives. A nominal `m`
/// outside `[0, 1]` is the same error as in the plain call; within 2 standard deviations of 0 or 1 the
/// results carry the `near_limit` warning that names `m`. Every output is available at every valid point.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::{jacobi_sn_cn_dn, jacobi_sn_cn_dn_u, Measured};
/// let (sn, _cn, _dn) = jacobi_sn_cn_dn_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(sn.unwrap().value, jacobi_sn_cn_dn(0.3_f64, 0.5).unwrap().0);
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_propagate`] gives the gradient too. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call.
pub fn jacobi_sn_cn_dn_u<T: Float>(
    u: Measured<T>,
    m: Measured<T>,
) -> Result<JacobiFields<T>, UncertainError> {
    let v = [u.value(), m.value()];
    let s = [u.std_dev(), m.std_dev()];
    let [a, b, c] = three_outputs(v, s, None, false)?;
    Ok((
        a.map(|p| p.output),
        b.map(|p| p.output),
        c.map(|p| p.output),
    ))
}

/// Computes sn, cn and dn with their standard deviations and gradients, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass `[u, m]` and their standard deviations as arrays; pass `None` for the identity matrix. The gradient
/// holds the partial derivative of every input, also of an exact one.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_sn_cn_dn_propagate;
/// let [sn, _, _] = jacobi_sn_cn_dn_propagate([0.3_f64, 0.5], [0.01, 0.01], None).unwrap();
/// assert!(sn.unwrap().gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_sn_cn_dn_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
pub fn jacobi_sn_cn_dn_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, Unavailable>; 3], UncertainError> {
    three_outputs(v, s, r, true)
}

/// Computes the Jacobi sine sn(u | m) with its standard deviation. Use it when `u` or `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`jacobi_sn`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives. A nominal
/// `m` outside `[0, 1]` is the plain error; within 2 standard deviations of 0 or 1 the result has the
/// `near_limit` warning that names `m`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::{jacobi_sn, jacobi_sn_u, Measured};
/// let r = jacobi_sn_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, jacobi_sn(0.3_f64, 0.5).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_sn_propagate`] gives the gradient too. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where the slope of an input with a standard deviation is not finite.
pub fn jacobi_sn_u<T: Float>(
    u: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [u.value(), m.value()];
    let s = [u.std_dev(), m.std_dev()];
    one_output(v, s, None, false, D_SN, jacobi_sn).map(|p| p.output)
}

/// Computes the Jacobi sine sn(u | m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass `[u, m]` and their standard deviations as arrays; pass `None` for the identity matrix. The gradient
/// holds the partial derivative of every input, also of an exact one; where one is infinite the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_sn_propagate;
/// let p = jacobi_sn_propagate([0.3_f64, 0.5], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_sn_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
pub fn jacobi_sn_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    one_output(v, s, r, true, D_SN, jacobi_sn)
}

/// Computes the Jacobi cosine cn(u | m) with its standard deviation. Use it when `u` or `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`jacobi_cn`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives. A nominal
/// `m` outside `[0, 1]` is the plain error; within 2 standard deviations of 0 or 1 the result has the
/// `near_limit` warning that names `m`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::{jacobi_cn, jacobi_cn_u, Measured};
/// let r = jacobi_cn_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, jacobi_cn(0.3_f64, 0.5).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_cn_propagate`] gives the gradient too. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where the slope of an input with a standard deviation is not finite.
pub fn jacobi_cn_u<T: Float>(
    u: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [u.value(), m.value()];
    let s = [u.std_dev(), m.std_dev()];
    one_output(v, s, None, false, D_CN, jacobi_cn).map(|p| p.output)
}

/// Computes the Jacobi cosine cn(u | m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass `[u, m]` and their standard deviations as arrays; pass `None` for the identity matrix. The gradient
/// holds the partial derivative of every input, also of an exact one; where one is infinite the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_cn_propagate;
/// let p = jacobi_cn_propagate([0.3_f64, 0.5], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_cn_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
pub fn jacobi_cn_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    one_output(v, s, r, true, D_CN, jacobi_cn)
}

/// Computes the Jacobi delta amplitude dn(u | m) with its standard deviation. Use it when `u` or `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`jacobi_dn`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives. A nominal
/// `m` outside `[0, 1]` is the plain error; within 2 standard deviations of 0 or 1 the result has the
/// `near_limit` warning that names `m`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::{jacobi_dn, jacobi_dn_u, Measured};
/// let r = jacobi_dn_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, jacobi_dn(0.3_f64, 0.5).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_dn_propagate`] gives the gradient too. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where the slope of an input with a standard deviation is not finite.
pub fn jacobi_dn_u<T: Float>(
    u: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [u.value(), m.value()];
    let s = [u.std_dev(), m.std_dev()];
    one_output(v, s, None, false, D_DN, jacobi_dn).map(|p| p.output)
}

/// Computes the Jacobi delta amplitude dn(u | m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass `[u, m]` and their standard deviations as arrays; pass `None` for the identity matrix. The gradient
/// holds the partial derivative of every input, also of an exact one; where one is infinite the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_dn_propagate;
/// let p = jacobi_dn_propagate([0.3_f64, 0.5], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_dn_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
pub fn jacobi_dn_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    one_output(v, s, r, true, D_DN, jacobi_dn)
}

/// Computes the Jacobi amplitude am(u | m) with its standard deviation. Use it when `u` or `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`jacobi_am`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives. A nominal
/// `m` outside `[0, 1]` is the plain error; within 2 standard deviations of 0 or 1 the result has the
/// `near_limit` warning that names `m`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::{jacobi_am, jacobi_am_u, Measured};
/// let r = jacobi_am_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, jacobi_am(0.3_f64, 0.5).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_am_propagate`] gives the gradient too. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where the slope of an input with a standard deviation is not finite.
pub fn jacobi_am_u<T: Float>(
    u: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [u.value(), m.value()];
    let s = [u.std_dev(), m.std_dev()];
    one_output(v, s, None, false, D_AM, jacobi_am).map(|p| p.output)
}

/// Computes the Jacobi amplitude am(u | m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass `[u, m]` and their standard deviations as arrays; pass `None` for the identity matrix. The gradient
/// holds the partial derivative of every input, also of an exact one; where one is infinite the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_am_propagate;
/// let p = jacobi_am_propagate([0.3_f64, 0.5], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_am_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
pub fn jacobi_am_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    one_output(v, s, r, true, D_AM, jacobi_am)
}

/// Computes the Jacobi epsilon function with its standard deviation. Use it when `u` or `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`jacobi_epsilon`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives. A nominal
/// `m` outside `[0, 1]` is the plain error; within 2 standard deviations of 0 or 1 the result has the
/// `near_limit` warning that names `m`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::{jacobi_epsilon, jacobi_epsilon_u, Measured};
/// let r = jacobi_epsilon_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, jacobi_epsilon(0.3_f64, 0.5).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_epsilon_propagate`] gives the gradient too. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where the slope of an input with a standard deviation is not finite.
pub fn jacobi_epsilon_u<T: Float>(
    u: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [u.value(), m.value()];
    let s = [u.std_dev(), m.std_dev()];
    one_output(v, s, None, false, D_EPS, jacobi_epsilon).map(|p| p.output)
}

/// Computes the Jacobi epsilon function, its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass `[u, m]` and their standard deviations as arrays; pass `None` for the identity matrix. The gradient
/// holds the partial derivative of every input, also of an exact one; where one is infinite the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_epsilon_propagate;
/// let p = jacobi_epsilon_propagate([0.3_f64, 0.5], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_epsilon_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
pub fn jacobi_epsilon_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    one_output(v, s, r, true, D_EPS, jacobi_epsilon)
}

/// Computes the Jacobi zeta function with its standard deviation. Use it when `u` or `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`jacobi_zeta`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives. A nominal
/// `m` outside `[0, 1]` is the plain error; within 2 standard deviations of 0 or 1 the result has the
/// `near_limit` warning that names `m`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::{jacobi_zeta, jacobi_zeta_u, Measured};
/// let r = jacobi_zeta_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, jacobi_zeta(0.3_f64, 0.5).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`jacobi_zeta_propagate`] gives the gradient too. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where the slope of an input with a standard deviation is not finite.
pub fn jacobi_zeta_u<T: Float>(
    u: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [u.value(), m.value()];
    let s = [u.std_dev(), m.std_dev()];
    one_output(v, s, None, false, D_ZETA, jacobi_zeta).map(|p| p.output)
}

/// Computes the Jacobi zeta function, its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass `[u, m]` and their standard deviations as arrays; pass `None` for the identity matrix. The gradient
/// holds the partial derivative of every input, also of an exact one; where one is infinite the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::jacobi::jacobi_zeta_propagate;
/// let p = jacobi_zeta_propagate([0.3_f64, 0.5], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`jacobi_zeta_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
pub fn jacobi_zeta_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    one_output(v, s, r, true, D_ZETA, jacobi_zeta)
}
