//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal: a function calls the input
//! checks first and computes nothing before they pass.

use core::fmt;

use crate::complex::Complex;
use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside the domain of the function (for
    /// example `m > 1`, `|q| >= 1`, or `Im tau <= 0`).
    InvalidInput {
        /// The name of the input (`"m"`, `"u"`, `"z"`, `"q"`, `"tau"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The input is valid, but release 0.1 does not compute the function there (for example
    /// a theta function with `|q|` above the limit of design point C9).
    Unsupported {
        /// The name of the input.
        name: &'static str,
        /// The limit.
        reason: &'static str,
    },
    /// The inputs are valid, but the value is not a finite value of the type (a pole, or a
    /// result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration did not meet its stop rule within its limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::Unsupported { name, reason } => write!(f, "unsupported input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite (name `name`).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that both parts of `z` are finite (name `name`).
pub(crate) fn check_finite_c<T: Float>(name: &'static str, z: Complex<T>) -> Result<(), Error> {
    if z.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "both parts must be finite",
        })
    }
}

/// Checks that `v` is in `[lo, hi]` (NaN fails; name `name`).
pub(crate) fn check_range<T: Float>(name: &'static str, v: T, lo: T, hi: T) -> Result<(), Error> {
    if v >= lo && v <= hi {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "outside the domain of the function",
        })
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`].
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

/// Returns `z` when both parts are finite, else [`Error::NoValue`].
pub(crate) fn value_c<T: Float>(z: Complex<T>) -> Result<Complex<T>, Error> {
    if z.is_finite() {
        Ok(z)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_finite_c, check_range, value, value_c};
    use crate::complex::Complex;

    #[test]
    fn checks() {
        assert_eq!(check_finite("u", 1.0_f64), Ok(()));
        assert!(matches!(
            check_finite("u", f64::NAN),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        assert!(check_finite("u", f32::INFINITY).is_err());
        assert_eq!(check_finite_c("z", Complex::new(1.0_f64, -2.0)), Ok(()));
        assert!(check_finite_c("z", Complex::new(1.0_f32, f32::NEG_INFINITY)).is_err());
        assert_eq!(check_range("m", 0.0_f64, 0.0, 1.0), Ok(()));
        assert_eq!(check_range("m", 1.0_f32, 0.0, 1.0), Ok(()));
        assert!(matches!(
            check_range("m", 1.5_f64, 0.0, 1.0),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(check_range("m", f64::NAN, 0.0, 1.0).is_err());
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert!(value_c(Complex::new(f64::NAN, 0.0)).is_err());
        assert_eq!(
            value_c(Complex::new(1.0_f32, 2.0)),
            Ok(Complex::new(1.0, 2.0))
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        extern crate std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "m",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input m: x");
        assert_eq!(
            Error::Unsupported {
                name: "q",
                reason: "r"
            }
            .to_string(),
            "unsupported input q: r"
        );
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
