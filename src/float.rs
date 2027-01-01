//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// ```compile_fail
/// use ricemath_elliptic_modular::Float;
/// #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
/// struct Mine(f64);
/// impl Float for Mine {}
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// pi / 2.
    const FRAC_PI_2: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// Converts a double-precision value to the selected floating-point type. Use it to supply constants in generic numerical code.
    ///
    /// The value nearest to `v`.
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::to_f64`] to convert back to double precision.
    ///
    /// Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn from_f64(v: f64) -> Self;
    /// Converts a value to double precision. Use it to inspect or report a result from generic numerical code.
    ///
    /// The value as `f64` (exact).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::from_f64`] to convert a double-precision input to the selected type.
    ///
    /// Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn to_f64(self) -> f64;
    /// Computes the distance of a real number from zero. Use it to compare magnitudes without their signs.
    ///
    /// The absolute value.
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::max`] to choose the larger of two magnitudes.
    ///
    /// Reading aid: [Wikipedia: Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    #[must_use]
    fn abs(self) -> Self;
    /// Selects the smaller of two real values. Use it to enforce an upper bound.
    ///
    /// The smaller of two values (`other` when `self` is NaN).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::max`] to enforce a lower bound.
    ///
    /// Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// Selects the larger of two real values. Use it to enforce a lower bound.
    ///
    /// The larger of two values (`other` when `self` is NaN).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::min`] to enforce an upper bound.
    ///
    /// Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// Computes the nonnegative square root of a real value. Use it to undo squaring for a nonnegative input.
    ///
    /// The square root (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::hypot`] to find a length from two components without squaring them directly.
    ///
    /// Reading aid: [Wikipedia: Square root](https://en.wikipedia.org/wiki/Square_root).
    #[must_use]
    fn sqrt(self) -> Self;
    /// Computes the exponential with base e. Use it for exponential growth or decay.
    ///
    /// `e` raised to the power `self` (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::ln`] to undo the exponential for a positive finite value.
    ///
    /// Reading aid: [Wikipedia: Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    #[must_use]
    fn exp(self) -> Self;
    /// Computes the natural logarithm, the inverse of the exponential for positive real values. Use it to turn products into sums.
    ///
    /// The natural logarithm (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::exp`] to turn the logarithm back into a value.
    ///
    /// Reading aid: [Wikipedia: Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    #[must_use]
    fn ln(self) -> Self;
    /// Computes the sine of an angle in radians. Use it for the vertical component of a unit-circle direction.
    ///
    /// The sine (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::cos`] to obtain the horizontal component.
    ///
    /// Reading aid: [Wikipedia: Trigonometric functions](https://en.wikipedia.org/wiki/Trigonometric_functions).
    #[must_use]
    fn sin(self) -> Self;
    /// Computes the cosine of an angle in radians. Use it for the horizontal component of a unit-circle direction.
    ///
    /// The cosine (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::sin`] to obtain the vertical component.
    ///
    /// Reading aid: [Wikipedia: Trigonometric functions](https://en.wikipedia.org/wiki/Trigonometric_functions).
    #[must_use]
    fn cos(self) -> Self;
    /// Computes the hyperbolic sine, the difference of two opposite exponentials divided by two. Use it in hyperbolic-function formulas.
    ///
    /// The hyperbolic sine (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::cosh`] to obtain the matching hyperbolic cosine.
    ///
    /// Reading aid: [Wikipedia: Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions).
    #[must_use]
    fn sinh(self) -> Self;
    /// Computes the hyperbolic cosine, the sum of two opposite exponentials divided by two. Use it in hyperbolic-function formulas.
    ///
    /// The hyperbolic cosine (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::sinh`] to obtain the matching hyperbolic sine.
    ///
    /// Reading aid: [Wikipedia: Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions).
    #[must_use]
    fn cosh(self) -> Self;
    /// Computes the hyperbolic tangent, the ratio of hyperbolic sine to hyperbolic cosine. Use it for a bounded version of exponential growth.
    ///
    /// The hyperbolic tangent (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::sinh`] to obtain the numerator of that ratio.
    ///
    /// Reading aid: [Wikipedia: Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions).
    #[must_use]
    fn tanh(self) -> Self;
    /// Computes the principal angle whose sine is the input. Use it to recover an angle in radians from a sine value.
    ///
    /// The inverse sine (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::sin`] to evaluate the sine of the recovered angle.
    ///
    /// Reading aid: [Wikipedia: Inverse trigonometric functions](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
    #[must_use]
    fn asin(self) -> Self;
    /// Computes the principal angle whose tangent is the input. Use it to recover an angle in radians from a slope.
    ///
    /// The inverse tangent (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::atan2`] to also distinguish opposite directions.
    ///
    /// Reading aid: [Wikipedia: Inverse trigonometric functions](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
    #[must_use]
    fn atan(self) -> Self;
    /// Computes the angle of a point using both coordinates to select its direction. Use it when a slope alone would lose the quadrant.
    ///
    /// The angle of the point `(other, self)`: `atan2(self, other)` (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::hypot`] to obtain the distance of the same point from zero.
    ///
    /// Reading aid: [Wikipedia: Atan2](https://en.wikipedia.org/wiki/Atan2).
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// Computes the length of a vector from two real components. Use it to avoid overflow from directly squaring large components.
    ///
    /// `sqrt(self^2 + other^2)` with no overflow of the squares (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::sqrt`] to take the root of an already available squared length.
    ///
    /// Reading aid: [Wikipedia: Hypot](https://en.wikipedia.org/wiki/Hypot).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// Rounds downward to an integer-valued real number. Use it to find the lower integer boundary.
    ///
    /// The largest integer value not greater than `self` (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::round`] to choose the nearest integer instead.
    ///
    /// Reading aid: [Wikipedia: Floor and ceiling functions](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions).
    #[must_use]
    fn floor(self) -> Self;
    /// Rounds to the nearest integer-valued real number, sending halfway cases away from zero. Use it to select the closest integer shift.
    ///
    /// The nearest integer value, half-way cases away from 0 (libm).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::floor`] to round downward instead.
    ///
    /// Reading aid: [Wikipedia: Rounding](https://en.wikipedia.org/wiki/Rounding).
    #[must_use]
    fn round(self) -> Self;
    /// Multiplies and adds with one final rounding. Use it when rounding the intermediate product could lose needed digits.
    ///
    /// `self * a + b` with one rounding (libm `fma`).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::scalbn`] to scale by an integer power of two.
    ///
    /// Reading aid: [Wikipedia: Multiply–accumulate operation](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation).
    #[must_use]
    fn mul_add(self, a: Self, b: Self) -> Self;
    /// Scales a value by an integer power of two. Use it to change the binary exponent without forming that power separately.
    ///
    /// `self * 2^n`, exact when the result is a normal value (libm `scalbn`).
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::mul_add`] to combine multiplication and addition with one rounding.
    ///
    /// Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    #[must_use]
    fn scalbn(self, n: i32) -> Self;
    /// Checks whether a value is not a number, the floating-point marker for an undefined numerical result. Use it to detect that marker before comparisons.
    ///
    /// True for NaN.
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::is_finite`] to also reject infinite values.
    ///
    /// Reading aid: [Wikipedia: NaN](https://en.wikipedia.org/wiki/NaN).
    fn is_nan(self) -> bool;
    /// Checks whether a value is neither infinite nor not a number. Use it to validate real inputs before a numerical calculation.
    ///
    /// True when the value is neither infinite nor NaN.
    ///
    /// # See also
    ///
    ///
    /// Use [`Self::is_nan`] to distinguish the not-a-number case.
    ///
    /// Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $pi:expr, $from_f64:path, $to_f64:path, $sqrt:path, $exp:path, $ln:path,
     $sin:path, $cos:path, $sinh:path, $cosh:path, $tanh:path, $asin:path, $atan:path,
     $atan2:path, $hypot:path, $floor:path, $round:path, $fma:path, $scalbn:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const FRAC_PI_2: Self = $pi / 2.0;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const MAX: Self = <$t>::MAX;
            const EPSILON: Self = <$t>::EPSILON;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from_f64(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to_f64(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn sinh(self) -> Self {
                $sinh(self)
            }
            #[inline]
            fn cosh(self) -> Self {
                $cosh(self)
            }
            #[inline]
            fn tanh(self) -> Self {
                $tanh(self)
            }
            #[inline]
            fn asin(self) -> Self {
                $asin(self)
            }
            #[inline]
            fn atan(self) -> Self {
                $atan(self)
            }
            #[inline]
            fn atan2(self, other: Self) -> Self {
                $atan2(self, other)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn round(self) -> Self {
                $round(self)
            }
            #[inline]
            fn mul_add(self, a: Self, b: Self) -> Self {
                $fma(self, a, b)
            }
            #[inline]
            fn scalbn(self, n: i32) -> Self {
                $scalbn(self, n)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

#[inline]
fn f64_from_f64(v: f64) -> f64 {
    v
}

#[inline]
fn f64_to_f64(v: f64) -> f64 {
    v
}

#[inline]
fn f32_from_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = if v.is_sign_negative() { 1_u32 << 31 } else { 0 };
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = if exponent == 0x7ff && fraction != 0 {
        // Preserve the payload's high bits and quiet a signaling NaN.
        0x7fc0_0000 | u32::try_from(fraction >> 29).unwrap_or(0)
    } else if exponent >= 1151 {
        0x7f80_0000 // Infinity, including overflow of a finite value.
    } else if exponent < 873 {
        0 // Smaller than half the least f32 subnormal.
    } else {
        let significand = fraction | (1_u64 << 52);
        let shift = if exponent < 897 { 926 - exponent } else { 29 };
        let retained = significand >> shift;
        let remainder = significand & ((1_u64 << shift) - 1);
        let halfway = 1_u64 << (shift - 1);
        // Round to nearest, ties to even, including subnormal and overflow boundaries.
        let rounded = retained
            + u64::from(remainder > halfway || (remainder == halfway && retained & 1 != 0));
        let biased = if exponent < 897 {
            0
        } else {
            (exponent - 897) << 23
        };
        // The packed magnitude is at most the f32 infinity encoding.
        u32::try_from(biased + rounded).unwrap_or(0)
    };
    f32::from_bits(sign | magnitude)
}

#[inline]
fn f32_to_f64(v: f32) -> f64 {
    f64::from(v)
}

impl_float!(
    f32,
    u32,
    core::f32::consts::PI,
    f32_from_f64,
    f32_to_f64,
    libm::sqrtf,
    libm::expf,
    libm::logf,
    libm::sinf,
    libm::cosf,
    libm::sinhf,
    libm::coshf,
    libm::tanhf,
    libm::asinf,
    libm::atanf,
    libm::atan2f,
    libm::hypotf,
    libm::floorf,
    libm::roundf,
    libm::fmaf,
    libm::scalbnf
);
impl_float!(
    f64,
    u64,
    core::f64::consts::PI,
    f64_from_f64,
    f64_to_f64,
    libm::sqrt,
    libm::exp,
    libm::log,
    libm::sin,
    libm::cos,
    libm::sinh,
    libm::cosh,
    libm::tanh,
    libm::asin,
    libm::atan,
    libm::atan2,
    libm::hypot,
    libm::floor,
    libm::round,
    libm::fma,
    libm::scalbn
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::sinh(0.0_f64), 0.0);
        assert_eq!(Float::cosh(0.0_f32), 1.0);
        assert_eq!(Float::tanh(0.0_f64), 0.0);
        assert_eq!(Float::asin(1.0_f64), core::f64::consts::FRAC_PI_2);
        assert_eq!(Float::atan(0.0_f32), 0.0);
        assert_eq!(Float::atan2(1.0_f64, 0.0), core::f64::consts::FRAC_PI_2);
        assert_eq!(Float::hypot(3.0_f32, 4.0), 5.0);
        assert_eq!(Float::floor(-0.5_f64), -1.0);
        assert_eq!(Float::round(0.5_f64), 1.0);
        assert_eq!(Float::round(-2.5_f32), -3.0);
        assert_eq!(Float::mul_add(2.0_f64, 3.0, 1.0), 7.0);
        assert_eq!(Float::scalbn(3.0_f32, 4), 48.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn fma_has_one_rounding() {
        // (1 + 2^-30)^2 - 1 = 2^-29 + 2^-60: the plain product loses the 2^-60 term.
        let p = |n: i32| Float::scalbn(1.0_f64, n);
        let a = 1.0 + p(-30);
        assert_eq!(Float::mul_add(a, a, -1.0), p(-29) + p(-60));
        assert_eq!(a * a - 1.0, p(-29));
    }

    #[test]
    fn narrowing_roundtrips_and_ties() {
        // Given finite f32 values across every exponent, widening then narrowing is exact.
        // Midpoints between neighbors round to the value with an even low bit.
        for sign in [0, 1_u32 << 31] {
            for exponent in 0..255_u32 {
                for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
                    let bits = sign | (exponent << 23) | fraction;
                    let value = f32::from_bits(bits);
                    assert_eq!(super::f32_from_f64(f64::from(value)).to_bits(), bits);
                    if exponent == 254 && fraction == 0x007f_ffff {
                        continue;
                    }
                    let next = f32::from_bits(bits + 1);
                    let midpoint = f64::midpoint(f64::from(value), f64::from(next));
                    let even = bits + (bits & 1);
                    assert_eq!(super::f32_from_f64(midpoint).to_bits(), even);
                    let gap = Float::abs(f64::from(next) - f64::from(value));
                    let direction = if sign == 0 { 1.0 } else { -1.0 };
                    assert_eq!(
                        super::f32_from_f64(midpoint - direction * gap * 0.25).to_bits(),
                        bits
                    );
                    assert_eq!(
                        super::f32_from_f64(midpoint + direction * gap * 0.25).to_bits(),
                        bits + 1
                    );
                }
            }
        }
    }

    #[test]
    fn narrowing_extremes_and_nan_payloads() {
        // Given extreme inputs, narrowing preserves signs, infinity, and NaN payload bits.
        for sign in [0, 1_u64 << 63] {
            let negative = sign != 0;
            for value in [f64::MAX, f64::INFINITY] {
                let narrowed = super::f32_from_f64(f64::from_bits(value.to_bits() | sign));
                assert!(narrowed.is_infinite());
                assert_eq!(narrowed.is_sign_negative(), negative);
            }
            let tiny = super::f32_from_f64(f64::from_bits(1 | sign));
            assert_eq!(tiny.to_bits(), if negative { 1 << 31 } else { 0 });
            for payload in [1, 1 << 28, 1 << 29, (1_u64 << 52) - 1] {
                let nan = f64::from_bits(sign | 0x7ff0_0000_0000_0000 | payload);
                let narrowed = super::f32_from_f64(nan);
                assert!(narrowed.is_nan());
                assert_eq!(narrowed.is_sign_negative(), negative);
                let expected = u32::try_from(payload >> 29).unwrap() | 0x0040_0000;
                assert_eq!(narrowed.to_bits() & 0x007f_ffff, expected);
            }
        }
        let overflow_midpoint = Float::scalbn(1.0_f64, 128) - Float::scalbn(1.0_f64, 103);
        assert!(super::f32_from_f64(overflow_midpoint).is_infinite());
        assert_eq!(
            super::f32_from_f64(overflow_midpoint - Float::scalbn(1.0_f64, 102)),
            f32::MAX
        );
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert!(Float::is_finite(<f64 as Float>::MAX));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            <f64 as Float>::PI.to_bits(),
            core::f64::consts::PI.to_bits()
        );
        assert_eq!(
            <f32 as Float>::FRAC_PI_2.to_bits(),
            core::f32::consts::FRAC_PI_2.to_bits()
        );
        assert_eq!(Float::min(1.0_f64, 2.0), 1.0);
        assert_eq!(Float::max(1.0_f32, 2.0), 2.0);
    }
}
