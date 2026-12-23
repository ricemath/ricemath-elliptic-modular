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

/// Computes the complete first-kind elliptic integral, which sets the period of a pendulum. Use it to calculate a full period rather than an arc ending at a supplied angle.
///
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
///
/// Reading aid: [Wikipedia: Arithmetic–geometric mean](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean).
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

/// Computes the complete second-kind elliptic integral, used to measure ellipse arcs. Use it when the integral covers a full quarter turn.
///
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
///
/// Reading aid: [Wikipedia: Arithmetic–geometric mean](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean).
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

// Expand the defining integral after u = A/(t+A). The coefficient of
// total degree n integrates to 1/(2n+1) for RF and 3/(2n+3) for RD.
fn symmetric_series<T: Float, const N: usize>(d: [T; N], rd: bool) -> T {
    let mut p = [T::ZERO; 6];
    p[0] = T::ONE;
    for (i, delta) in d.into_iter().enumerate() {
        let mut next = [T::ZERO; 6];
        let mut coefficient = T::ONE;
        for (k, degree) in (0..6).zip(0..6_u32) {
            for (out, input) in next.iter_mut().skip(k).zip(p) {
                *out = *out + input * coefficient;
            }
            let exponent = if i == 3 {
                1.0
            } else if rd && i == 2 && N == 3 {
                1.5
            } else {
                0.5
            };
            coefficient = coefficient * delta * T::from_f64(f64::from(degree) + exponent)
                / T::from_f64(f64::from(degree + 1));
        }
        p = next;
    }
    p.into_iter().zip(0..6_u32).fold(T::ZERO, |s, (c, n)| {
        s + c * T::from_f64(if rd { 3.0 } else { 1.0 })
            / T::from_f64(f64::from(2 * n + if rd { 3 } else { 1 }))
    })
}

fn symmetric<T: Float>(mut a: [T; 3], rd: bool) -> Result<T, Error> {
    let q = T::from_f64(0.25);
    let (mut sum, mut weight) = (T::ZERO, T::ONE);
    // Sixth-degree remainder is smaller than EPSILON^(3/2).
    let tolerance = T::EPSILON.sqrt().sqrt() * q;
    for _ in 0..1000 {
        let mean = a[0] / T::from_f64(3.0) + a[1] / T::from_f64(3.0) + a[2] / T::from_f64(3.0);
        let d = a.map(|v| (mean - v) / mean);
        if d.iter().all(|v| v.abs() <= tolerance) {
            let tail = symmetric_series(d, rd) / mean.sqrt();
            return value(if rd {
                T::from_f64(3.0) * sum + weight * (tail / mean)
            } else {
                tail
            });
        }
        let roots = a.map(Float::sqrt);
        let lambda4 =
            (roots[0] * q) * roots[1] + (roots[1] * q) * roots[2] + (roots[2] * q) * roots[0];
        if rd {
            sum = sum + (weight / roots[2]) * q / (a[2] * q + lambda4);
            weight = weight * q;
        }
        a = a.map(|v| v * q + lambda4);
    }
    Err(Error::NoConvergence {
        reason: "Carlson duplication after 1000 steps",
    })
}
fn check_carlson<T: Float>(a: [T; 3], rd: bool) -> Result<(), Error> {
    for (name, v) in ["x", "y", "z"].into_iter().zip(a) {
        check_finite(name, v)?;
        check_range(name, v, T::ZERO, T::MAX)?;
    }
    if a.iter().filter(|v| **v == T::ZERO).count() > 1 || (rd && a[2] == T::ZERO) {
        return Err(Error::InvalidInput {
            name: if rd && a[2] == T::ZERO { "z" } else { "x" },
            reason: "singular Carlson arguments",
        });
    }
    Ok(())
}

/// Computes Carlson RF, a symmetric form of the first-kind elliptic integral. Use it when the problem supplies three real arguments instead of an angle and a shape parameter.
///
/// Carlson's symmetric first-kind integral RF(x,y,z), by duplication.
/// # Usage
/// Pass finite nonnegative arguments, with at most one zero.
/// # Errors
/// Returns `InvalidInput` naming an invalid argument, `NoValue` on overflow,
/// or `NoConvergence` after 1000 steps.
/// # Examples
/// ```
/// assert_eq!(ricemath_elliptic_modular::complete::carlson_rf(1.0,1.0,1.0).unwrap(), 1.0);
/// ```
/// # See also
/// [`carlson_rd`], [`carlson_rc`].
///
/// Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
pub fn carlson_rf<T: Float>(x: T, y: T, z: T) -> Result<T, Error> {
    check_carlson([x, y, z], false)?;
    symmetric([x, y, z], false)
}
/// Computes Carlson RD, a second-kind elliptic integral with a distinguished third argument. Use it with Carlson RF to express other real elliptic integrals.
///
/// Carlson's symmetric second-kind integral RD(x,y,z), by duplication.
/// # Usage
/// Pass finite nonnegative arguments, at most one zero, and z > 0.
/// # Errors
/// Returns `InvalidInput` naming an invalid argument, `NoValue` on overflow,
/// or `NoConvergence` after 1000 steps.
/// # Examples
/// ```
/// assert_eq!(ricemath_elliptic_modular::complete::carlson_rd(1.0,1.0,1.0).unwrap(), 1.0);
/// ```
/// # See also
/// [`carlson_rf`], [`ellipe_incomplete`].
///
/// Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
pub fn carlson_rd<T: Float>(x: T, y: T, z: T) -> Result<T, Error> {
    check_carlson([x, y, z], true)?;
    symmetric([x, y, z], true)
}
/// Computes Carlson RC, the two-argument special case of the symmetric first-kind integral. Use it when two arguments of that three-argument form coincide.
///
/// Carlson's degenerate integral RC(x,y), including its real principal value.
/// # Usage
/// Pass finite x >= 0 and nonzero y; negative y selects the Cauchy principal value.
/// # Errors
/// Returns `InvalidInput` naming x or y, `NoValue` on overflow, or `NoConvergence`.
/// # Examples
/// ```
/// assert_eq!(ricemath_elliptic_modular::complete::carlson_rc(1.0,1.0).unwrap(), 1.0);
/// ```
/// # See also
/// [`carlson_rf`].
///
/// Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
pub fn carlson_rc<T: Float>(x: T, y: T) -> Result<T, Error> {
    check_finite("x", x)?;
    check_range("x", x, T::ZERO, T::MAX)?;
    check_finite("y", y)?;
    if y == T::ZERO {
        return Err(Error::InvalidInput {
            name: "y",
            reason: "must be nonzero",
        });
    }
    if y < T::ZERO {
        if x == T::ZERO {
            return Ok(T::ZERO);
        }
        let scale = if x.max(-y) > T::MAX * T::HALF {
            T::HALF
        } else {
            T::ONE
        };
        let d = x * scale - y * scale;
        return value((x.sqrt() / d.sqrt()) * carlson_rc(d, -y * scale)? * scale);
    }
    let (mut x, mut y) = (x, y);
    let q = T::from_f64(0.25);
    for _ in 0..1000 {
        let mean = x / T::from_f64(3.0) + (y / T::from_f64(3.0)) * T::TWO;
        let dx = (mean - x) / mean;
        let dy = (mean - y) / mean;
        if dx.abs().max(dy.abs()) <= T::EPSILON.sqrt().sqrt() * q {
            return value(symmetric_series([dx, dy, dy], false) / mean.sqrt());
        }
        let lambda4 = (x.sqrt() * T::HALF) * y.sqrt() + y * q;
        x = x * q + lambda4;
        y = y * q + lambda4;
    }
    Err(Error::NoConvergence {
        reason: "RC duplication after 1000 steps",
    })
}
fn incomplete<T: Float>(phi: T, m: T, second: bool) -> Result<T, Error> {
    check_finite("phi", phi)?;
    check_m(m)?;
    if m == T::ZERO {
        return Ok(phi);
    }
    let j = (phi / T::PI).round();
    let t = phi - j * T::PI;
    if m == T::ONE && !second && (j != T::ZERO || t.abs() >= T::FRAC_PI_2) {
        return Err(Error::NoValue {
            reason: "F crosses a singularity at m=1",
        });
    }
    let s = t.sin();
    if m == T::ONE && second {
        return value(s + T::TWO * j);
    }
    let c = t.cos();
    // This form retains 1-m near the endpoint without subtracting m*sin(t)^2.
    let y = if m > T::ZERO {
        (T::ONE - m) + m * c * c
    } else {
        T::ONE - m * s * s
    };
    let mut local = s * carlson_rf(c * c, y, T::ONE)?;
    if second {
        local = local - m * s * s * s * carlson_rd(c * c, y, T::ONE)? / T::from_f64(3.0);
    }
    if j == T::ZERO {
        return value(local);
    }
    value(local + T::TWO * j * if second { ellipe(m)? } else { ellipk(m)? })
}
/// Computes the first-kind elliptic integral up to a supplied angle. Use it to turn an angle into the argument of the Jacobi functions.
///
/// The real incomplete first-kind integral F(phi|m).
/// # Usage
/// Pass a finite amplitude phi in radians and a finite parameter m <= 1.
/// Amplitudes are reduced by multiples of pi, with complete periods restored.
/// # Errors
/// `InvalidInput` names phi or m. `NoValue` denotes a singularity at m=1 or overflow;
/// `NoConvergence` denotes a failed Carlson or AGM iteration.
/// # Examples
/// ```
/// assert_eq!(ricemath_elliptic_modular::complete::ellipf(0.5,0.0).unwrap(), 0.5);
/// ```
/// # See also
/// [`ellipk`], [`ellipe_incomplete`].
///
/// Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
pub fn ellipf<T: Float>(phi: T, m: T) -> Result<T, Error> {
    incomplete(phi, m, false)
}
/// Computes the second-kind elliptic integral up to a supplied angle. Use it for an ellipse arc that ends before or after a quarter turn.
///
/// The real incomplete second-kind integral E(phi|m).
/// # Usage
/// Pass a finite amplitude phi in radians and a finite parameter m <= 1.
/// Amplitudes are reduced by multiples of pi, with complete periods restored.
/// # Errors
/// `InvalidInput` names phi or m; `NoValue` denotes overflow;
/// `NoConvergence` denotes a failed Carlson or AGM iteration.
/// # Examples
/// ```
/// assert_eq!(ricemath_elliptic_modular::complete::ellipe_incomplete(0.5,0.0).unwrap(), 0.5);
/// ```
/// # See also
/// [`ellipe`], [`ellipf`].
///
/// Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
pub fn ellipe_incomplete<T: Float>(phi: T, m: T) -> Result<T, Error> {
    incomplete(phi, m, true)
}

/// Computes Carlson RJ, a symmetric form of the third-kind elliptic integral with a separate pole parameter. Use it to express third-kind integrals in terms of real arguments.
///
/// Carlson's symmetric third-kind integral RJ(x,y,z,p), by duplication.
/// # Usage
/// Pass finite nonnegative x,y,z with at most one zero, and finite p > 0.
/// # Errors
/// Returns `InvalidInput` naming the argument, `NoValue` on overflow, or `NoConvergence`.
/// # Examples
/// ```
/// assert_eq!(ricemath_elliptic_modular::complete::carlson_rj(1.0,1.0,1.0,1.0).unwrap(), 1.0);
/// ```
/// # See also
/// [`carlson_rd`], [`ellippi`].
///
/// Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
pub fn carlson_rj<T: Float>(x: T, y: T, z: T, p: T) -> Result<T, Error> {
    check_carlson([x, y, z], false)?;
    check_finite("p", p)?;
    if p <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "p",
            reason: "must be positive",
        });
    }
    let scale = x.max(y).max(z).max(p);
    let mut a = [x, y, z, p].map(|v| v / scale);
    let q = T::from_f64(0.25);
    let (mut sum, mut weight) = (T::ZERO, T::ONE);
    for _ in 0..1000 {
        let mean = a.into_iter().fold(T::ZERO, |s, v| s + v * q);
        let d = a.map(|v| (mean - v) / mean);
        if d.iter().all(|v| v.abs() <= T::EPSILON.sqrt().sqrt() * q) {
            return value(
                (T::from_f64(3.0) * sum + weight * symmetric_series(d, true) / mean.sqrt() / mean)
                    / scale.sqrt()
                    / scale,
            );
        }
        let [rx, ry, rz, rp] = a.map(Float::sqrt);
        let lambda = rx * ry + ry * rz + rz * rx;
        let alpha = a[3] * (rx + ry + rz) + rx * ry * rz;
        let beta_root = rp * (a[3] + lambda);
        sum = sum + weight * carlson_rc(alpha * alpha, beta_root * beta_root)?;
        weight = weight * q;
        a = a.map(|v| (v + lambda) * q);
    }
    Err(Error::NoConvergence {
        reason: "RJ duplication after 1000 steps",
    })
}
/// Computes Carlson RG, a symmetric form of the second-kind elliptic integral. Use it when no one of the three arguments should have a special role.
///
/// Carlson's symmetric second-kind integral RG(x,y,z).
/// # Usage
/// Pass three finite nonnegative arguments; zeros are allowed.
/// # Errors
/// Returns `InvalidInput` naming the argument, `NoValue` on overflow, or `NoConvergence`.
/// # Examples
/// ```
/// assert_eq!(ricemath_elliptic_modular::complete::carlson_rg(1.0,1.0,1.0).unwrap(), 1.0);
/// ```
/// # See also
/// [`carlson_rf`], [`carlson_rd`].
///
/// Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
pub fn carlson_rg<T: Float>(x: T, y: T, z: T) -> Result<T, Error> {
    for (name, v) in ["x", "y", "z"].into_iter().zip([x, y, z]) {
        check_finite(name, v)?;
        check_range(name, v, T::ZERO, T::MAX)?;
    }
    let mut a = [x, y, z];
    a.sort_unstable_by(|a, b| a.to_f64().total_cmp(&b.to_f64()));
    let [x, y, z] = a;
    if y == T::ZERO {
        return Ok(z.sqrt() * T::HALF);
    }
    let (x, y) = (x / z, y / z);
    if y == T::ZERO {
        return Ok(z.sqrt() * T::HALF);
    }
    value(
        (carlson_rf(x, y, T::ONE)?
            - (x - T::ONE) * (y - T::ONE) * carlson_rd(x, y, T::ONE)? / T::from_f64(3.0)
            + x.sqrt() * y.sqrt())
            * T::HALF
            * z.sqrt(),
    )
}
/// Computes the complete third-kind elliptic integral, which includes an extra denominator parameter. Use it when the integral spans a full quarter turn.
///
/// The complete real third-kind elliptic integral Pi(n|m).
/// # Usage
/// Pass finite n < 1 and m < 1, using the parameter m = k^2.
/// # Errors
/// Returns `InvalidInput` naming n or m, `NoValue` on overflow, or `NoConvergence`.
/// # Examples
/// ```
/// assert!(ricemath_elliptic_modular::complete::ellippi(0.5,0.5).unwrap() > 2.0);
/// ```
/// # See also
/// [`ellippi_incomplete`], [`ellipk`].
///
/// Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
pub fn ellippi<T: Float>(n: T, m: T) -> Result<T, Error> {
    check_finite("n", n)?;
    check_range("n", n, -T::MAX, T::ONE - T::EPSILON * T::HALF)?;
    check_m(m)?;
    if m == T::ONE {
        return Err(Error::InvalidInput {
            name: "m",
            reason: "must be less than one",
        });
    }
    value(
        carlson_rf(T::ZERO, T::ONE - m, T::ONE)?
            + n / T::from_f64(3.0) * carlson_rj(T::ZERO, T::ONE - m, T::ONE, T::ONE - n)?,
    )
}
/// Computes the third-kind elliptic integral up to a supplied angle, with an extra denominator parameter. Use it when the endpoint angle is part of your problem.
///
/// The real incomplete third-kind integral Pi(n;phi|m), with amplitude in radians.
/// # Usage
/// Pass finite n < 1, finite phi, and finite m <= 1.
/// # Errors
/// Returns `InvalidInput` naming the argument, `NoValue` at m=1 across pi/2 or
/// on overflow, or `NoConvergence`.
/// # Examples
/// ```
/// assert!(ricemath_elliptic_modular::complete::ellippi_incomplete(0.5,0.2,0.5).unwrap() > 0.2);
/// ```
/// # See also
/// [`ellippi`], [`ellipf`].
///
/// Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
pub fn ellippi_incomplete<T: Float>(n: T, phi: T, m: T) -> Result<T, Error> {
    check_finite("n", n)?;
    check_range("n", n, -T::MAX, T::ONE - T::EPSILON * T::HALF)?;
    check_finite("phi", phi)?;
    check_m(m)?;
    let j = (phi / T::PI).round();
    let t = phi - j * T::PI;
    if m == T::ONE && (j != T::ZERO || t.abs() >= T::FRAC_PI_2) {
        return Err(Error::NoValue {
            reason: "Pi crosses a singularity at m=1",
        });
    }
    let (s, c) = (t.sin(), t.cos());
    let y = if m > T::ZERO {
        (T::ONE - m) + m * c * c
    } else {
        T::ONE - m * s * s
    };
    let p = if n > T::ZERO {
        (T::ONE - n) + n * c * c
    } else {
        T::ONE - n * s * s
    };
    let local = s * carlson_rf(c * c, y, T::ONE)?
        + (n / T::from_f64(3.0)) * s * s * s * carlson_rj(c * c, y, T::ONE, p)?;
    value(if j == T::ZERO {
        local
    } else {
        local + T::TWO * j * ellippi(n, m)?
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
