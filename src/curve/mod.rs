//! Elliptic curves `y^2 = x^3 + A x + B`: the exact invariants over the rationals, the
//! group law over a prime field, point counts, Frobenius traces and L-series sums.
//!
//! The functions use integers (`i64`, `u64`, with `u128` and `i128` for products) and `f64`
//! through `libm`. Nothing allocates: a function that needs memory takes it from the caller.
//! The code is not constant time: do not use it for cryptography.
//!
//! The short model cannot give the trace at `p = 2` and `p = 3`, nor at a prime that is bad
//! for the short model only (a prime where the short model is singular but the curve has good
//! reduction). The caller gives `a_p` at those primes (see [`l_coefficients`]).
//!
//! The units: `a_p` and counts are integers; the Sato and Tate angle is in radians; `s` is
//! a real number. The spec is `spec/curve.yaml`; the signatures and the accuracy are in
//! `docs/expansion/curves-over-prime-fields.md`.

mod arith;
mod count;
mod fp;
mod lseries;

pub use count::point_count_work_len;
pub use fp::{CurveFp, Point};
pub use lseries::{
    LValue, UncertainLValue, euler_factor, euler_factor_f32, euler_factor_ratio, euler_factor_u,
    frobenius_trace, l_coefficients, l_series, l_series_f32, l_series_ratio, l_series_u,
    l_value_at_1, sato_tate_angle, sato_tate_angle_f32,
};

use crate::error::Error;
use arith::{gcd, i128_to_f64};

/// Tells whether `n` is prime (Miller and Rabin with 12 fixed bases; exact for every `u64`).
/// Use it to choose the primes for [`CurveFp::new`].
///
/// # Usage
///
/// Use it to choose the primes for [`CurveFp::new`]. It is not constant time.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::is_prime;
/// assert!(is_prime(2_305_843_009_213_693_951));
/// assert!(!is_prime(3_215_031_751));
/// ```
///
/// # See also
///
/// [`CurveFp::new`]; [primality test](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test).
#[must_use]
pub fn is_prime(n: u64) -> bool {
    arith::is_prime(n)
}

/// An elliptic curve `y^2 = x^3 + A x + B` over the rational numbers with integer `A`, `B`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Curve {
    a: i64,
    b: i64,
    sum: i128,
}

impl Curve {
    /// Makes the curve `y^2 = x^3 + a x + b`; `4 a^3 + 27 b^2` must not be 0.
    /// Use it to get the exact discriminant and the `j`-invariant. The products are checked
    ///
    /// # Usage
    ///
    /// Use it to get the exact discriminant and the `j`-invariant. The products are checked
    /// in `i128`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] when the discriminant is 0; [`Error::NoValue`] when a product
    /// does not fit in `i128` (about `|a| > 2^40` or `|b| > 2^58`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::Curve;
    /// let c = Curve::new(-16, 16).unwrap();
    /// assert_eq!(c.discriminant(), 151_552);
    /// assert!(Curve::new(0, 0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Curve::discriminant`], [`CurveFp::new`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvenew`
    pub fn new(a: i64, b: i64) -> Result<Self, Error> {
        let overflow = Error::NoValue {
            reason: "4 a^3 + 27 b^2 does not fit in i128",
        };
        let a3 = i128::from(a)
            .checked_mul(i128::from(a))
            .and_then(|v| v.checked_mul(i128::from(a)))
            .and_then(|v| v.checked_mul(4))
            .ok_or(overflow)?;
        let b2 = i128::from(b)
            .checked_mul(i128::from(b))
            .and_then(|v| v.checked_mul(27))
            .ok_or(overflow)?;
        let sum = a3.checked_add(b2).ok_or(overflow)?;
        if sum == 0 {
            return Err(Error::InvalidInput {
                name: "a, b",
                reason: "the discriminant is 0",
            });
        }
        sum.checked_mul(-16).ok_or(overflow)?;
        Ok(Self { a, b, sum })
    }

    /// The discriminant `-16 (4 A^3 + 27 B^2)`, exact.
    /// Use it to find the primes of bad reduction of the short model.
    ///
    /// # Usage
    ///
    /// Use it to find the primes of bad reduction of the short model.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::Curve;
    /// assert_eq!(Curve::new(-16, 16).unwrap().discriminant(), 151_552);
    /// ```
    ///
    /// # See also
    ///
    /// [`Curve::j_invariant_fraction`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvediscriminant`
    #[must_use]
    pub fn discriminant(&self) -> i128 {
        self.sum * -16
    }

    /// The coefficients `(A, B)`.
    /// Use it to read back what [`Curve::new`] got.
    ///
    /// # Usage
    ///
    /// Use it to read back what [`Curve::new`] got.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::Curve;
    /// assert_eq!(Curve::new(-16, 16).unwrap().coefficients(), (-16, 16));
    /// ```
    ///
    /// # See also
    ///
    /// [`Curve::new`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvecoefficients`
    #[must_use]
    pub fn coefficients(&self) -> (i64, i64) {
        (self.a, self.b)
    }

    /// The `j`-invariant `1728 * 4 A^3 / (4 A^3 + 27 B^2)` as a reduced fraction
    /// `(numerator, denominator)` with a positive denominator.
    /// Use it when you need the exact value. A curve with `A = 0` has `j = 0`.
    ///
    /// # Usage
    ///
    /// Use it when you need the exact value. A curve with `A = 0` has `j = 0`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when `6912 A^3` does not fit in `i128`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::Curve;
    /// assert_eq!(Curve::new(-16, 16).unwrap().j_invariant_fraction().unwrap(), (110592, 37));
    /// ```
    ///
    /// # See also
    ///
    /// [`Curve::j_invariant`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvej_invariant_fraction`
    pub fn j_invariant_fraction(&self) -> Result<(i128, i128), Error> {
        let a3 = i128::from(self.a) * i128::from(self.a) * i128::from(self.a);
        let num = a3.checked_mul(6912).ok_or(Error::NoValue {
            reason: "1728 * 4 A^3 does not fit in i128",
        })?;
        let (mut num, mut den) = (num, self.sum);
        let g = i128::try_from(gcd(num.unsigned_abs(), den.unsigned_abs())).unwrap_or(1);
        num /= g;
        den /= g;
        if den < 0 {
            num = -num;
            den = -den;
        }
        Ok((num, den))
    }

    /// The `j`-invariant as `f64`.
    /// Use it for plots and for comparison. The fraction is exact; the quotient has a
    ///
    /// # Usage
    ///
    /// Use it for plots and for comparison. The fraction is exact; the quotient has a
    /// relative error of at most 2^-52 once the fraction is below 2^53.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] as [`Curve::j_invariant_fraction`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::curve::Curve;
    /// let j = Curve::new(0, 1).unwrap().j_invariant().unwrap();
    /// assert_eq!(j, 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Curve::j_invariant_fraction`].
    /// See also [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/curve.md#curvej_invariant`
    pub fn j_invariant(&self) -> Result<f64, Error> {
        let (n, d) = self.j_invariant_fraction()?;
        Ok(i128_to_f64(n) / i128_to_f64(d))
    }
}
