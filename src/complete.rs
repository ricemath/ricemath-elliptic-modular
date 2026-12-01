//! The complete elliptic integrals of the first and second kind, `K(m)` and `E(m)`, by the
//! arithmetic-geometric mean (AGM).
//!
//! Design point C5 (`PLAN.md`). The parameter is `m = k^2` (the convention of mpmath and of
//! scipy): `K(m) = integral from 0 to pi/2 of dt / sqrt(1 - m sin^2 t)` and
//! `E(m) = integral from 0 to pi/2 of sqrt(1 - m sin^2 t) dt`, for every finite `m <= 1`.
//!
//! The crate-internal `agm` is also used by the module `nome`.

use crate::error::{Error, check_finite, check_range, value};
use crate::float::Float;

/// The largest number of AGM steps. The AGM converges quadratically: 7 steps are enough for
/// `m` in `[0, 1 - 2^-52]` in `f64`, and about 12 for `m = -1e300`.
pub(crate) const AGM_MAX_STEPS: usize = 40;

/// The arithmetic-geometric mean of `a > 0` and `b >= 0`.
///
/// Rule: while `|a - b| > EPSILON * a`, replace `(a, b)` by `((a + b) / 2, sqrt(a b))`; then
/// return `(a + b) / 2`. The error of the result is a few rounding errors, because the
/// convergence is quadratic. After [`AGM_MAX_STEPS`] steps: [`Error::NoConvergence`] (for
/// example `b = 0`, where the mean is 0).
pub(crate) fn agm<T: Float>(a: T, b: T) -> Result<T, Error> {
    let (mut a, mut b) = (a, b);
    for _ in 0..AGM_MAX_STEPS {
        if (a - b).abs() <= T::EPSILON * a {
            return Ok((a + b) * T::HALF);
        }
        let s = (a * b).sqrt();
        a = (a + b) * T::HALF;
        b = s;
    }
    Err(Error::NoConvergence {
        reason: "the arithmetic-geometric mean",
    })
}

/// Checks `m`: finite and at most 1 (name `"m"`).
fn check_m<T: Float>(m: T) -> Result<(), Error> {
    check_finite("m", m)?;
    check_range("m", m, -T::MAX, T::ONE)
}

/// The complete elliptic integral of the first kind `K(m)`.
///
/// `K(m) = pi / (2 agm(1, sqrt(1 - m)))`. `1 - m` is exact for `m` in `[1/2, 1]`, so `K`
/// keeps its relative accuracy as `m` goes to 1, where `K(m)` grows like
/// `ln(16 / (1 - m)) / 2`. A negative `m` is valid: `K` falls to 0 like
/// `ln(4 sqrt(-m)) / sqrt(-m)`.
///
/// # Usage
///
/// Use for the complete first-kind integral; use [`ellipe`] for the second kind.
/// The dimensionless parameter `m = k^2` must be finite and at most 1; negative
/// values are valid. Pass `m`, not the modulus `k`. At `m = 1`, `K` diverges.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or above 1.
/// - [`Error::NoValue`]: `m = 1`, or the result is nonfinite.
/// - [`Error::NoConvergence`]: the AGM does not converge within 40 steps.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::ellipk;
/// let k = ellipk(0.0_f64).unwrap();
/// assert!((k - core::f64::consts::FRAC_PI_2).abs() <= 2.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`crate::ellipe`] computes `E(m)`; [`crate::nome()`] converts `m` to the nome.
pub fn ellipk<T: Float>(m: T) -> Result<T, Error> {
    check_m(m)?;
    if m == T::ONE {
        return Err(Error::NoValue {
            reason: "K(1) is infinite",
        });
    }
    let g = agm(T::ONE, (T::ONE - m).sqrt())?;
    value(T::FRAC_PI_2 / g)
}

/// The complete elliptic integral of the second kind `E(m)`.
///
/// The AGM with the sequence `c`: `a0 = 1`, `b0 = sqrt(1 - m)`, `c0^2 = m`; each step
/// `a' = (a + b) / 2`, `c' = c^2 / (4 a')`, `b' = sqrt(a b)` (the form `c' = c^2 / (4 a')`
/// does not cancel, unlike `(a - b) / 2`). With `S = sum over n >= 0 of 2^(n-1) c_n^2`, the
/// result is `E = K (1 - S)`, `K = pi / (2 a)`. The loop stops after the step whose
/// `|c'| <= EPSILON a'`. `E(1) = 1` exactly.
///
/// # Usage
///
/// Use for the complete second-kind integral; use [`ellipk`] for the first kind.
/// The dimensionless parameter `m = k^2` must be finite and at most 1; negative
/// values are valid. Pass `m`, not the modulus `k`. The endpoint `E(1) = 1` is valid.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"m"`: NaN, infinite, or above 1.
/// - [`Error::NoConvergence`]: the AGM does not converge within 40 steps.
/// - [`Error::NoValue`]: the computed result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::ellipe;
/// assert_eq!(ellipe(1.0_f64).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// [`crate::ellipk`] computes `K(m)`; [`crate::jacobi_am`] computes the Jacobi amplitude.
pub fn ellipe<T: Float>(m: T) -> Result<T, Error> {
    check_m(m)?;
    if m == T::ONE {
        return Ok(T::ONE);
    }
    let four = T::TWO * T::TWO;
    let (mut a, mut b) = (T::ONE, (T::ONE - m).sqrt());
    let (mut csq, mut s, mut p) = (m, m * T::HALF, T::HALF);
    for _ in 0..AGM_MAX_STEPS {
        let a1 = (a + b) * T::HALF;
        let c1 = csq / (four * a1);
        b = (a * b).sqrt();
        a = a1;
        csq = c1 * c1;
        p = p * T::TWO;
        s = s + p * csq;
        if c1.abs() <= T::EPSILON * a {
            let k = T::FRAC_PI_2 / a;
            return value(k * (T::ONE - s));
        }
    }
    Err(Error::NoConvergence {
        reason: "the arithmetic-geometric mean of E(m)",
    })
}

#[cfg(test)]
mod tests {
    use super::{Error, agm, ellipe, ellipk};
    use crate::float::Float;

    #[test]
    fn agm_values_and_limit() {
        // agm(1, sqrt 2) = 1.198140234735592207439922492280...
        let g = agm(1.0_f64, Float::sqrt(2.0_f64)).unwrap();
        assert!(Float::abs(g - 1.198_140_234_735_592_2) <= 2.0 * f64::EPSILON);
        assert_eq!(agm(3.0_f32, 3.0).unwrap(), 3.0);
        assert!(matches!(
            agm(1.0_f64, 0.0),
            Err(Error::NoConvergence { .. })
        ));
    }

    #[test]
    fn input_rules() {
        assert!(matches!(
            ellipk(1.5_f64),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(matches!(
            ellipe(f32::NAN),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(matches!(
            ellipk(f64::NEG_INFINITY),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(matches!(ellipk(1.0_f32), Err(Error::NoValue { .. })));
        assert_eq!(ellipe(1.0_f32), Ok(1.0));
    }
}
