//! The nome `q(m) = exp(-pi K(1 - m) / K(m))` and its inverse, the parameter `m(q)`.
//!
//! Row `NOME-AND-INVERSE`; validated by `tests/nome.rs` and the specs named below.
//!
//! Functions (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn nome<T: Float>(m: T) -> Result<T, Error>
//! pub fn parameter_from_nome<T: Float>(q: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/nome.yaml` | `nome` | `values.tsv nome` |
//! | `spec/parameter_from_nome.yaml` | `parameter_from_nome` | `values.tsv parameter_from_nome` |
//!
//! Method (design point C6 of `PLAN.md`; keep it, the tolerance factors of the fixture rows
//! were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! `nome(m)`: input `m` finite and in `[0, 1]`, else `Error::InvalidInput` with the name
//! `"m"` (use `crate::error::check_range`). `m == 0` gives 0, `m == 1` gives 1 (exact).
//!
//! ```text
//! m <= 1/2:  kp = sqrt(1 - m); r = sqrt(kp)
//!            lam = m / (2 (1 + kp) (1 + r)^2)        (= (1 - r) / (2 (1 + r)), no cancellation)
//!            l4 = (lam^2)^2
//!            q = lam (1 + l4 (2 + l4 (15 + l4 (150 + l4 1707))))
//! m > 1/2:   q = exp(-pi g1 / g2), g1 = agm(1, sqrt(1 - m)), g2 = agm(1, sqrt(m))
//! ```
//!
//! `agm` is `crate::complete::agm` (crate-internal; it returns `Result`). The series form for
//! `m <= 1/2` keeps the relative accuracy of `q ~ m / 16` for a small `m`, where the form
//! with `exp` loses `ln(16 / m)` rounding errors.
//!
//! `parameter_from_nome(q)`: input `q` finite and in `[0, 1]`, else `Error::InvalidInput`
//! with the name `"q"`. `q == 0` gives 0. `q >= 0.9` gives 1 exactly (there `1 - m` is below
//! `1e-39`, so the nearest value of both types is 1). Else, with the sums
//! `s2 = sum over n >= 0 of q^(n (n + 1))` and `s3 = 1 + 2 sum over n >= 1 of q^(n^2)`:
//!
//! ```text
//! p = q; t2 = 1; t3 = 1; s2 = 1; s3 = 1
//! loop (at most 60 times, then Error::NoConvergence):
//!     t3 = t3 * p          (= q^(n^2))
//!     t2 = t2 * p * q      (= q^(n (n + 1)))
//!     s2 = s2 + t2; s3 = s3 + 2 t3
//!     if t3 < EPSILON / 8: stop
//!     p = p * q^2          (q^2 computed once, before the loop)
//! r = s2 / s3; m = 16 q (r^2)^2
//! ```
//!
//! This is `m = (theta2(0, q) / theta3(0, q))^4` with the factor `q^(1/4)` of `theta2` taken
//! out, so no root of `q` is rounded.

use crate::complete::{agm, ellipk};
use crate::error::{Error, check_range, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Seam, Unavailable, Uncertain, UncertainError, as_f64, check_correlation,
    near_limit, propagate_std_dev, require_slope, round_once, seam,
};

/// Converts the elliptic parameter, a number that controls the shape of the functions, into a nome. Use the nome as the input that controls a theta series.
///
/// The elliptic nome `q(m) = exp(-pi K(1 - m) / K(m))`.
///
/// # Usage
///
/// Convert a dimensionless elliptic parameter `m = k^2` to the real nome `q`;
/// use [`parameter_from_nome`] for the inverse conversion.
/// Supply finite `m` in `[0, 1]`, using the parameter rather than the modulus `k`.
/// The endpoints are exact: `q(0) = 0` and `q(1) = 1`.
/// A returned nome above `0.6` exceeds the supported range of [`crate::theta3`].
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `"m"` if `m` is not finite or outside `[0, 1]`.
/// - [`Error::NoConvergence`] if an AGM does not converge within 40 steps.
/// - [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::nome;
/// let q = nome(0.5_f64).unwrap();
/// assert!(q > 0.0 && q < 1.0);
/// assert_eq!(nome(1.0_f64).unwrap(), 1.0); // Exact endpoint.
/// ```
///
/// # See also
///
/// - [`parameter_from_nome`]: recover the parameter from a real nome.
/// - [`crate::ellipk`]: compute the complete integral used to define the nome.
/// - [`crate::theta3`]: evaluate a theta function using the nome as input.
///
/// Reading aid: [Wikipedia: Nome (mathematics)](https://en.wikipedia.org/wiki/Nome_(mathematics)).
///
/// # References
///
/// - Method: `docs/methods/nome.md#nome`
/// - `dlmf` (formula), locator: Eqs. 22.2.1, 22.2.2, <https://dlmf.nist.gov/22.2>; read directly.
pub fn nome<T: Float>(m: T) -> Result<T, Error> {
    check_range("m", m, T::ZERO, T::ONE)?;
    if m == T::ZERO || m == T::ONE {
        return Ok(m);
    }
    let q = if m <= T::HALF {
        nome_series(m)
    } else {
        nome_agm(m)?
    };
    value(q)
}

/// The series branch of [`nome`] (`m <= 1/2`), also used to measure the step at the seam.
fn nome_series<T: Float>(m: T) -> T {
    let kp = (T::ONE - m).sqrt();
    let r = kp.sqrt();
    let one_plus_r = T::ONE + r;
    let lam = m / (T::TWO * (T::ONE + kp) * (one_plus_r * one_plus_r));
    let l2 = lam * lam;
    let l4 = l2 * l2;
    lam * (T::ONE
        + l4 * (T::TWO
            + l4 * (T::from_f64(15.0) + l4 * (T::from_f64(150.0) + l4 * T::from_f64(1707.0)))))
}

/// The AGM branch of [`nome`] (`m > 1/2`), also used to measure the step at the seam.
fn nome_agm<T: Float>(m: T) -> Result<T, Error> {
    let g1 = agm(T::ONE, (T::ONE - m).sqrt())?;
    let g2 = agm(T::ONE, m.sqrt())?;
    Ok((-T::PI * g1 / g2).exp())
}

/// Converts a real nome back into the elliptic parameter that controls the shape of the functions. Use it before calling an integral or a Jacobi function when you know the nome.
///
/// The parameter `m(q) = (theta2(0, q) / theta3(0, q))^4` of an elliptic nome.
///
/// # Usage
///
/// Convert a dimensionless real nome `q` to the elliptic parameter `m = k^2`;
/// use [`nome`] for the inverse conversion. Supply finite `q` in `[0, 1]`.
/// The result is the parameter, so take its square root if you need the modulus `k`.
/// At `q = 0` the result is exactly 0; at `q >= 0.9` it is exactly 1 in both
/// `f32` and `f64`. Rounding near 1 can therefore prevent a nome round trip.
/// Unlike the theta functions, this inverse supports real nomes above `0.6`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with name `"q"` if `q` is not finite or outside `[0, 1]`.
/// - [`Error::NoConvergence`] if the theta sums do not converge within 60 terms.
/// - [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::parameter_from_nome;
/// // A nome near 1 produces a parameter that rounds to 1.
/// let m = parameter_from_nome(0.95_f64).unwrap();
/// assert_eq!(m, 1.0);
/// ```
///
/// # See also
///
/// - [`nome`]: convert the parameter back to a real nome.
/// - [`crate::theta2`]: evaluate the numerator theta function at a complex argument.
/// - [`crate::theta3`]: evaluate the denominator theta function at a complex argument.
///
/// Reading aid: [Wikipedia: Nome (mathematics)](https://en.wikipedia.org/wiki/Nome_(mathematics)).
///
/// # References
///
/// - Method: `docs/methods/nome.md#parameter_from_nome`
/// - `dlmf` (formula), locator: Eqs. 22.2.1, 22.2.2, <https://dlmf.nist.gov/22.2>; read directly.
pub fn parameter_from_nome<T: Float>(q: T) -> Result<T, Error> {
    check_range("q", q, T::ZERO, T::ONE)?;
    if q == T::ZERO {
        return Ok(T::ZERO);
    }
    if q >= T::from_f64(0.9) {
        return Ok(T::ONE);
    }
    let (s2, s3) = theta_null_sums(q)?;
    let r = s2 / s3;
    let r2 = r * r;
    value(T::from_f64(16.0) * q * (r2 * r2))
}

/// The sums `(s2, s3)` of [`parameter_from_nome`] for `0 < q < 0.9`; also used for the slope.
fn theta_null_sums<T: Float>(q: T) -> Result<(T, T), Error> {
    let q2 = q * q;
    let mut p = q;
    let (mut t2, mut t3, mut s2, mut s3) = (T::ONE, T::ONE, T::ONE, T::ONE);
    for _ in 0..60 {
        t3 = t3 * p;
        t2 = t2 * p * q;
        s2 = s2 + t2;
        s3 = s3 + T::TWO * t3;
        if t3 < T::EPSILON / T::from_f64(8.0) {
            return Ok((s2, s3));
        }
        p = p * q2;
    }
    Err(Error::NoConvergence {
        reason: "the theta-null sums of the parameter",
    })
}

/// Rounding floor of a seam step: below this the step is rounding noise, not a step.
fn step_floor(v: f64) -> f64 {
    64.0 * f64::EPSILON * (1.0 + libm::fabs(v))
}

/// The shared end of the four uncertain forms: checks, warnings, slope, seam, rounding.
///
/// `g` is the exact derivative in `f64`; `step` is the step of the value across a seam that
/// lies within 2 standard deviations of the nominal point (`None` when there is none).
fn finish<T: Float>(
    name: &'static str,
    v: T,
    s: T,
    plain: T,
    (g, step): (f64, Option<f64>),
    corr: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    if !(s >= T::ZERO && s.is_finite()) {
        return Err(UncertainError::BadStdDev { input: name });
    }
    if let Some(r) = corr {
        check_correlation(r)?;
    }
    let u = as_f64(s);
    let mut warning = near_limit(name, v, s, T::ZERO, T::ONE)?;
    if (strict || u > 0.0) && !g.is_finite() {
        require_slope(name, 1.0_f64, g).map_err(UncertainError::Unavailable)?;
    }
    // The slope of an exact input is not used.
    let g = if u == 0.0 && !g.is_finite() { 0.0 } else { g };
    let base = propagate_std_dev(&[g], &[u], None)?;
    let (mut std, mut scale) = (base, 1.0_f64);
    if let Some(st) = step {
        match seam(name, st, base) {
            Seam::Corner {
                std_dev,
                scale: sc,
                warning: w,
            } => {
                std = std_dev;
                scale = sc;
                warning = warning.or(Some(w));
            }
            Seam::Jump(j) => return Err(UncertainError::Unavailable(j)),
        }
    }
    let grad = round_once::<T>(g * scale);
    let std_t = round_once::<T>(std);
    if !grad.is_finite() || !std_t.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the std_dev or the gradient is not finite in this type",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: std_t,
            warning,
        },
        gradient: [grad],
    })
}

/// The step of `nome` across the seam `m = 1/2`, when it is within 2 standard deviations.
fn nome_step(m: f64, u: f64) -> Option<f64> {
    if !(u > 0.0 && libm::fabs(m - 0.5) <= 2.0 * u) {
        return None;
    }
    let a = nome_series(0.5_f64);
    let raw = nome_agm(0.5_f64).map_or(0.0, |b| libm::fabs(a - b));
    Some(if raw <= step_floor(a) { 0.0 } else { raw })
}

/// The slope `dq/dm = pi^2 q / (4 m (1 - m) K(m)^2)` in `f64`; `1/16` at 0, infinite at 1.
fn nome_slope(m: f64) -> f64 {
    if m <= 0.0 {
        return 1.0 / 16.0;
    }
    if m >= 1.0 {
        return f64::INFINITY;
    }
    match (nome(m), ellipk(m)) {
        (Ok(q), Ok(k)) => {
            core::f64::consts::PI * core::f64::consts::PI * q / (4.0 * m * (1.0 - m) * k * k)
        }
        _ => f64::NAN,
    }
}

fn nome_core<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (m, sd) = (v[0], s[0]);
    if !(sd >= T::ZERO && sd.is_finite()) {
        return Err(UncertainError::BadStdDev { input: "m" });
    }
    let plain = nome(m)?;
    let (m64, u) = (as_f64(m), as_f64(sd));
    finish(
        "m",
        m,
        sd,
        plain,
        (nome_slope(m64), nome_step(m64, u)),
        r,
        strict,
    )
}

/// Converts the elliptic parameter into a nome, with the standard deviation of the nome. Use it when `m` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument, `m`. The value has the bits of the plain [`nome`] result; the
/// standard deviation comes from the exact slope `pi^2 q / (4 m (1 - m) K(m)^2)`. Within 2
/// standard deviations of a limit of `[0, 1]`, or of the seam `m = 1/2` (a corner), the result
/// has the `near_limit` warning. At `m = 1` the slope is infinite: with a `std_dev` above 0 the
/// call gives [`UncertainError::Unavailable`] with a reason that names `m`. A nominal value
/// outside `[0, 1]` is the plain error.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::nome::{nome, nome_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = nome_u(Measured::new(0.3_f64, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value, nome(0.3_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`nome_propagate`] gives the gradient too; [`parameter_from_nome_u`]. Reading aid: [Wikipedia: Nome (mathematics)](https://en.wikipedia.org/wiki/Nome_(mathematics)).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::BadStdDev`]; [`UncertainError::Unavailable`] where there is no finite single slope.
///
/// # References
///
/// - Same method as [`nome`]; see its references.
pub fn nome_u<T: Float>(m: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (r, strict): (Option<&[[T; 1]; 1]>, bool) = (None, false);
    nome_core([m.value()], [m.std_dev()], r, strict).map(|p| p.output)
}

/// Converts the elliptic parameter into a nome, with the standard deviation and the gradient, and an optional correlation matrix. Use it when you need the partial derivative.
///
/// # Usage
///
/// Pass the value and the standard deviation as arrays of one element, in the order of
/// [`nome`]; pass `None` for the identity matrix. The gradient holds the partial derivative,
/// also of an exact input; at `m = 1` it is infinite, so the call gives
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::nome::nome_propagate;
/// let p = nome_propagate([0.3_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite() && p.gradient[0] > 0.0);
/// ```
///
/// # See also
///
/// [`nome_u`] takes a [`Measured`] input. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # References
///
/// - Same method as [`nome`]; see its references.
pub fn nome_propagate<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    nome_core(v, s, r, true)
}

/// The step of `parameter_from_nome` across the seam `q = 0.9`, when within 2 standard deviations.
fn pfn_step(q: f64, u: f64) -> Option<f64> {
    if !(u > 0.0 && libm::fabs(q - 0.9) <= 2.0 * u) {
        return None;
    }
    let raw = theta_null_sums(0.9_f64).map_or(0.0, |(s2, s3)| {
        let r = s2 / s3;
        let r2 = r * r;
        libm::fabs(1.0 - 16.0 * 0.9 * (r2 * r2))
    });
    Some(if raw <= step_floor(1.0) { 0.0 } else { raw })
}

/// The slope `dm/dq = 16 s2^4 (s4 / s3)^4` in `f64` (`1 - m = (s4 / s3)^4` keeps the accuracy
/// where `1 - m` is below the rounding of `m`); 16 at 0, and 0 from `q = 0.9` (the clamp).
fn pfn_slope(q: f64) -> f64 {
    if q <= 0.0 {
        return 16.0;
    }
    if q >= 0.9 {
        return 0.0;
    }
    let Ok((s2, s3)) = theta_null_sums(q) else {
        return f64::NAN;
    };
    // s4 = 1 + 2 sum (-1)^n q^(n^2)
    let (mut s4, mut t, mut p, q2) = (1.0_f64, 1.0_f64, q, q * q);
    let mut sign = -1.0_f64;
    for _ in 0..60 {
        t *= p;
        s4 += 2.0 * sign * t;
        sign = -sign;
        if t < f64::EPSILON * 1e-6 {
            break;
        }
        p *= q2;
    }
    let (s22, rr) = (s2 * s2, s4 / s3);
    let rr2 = rr * rr;
    16.0 * (s22 * s22) * (rr2 * rr2)
}

fn pfn_core<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
    strict: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let (q, sd) = (v[0], s[0]);
    if !(sd >= T::ZERO && sd.is_finite()) {
        return Err(UncertainError::BadStdDev { input: "q" });
    }
    let plain = parameter_from_nome(q)?;
    let (q64, u) = (as_f64(q), as_f64(sd));
    finish(
        "q",
        q,
        sd,
        plain,
        (pfn_slope(q64), pfn_step(q64, u)),
        r,
        strict,
    )
}

/// Converts a real nome into the elliptic parameter, with the standard deviation of the parameter. Use it when `q` has an uncertainty.
///
/// # Usage
///
/// One [`Measured`] argument, `q`. The value has the bits of the plain [`parameter_from_nome`]
/// result; the standard deviation comes from the exact slope `16 s2^4 (s4 / s3)^4`, with
/// the theta sums `s2`, `s3` and `s4`. From `q = 0.9` the plain result is exactly 1 and the slope is 0.
/// Within 2 standard deviations of a limit of `[0, 1]`, or of the seam `q = 0.9` (a corner),
/// the result has the `near_limit` warning. A nominal value outside `[0, 1]` is the plain error.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::nome::{parameter_from_nome, parameter_from_nome_u};
/// use ricemath_elliptic_modular::uncertain::Measured;
/// let r = parameter_from_nome_u(Measured::new(0.1_f64, 0.002).unwrap()).unwrap();
/// assert_eq!(r.value, parameter_from_nome(0.1_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`parameter_from_nome_propagate`] gives the gradient too; [`nome_u`]. Reading aid: [Wikipedia: Nome (mathematics)](https://en.wikipedia.org/wiki/Nome_(mathematics)).
///
/// # Errors
///
/// [`UncertainError::Plain`] as the plain call; [`UncertainError::BadStdDev`].
///
/// # References
///
/// - Same method as [`parameter_from_nome`]; see its references.
pub fn parameter_from_nome_u<T: Float>(q: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (r, strict): (Option<&[[T; 1]; 1]>, bool) = (None, false);
    pfn_core([q.value()], [q.std_dev()], r, strict).map(|p| p.output)
}

/// Converts a real nome into the elliptic parameter, with the standard deviation and the gradient, and an optional correlation matrix. Use it when you need the partial derivative.
///
/// # Usage
///
/// Pass the value and the standard deviation as arrays of one element, in the order of
/// [`parameter_from_nome`]; pass `None` for the identity matrix. The gradient holds the
/// partial derivative, also of an exact input.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::nome::parameter_from_nome_propagate;
/// let p = parameter_from_nome_propagate([0.1_f64], [0.002], None).unwrap();
/// assert!(p.gradient[0].is_finite() && p.gradient[0] > 0.0);
/// ```
///
/// # See also
///
/// [`parameter_from_nome_u`] takes a [`Measured`] input. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
///
/// # References
///
/// - Same method as [`parameter_from_nome`]; see its references.
pub fn parameter_from_nome_propagate<T: Float>(
    v: [T; 1],
    s: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    pfn_core(v, s, r, true)
}

#[rustfmt::skip]
#[path = "generated/nome.rs"]
mod forms;
pub use forms::*;
