//! Frobenius traces, Euler factors and sums of the L-series.

use super::arith::{i64_to_f64, u64_to_f64};
use crate::error::Error;

/// A partial sum with a bound of the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LValue {
    /// The partial sum.
    pub value: f64,
    /// A bound of the absolute error from the terms that are left out; infinite when no
    /// bound is known for the `s` of the call.
    pub tail_bound: f64,
}

fn bad_input(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks `|a_p| <= 2 sqrt p`, that is `a_p^2 <= 4 p`.
fn check_hasse(a_p: i64, p: u64) -> Result<(), Error> {
    if i128::from(a_p) * i128::from(a_p) > 4 * i128::from(p) {
        return Err(bad_input("a_p", "must satisfy |a_p| <= 2 sqrt(p)"));
    }
    Ok(())
}

/// The Frobenius trace `a_p = p + 1 - count`. Use it after a point count.
///
/// # Usage
///
/// Use it with the count from [`crate::curve::CurveFp::point_count`] (infinity included).
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p < 2` or `|a_p| > 2 sqrt p` (Hasse's bound fails).
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::frobenius_trace;
/// assert_eq!(frobenius_trace(5, 8).unwrap(), -2);
/// assert!(frobenius_trace(5, 100).is_err());
/// ```
///
/// # See also
///
/// [`sato_tate_angle`]; [Hasse's theorem](https://en.wikipedia.org/wiki/Hasse%27s_theorem_on_elliptic_curves).
///
/// # References
///
/// - Method: `docs/methods/curve.md#frobenius_trace`
pub fn frobenius_trace(p: u64, count: u64) -> Result<i64, Error> {
    if !(2..1_u64 << 62).contains(&p) {
        return Err(bad_input("p", "must satisfy 2 <= p < 2^62"));
    }
    let a = i128::from(p) + 1 - i128::from(count);
    let a = i64::try_from(a).map_err(|_| bad_input("count", "outside the Hasse interval"))?;
    check_hasse(a, p).map_err(|_| bad_input("count", "outside the Hasse interval"))?;
    Ok(a)
}

/// The Sato and Tate angle `theta = arccos(a_p / (2 sqrt p))` in radians, in `[0, pi]`.
/// Use it for a Sato and Tate histogram.
///
/// # Usage
///
/// Use it to plot a Sato and Tate histogram over many primes.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p < 2` or `|a_p| > 2 sqrt p`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::sato_tate_angle;
/// let t = sato_tate_angle(0, 17).unwrap();
/// assert!((t - std::f64::consts::FRAC_PI_2).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`frobenius_trace`]; [Sato-Tate conjecture](https://en.wikipedia.org/wiki/Sato%E2%80%93Tate_conjecture).
///
/// # References
///
/// - Method: `docs/methods/curve.md#sato_tate_angle`
pub fn sato_tate_angle(a_p: i64, p: u64) -> Result<f64, Error> {
    if p < 2 {
        return Err(bad_input("p", "must be at least 2"));
    }
    check_hasse(a_p, p)?;
    let x = i64_to_f64(a_p) / (2.0 * libm::sqrt(u64_to_f64(p)));
    Ok(libm::acos(x.clamp(-1.0, 1.0)))
}

/// The Euler factor `1 / (1 - a_p p^-s + p^(1 - 2 s))` at a good prime; at a bad prime
/// (`good = false`) the last term is left out. Use it for an Euler product.
///
/// # Usage
///
/// Use it for an Euler product. `s` is real. The factor is positive for `s > 1/2` up to
/// rounding at a good prime.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p < 2`, `s` is not finite, or (good prime) `|a_p| > 2 sqrt p`;
/// [`Error::NoValue`] when the denominator is 0 or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::euler_factor;
/// let f = euler_factor(-2, 5, true, 2.0).unwrap();
/// assert!((f - 1.0 / (1.0 + 2.0 / 25.0 + 5.0 / 625.0)).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`l_series`]; [Euler product](https://en.wikipedia.org/wiki/Euler_product).
///
/// # References
///
/// - Method: `docs/methods/curve.md#euler_factor`
pub fn euler_factor(a_p: i64, p: u64, good: bool, s: f64) -> Result<f64, Error> {
    if p < 2 {
        return Err(bad_input("p", "must be at least 2"));
    }
    if !s.is_finite() {
        return Err(bad_input("s", "must be finite"));
    }
    if good {
        check_hasse(a_p, p)?;
    }
    let lp = libm::log(u64_to_f64(p));
    let t = i64_to_f64(a_p) * libm::exp(-s * lp);
    let q = if good {
        libm::exp((1.0 - 2.0 * s) * lp)
    } else {
        0.0
    };
    let den = 1.0 - t + q;
    let v = 1.0 / den;
    if den == 0.0 || !v.is_finite() {
        return Err(Error::NoValue {
            reason: "the Euler factor is not a finite number",
        });
    }
    Ok(v)
}

/// Computes an Euler factor with the standard deviation of `s`. Use it for a measured exponent.
///
/// # Usage
///
/// Prime `p`, trace `a_p` and reduction flag `good` are exact. The value has the bits
/// of [`euler_factor`]. Independent first-order propagation uses
/// `df/ds = -ln(p) (a_p p^-s - 2 good p^(1-2s)) f^2`.
///
/// Precision: the value is the plain f64 result; the standard deviation uses the analytic slope.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::{euler_factor, euler_factor_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = euler_factor_u(-2, 5, true, Measured::new(2.0, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, euler_factor(-2, 5, true, 2.0).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`euler_factor`]; [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// The plain error, or an unavailable uncertainty if the slope is not finite.
///
/// # References
///
/// - Same method as [`euler_factor`]; see its references.
pub fn euler_factor_u(
    a_p: i64,
    p: u64,
    good: bool,
    s: crate::uncertain::Measured<f64>,
) -> Result<crate::uncertain::Uncertain<f64>, crate::uncertain::UncertainError> {
    use crate::uncertain::{Uncertain, propagate_std_dev};
    let value = euler_factor(a_p, p, good, s.value())?;
    let lp = libm::log(u64_to_f64(p));
    let t = i64_to_f64(a_p) * libm::exp(-s.value() * lp);
    let q = if good {
        libm::exp((1.0 - 2.0 * s.value()) * lp)
    } else {
        0.0
    };
    let gradient = -lp * (t - 2.0 * q) * value * value;
    let std_dev = propagate_std_dev(&[gradient], &[s.std_dev()], None)?;
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}

/// The smallest prime factor of `n >= 2`.
fn least_factor(n: usize) -> usize {
    let mut q = 2;
    while q * q <= n {
        if n % q == 0 {
            return q;
        }
        q += 1;
    }
    n
}

/// The coefficients `a_1 ..= a_M` of the L-series from the `a_p` of the caller. Index `i`
/// of each slice is the integer `n = i + 1`: `out[0] = a_1 = 1`. Use it once you have `a_p`
/// for each prime up to `M`.
///
/// `ap[p - 1]` is `a_p` for each prime `p <= M`; `bad[p - 1]` is true at a bad prime.
/// Entries at other indices are not read. The rules: `a_(p^(k+1)) = a_p a_(p^k) - p a_(p^(k-1))`
/// (without the second part at a bad prime) and `a_(m n) = a_m a_n` for coprime `m`, `n`.
///
/// # Usage
///
/// Use it after you found `a_p` for each prime up to `M = out.len()`. For `p = 2`, `p = 3`
/// and primes that are bad for the short model only, the caller gives `a_p` from the true
/// reduction of the curve (the short model cannot).
///
/// # Errors
///
/// [`Error::InvalidInput`] when `ap` or `bad` is shorter than `out`, or a bad prime has
/// `|a_p| > 1`, or a good prime has `|a_p| > 2 sqrt p`; [`Error::NoValue`] on `i64` overflow.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::l_coefficients;
/// // The curve 11a1: a_2 = -2, a_3 = -1, a_5 = 1, a_7 = -2, bad prime 11 (a_11 = 1).
/// let ap = [0, -2, -1, 0, 1, 0, -2, 0, 0, 0, 1];
/// let mut bad = [false; 11];
/// bad[10] = true;
/// let mut out = [0_i64; 11];
/// l_coefficients(&ap, &bad, &mut out).unwrap();
/// assert_eq!(out, [1, -2, -1, 2, 1, 2, -2, 0, -2, -2, 1]);
/// ```
///
/// # See also
///
/// [`l_series`], [`l_value_at_1`]; [Hasse-Weil L-function](https://en.wikipedia.org/wiki/Hasse%E2%80%93Weil_zeta_function).
pub fn l_coefficients(ap: &[i64], bad: &[bool], out: &mut [i64]) -> Result<(), Error> {
    let len = out.len();
    if ap.len() < len || bad.len() < len {
        return Err(bad_input("ap", "ap and bad must be as long as out"));
    }
    let overflow = Error::NoValue {
        reason: "a coefficient does not fit in i64",
    };
    for n in 1..=len {
        let q = least_factor(n.max(2));
        let value = if n == 1 {
            1
        } else {
            // n = q^k * r with r coprime to q.
            let (mut pk, mut k) = (1_usize, 0_u32);
            let mut rest = n;
            while rest % q == 0 {
                rest /= q;
                pk *= q;
                k += 1;
            }
            let at = |i: usize| out.get(i - 1).copied().unwrap_or(0);
            if rest > 1 {
                at(pk).checked_mul(at(rest)).ok_or(overflow)?
            } else {
                let a_q = ap.get(q - 1).copied().unwrap_or(0);
                let is_bad = bad.get(q - 1).copied().unwrap_or(false);
                let qq = u64::try_from(q).unwrap_or(0);
                if is_bad && a_q.abs() > 1 {
                    return Err(bad_input("ap", "a_p of a bad prime must be -1, 0 or 1"));
                }
                if !is_bad {
                    check_hasse(a_q, qq)?;
                }
                if k == 1 {
                    a_q
                } else {
                    let prev = at(pk / q);
                    let second = if is_bad {
                        0
                    } else {
                        i64::try_from(q)
                            .ok()
                            .and_then(|qi| qi.checked_mul(at(pk / q / q)))
                            .ok_or(overflow)?
                    };
                    a_q.checked_mul(prev)
                        .and_then(|v| v.checked_sub(second))
                        .ok_or(overflow)?
                }
            }
        };
        if let Some(slot) = out.get_mut(n - 1) {
            *slot = value;
        }
    }
    Ok(())
}

/// The partial sum `sum a_n n^-s` for `n <= M`, with a bound of the rest, for real `s > 3/2`.
/// Use it to check an Euler product or estimate `L(E, s)`.
///
/// The bound uses `|a_n| <= d(n) sqrt n` and `d(n) <= 1.54 n^(1/3)` (the constant is a
/// maximum of `d(n) / n^(1/3)` found by a computer search; read: none, not proved here),
/// so the rest is at most `1.54 M^(11/6 - s) / (s - 11/6)` for `s > 11/6`. For
/// `3/2 < s <= 11/6` the sum converges, but no bound is known here and `tail_bound` is
/// infinite.
///
/// # Usage
///
/// Use it to check an Euler product or to estimate `L(E, s)` far from the critical line.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `coeffs` is empty or `s` is not finite or `s <= 3/2`.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::l_series;
/// let r = l_series(&[1, -2, -1, 2], 3.0).unwrap();
/// assert!(r.value > 0.5 && r.tail_bound.is_finite());
/// ```
///
/// # See also
///
/// [`l_coefficients`], [`l_value_at_1`]; [Dirichlet series](https://en.wikipedia.org/wiki/Dirichlet_series).
pub fn l_series(coeffs: &[i64], s: f64) -> Result<LValue, Error> {
    if coeffs.is_empty() {
        return Err(bad_input("coeffs", "must not be empty"));
    }
    if !s.is_finite() || s <= 1.5 {
        return Err(bad_input("s", "must be a real number above 3/2"));
    }
    let mut total = 0.0;
    let mut k = 0.0;
    for &a in coeffs {
        k += 1.0;
        total += i64_to_f64(a) * libm::exp(-s * libm::log(k));
    }
    let tail_bound = if s > 11.0 / 6.0 {
        1.54 * libm::exp((11.0 / 6.0 - s) * libm::log(k)) / (s - 11.0 / 6.0)
    } else {
        f64::INFINITY
    };
    Ok(LValue {
        value: total,
        tail_bound,
    })
}

/// A measured partial sum, with the nominal truncation bound kept separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UncertainLValue {
    /// Partial sum and its first-order standard deviation from the measured exponent.
    pub value: crate::uncertain::Uncertain<f64>,
    /// The plain truncation bound at the nominal exponent, not a standard deviation.
    pub tail_bound: f64,
}

/// Computes an L-series partial sum with the standard deviation of its exponent.
/// Use it to evaluate a finite series at a measured real exponent.
///
/// # Usage
///
/// The integer coefficients are exact. Only `s` is measured. The partial sum uses
/// `df/ds = -sum a_n ln(n) n^-s`; the tail bound is the plain bound at nominal `s`.
/// It does not include uncertainty in that bound or in omitted terms.
/// A warning reports when two standard deviations reach the domain limit `s = 3/2`.
///
/// Precision: the value and tail bound have the bits of [`l_series`]. The standard
/// deviation uses the analytic derivative in f64 and first-order propagation.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::{l_series, l_series_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let out = l_series_u(&[1, -2, -1, 2], Measured::new(3.0, 0.01).unwrap()).unwrap();
/// let plain = l_series(&[1, -2, -1, 2], 3.0).unwrap();
/// assert_eq!(out.value.value, plain.value);
/// assert_eq!(out.tail_bound, plain.tail_bound);
/// assert!(out.value.std_dev > 0.0);
/// ```
///
/// # Errors
///
/// The plain error, or unavailable uncertainty if the propagated deviation is not finite.
///
/// # See also
///
/// [`l_series`], [`euler_factor_u`];
/// [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # References
///
/// - Method: `docs/methods/uncertain_rest_2.md#l_series_u`
pub fn l_series_u(
    coeffs: &[i64],
    s: crate::uncertain::Measured<f64>,
) -> Result<UncertainLValue, crate::uncertain::UncertainError> {
    use crate::uncertain::{Uncertain, Warning, WarningKind, propagate_std_dev};
    let plain = l_series(coeffs, s.value())?;
    let mut gradient = 0.0;
    if s.std_dev() > 0.0 {
        let mut n = 0.0;
        for &a in coeffs {
            n += 1.0;
            let ln = libm::log(n);
            gradient -= i64_to_f64(a) * ln * libm::exp(-s.value() * ln);
        }
    }
    let std_dev = propagate_std_dev(&[gradient], &[s.std_dev()], None)?;
    let warning =
        (s.std_dev() > 0.0 && s.value() - 2.0 * s.std_dev() <= 3.0 / 2.0).then_some(Warning {
            kind: WarningKind::NearLimit,
            input: "s",
        });
    Ok(UncertainLValue {
        value: Uncertain {
            value: plain.value,
            std_dev,
            warning,
        },
        tail_bound: plain.tail_bound,
    })
}

/// `L(E, 1) = (1 + w) sum a_n / n exp(-2 pi n / sqrt N)` for the conductor `N` and the root
/// number `w` (`1` or `-1`), with a bound of the rest (`|a_n / n| <= 2`). Use it to get
/// `L(E, 1)` from the coefficients.
///
/// # Usage
///
/// Use it to get `L(E, 1)` from `a_1 ..= a_M`. Choose `M` so that `exp(-2 pi M / sqrt N)` is
/// below the accuracy you need. `w = -1` gives 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `coeffs` is empty, `conductor` is 0 or above `2^53`, or
/// `root_number` is not 1 or -1.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::curve::l_value_at_1;
/// let r = l_value_at_1(&[1, -2, -1, 2, 1, 2, -2, 0, -2, -2, 1], 11, 1).unwrap();
/// assert!(r.value.is_finite());
/// ```
///
/// # See also
///
/// [`l_coefficients`]; [elliptic curve](https://en.wikipedia.org/wiki/Elliptic_curve).
pub fn l_value_at_1(coeffs: &[i64], conductor: u64, root_number: i32) -> Result<LValue, Error> {
    if coeffs.is_empty() {
        return Err(bad_input("coeffs", "must not be empty"));
    }
    if conductor == 0 || conductor > 1 << 53 {
        return Err(bad_input("conductor", "must satisfy 1 <= N <= 2^53"));
    }
    if root_number != 1 && root_number != -1 {
        return Err(bad_input("root_number", "must be 1 or -1"));
    }
    let c = 2.0 * core::f64::consts::PI / libm::sqrt(u64_to_f64(conductor));
    let mut total = 0.0;
    let mut n = 0.0;
    for &a in coeffs {
        n += 1.0;
        total += i64_to_f64(a) / n * libm::exp(-c * n);
    }
    let w = f64::from(root_number);
    let tail = 2.0 * libm::exp(-c * (n + 1.0)) / (1.0 - libm::exp(-c));
    Ok(LValue {
        value: (1.0 + w) * total,
        tail_bound: (1.0 + w) * tail,
    })
}

#[rustfmt::skip]
#[path = "generated/lseries.rs"]
mod forms;
pub use forms::*;
