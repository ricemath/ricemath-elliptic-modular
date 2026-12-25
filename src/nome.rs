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

use crate::complete::agm;
use crate::error::{Error, check_range, value};
use crate::float::Float;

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
