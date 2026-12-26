//! A small complex number type for the functions of a complex argument.
//!
//! Design point C2 (`PLAN.md`). The type holds two values of a [`Float`] type. The
//! operations are the ones the functions need. Every transcendental operation goes through
//! the [`Float`] trait, so through `libm`. The division uses the scaled form of Smith, so a
//! quotient does not overflow before the result does.

use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// Constructs a complex number from its real and imaginary parts. Use it when both components are known.
    ///
    /// The number `re + i im`.
    /// # Usage
    /// Construct a value from its real and imaginary parts.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::new(2.0_f64, 3.0).im, 3.0);
    /// ```
    /// # See also
    /// [`Complex::from_real`].
    ///
    /// Use [`Complex::from_real`] to construct a value with no imaginary part.
    ///
    /// Reading aid: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexnew`
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// Constructs a complex number from a real value. Use it to pass real data to a function that expects complex input.
    ///
    /// The real number `re` (imaginary part 0).
    /// # Usage
    /// Construct a complex value with a zero imaginary part.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::from_real(2.0_f64).im, 0.0);
    /// ```
    /// # See also
    /// [`Complex::new`].
    ///
    /// Use [`Complex::new`] to supply both components.
    ///
    /// Reading aid: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexfrom_real`
    pub fn from_real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// Constructs complex zero, the value that leaves a sum unchanged. Use it to initialize a sum or specify a zero argument.
    ///
    /// 0.
    /// # Usage
    /// Construct the additive identity for the selected float type.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::<f64>::zero().re, 0.0);
    /// ```
    /// # See also
    /// [`Complex::one`].
    ///
    /// Use [`Complex::one`] to initialize a product instead.
    ///
    /// Reading aid: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexzero`
    pub fn zero() -> Self {
        Self::new(T::ZERO, T::ZERO)
    }

    /// Constructs complex one, the value that leaves a product unchanged. Use it to initialize a product.
    ///
    /// 1.
    /// # Usage
    /// Construct the multiplicative identity for the selected float type.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::<f64>::one().re, 1.0);
    /// ```
    /// # See also
    /// [`Complex::zero`].
    ///
    /// Use [`Complex::zero`] to initialize a sum instead.
    ///
    /// Reading aid: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexone`
    pub fn one() -> Self {
        Self::new(T::ONE, T::ZERO)
    }

    /// Constructs the imaginary unit, whose square is negative one. Use it to express a purely imaginary direction.
    ///
    /// The imaginary unit `i`.
    /// # Usage
    /// Construct the imaginary unit for the selected float type.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::<f64>::i().im, 1.0);
    /// ```
    /// # See also
    /// [`Complex::one`].
    ///
    /// Use [`Complex::new`] to construct other imaginary values.
    ///
    /// Reading aid: [Wikipedia: Imaginary unit](https://en.wikipedia.org/wiki/Imaginary_unit).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexi`
    pub fn i() -> Self {
        Self::new(T::ZERO, T::ONE)
    }

    /// Reflects a complex number across the real axis by reversing its imaginary part. Use it in formulas involving complex conjugates.
    ///
    /// The complex conjugate `re - i im`.
    /// # Usage
    /// Reverse the sign of the imaginary part.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::new(2.0_f64, 3.0).conj().im, -3.0);
    /// ```
    /// # See also
    /// [`Complex::norm_sqr`].
    ///
    /// Use [`Complex::norm_sqr`] to obtain the real product of a value and its conjugate.
    ///
    /// Reading aid: [Wikipedia: Complex conjugate](https://en.wikipedia.org/wiki/Complex_conjugate).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexconj`
    #[must_use]
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    /// Multiplies both parts of a complex number by a real value. Use it to change its size or reverse its direction.
    ///
    /// The number times the real number `k`.
    /// # Usage
    /// Multiply both components by a real scalar.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::new(2.0_f64, 3.0).scale(2.0).im, 6.0);
    /// ```
    /// # See also
    /// [`Complex::new`].
    ///
    /// Use [`Complex::abs`] to measure the size after scaling.
    ///
    /// Reading aid: [Wikipedia: Complex number](https://en.wikipedia.org/wiki/Complex_number).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexscale`
    #[must_use]
    pub fn scale(self, k: T) -> Self {
        Self::new(self.re * k, self.im * k)
    }

    /// Computes the squared distance of a complex number from zero. Use it when a formula needs the squared size and the components are small enough to square safely.
    ///
    /// `re^2 + im^2` (it can overflow; [`Complex::abs`] does not).
    /// # Usage
    /// Compute the squared modulus; large components can overflow.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::new(3.0_f64, 4.0).norm_sqr(), 25.0);
    /// ```
    /// # See also
    /// [`Complex::abs`].
    ///
    /// Use [`Complex::abs`] to measure distance without directly squaring the components.
    ///
    /// Reading aid: [Wikipedia: Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexnorm_sqr`
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// Computes the distance of a complex number from zero. Use it to measure size without directly squaring its components.
    ///
    /// The modulus `|z|` (libm `hypot`).
    /// # Usage
    /// Compute the modulus without squaring large components directly.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::new(3.0_f64, 4.0).abs(), 5.0);
    /// ```
    /// # See also
    /// [`Complex::norm_sqr`].
    ///
    /// Use [`Complex::norm_sqr`] to obtain the squared distance when that is what a formula needs.
    ///
    /// Reading aid: [Wikipedia: Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexabs`
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// Computes the angle of a complex number measured from the positive real axis. Use it when you need its direction in radians.
    ///
    /// The argument in `(-pi, pi]` (libm `atan2`).
    /// # Usage
    /// Compute the phase in radians with the signed-zero convention of atan2.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::from_real(1.0_f64).arg(), 0.0);
    /// ```
    /// # See also
    /// [`Complex::ln`].
    ///
    /// Use [`Complex::ln`] to combine this angle with the logarithm of the distance.
    ///
    /// Reading aid: [Wikipedia: Argument (complex analysis)](https://en.wikipedia.org/wiki/Argument_(complex_analysis)).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexarg`
    pub fn arg(self) -> T {
        self.im.atan2(self.re)
    }

    /// Checks whether both components are ordinary finite numbers. Use it to detect infinities and not-a-number values before a calculation.
    ///
    /// True when both parts are finite.
    /// # Usage
    /// Check both components before passing a value to a numerical function.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert!(Complex::new(2.0_f64, 3.0).is_finite());
    /// ```
    /// # See also
    /// [`Complex::new`].
    ///
    /// Use [`Complex::new`] to construct a value whose components you can check.
    ///
    /// Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexis_finite`
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }

    /// Computes the exponential of a complex number. Use it when the real part controls size and the imaginary part controls rotation.
    ///
    /// `e^z = e^re (cos im + i sin im)`.
    /// # Usage
    /// Compute the complex exponential; large real parts can overflow.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::<f64>::zero().exp(), Complex::one());
    /// ```
    /// # See also
    /// [`Complex::ln`].
    ///
    /// Use [`Complex::ln`] to recover a principal logarithm of a value.
    ///
    /// Reading aid: [Wikipedia: Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexexp`
    #[must_use]
    pub fn exp(self) -> Self {
        let e = self.re.exp();
        Self::new(e * self.im.cos(), e * self.im.sin())
    }

    /// Computes the principal natural logarithm of a complex number, choosing one angle for its imaginary part. Use it when a complex formula needs this branch of the logarithm.
    ///
    /// The principal logarithm `ln |z| + i arg z`.
    /// # Usage
    /// Compute the principal logarithm, with a cut on the negative real axis.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::<f64>::one().ln(), Complex::zero());
    /// ```
    /// # See also
    /// [`Complex::exp`].
    ///
    /// Use [`Complex::exp`] to map the logarithm back to its value.
    ///
    /// Reading aid: [Wikipedia: Complex logarithm](https://en.wikipedia.org/wiki/Complex_logarithm).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexln`
    #[must_use]
    pub fn ln(self) -> Self {
        Self::new(self.abs().ln(), self.arg())
    }

    /// Computes the principal complex square root, selecting the root with a nonnegative real part. Use it when a formula requires a consistent choice between the two square roots.
    ///
    /// The principal square root (real part at least 0; on the negative real axis the sign
    /// of the imaginary part follows the sign of `im`, so `-0.0` gives `-i sqrt(-re)`).
    /// # Usage
    /// Compute the principal square root, preserving the side of the branch cut.
    /// # Examples
    /// ```
    /// use ricemath_elliptic_modular::Complex;
    /// assert_eq!(Complex::from_real(4.0_f64).sqrt(), Complex::from_real(2.0));
    /// ```
    /// # See also
    /// [`Complex::ln`].
    ///
    /// Use [`Complex::arg`] to inspect the angle that determines the root direction.
    ///
    /// Reading aid: [Wikipedia: Square root](https://en.wikipedia.org/wiki/Square_root).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complexsqrt`
    #[must_use]
    pub fn sqrt(self) -> Self {
        if self.re == T::ZERO && self.im == T::ZERO {
            return Self::new(T::ZERO, self.im);
        }
        let r = self.abs();
        if self.re >= T::ZERO {
            let t = ((r + self.re) * T::HALF).sqrt();
            Self::new(t, self.im / (t + t))
        } else {
            let t = ((r - self.re) * T::HALF).sqrt();
            let neg =
                self.im < T::ZERO || (self.im == T::ZERO && self.im.to_f64().is_sign_negative());
            Self::new(self.im.abs() / (t + t), if neg { -t } else { t })
        }
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}

impl<T: Float> Div for Complex<T> {
    type Output = Self;
    /// Smith's scaled division.
    fn div(self, o: Self) -> Self {
        if o.re.abs() >= o.im.abs() {
            let r = o.im / o.re;
            let d = o.re + o.im * r;
            Self::new((self.re + self.im * r) / d, (self.im - self.re * r) / d)
        } else {
            let r = o.re / o.im;
            let d = o.re * r + o.im;
            Self::new((self.re * r + self.im) / d, (self.im * r - self.re) / d)
        }
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;
    use crate::float::Float;

    fn close(a: Complex<f64>, b: Complex<f64>, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    #[test]
    fn arithmetic() {
        let a = Complex::new(1.0_f64, 2.0);
        let b = Complex::new(3.0_f64, -4.0);
        assert_eq!(a + b, Complex::new(4.0, -2.0));
        assert_eq!(a - b, Complex::new(-2.0, 6.0));
        assert_eq!(a * b, Complex::new(11.0, 2.0));
        assert!(close(a / b, Complex::new(-0.2, 0.4), 4e-16));
        assert!(close(
            Complex::new(1.0, 1.0) / Complex::new(1e-300, 1e300),
            Complex::new(1e-300, -1e-300),
            4e-16
        ));
        assert_eq!(-a, Complex::new(-1.0, -2.0));
        assert_eq!(a.conj(), Complex::new(1.0, -2.0));
        assert_eq!(a.scale(2.0), Complex::new(2.0, 4.0));
        assert_eq!(b.norm_sqr(), 25.0);
        assert_eq!(b.abs(), 5.0);
        assert_eq!(Complex::<f32>::i() * Complex::i(), -Complex::one());
        assert_eq!(Complex::from_real(2.0_f32), Complex::new(2.0, 0.0));
        assert_eq!(Complex::<f64>::zero(), Complex::new(0.0, 0.0));
        assert!(!Complex::new(f64::NAN, 0.0).is_finite());
        assert!(a.is_finite());
    }

    #[test]
    fn exp_ln_sqrt() {
        let pi = <f64 as Float>::PI;
        assert!(close(
            Complex::new(0.0, pi).exp(),
            Complex::new(-1.0, 0.0),
            4e-16
        ));
        assert!(close(
            Complex::new(-1.0_f64, 0.0).ln(),
            Complex::new(0.0, pi),
            4e-16
        ));
        assert_eq!(Complex::new(0.0_f64, 2.0).arg(), pi / 2.0);
        let z = Complex::new(-3.0_f64, 4.0);
        assert!(close(z.sqrt(), Complex::new(1.0, 2.0), 4e-16));
        assert!(close(
            Complex::new(3.0_f64, -4.0).sqrt(),
            Complex::new(2.0, -1.0),
            4e-16
        ));
        assert_eq!(Complex::new(-4.0_f64, 0.0).sqrt(), Complex::new(0.0, 2.0));
        assert_eq!(Complex::new(-4.0_f64, -0.0).sqrt(), Complex::new(0.0, -2.0));
        assert_eq!(Complex::new(0.0_f32, 0.0).sqrt(), Complex::new(0.0, 0.0));
        let w = Complex::new(0.3_f64, -1.7);
        assert!(close(w.ln().exp(), w, 8e-16));
        assert!(close(w.sqrt() * w.sqrt(), w, 8e-16));
    }
}
