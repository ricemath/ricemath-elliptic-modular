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
///
/// # References
///
/// - Method: `docs/methods/complete.md#ellipk`
/// - `dlmf` (formula), locator: Eqs. 19.2.8, 19.8.5, <https://dlmf.nist.gov/19.8#E5>; read directly.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#ellipe`
/// - `dlmf` (formula), locator: Eq. 19.8.6, <https://dlmf.nist.gov/19.8#E6>; read directly.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#carlson_rf`
/// - `dlmf` (formula), locator: Eq. 19.16.1 (duplication and series: Eqs. 19.36.1, 19.36.2), <https://dlmf.nist.gov/19.16#E1>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#carlson_rd`
/// - `dlmf` (formula), locator: Eq. 19.16.5, <https://dlmf.nist.gov/19.16#E5>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#carlson_rc`
/// - `dlmf` (formula), locator: Eq. 19.16.6 and Eqs. 19.2.17 to 19.2.20, <https://dlmf.nist.gov/19.2>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#ellipf`
/// - `dlmf` (formula), locator: Eqs. 19.2.4, 19.2.5, 19.2.10, 19.25.5, 19.25.9, <https://dlmf.nist.gov/19.25>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#ellipe_incomplete`
/// - `dlmf` (formula), locator: Eqs. 19.2.4, 19.2.5, 19.2.10, 19.25.5, 19.25.9, <https://dlmf.nist.gov/19.25>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#carlson_rj`
/// - `dlmf` (formula), locator: Eq. 19.16.2, <https://dlmf.nist.gov/19.16#E2>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#carlson_rg`
/// - `dlmf` (formula), locator: Eq. `19.16.2_5`, <https://dlmf.nist.gov/19.16>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#ellippi`
/// - `dlmf` (formula), locator: Eqs. 19.2.7, 19.2.8, 19.25.14, <https://dlmf.nist.gov/19.25#E14>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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
///
/// # References
///
/// - Method: `docs/methods/complete.md#ellippi_incomplete`
/// - `dlmf` (formula), locator: Eqs. 19.2.7, 19.2.8, 19.25.14, <https://dlmf.nist.gov/19.25#E14>; read directly.
/// - `carlson1995` (see-also), locator: missing; not read yet.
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

// ---------------------------------------------------------------------------
// Uncertain forms (`_u` and `_propagate`). The value is the plain result; the
// derivatives are exact (series, Carlson forms and closed forms), computed in f64.
// ---------------------------------------------------------------------------

use crate::uncertain::{
    Measured, Propagated, Seam, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    as_f64, check_correlation, propagate_std_dev, require_slope, round_once, seam,
};

/// Rounding floor of a seam step: below this the step is rounding noise, not a step.
fn step_floor(v: f64) -> f64 {
    64.0 * f64::EPSILON * (1.0 + libm::fabs(v))
}

/// Series `(dK/dm, dE/dm)` for small `|m|`, and the closed forms elsewhere.
/// `m = 1` gives `(+inf, -inf)`.
pub(crate) fn complete_deriv(m: f64) -> (f64, f64) {
    if m >= 1.0 {
        return (f64::INFINITY, f64::NEG_INFINITY);
    }
    if libm::fabs(m) < 0.25 {
        let (mut c, mut mp, mut dk, mut de) = (1.0_f64, 1.0_f64, 0.0_f64, 0.0_f64);
        for n in 1..60_u32 {
            let nf = f64::from(n);
            c *= (2.0 * nf - 1.0) / (2.0 * nf);
            let term = nf * c * c * mp;
            dk += term;
            de += term / (1.0 - 2.0 * nf);
            mp *= m;
        }
        return (
            dk * core::f64::consts::FRAC_PI_2,
            de * core::f64::consts::FRAC_PI_2,
        );
    }
    match (ellipk(m), ellipe(m)) {
        (Ok(k), Ok(e)) => (
            (e - (1.0 - m) * k) / (2.0 * m * (1.0 - m)),
            (e - k) / (2.0 * m),
        ),
        _ => (f64::NAN, f64::NAN),
    }
}

/// Splits `phi` into `j` periods and the rest `t`, as the plain code does.
fn reduce_phi(phi: f64) -> (f64, f64) {
    let j = libm::round(phi / core::f64::consts::PI);
    (j, phi - j * core::f64::consts::PI)
}

/// Partial derivatives `[phi, m]` of F (`second = false`) or E (`second = true`).
pub(crate) fn incomplete_grad(phi: f64, m: f64, second: bool) -> [f64; 2] {
    let (j, t) = reduce_phi(phi);
    let (s, c) = (libm::sin(t), libm::cos(t));
    let y = if m > 0.0 {
        (1.0 - m) + m * c * c
    } else {
        1.0 - m * s * s
    };
    let delta = libm::sqrt(y);
    let nan = f64::NAN;
    let dm_local = if second {
        -s * s * s / 6.0 * carlson_rd(c * c, y, 1.0_f64).unwrap_or(nan)
    } else {
        s * s * s / 6.0 * carlson_rd(c * c, 1.0, y).unwrap_or(nan)
    };
    let (dk, de) = complete_deriv(m);
    let dm = if j == 0.0 {
        dm_local
    } else {
        dm_local + 2.0 * j * if second { de } else { dk }
    };
    [if second { delta } else { 1.0 / delta }, dm]
}

/// Reads `a[i]`; 0 outside the array (the callers stay inside).
fn pick<T: Copy, const N: usize>(a: &[T; N], i: usize, d: T) -> T {
    a.get(i).copied().unwrap_or(d)
}

/// Writes `a[i]`; nothing outside the array.
fn store<const N: usize>(a: &mut [f64; N], i: usize, v: f64) {
    if let Some(x) = a.get_mut(i) {
        *x = v;
    }
}

/// Integral of `f` on `[a, b]` by Romberg extrapolation (smooth integrands).
fn romberg(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let mut prev = [0.0_f64; 14];
    let mut h = b - a;
    store(&mut prev, 0, 0.5 * h * (f(a) + f(b)));
    let mut last = pick(&prev, 0, 0.0);
    for i in 1..14_usize {
        h *= 0.5;
        let mut sum = 0.0;
        let mut k = 1_u32;
        while k < (1_u32 << i) {
            sum += f(a + f64::from(k) * h);
            k += 2;
        }
        let mut cur = [0.0_f64; 14];
        store(&mut cur, 0, 0.5 * pick(&prev, 0, 0.0) + h * sum);
        let mut p = 1.0_f64;
        for jx in 1..=i {
            p *= 4.0;
            let (c0, c1, p1) = (
                pick(&cur, jx - 1, 0.0),
                pick(&cur, jx - 1, 0.0),
                pick(&prev, jx - 1, 0.0),
            );
            store(&mut cur, jx, c0 + (c1 - p1) / (p - 1.0));
        }
        let now = pick(&cur, i, 0.0);
        if i > 3 && libm::fabs(now - last) <= 1e-14 * libm::fabs(now) {
            return now;
        }
        last = now;
        prev = cur;
    }
    last
}

/// Partial derivatives `(dPi/dn, dPi/dm)` of the integral from 0 to `t`
/// (`complete`: to pi/2), from the closed form, or by quadrature of the exact
/// derivative integrand where the closed form divides by a small number.
fn pi_part(n: f64, t: f64, m: f64, complete: bool) -> (f64, f64) {
    let (s, c) = if complete {
        (1.0, 0.0)
    } else {
        (libm::sin(t), libm::cos(t))
    };
    let y = if m > 0.0 {
        (1.0 - m) + m * c * c
    } else {
        1.0 - m * s * s
    };
    let delta = libm::sqrt(y);
    let d = 1.0 - n * s * s;
    let vals = if complete {
        match (ellipk(m), ellipe(m), ellippi(n, m)) {
            (Ok(k), Ok(e), Ok(p)) => Some((k, e, p)),
            _ => None,
        }
    } else {
        match (
            ellipf(t, m),
            ellipe_incomplete(t, m),
            ellippi_incomplete(n, t, m),
        ) {
            (Ok(k), Ok(e), Ok(p)) => Some((k, e, p)),
            _ => None,
        }
    };
    let Some((f, e, p)) = vals else {
        return (f64::NAN, f64::NAN);
    };
    let near_n = libm::fabs(n - m) <= 1e-2;
    let closed_n = libm::fabs(n) > 1e-2 && !near_n;
    let closed_m = !near_n && (complete || libm::fabs(1.0 - m) > 1e-3);
    let upper = if complete {
        core::f64::consts::FRAC_PI_2
    } else {
        t
    };
    let dn = if closed_n {
        (e + (m - n) * f / n + (n * n - m) * p / n - n * s * c * delta / d)
            / (2.0 * (m - n) * (n - 1.0))
    } else {
        romberg(
            &|th: f64| {
                let sn = libm::sin(th);
                let dd = 1.0 - n * sn * sn;
                sn * sn / (dd * dd * libm::sqrt(1.0 - m * sn * sn))
            },
            0.0,
            upper,
        )
    };
    let dm = if closed_m {
        (e / (m - 1.0) + p - m * s * c / ((m - 1.0) * delta)) / (2.0 * (n - m))
    } else {
        romberg(
            &|th: f64| {
                let sn = libm::sin(th);
                let dd = 1.0 - n * sn * sn;
                let de = 1.0 - m * sn * sn;
                0.5 * sn * sn / (dd * de * libm::sqrt(de))
            },
            0.0,
            upper,
        )
    };
    (dn, dm)
}

/// Partial derivatives `[n, phi, m]` of the incomplete third-kind integral.
fn pi_incomplete_grad(n: f64, phi: f64, m: f64) -> [f64; 3] {
    let (j, t) = reduce_phi(phi);
    let s = libm::sin(t);
    let d = 1.0 - n * s * s;
    let delta = libm::sqrt(1.0 - m * s * s);
    let (mut dn, mut dm) = pi_part(n, t, m, false);
    if j != 0.0 {
        let (cn, cm) = pi_part(n, 0.0, m, true);
        dn += 2.0 * j * cn;
        dm += 2.0 * j * cm;
    }
    [dn, 1.0 / (d * delta), dm]
}

/// A seam step to report: the input that decides the branch and the step of the value.
type SeamStep = Option<(&'static str, f64)>;

/// Distance from `phi` to the nearest `pi/2 + k pi` and that point.
fn phi_seam_point(phi: f64) -> (f64, f64) {
    let pi = core::f64::consts::PI;
    let p0 =
        core::f64::consts::FRAC_PI_2 + libm::round((phi - core::f64::consts::FRAC_PI_2) / pi) * pi;
    (p0, libm::fabs(phi - p0))
}

/// Step of the value across `phi = pi/2 + k pi`: the two sides of the formula
/// (value and slope) are compared at 1e-5 from the seam.
fn phi_step(
    phi: f64,
    sd: f64,
    value: &dyn Fn(f64) -> Option<f64>,
    slope: &dyn Fn(f64) -> f64,
) -> SeamStep {
    let (p0, dist) = phi_seam_point(phi);
    if !(sd > 0.0 && dist <= 2.0 * sd) {
        return None;
    }
    let h = 1e-5;
    let s = match (value(p0 - h), value(p0 + h)) {
        (Some(a), Some(b)) => {
            let raw = libm::fabs(b - a - h * (slope(p0 - h) + slope(p0 + h)));
            if raw <= step_floor(a) { 0.0 } else { raw }
        }
        _ => 0.0,
    };
    Some(("phi", s))
}

/// Step of the value across `m = 0` for the two functions with a shortcut there.
fn m_zero_step(phi: f64, m: f64, sd: f64, second: bool) -> SeamStep {
    if !(sd > 0.0 && libm::fabs(m) <= 2.0 * sd) {
        return None;
    }
    let f = |x: f64| {
        if second {
            ellipe_incomplete(phi, x)
        } else {
            ellipf(phi, x)
        }
    };
    let s = match (f(0.0), f(1e-20)) {
        (Ok(a), Ok(b)) => {
            let raw = libm::fabs(a - b);
            if raw <= step_floor(a) { 0.0 } else { raw }
        }
        _ => 0.0,
    };
    Some(("m", s))
}

/// Checks the standard deviations; the error names the input.
fn check_sds<T: Float, const N: usize>(
    names: &[&'static str; N],
    sds: &[T; N],
) -> Result<(), UncertainError> {
    for (name, sd) in names.iter().zip(sds.iter()) {
        if !(*sd >= T::ZERO && sd.is_finite()) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok(())
}

/// The inputs of [`assemble`].
struct Parts<T, const N: usize> {
    names: [&'static str; N],
    upper: [f64; N],
    vals: [T; N],
    sds: [T; N],
    plain: T,
    grad: [f64; N],
    steps: [SeamStep; 2],
}

/// Range warning and slope checks of every input; gives the first `near_limit` warning.
fn screen<T: Float, const N: usize>(
    p: &Parts<T, N>,
    strict: bool,
) -> Result<Option<Warning>, UncertainError> {
    let mut warning: Option<Warning> = None;
    for i in 0..N {
        let name = pick(&p.names, i, "");
        let ui = as_f64(pick(&p.sds, i, T::ZERO));
        let gi = pick(&p.grad, i, 0.0);
        if warning.is_none()
            && as_f64(pick(&p.vals, i, T::ZERO)) + 2.0 * ui > pick(&p.upper, i, f64::INFINITY)
        {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
        if (strict || ui > 0.0) && !gi.is_finite() {
            require_slope(name, 1.0_f64, gi).map_err(UncertainError::Unavailable)?;
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "an input has no finite single derivative",
            }));
        }
    }
    Ok(warning)
}

/// The correlation matrix in `f64`, after the checks of [`check_correlation`].
fn matrix_f64<T: Float, const N: usize>(
    corr: Option<&[[T; N]; N]>,
) -> Result<Option<[[f64; N]; N]>, UncertainError> {
    let Some(r) = corr else { return Ok(None) };
    check_correlation(r)?;
    let mut a = [[0.0_f64; N]; N];
    for (ra, rr) in a.iter_mut().zip(r.iter()) {
        for (x, v) in ra.iter_mut().zip(rr.iter()) {
            *x = as_f64(*v);
        }
    }
    Ok(Some(a))
}

/// The shared assembly: range warnings, slope checks, the sum, the seams, the rounding.
fn assemble<T: Float, const N: usize>(
    p: &Parts<T, N>,
    corr: Option<&[[T; N]; N]>,
    strict: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut warning = screen(p, strict)?;
    let rf = matrix_f64(corr)?;
    let u: [f64; N] = core::array::from_fn(|i| as_f64(pick(&p.sds, i, T::ZERO)));
    // The slope of an exact input is not used.
    let g: [f64; N] = core::array::from_fn(|i| {
        let gi = pick(&p.grad, i, 0.0);
        if pick(&u, i, 0.0) == 0.0 && !gi.is_finite() {
            0.0
        } else {
            gi
        }
    });
    let base = propagate_std_dev(&g, &u, rf.as_ref())?;
    let mut total = 0.0_f64;
    for (name, s) in p.steps.iter().flatten() {
        match seam(name, *s, base) {
            Seam::Corner { warning: w, .. } => {
                total += libm::fabs(*s);
                if warning.is_none() {
                    warning = Some(w);
                }
            }
            Seam::Jump(j) => return Err(UncertainError::Unavailable(j)),
        }
    }
    let (std, scale) = if total > 0.0 && base > 0.0 {
        (base + total, (base + total) / base)
    } else {
        (base, 1.0)
    };
    let mut gradient = [T::ZERO; N];
    for (out, gi) in gradient.iter_mut().zip(g.iter()) {
        *out = round_once::<T>(*gi * scale);
        if !out.is_finite() && gi.is_finite() {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "the gradient is not finite in this type",
            }));
        }
    }
    let std_t = round_once::<T>(std);
    if !std_t.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the std_dev is not finite",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value: p.plain,
            std_dev: std_t,
            warning,
        },
        gradient,
    })
}

fn ellipk_core<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    check_sds(&["m"], &s)?;
    let plain = ellipk(v[0])?;
    let g = [complete_deriv(as_f64(v[0])).0];
    assemble(
        &Parts {
            names: ["m"],
            upper: [1.0],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps: [None, None],
        },
        r,
        strict,
    )
}

fn ellipe_core<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    check_sds(&["m"], &s)?;
    let plain = ellipe(v[0])?;
    let g = [complete_deriv(as_f64(v[0])).1];
    assemble(
        &Parts {
            names: ["m"],
            upper: [1.0],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps: [None, None],
        },
        r,
        strict,
    )
}

fn incomplete_core<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    strict: bool,
    second: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    check_sds(&["phi", "m"], &s)?;
    let plain = incomplete(v[0], v[1], second)?;
    let (phi, m) = (as_f64(v[0]), as_f64(v[1]));
    let [dphi, dm] = incomplete_grad(phi, m, second);
    let value = |p: f64| {
        let f = if second {
            ellipe_incomplete(p, m)
        } else {
            ellipf(p, m)
        };
        f.ok()
    };
    let slope = |p: f64| incomplete_grad(p, m, second)[0];
    let steps = [
        phi_step(phi, as_f64(s[0]), &value, &slope),
        m_zero_step(phi, m, as_f64(s[1]), second),
    ];
    assemble(
        &Parts {
            names: ["phi", "m"],
            upper: [f64::INFINITY, 1.0],
            vals: v,
            sds: s,
            plain,
            grad: [dphi, dm],
            steps,
        },
        r,
        strict,
    )
}

fn ellippi_core<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    check_sds(&["n", "m"], &s)?;
    let plain = ellippi(v[0], v[1])?;
    let (n, m) = (as_f64(v[0]), as_f64(v[1]));
    let (dn, dm) = pi_part(n, 0.0, m, true);
    assemble(
        &Parts {
            names: ["n", "m"],
            upper: [1.0, 1.0],
            vals: v,
            sds: s,
            plain,
            grad: [dn, dm],
            steps: [None, None],
        },
        r,
        strict,
    )
}

fn ellippi_incomplete_core<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    check_sds(&["n", "phi", "m"], &s)?;
    let plain = ellippi_incomplete(v[0], v[1], v[2])?;
    let (n, phi, m) = (as_f64(v[0]), as_f64(v[1]), as_f64(v[2]));
    let g = pi_incomplete_grad(n, phi, m);
    let value = |p: f64| ellippi_incomplete(n, p, m).ok();
    let slope = |p: f64| pi_incomplete_grad(n, p, m)[1];
    let steps = [phi_step(phi, as_f64(s[1]), &value, &slope), None];
    assemble(
        &Parts {
            names: ["n", "phi", "m"],
            upper: [1.0, f64::INFINITY, 1.0],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps,
        },
        r,
        strict,
    )
}

/// Computes the complete first-kind integral K(m) with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`ellipk`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives.
/// A nominal value outside the range is the same error as in the plain call. Within 2
/// standard deviations of a limit the result has the `near_limit` warning. Where the slope
/// is infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{ellipk, ellipk_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = ellipk_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, ellipk(0.5_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ellipk_propagate`] gives the gradient too; [`ellipe_u`]. Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`ellipk`]; see its references.
pub fn ellipk_u<T: Float>(m: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = ([m.value()], [m.std_dev()]);
    let (r, strict): (Option<&[[T; 1]; 1]>, bool) = (None, false);
    ellipk_core(v, s, r, strict).map(|p| p.output)
}

/// Computes the complete first-kind integral K(m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`ellipk`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::ellipk_propagate;
/// let p = ellipk_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`ellipk_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`ellipk`]; see its references.
pub fn ellipk_propagate<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let strict = true;
    ellipk_core(v, s, r, strict)
}

/// Computes the complete second-kind integral E(m) with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`ellipe`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives.
/// A nominal value outside the range is the same error as in the plain call. Within 2
/// standard deviations of a limit the result has the `near_limit` warning. Where the slope
/// is infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{ellipe, ellipe_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = ellipe_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, ellipe(0.5_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ellipe_propagate`] gives the gradient too; [`ellipk_u`]. Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`ellipe`]; see its references.
pub fn ellipe_u<T: Float>(m: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = ([m.value()], [m.std_dev()]);
    let (r, strict): (Option<&[[T; 1]; 1]>, bool) = (None, false);
    ellipe_core(v, s, r, strict).map(|p| p.output)
}

/// Computes the complete second-kind integral E(m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`ellipe`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::ellipe_propagate;
/// let p = ellipe_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`ellipe_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`ellipe`]; see its references.
pub fn ellipe_propagate<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let strict = true;
    ellipe_core(v, s, r, strict)
}

/// Computes the incomplete first-kind integral F(phi|m) with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`ellipf`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives.
/// A nominal value outside the range is the same error as in the plain call. Within 2
/// standard deviations of a limit the result has the `near_limit` warning. Where the slope
/// is infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{ellipf, ellipf_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = ellipf_u(Measured::new(0.7_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, ellipf(0.7_f64, 0.5_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ellipf_propagate`] gives the gradient too; [`ellipe_incomplete_u`]. Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`ellipf`]; see its references.
pub fn ellipf_u<T: Float>(
    phi: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = ([phi.value(), m.value()], [phi.std_dev(), m.std_dev()]);
    let (r, strict): (Option<&[[T; 2]; 2]>, bool) = (None, false);
    incomplete_core(v, s, r, strict, false).map(|p| p.output)
}

/// Computes the incomplete first-kind integral F(phi|m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`ellipf`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::ellipf_propagate;
/// let p = ellipf_propagate([0.7_f64, 0.5_f64], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`ellipf_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`ellipf`]; see its references.
pub fn ellipf_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let strict = true;
    incomplete_core(v, s, r, strict, false)
}

/// Computes the incomplete second-kind integral E(phi|m) with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`ellipe_incomplete`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives.
/// A nominal value outside the range is the same error as in the plain call. Within 2
/// standard deviations of a limit the result has the `near_limit` warning. Where the slope
/// is infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{ellipe_incomplete, ellipe_incomplete_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = ellipe_incomplete_u(Measured::new(0.7_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, ellipe_incomplete(0.7_f64, 0.5_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ellipe_incomplete_propagate`] gives the gradient too; [`ellipf_u`]. Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`ellipe_incomplete`]; see its references.
pub fn ellipe_incomplete_u<T: Float>(
    phi: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = ([phi.value(), m.value()], [phi.std_dev(), m.std_dev()]);
    let (r, strict): (Option<&[[T; 2]; 2]>, bool) = (None, false);
    incomplete_core(v, s, r, strict, true).map(|p| p.output)
}

/// Computes the incomplete second-kind integral E(phi|m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`ellipe_incomplete`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::ellipe_incomplete_propagate;
/// let p = ellipe_incomplete_propagate([0.7_f64, 0.5_f64], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`ellipe_incomplete_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`ellipe_incomplete`]; see its references.
pub fn ellipe_incomplete_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let strict = true;
    incomplete_core(v, s, r, strict, true)
}

/// Computes the complete third-kind integral Pi(n|m) with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`ellippi`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives.
/// A nominal value outside the range is the same error as in the plain call. Within 2
/// standard deviations of a limit the result has the `near_limit` warning. Where the slope
/// is infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{ellippi, ellippi_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = ellippi_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, ellippi(0.3_f64, 0.5_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ellippi_propagate`] gives the gradient too; [`ellippi_incomplete_u`]. Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`ellippi`]; see its references.
pub fn ellippi_u<T: Float>(n: Measured<T>, m: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = ([n.value(), m.value()], [n.std_dev(), m.std_dev()]);
    let (r, strict): (Option<&[[T; 2]; 2]>, bool) = (None, false);
    ellippi_core(v, s, r, strict).map(|p| p.output)
}

/// Computes the complete third-kind integral Pi(n|m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`ellippi`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::ellippi_propagate;
/// let p = ellippi_propagate([0.3_f64, 0.5_f64], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`ellippi_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`ellippi`]; see its references.
pub fn ellippi_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let strict = true;
    ellippi_core(v, s, r, strict)
}

/// Computes the incomplete third-kind integral Pi(n;phi|m) with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`ellippi_incomplete`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives.
/// A nominal value outside the range is the same error as in the plain call. Within 2
/// standard deviations of a limit the result has the `near_limit` warning. Where the slope
/// is infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{ellippi_incomplete, ellippi_incomplete_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = ellippi_incomplete_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::new(0.7_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, ellippi_incomplete(0.3_f64, 0.7_f64, 0.5_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ellippi_incomplete_propagate`] gives the gradient too; [`ellippi_u`]. Reading aid: [Wikipedia: Elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`ellippi_incomplete`]; see its references.
pub fn ellippi_incomplete_u<T: Float>(
    n: Measured<T>,
    phi: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = (
        [n.value(), phi.value(), m.value()],
        [n.std_dev(), phi.std_dev(), m.std_dev()],
    );
    let (r, strict): (Option<&[[T; 3]; 3]>, bool) = (None, false);
    ellippi_incomplete_core(v, s, r, strict).map(|p| p.output)
}

/// Computes the incomplete third-kind integral Pi(n;phi|m), its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`ellippi_incomplete`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::ellippi_incomplete_propagate;
/// let p = ellippi_incomplete_propagate([0.3_f64, 0.7_f64, 0.5_f64], [0.01, 0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`ellippi_incomplete_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`ellippi_incomplete`]; see its references.
pub fn ellippi_incomplete_propagate<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let strict = true;
    ellippi_incomplete_core(v, s, r, strict)
}

// ---------------------------------------------------------------------------
// Uncertain forms of the Carlson functions. The derivatives are the closed forms
// that the integral representations give (partial fractions of the integrand), so
// they are RD, RJ and RC values and never a derivative of the duplication loop.
// ---------------------------------------------------------------------------

/// RD in `f64`; an argument that makes it infinite (a zero distinguished argument) gives `+inf`.
fn rd64(x: f64, y: f64, z: f64) -> f64 {
    carlson_rd(x, y, z).unwrap_or(f64::INFINITY)
}

/// `v * g`, with 0 for an input that is 0 (its term is 0 in the Euler relation).
fn term(v: f64, g: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v * g }
}

/// Integral over `[0, inf)` of a smooth `g` with a scale `c`: `[0, c]` by `t = c w^2`
/// and `[c, inf)` by `t = c / v^2`, so that the end points are smooth.
fn quad_inf(g: &dyn Fn(f64) -> f64, c: f64) -> f64 {
    let near = |w: f64| g(c * w * w) * 2.0 * c * w;
    let far = |v: f64| {
        if v <= 0.0 {
            0.0
        } else {
            g(c / (v * v)) * 2.0 * c / (v * v * v)
        }
    };
    romberg(&near, 0.0, 1.0) + romberg(&far, 0.0, 1.0)
}

/// True when two arguments are so close that the divided difference loses digits.
fn close_args(a: f64, b: f64) -> bool {
    libm::fabs(a - b) <= 1e-3 * a.max(b)
}

/// `dRD(x,y,z)/dx`, where `x` is not the distinguished argument.
fn rd_dx(x: f64, y: f64, z: f64) -> f64 {
    if close_args(x, z) {
        let g = |t: f64| {
            -0.75 / ((t + x) * libm::sqrt(t + x) * libm::sqrt(t + y) * (t + z) * libm::sqrt(t + z))
        };
        return quad_inf(&g, x.max(z));
    }
    let rd = rd64(x, y, z);
    (rd - rd64(y, z, x)) / (2.0 * (z - x))
}

fn rf_grad(x: f64, y: f64, z: f64) -> [f64; 3] {
    [
        -rd64(y, z, x) / 6.0,
        -rd64(x, z, y) / 6.0,
        -rd64(x, y, z) / 6.0,
    ]
}

fn rd_grad(x: f64, y: f64, z: f64) -> [f64; 3] {
    let rd = rd64(x, y, z);
    let (gx, gy) = (rd_dx(x, y, z), rd_dx(y, x, z));
    [gx, gy, (-1.5 * rd - term(x, gx) - term(y, gy)) / z]
}

fn rc_grad(x: f64, y: f64) -> [f64; 2] {
    let rc = carlson_rc(x, y).unwrap_or(f64::NAN);
    let e = (y - x) / x;
    let gx = if y > 0.0 && x > 0.0 && libm::fabs(e) < 0.25 {
        let (mut sum, mut p) = (0.0_f64, 1.0_f64);
        for k in 0..40_u32 {
            sum += p / (f64::from(k) + 1.5);
            p *= -e;
        }
        -sum / (4.0 * x * libm::sqrt(x))
    } else {
        (rc - 1.0 / libm::sqrt(x)) / (2.0 * (y - x))
    };
    [gx, (-0.5 * rc - term(x, gx)) / y]
}

/// `dRJ/dx` for the argument `x` (the other two of the first three are `y`, `z`).
fn rj_dx(x: f64, y: f64, z: f64, p: f64, rj: f64) -> f64 {
    if close_args(x, p) {
        let g = |t: f64| {
            -0.75 / ((t + p) * (t + x) * libm::sqrt(t + x) * libm::sqrt(t + y) * libm::sqrt(t + z))
        };
        return quad_inf(&g, x.max(p));
    }
    (rj - rd64(y, z, x)) / (2.0 * (p - x))
}

fn rj_grad(x: f64, y: f64, z: f64, p: f64) -> [f64; 4] {
    let rj = carlson_rj(x, y, z, p).unwrap_or(f64::NAN);
    let (gx, gy, gz) = (
        rj_dx(x, y, z, p, rj),
        rj_dx(y, x, z, p, rj),
        rj_dx(z, x, y, p, rj),
    );
    [
        gx,
        gy,
        gz,
        (-1.5 * rj - term(x, gx) - term(y, gy) - term(z, gz)) / p,
    ]
}

fn rg_grad(x: f64, y: f64, z: f64) -> [f64; 3] {
    let a = [x, y, z];
    let big = if x >= y && x >= z {
        0
    } else if y >= z {
        1
    } else {
        2
    };
    let (i1, i2) = match big {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let (xs, ys, zs) = (pick(&a, i1, 0.0), pick(&a, i2, 0.0), pick(&a, big, 0.0));
    let mut g = [f64::INFINITY; 3];
    if zs > 0.0 {
        let rg = carlson_rg(xs, ys, zs).unwrap_or(f64::NAN);
        let one = |u: f64, w: f64| {
            if u == 0.0 {
                return f64::INFINITY;
            }
            let rd = rd64(u, w, zs);
            let head = zs * (-rd64(w, zs, u) / 6.0)
                - ((w - zs) * rd + (u - zs) * (w - zs) * rd_dx(u, w, zs)) / 3.0;
            0.5 * head + 0.25 * libm::sqrt(w / (u * zs))
        };
        let (gx, gy) = (one(xs, ys), one(ys, xs));
        store(&mut g, i1, gx);
        store(&mut g, i2, gy);
        store(&mut g, big, (0.5 * rg - term(xs, gx) - term(ys, gy)) / zs);
    }
    g
}

/// Adds the lower-range warning (`value - 2 std_dev` below 0; for `rc_y` the singular `y = 0`),
/// then assembles.
fn finish<T: Float, const N: usize>(
    p: &Parts<T, N>,
    corr: Option<&[[T; N]; N]>,
    strict: bool,
    rc_y: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut out = assemble(p, corr, strict)?;
    if out.output.warning.is_none() {
        for i in 0..N {
            let v = as_f64(pick(&p.vals, i, T::ZERO));
            let u2 = 2.0 * as_f64(pick(&p.sds, i, T::ZERO));
            let rc_y_here = rc_y && i == 1;
            let near = if rc_y_here {
                libm::fabs(v) < u2
            } else {
                v - u2 < 0.0
            };
            if near {
                out.output.warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: pick(&p.names, i, ""),
                });
                break;
            }
        }
    }
    Ok(out)
}

fn carlson_rf_core<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["x", "y", "z"];
    check_sds(&names, &s)?;
    let plain = carlson_rf(v[0], v[1], v[2])?;
    let a: [f64; 3] = core::array::from_fn(|i| as_f64(pick(&v, i, T::ZERO)));
    let g = rf_grad(a[0], a[1], a[2]);
    finish(
        &Parts {
            names,
            upper: [as_f64(T::MAX); 3],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps: [None, None],
        },
        r,
        strict,
        false,
    )
}

/// Computes Carlson RF with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`carlson_rf`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives
/// (closed forms from the Carlson relations, never a derivative of the iteration). A nominal
/// value outside the range is the same error as in the plain call. Within 2 standard
/// deviations of a limit the result has the `near_limit` warning. Where the slope is
/// infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{carlson_rf, carlson_rf_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = carlson_rf_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, carlson_rf(1.0_f64, 2.0_f64, 3.0_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`carlson_rf_propagate`] gives the gradient too; [`carlson_rd`]. Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`carlson_rf`]; see its references.
pub fn carlson_rf_u<T: Float>(
    x: Measured<T>,
    y: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = (
        [x.value(), y.value(), z.value()],
        [x.std_dev(), y.std_dev(), z.std_dev()],
    );
    let (r, strict): (Option<&[[T; 3]; 3]>, bool) = (None, false);
    carlson_rf_core(v, s, r, strict).map(|p| p.output)
}

/// Computes Carlson RF, its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`carlson_rf`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::carlson_rf_propagate;
/// let p = carlson_rf_propagate([1.0_f64, 2.0_f64, 3.0_f64], [0.01, 0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`carlson_rf_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`carlson_rf`]; see its references.
pub fn carlson_rf_propagate<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let strict = true;
    carlson_rf_core(v, s, r, strict)
}

fn carlson_rd_core<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["x", "y", "z"];
    check_sds(&names, &s)?;
    let plain = carlson_rd(v[0], v[1], v[2])?;
    let a: [f64; 3] = core::array::from_fn(|i| as_f64(pick(&v, i, T::ZERO)));
    let g = rd_grad(a[0], a[1], a[2]);
    finish(
        &Parts {
            names,
            upper: [as_f64(T::MAX); 3],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps: [None, None],
        },
        r,
        strict,
        false,
    )
}

/// Computes Carlson RD with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`carlson_rd`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives
/// (closed forms from the Carlson relations, never a derivative of the iteration). A nominal
/// value outside the range is the same error as in the plain call. Within 2 standard
/// deviations of a limit the result has the `near_limit` warning. Where the slope is
/// infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{carlson_rd, carlson_rd_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = carlson_rd_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, carlson_rd(1.0_f64, 2.0_f64, 3.0_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`carlson_rd_propagate`] gives the gradient too; [`carlson_rf`]. Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`carlson_rd`]; see its references.
pub fn carlson_rd_u<T: Float>(
    x: Measured<T>,
    y: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = (
        [x.value(), y.value(), z.value()],
        [x.std_dev(), y.std_dev(), z.std_dev()],
    );
    let (r, strict): (Option<&[[T; 3]; 3]>, bool) = (None, false);
    carlson_rd_core(v, s, r, strict).map(|p| p.output)
}

/// Computes Carlson RD, its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`carlson_rd`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::carlson_rd_propagate;
/// let p = carlson_rd_propagate([1.0_f64, 2.0_f64, 3.0_f64], [0.01, 0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`carlson_rd_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`carlson_rd`]; see its references.
pub fn carlson_rd_propagate<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let strict = true;
    carlson_rd_core(v, s, r, strict)
}

fn carlson_rc_core<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["x", "y"];
    check_sds(&names, &s)?;
    let plain = carlson_rc(v[0], v[1])?;
    let a: [f64; 2] = core::array::from_fn(|i| as_f64(pick(&v, i, T::ZERO)));
    let g = rc_grad(a[0], a[1]);
    finish(
        &Parts {
            names,
            upper: [as_f64(T::MAX); 2],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps: [None, None],
        },
        r,
        strict,
        true,
    )
}

/// Computes Carlson RC with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`carlson_rc`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives
/// (closed forms from the Carlson relations, never a derivative of the iteration). A nominal
/// value outside the range is the same error as in the plain call. Within 2 standard
/// deviations of a limit the result has the `near_limit` warning. Where the slope is
/// infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{carlson_rc, carlson_rc_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = carlson_rc_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, carlson_rc(1.0_f64, 2.0_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`carlson_rc_propagate`] gives the gradient too; [`carlson_rf`]. Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`carlson_rc`]; see its references.
pub fn carlson_rc_u<T: Float>(
    x: Measured<T>,
    y: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = ([x.value(), y.value()], [x.std_dev(), y.std_dev()]);
    let (r, strict): (Option<&[[T; 2]; 2]>, bool) = (None, false);
    carlson_rc_core(v, s, r, strict).map(|p| p.output)
}

/// Computes Carlson RC, its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`carlson_rc`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::carlson_rc_propagate;
/// let p = carlson_rc_propagate([1.0_f64, 2.0_f64], [0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`carlson_rc_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`carlson_rc`]; see its references.
pub fn carlson_rc_propagate<T: Float>(
    v: [T; 2],
    s: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let strict = true;
    carlson_rc_core(v, s, r, strict)
}

fn carlson_rj_core<T: Float>(
    v: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
    strict: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let names = ["x", "y", "z", "p"];
    check_sds(&names, &s)?;
    let plain = carlson_rj(v[0], v[1], v[2], v[3])?;
    let a: [f64; 4] = core::array::from_fn(|i| as_f64(pick(&v, i, T::ZERO)));
    let g = rj_grad(a[0], a[1], a[2], a[3]);
    finish(
        &Parts {
            names,
            upper: [as_f64(T::MAX); 4],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps: [None, None],
        },
        r,
        strict,
        false,
    )
}

/// Computes Carlson RJ with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`carlson_rj`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives
/// (closed forms from the Carlson relations, never a derivative of the iteration). A nominal
/// value outside the range is the same error as in the plain call. Within 2 standard
/// deviations of a limit the result has the `near_limit` warning. Where the slope is
/// infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{carlson_rj, carlson_rj_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = carlson_rj_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap(), Measured::new(4.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, carlson_rj(1.0_f64, 2.0_f64, 3.0_f64, 4.0_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`carlson_rj_propagate`] gives the gradient too; [`carlson_rd`]. Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`carlson_rj`]; see its references.
pub fn carlson_rj_u<T: Float>(
    x: Measured<T>,
    y: Measured<T>,
    z: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = (
        [x.value(), y.value(), z.value(), p.value()],
        [x.std_dev(), y.std_dev(), z.std_dev(), p.std_dev()],
    );
    let (r, strict): (Option<&[[T; 4]; 4]>, bool) = (None, false);
    carlson_rj_core(v, s, r, strict).map(|p| p.output)
}

/// Computes Carlson RJ, its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`carlson_rj`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::carlson_rj_propagate;
/// let p = carlson_rj_propagate([1.0_f64, 2.0_f64, 3.0_f64, 4.0_f64], [0.01, 0.01, 0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`carlson_rj_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`carlson_rj`]; see its references.
pub fn carlson_rj_propagate<T: Float>(
    v: [T; 4],
    s: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let strict = true;
    carlson_rj_core(v, s, r, strict)
}

fn carlson_rg_core<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
    strict: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["x", "y", "z"];
    check_sds(&names, &s)?;
    let plain = carlson_rg(v[0], v[1], v[2])?;
    let a: [f64; 3] = core::array::from_fn(|i| as_f64(pick(&v, i, T::ZERO)));
    let g = rg_grad(a[0], a[1], a[2]);
    finish(
        &Parts {
            names,
            upper: [as_f64(T::MAX); 3],
            vals: v,
            sds: s,
            plain,
            grad: g,
            steps: [None, None],
        },
        r,
        strict,
        false,
    )
}

/// Computes Carlson RG with its standard deviation. Use it when the inputs have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument for each real input, in the order of [`carlson_rg`]. The value has the
/// bits of the plain result; the standard deviation comes from the exact partial derivatives
/// (closed forms from the Carlson relations, never a derivative of the iteration). A nominal
/// value outside the range is the same error as in the plain call. Within 2 standard
/// deviations of a limit the result has the `near_limit` warning. Where the slope is
/// infinite and an input has a standard deviation, the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::{carlson_rg, carlson_rg_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = carlson_rg_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::new(2.0_f64, 0.01).unwrap(), Measured::new(3.0_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, carlson_rg(1.0_f64, 2.0_f64, 3.0_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`carlson_rg_propagate`] gives the gradient too; [`carlson_rf`]. Reading aid: [Wikipedia: Carlson symmetric form](https://en.wikipedia.org/wiki/Carlson_symmetric_form).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`carlson_rg`]; see its references.
pub fn carlson_rg_u<T: Float>(
    x: Measured<T>,
    y: Measured<T>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = (
        [x.value(), y.value(), z.value()],
        [x.std_dev(), y.std_dev(), z.std_dev()],
    );
    let (r, strict): (Option<&[[T; 3]; 3]>, bool) = (None, false);
    carlson_rg_core(v, s, r, strict).map(|p| p.output)
}

/// Computes Carlson RG, its standard deviation and its gradient, with an optional correlation matrix. Use it when inputs are linked or when you need the partial derivatives.
///
/// # Usage
///
/// Pass the values and the standard deviations as arrays, in the order of [`carlson_rg`]; pass
/// `None` for the identity matrix. The gradient holds the partial derivative of every input,
/// also of an exact one; where one is infinite the call gives [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::complete::carlson_rg_propagate;
/// let p = carlson_rg_propagate([1.0_f64, 2.0_f64, 3.0_f64], [0.01, 0.01, 0.01], None).unwrap();
/// assert!(p.gradient.iter().all(|g| g.is_finite()));
/// ```
///
/// # See also
///
/// [`carlson_rg_u`] takes [`Measured`] inputs. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`carlson_rg`]; see its references.
pub fn carlson_rg_propagate<T: Float>(
    v: [T; 3],
    s: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let strict = true;
    carlson_rg_core(v, s, r, strict)
}

#[rustfmt::skip]
#[path = "generated/complete.rs"]
mod forms;
pub use forms::*;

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
    fn a_large_seam_step_makes_the_output_unavailable() {
        use super::{Parts, UncertainError, assemble};
        let p = Parts {
            names: ["phi"],
            upper: [f64::INFINITY],
            vals: [1.0_f64],
            sds: [0.1],
            plain: 1.0,
            grad: [1.0],
            steps: [Some(("phi", 0.5)), None],
        };
        assert!(matches!(
            assemble(&p, None, false),
            Err(UncertainError::Unavailable(_))
        ));
        let p = Parts {
            names: ["phi"],
            upper: [f64::INFINITY],
            vals: [1.0_f64],
            sds: [0.1],
            plain: 1.0,
            grad: [1.0],
            steps: [Some(("phi", 0.0005)), None],
        };
        let r = assemble(&p, None, false).unwrap();
        assert!((r.output.std_dev - 0.1005).abs() < 1e-15);
        assert!((r.gradient[0] - 1.005).abs() < 1e-12);
        assert!(r.output.warning.is_some());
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
