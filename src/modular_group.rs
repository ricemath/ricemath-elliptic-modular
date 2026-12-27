//! The reduction of a point `tau` of the upper half plane to the fundamental domain of the
//! modular group `SL(2, Z)`.
//!
//! Design point C8 (`PLAN.md`). The modular functions of the modules `modular` and `eta`
//! sum their q-series at the reduced point, where `|q| = |exp(2 pi i tau')| <= exp(-pi sqrt 3)`
//! (about 0.0043), and transform the value back with the factor `c tau + d`.

use crate::complex::Complex;
use crate::error::{Error, check_finite_c, value_c};
use crate::float::Float;

/// The largest number of steps of the rule of [`reduce_tau`].
pub const REDUCE_MAX_STEPS: usize = 1000;

/// The result of [`reduce_tau`]: the reduced point and the matrix that maps `tau` to it.
///
/// `tau' = (a tau + b) / (c tau + d)` with `a d - b c = 1`, `c > 0` or (`c = 0` and `d = 1`).
/// `eta_root` is the index `r` (0 to 23) of the 24th root of unity of the transformation of
/// the Dedekind eta function:
/// `eta(tau') = exp(i pi r / 12) * sqrt(c tau + d) * eta(tau)` (principal square root).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reduced<T> {
    /// The reduced point `tau'`.
    pub tau: Complex<T>,
    /// The matrix entry `a`.
    pub a: i64,
    /// The matrix entry `b`.
    pub b: i64,
    /// The matrix entry `c`.
    pub c: i64,
    /// The matrix entry `d`.
    pub d: i64,
    /// The index `r` of the 24th root of unity `exp(i pi r / 12)` of eta.
    pub eta_root: u8,
}

impl<T: Float> Reduced<T> {
    /// Computes the factor associated with the bottom row of a recorded change-of-basis matrix. Use it at the original period ratio when transforming modular values back.
    ///
    /// The factor `c tau + d` at the input point `tau` (the real part with one rounding,
    /// `fma(c, Re tau, d)`, so it does not cancel when `tau` is near the real axis).
    ///
    /// # Usage
    ///
    /// Use on a result of [`reduce_tau`] to obtain the transformation factor;
    /// use [`crate::dedekind_eta`] when only the eta value is needed.
    /// Supply the original, dimensionless `tau` used for reduction, with finite parts
    /// and positive imaginary part, not the reduced point `self.tau`.
    /// This method does not validate `tau` or check the result for overflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::{reduce_tau, Complex};
    /// let tau = Complex::new(0.0_f64, 0.5);
    /// let r = reduce_tau(tau).unwrap();
    /// assert_eq!(r.automorphy_factor(tau), tau);
    /// ```
    ///
    /// # See also
    ///
    /// [`reduce_tau`] supplies the matrix; [`crate::dedekind_eta`] uses the
    /// principal square root of this factor.
    ///
    /// Reading aid: [Wikipedia: Modular form](https://en.wikipedia.org/wiki/Modular_form).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/modular_group.md#reducedautomorphy_factor`
    pub fn automorphy_factor(&self, tau: Complex<T>) -> Complex<T> {
        let c = T::from_f64(matrix_float(self.c));
        let d = T::from_f64(matrix_float(self.d));
        Complex::new(c.mul_add(tau.re, d), c * tau.im)
    }
}

/// Convert the signed high word and unsigned low word with one final rounding.
/// Each word and the power-of-two scaling are exact, including for caller-built matrices.
fn matrix_float(v: i64) -> f64 {
    let [a, b, c, d, e, f, g, h] = v.to_le_bytes();
    f64::from(i32::from_le_bytes([e, f, g, h])) * 4_294_967_296.0
        + f64::from(u32::from_le_bytes([a, b, c, d]))
}

/// Truncate toward zero, saturating at the signed bounds and mapping NaN to zero,
/// as the floating-point conversion did. Decode the magnitude without a lossy cast.
fn matrix_integer(v: f64) -> i64 {
    let bits = v.to_bits();
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1_u64 << 52) - 1);
    if exponent < 1023 || (exponent == 0x7ff && fraction != 0) {
        return 0;
    }
    if exponent >= 1086 {
        return if v.is_sign_negative() {
            i64::MIN
        } else {
            i64::MAX
        };
    }
    let significand = fraction | (1_u64 << 52);
    let magnitude = if exponent >= 1075 {
        significand << (exponent - 1075)
    } else {
        significand >> (1075 - exponent)
    };
    // exponent < 1086 guarantees magnitude < 2^63.
    let integer = i64::try_from(magnitude).unwrap_or(i64::MAX);
    if v.is_sign_negative() {
        -integer
    } else {
        integer
    }
}

/// The point `(a tau + b) / (c tau + d)`, each part of the numerator and the denominator with
/// one rounding (`fma`).
fn mobius<T: Float>(x: T, y: T, m: [T; 4]) -> Complex<T> {
    let [a, b, c, d] = m;
    Complex::new(a.mul_add(x, b), a * y) / Complex::new(c.mul_add(x, d), c * y)
}

/// Finds a standard representative of a period ratio and records the change of basis. Use it to inspect how a repeating complex grid moves into the standard region.
///
/// Reduces `tau` (with `Im tau > 0`) to the fundamental domain
/// `|Re tau'| <= 1/2`, `|tau'| >= 1` (within the rounding of the type).
///
/// Rule (the generator of the fixtures follows the same rule). Start with the matrix
/// `(a, b, c, d) = (1, 0, 0, 1)`. Each step:
///
/// 1. `t = (a tau + b) / (c tau + d)`, computed from the input `tau` and the matrix (so the
///    rounding errors of the steps do not add up). `n = round(Re t)` (half-way cases away
///    from 0). When `n != 0`: `a -= n c`, `b -= n d`, and `t` again.
/// 2. When `Re(t)^2 + Im(t)^2 < 1 - 8 EPSILON`: `(a, b, c, d) = (-c, -d, a, b)` (the map
///    `t -> -1/t`) and the next step. Else stop.
///
/// At the end the sign of the matrix is chosen so that `c > 0`, or `c = 0` and `d = 1`. The
/// eta root `r` is found from the steps: each shift by `n` adds `-n` (modulo 24), each map
/// `t -> -1/t` adds the angle `(arg t - pi/2) / 2` (the principal root of `-i t`); then
/// `r` is that sum minus the angle of `sqrt(c tau + d)`, in units of `pi / 12`, rounded.
///
/// # Usage
///
/// Use to obtain an equivalent point in the fundamental domain, its matrix,
/// and its eta root. Use [`crate::dedekind_eta`] to evaluate eta directly.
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
/// - [`Error::NoConvergence`]: reduction exceeds 1000 steps.
/// - [`Error::NoValue`]: the reduced point or final result has a nonfinite part.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::{reduce_tau, Complex};
/// let r = reduce_tau(Complex::new(0.0_f64, 0.5)).unwrap();
/// assert_eq!(r.tau, Complex::new(0.0, 2.0));
/// assert_eq!((r.a, r.b, r.c, r.d, r.eta_root), (0, -1, 1, 0, 21));
/// ```
///
/// # See also
///
/// [`Reduced::automorphy_factor`] evaluates `c tau + d` at the original point;
/// [`crate::dedekind_eta`] uses the eta root; [`crate::klein_j`] is modular invariant.
///
/// Reading aid: [Wikipedia: Modular group](https://en.wikipedia.org/wiki/Modular_group).
///
/// # References
///
/// - Method: `docs/methods/modular_group.md#reduce_tau`
/// - `dlmf` (formula), locator: Eqs. 23.15.3 to 23.15.5, 23.15.9, 23.17.8, 23.18.5 to 23.18.7, <https://dlmf.nist.gov/23.18>; read directly.
pub fn reduce_tau<T: Float>(tau: Complex<T>) -> Result<Reduced<T>, Error> {
    check_finite_c("tau", tau)?;
    let (x, y) = (tau.re, tau.im);
    if y <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "tau",
            reason: "Im tau must be greater than 0",
        });
    }
    let limit = T::ONE.scalbn(i32::try_from(T::MANTISSA_DIGITS).unwrap_or(i32::MAX));
    let threshold = T::ONE - T::from_f64(8.0) * T::EPSILON;
    let mut m = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    let mut nmod: i64 = 0;
    let mut phase = T::ZERO;
    let mut stopped = false;
    for _ in 0..REDUCE_MAX_STEPS {
        let mut t = mobius(x, y, m);
        let n = t.re.round();
        if n != T::ZERO {
            m[0] = m[0] - n * m[2];
            m[1] = m[1] - n * m[3];
            if m[0].abs() >= limit || m[1].abs() >= limit {
                return Err(Error::Unsupported {
                    name: "tau",
                    reason: "the matrix of the reduction is not exact in the type",
                });
            }
            nmod = (nmod - matrix_integer(n.to_f64()).rem_euclid(24)).rem_euclid(24);
            t = mobius(x, y, m);
        }
        if t.re * t.re + t.im * t.im < threshold {
            phase = phase + (t.arg() - T::FRAC_PI_2) * T::HALF;
            m = [-m[2], -m[3], m[0], m[1]];
            continue;
        }
        stopped = true;
        break;
    }
    if !stopped {
        return Err(Error::NoConvergence {
            reason: "the reduction to the fundamental domain",
        });
    }
    if m[2] < T::ZERO || (m[2] == T::ZERO && m[3] < T::ZERO) {
        m = [-m[0], -m[1], -m[2], -m[3]];
    }
    let s = Complex::new(m[2].mul_add(x, m[3]), m[2] * y);
    let rr = (phase - s.arg() * T::HALF) * T::from_f64(12.0) / T::PI;
    let r = (nmod + matrix_integer(rr.round().to_f64())).rem_euclid(24);
    let int = |v: T| matrix_integer(v.to_f64());
    Ok(Reduced {
        tau: value_c(mobius(x, y, m))?,
        a: int(m[0]),
        b: int(m[1]),
        c: int(m[2]),
        d: int(m[3]),
        // The Euclidean remainder is in 0..24.
        eta_root: u8::try_from(r).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::{Complex, Error, reduce_tau};

    #[test]
    fn matrix_conversion_boundaries() {
        // Given signed matrix entries, conversion preserves exact values and nearest rounding.
        for value in [0, 1, -1, i64::from(i32::MAX), i64::from(i32::MIN)] {
            assert_eq!(super::matrix_integer(super::matrix_float(value)), value);
        }
        let bound = crate::float::Float::scalbn(1.0_f64, 63);
        assert_eq!(super::matrix_float(i64::MAX), bound);
        assert_eq!(super::matrix_float(i64::MIN), -bound);
        assert_eq!(super::matrix_integer(bound), i64::MAX);
        assert_eq!(super::matrix_integer(-bound), i64::MIN);
        assert_eq!(super::matrix_integer(f64::NAN), 0);
        assert_eq!(super::matrix_integer(f64::INFINITY), i64::MAX);
        assert_eq!(super::matrix_integer(f64::NEG_INFINITY), i64::MIN);
        for (value, integer) in [(0.0, 0), (-0.0, 0), (0.9, 0), (1.9, 1), (-1.9, -1)] {
            assert_eq!(super::matrix_integer(value), integer);
        }
        let exact_limit = 1_i64 << 53;
        let exact_float = crate::float::Float::scalbn(1.0_f64, 53);
        assert_eq!(super::matrix_float(exact_limit + 1), exact_float);
        assert_eq!(super::matrix_float(-exact_limit - 1), -exact_float);
        assert_eq!(super::matrix_float(exact_limit + 3), exact_float + 4.0);
        assert_eq!(super::matrix_float(-exact_limit - 3), -exact_float - 4.0);
    }

    #[test]
    fn matrix_integer_above_the_53_bit_significand() {
        // Given exact integers that need a left shift of 1, 2 and 9 bits, the value is kept.
        let two = |e: i32| crate::float::Float::scalbn(1.0_f64, e);
        assert_eq!(super::matrix_integer(two(53) + 2.0), (1_i64 << 53) + 2);
        assert_eq!(super::matrix_integer(-two(55)), -(1_i64 << 55));
        assert_eq!(super::matrix_integer(two(62) + two(61)), 3_i64 << 61);
    }

    #[test]
    fn known_points() {
        let r = reduce_tau(Complex::new(0.0_f64, 1.0)).unwrap();
        assert_eq!(
            (r.tau, r.a, r.b, r.c, r.d, r.eta_root),
            (Complex::new(0.0, 1.0), 1, 0, 0, 1, 0)
        );
        // tau + 1: eta(tau) = exp(-i pi / 12) eta(tau + 1), so r = 23.
        let r = reduce_tau(Complex::new(1.0_f32, 1.0)).unwrap();
        assert_eq!((r.a, r.b, r.c, r.d, r.eta_root), (1, -1, 0, 1, 23));
        let r = reduce_tau(Complex::new(7.25_f64, 0.5)).unwrap();
        assert_eq!(r.a * r.d - r.b * r.c, 1);
        assert!(r.tau.re.abs() <= 0.5 && r.tau.norm_sqr() >= 1.0 - 1e-15);
    }

    #[test]
    fn input_rules() {
        for bad in [
            Complex::new(0.3_f64, 0.0),
            Complex::new(0.3, -1.0),
            Complex::new(f64::NAN, 1.0),
            Complex::new(0.1, f64::INFINITY),
        ] {
            assert!(matches!(
                reduce_tau(bad),
                Err(Error::InvalidInput { name: "tau", .. })
            ));
        }
        assert!(matches!(
            reduce_tau(Complex::new(1e20_f64, 1.0)),
            Err(Error::Unsupported { name: "tau", .. })
        ));
        assert!(reduce_tau(Complex::new(0.3_f32, 1e-30)).is_err());
    }
}
