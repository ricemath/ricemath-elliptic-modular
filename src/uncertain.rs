//! Uncertain numbers: the shared types and the propagation core.
//!
//! A [`Measured`] input is a value with a standard deviation. An [`Uncertain`] output is a
//! value, a standard deviation and an optional [`Warning`]. The helpers of this module
//! compute the standard deviation of an output from the gradient and the input standard
//! deviations (first-order propagation), check a correlation matrix, and decide what a
//! seam (a place where the formula changes) does to the result. Nothing here allocates.
//!
//! The scope of the functions and their seams is in `docs/uncertainty-scope.md`.

use core::fmt;

use crate::error::{Error, check_range};
use crate::float::Float;

/// A value with a standard deviation, as an input of a function.
///
/// The fields are private. `new` checks the standard deviation only; the function that
/// receives the value checks its range, as the plain call does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured input from a value and a standard deviation. Use it for an input that has an uncertainty.
    ///
    /// # Usage
    ///
    /// Use it for an input that has an uncertainty. The value is not checked here.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::uncertain::Measured;
    /// let m = Measured::new(0.5_f64, 0.01).unwrap();
    /// assert_eq!(m.value(), 0.5);
    /// assert!(Measured::new(0.5_f64, -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`] makes an input with no uncertainty. Reading aid: [Wikipedia: Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measurednew`
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        // `!(x >= 0)` is true for NaN; the finite check refuses infinity.
        if std_dev >= T::ZERO && std_dev.is_finite() {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes an input with standard deviation 0. Use it for an input that is exact.
    ///
    /// # Usage
    ///
    /// Use it for an input that is exact.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`] makes an input with an uncertainty. Reading aid: [Wikipedia: Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredexact`
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// Reads the value. Use it to get the nominal value.
    ///
    /// # Usage
    ///
    /// Use it to get the nominal value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f32).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`] reads the standard deviation. Reading aid: [Wikipedia: Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredvalue`
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// Reads the standard deviation. Use it to get the uncertainty of an input.
    ///
    /// # Usage
    ///
    /// Use it to get the uncertainty of the input.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_elliptic_modular::uncertain::Measured;
    /// assert_eq!(Measured::new(1.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`] reads the value. Reading aid: [Wikipedia: Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredstd_dev`
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a [`Warning`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input,
    /// or the result is at a corner of the function.
    NearLimit,
}

/// A warning on a result. It is not a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A value with its standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// Why one output has no uncertain value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function that has more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The name of the input; empty when not known.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The result has no uncertainty.
    Unavailable(Unavailable),
    /// The plain call failed.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives of the output with respect to the inputs.
    pub gradient: [T; N],
}

/// Tolerance of the correlation checks (symmetry, unit diagonal, pivots of the Cholesky test).
const CORR_TOL: f64 = 1e-12;

/// Checks a correlation matrix: symmetric, diagonal 1, positive semidefinite. Use it before propagating with a matrix that the caller gives.
///
/// # Usage
///
/// Call it before [`propagate_std_dev`] when the caller gives a matrix. The tolerance is
/// `1e-12` for the symmetry, the diagonal and the pivots of a Cholesky-style test in `f64`
/// (a pivot in `[-1e-12, 1e-12]` is a zero; its column must then be zero within the same
/// tolerance). It does not allocate.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::uncertain::check_correlation;
/// assert!(check_correlation(&[[1.0_f64, 0.5], [0.5, 1.0]]).is_ok());
/// assert!(check_correlation(&[[1.0_f64, 2.0], [2.0, 1.0]]).is_err());
/// ```
///
/// # See also
///
/// [`propagate_std_dev`] uses the matrix. Reading aid: [Wikipedia: Correlation](https://en.wikipedia.org/wiki/Correlation).
///
/// # Errors
///
/// [`UncertainError::BadCorrelation`] with the reason.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#check_correlation`
pub fn check_correlation<T: Float, const N: usize>(r: &[[T; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let mut a = [[0.0_f64; N]; N];
    for (row_a, row_r) in a.iter_mut().zip(r.iter()) {
        for (x, v) in row_a.iter_mut().zip(row_r.iter()) {
            *x = v.to_f64();
            if !x.is_finite() {
                return bad("has a value that is infinite or NaN");
            }
        }
    }
    for i in 0..N {
        if libm::fabs(at(&a, i, i) - 1.0) > CORR_TOL {
            return bad("has a diagonal value other than 1");
        }
        for j in 0..i {
            if libm::fabs(at(&a, i, j) - at(&a, j, i)) > CORR_TOL {
                return bad("is not symmetric");
            }
        }
    }
    // Cholesky-style test: l[i][j] for j <= i, in place in the lower triangle of `a`.
    for j in 0..N {
        let mut d = at(&a, j, j);
        for k in 0..j {
            d -= at(&a, j, k) * at(&a, j, k);
        }
        if d < -CORR_TOL {
            return bad("is not positive semidefinite");
        }
        let zero = d <= CORR_TOL;
        let p = if zero { 0.0 } else { libm::sqrt(d) };
        for i in (j + 1)..N {
            let mut s = at(&a, i, j);
            for k in 0..j {
                s -= at(&a, i, k) * at(&a, j, k);
            }
            if zero && libm::fabs(s) > CORR_TOL {
                return bad("is not positive semidefinite");
            }
            put(&mut a, i, j, if zero { 0.0 } else { s / p });
        }
        put(&mut a, j, j, p);
    }
    Ok(())
}

/// Reads `a[i][j]`; 0 outside the matrix (the callers stay inside).
fn at<const N: usize>(a: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    a.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)
}

/// Writes `a[i][j]`; nothing outside the matrix.
fn put<const N: usize>(a: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(x) = a.get_mut(i).and_then(|row| row.get_mut(j)) {
        *x = v;
    }
}

/// Computes `sqrt(sum g[i] g[j] u[i] u[j] r[i][j])`, the standard deviation of an output. Use it to get the standard deviation of an output from its gradient.
///
/// # Usage
///
/// `g` is the gradient, `u` the input standard deviations, `r` the correlation matrix
/// (`None` is the identity). An input with `u = 0` is exact and adds nothing, even when
/// its gradient is not finite. The sum is in `f64`. A sum that is slightly negative from
/// rounding gives 0. The matrix is not checked here: call [`check_correlation`] first.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::uncertain::propagate_std_dev;
/// let s = propagate_std_dev(&[3.0_f64, 4.0], &[1.0, 1.0], None).unwrap();
/// assert!((s - 5.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`check_correlation`] checks the matrix. Reading aid: [Wikipedia: Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`] when a `u` is negative, infinite or NaN;
/// [`UncertainError::Unavailable`] when a gradient of an input with `u > 0` is not finite
/// or the result is not finite.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#propagate_std_dev`
pub fn propagate_std_dev<T: Float, const N: usize>(
    g: &[T; N],
    u: &[T; N],
    r: Option<&[[T; N]; N]>,
) -> Result<T, UncertainError> {
    let mut w = [0.0_f64; N];
    for ((wi, gi), ui) in w.iter_mut().zip(g.iter()).zip(u.iter()) {
        let ui = ui.to_f64();
        if !(ui >= 0.0 && ui.is_finite()) {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        if ui > 0.0 {
            let gi = gi.to_f64();
            if !gi.is_finite() {
                return Err(UncertainError::Unavailable(Unavailable {
                    reason: "the gradient of an input with a std_dev is not finite",
                }));
            }
            *wi = gi * ui;
        }
    }
    let mut sum = 0.0_f64;
    for (i, wi) in w.iter().enumerate() {
        for (j, wj) in w.iter().enumerate() {
            let c = match r {
                Some(m) => m
                    .get(i)
                    .and_then(|row| row.get(j))
                    .map_or(0.0, |v| v.to_f64()),
                None if i == j => 1.0,
                None => 0.0,
            };
            if c != 0.0 {
                sum += wi * wj * c;
            }
        }
    }
    if sum < 0.0 {
        sum = 0.0;
    }
    let s = libm::sqrt(sum);
    let out = T::from_f64(s);
    if s.is_finite() && out.is_finite() {
        Ok(out)
    } else {
        Err(UncertainError::Unavailable(Unavailable {
            reason: "the std_dev is not finite",
        }))
    }
}

/// Tests whether the nominal value plus or minus 2 standard deviations leaves `[lo, hi]`. Use it to find out whether an input is near the limit of its range.
///
/// # Usage
///
/// Gives the `near_limit` warning that names `input`; it is not a failure. A nominal value
/// outside `[lo, hi]` (or NaN) is an error, as in the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::uncertain::near_limit;
/// let w = near_limit("m", 0.99_f64, 0.01, 0.0, 1.0).unwrap();
/// assert!(w.is_some());
/// assert!(near_limit("m", 1.5_f64, 0.01, 0.0, 1.0).is_err());
/// ```
///
/// # See also
///
/// [`Uncertain`] carries the warning. Reading aid: [Wikipedia: Confidence interval](https://en.wikipedia.org/wiki/Confidence_interval).
///
/// # Errors
///
/// [`UncertainError::Plain`] with `Error::InvalidInput` when the nominal value is outside.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#near_limit`
pub fn near_limit<T: Float>(
    input: &'static str,
    nominal: T,
    std_dev: T,
    lo: T,
    hi: T,
) -> Result<Option<Warning>, UncertainError> {
    check_range(input, nominal, lo, hi)?;
    let two = T::TWO * std_dev;
    if nominal - two < lo || nominal + two > hi {
        Ok(Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        }))
    } else {
        Ok(None)
    }
}

/// What a seam does to the result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seam<T> {
    /// The step is small: use the `std_dev`, scale the gradient of the side that gave `u`.
    Corner {
        /// The new standard deviation, `u + s`.
        std_dev: T,
        /// The factor for the gradient, `(u + s) / u` (1 when `u` is 0).
        scale: T,
        /// The warning.
        warning: Warning,
    },
    /// The step is large: the output has no uncertain value.
    Jump(Unavailable),
}

/// Decides CORNER or JUMP at a seam. Use it where the formula of a function changes.
///
/// # Usage
///
/// `s` is the step of the output value across the seam; `u` is the `std_dev` that the full
/// gradient of one side gives (use that side only, never mix slopes). With `s <= 0.01 u`
/// the result is a corner: `std_dev` `u + s`, gradient scale `(u + s) / u`, `near_limit`
/// warning that names `input`. Else it is a jump.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::uncertain::{Seam, seam};
/// assert!(matches!(seam("m", 0.001_f64, 1.0), Seam::Corner { .. }));
/// assert!(matches!(seam("m", 0.5_f64, 1.0), Seam::Jump(_)));
/// ```
///
/// # See also
///
/// [`near_limit`] gives the warning for a range. Reading aid: [Wikipedia: Classification of discontinuities](https://en.wikipedia.org/wiki/Classification_of_discontinuities).
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#seam`
#[must_use]
pub fn seam<T: Float>(input: &'static str, s: T, u: T) -> Seam<T> {
    let s = s.abs();
    let ok = s.is_finite() && u.is_finite() && s <= T::from_f64(0.01) * u;
    if ok {
        Seam::Corner {
            std_dev: u + s,
            scale: if u > T::ZERO { (u + s) / u } else { T::ONE },
            warning: Warning {
                kind: WarningKind::NearLimit,
                input,
            },
        }
    } else {
        Seam::Jump(Unavailable {
            reason: "the value jumps across a seam",
        })
    }
}

/// Checks that an input with a `std_dev` has a finite single derivative. Use it before a slope of an input enters the sum.
///
/// # Usage
///
/// An input with `std_dev > 0` and a derivative that is not finite gives
/// [`Unavailable`]; its reason names the input. An exact input needs no slope.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::uncertain::require_slope;
/// assert!(require_slope("m", 0.1_f64, 2.0).is_ok());
/// assert!(require_slope("m", 0.1_f64, f64::INFINITY).is_err());
/// assert!(require_slope("m", 0.0_f64, f64::INFINITY).is_ok());
/// ```
///
/// # See also
///
/// [`seam`] decides a seam. Reading aid: [Wikipedia: Derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # Errors
///
/// [`Unavailable`] with a reason that names the input.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#require_slope`
pub fn require_slope<T: Float>(
    input: &'static str,
    std_dev: T,
    derivative: T,
) -> Result<(), Unavailable> {
    if std_dev > T::ZERO && !derivative.is_finite() {
        Err(Unavailable {
            reason: match input {
                "m" => "input `m` has no finite single derivative",
                "n" => "input `n` has no finite single derivative",
                "phi" => "input `phi` has no finite single derivative",
                "x" => "input `x` has no finite single derivative",
                "y" => "input `y` has no finite single derivative",
                "z" => "input `z` has no finite single derivative",
                "p" => "input `p` has no finite single derivative",
                _ => "an input has no finite single derivative",
            },
        })
    } else {
        Ok(())
    }
}

/// Rounds a value computed in `f64` once to the type `T`. Use it at the end of an `f32` form.
///
/// # Usage
///
/// The `f32` forms calculate in `f64` and call this at the end.
///
/// # Examples
///
/// ```
/// use ricemath_elliptic_modular::uncertain::round_once;
/// assert_eq!(round_once::<f32>(0.1_f64), 0.1_f32);
/// ```
///
/// # See also
///
/// [`Float::from_f64`] is the conversion that it uses. Reading aid: [Wikipedia: Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic).
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#round_once`
#[must_use]
pub fn round_once<T: Float>(v: f64) -> T {
    T::from_f64(v)
}

/// Converts a value to `f64` for the calculation of the uncertain forms. Use it at the start of a `_u` or `_propagate` form.
///
/// The uncertain forms of `f32` calculate in `f64` (see [`round_once`]); this is the one
/// conversion that they use on the way in.
pub(crate) fn as_f64<T: Float>(v: T) -> f64 {
    v.to_f64()
}
