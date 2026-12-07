//! The pyo3 module `pyrmellipticmodular._native_pyo3`.
//!
//! The exception classes have the same names, bases, fields and status numbers as
//! `python/pyrmellipticmodular/_errors.py`. A Rust [`Error`] becomes the class that the ctypes
//! layer raises for the same C status, with the same message.

use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::complete;

/// The C status kinds of `capi/include/ricemath_elliptic.h`.
const INVALID_INPUT: i32 = 1;
const UNSUPPORTED: i32 = 2;
const NO_VALUE: i32 = 3;
const NO_CONVERGENCE: i32 = 4;
const UNKNOWN_ERROR: i32 = 7;

/// The exception classes, written in Python so that they can have two bases as in `_errors.py`.
const CLASSES: &core::ffi::CStr = cr#"
"""Typed exceptions of the pyo3 module; the same classes as _errors.py."""

from enum import IntEnum

Kind = IntEnum(
    "Kind", "INVALID_INPUT UNSUPPORTED NO_VALUE NO_CONVERGENCE NULL_POINTER PANIC UNKNOWN_ERROR"
)


class ErrorDetail:
    """The error detail record; the same fields as the C struct."""

    __slots__ = ("code", "set", "expected", "found", "index", "expected_value", "found_value",
                 "field", "reason")

    def __init__(self, code, field=b"", reason=b""):
        self.code, self.set = code, 0
        self.expected = self.found = self.index = 0
        self.expected_value = self.found_value = 0.0
        self.field, self.reason = field, reason


class EllipticModularError(Exception):
    """A C status, argument position and caller-owned detail record."""

    def __init__(self, status, detail):
        self.status, self.kind = status, Kind(status & 255)
        self.kind_name = error_kind_name(status)
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(EllipticModularError, ValueError):
    """Invalid input to the C API."""


class UnsupportedError(EllipticModularError, ValueError):
    """Valid input outside the implemented domain."""


class NoValueError(EllipticModularError, ArithmeticError):
    """A result with no finite value."""


class NoConvergenceError(EllipticModularError, ArithmeticError):
    """A numerical iteration did not converge."""


class NullPointerError(EllipticModularError, ValueError):
    """A required C pointer is null."""


class PanicError(EllipticModularError, ArithmeticError):
    """The C boundary caught a panic."""


class UnknownError(EllipticModularError, Exception):
    """An unknown C failure."""


ERRORS = (
    InvalidInputError,
    UnsupportedError,
    NoValueError,
    NoConvergenceError,
    NullPointerError,
    PanicError,
    UnknownError,
)
"#;

/// The names that the module takes from the class code.
const EXPORTS: [&str; 11] = [
    "Kind",
    "ErrorDetail",
    "EllipticModularError",
    "InvalidInputError",
    "UnsupportedError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "ERRORS",
];

/// The kind name of a full status, as `rm_elliptic_error_kind_name` gives it.
#[pyfunction]
fn error_kind_name(code: i32) -> &'static str {
    match code & 255 {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        UNSUPPORTED => "unsupported",
        NO_VALUE => "no_value",
        NO_CONVERGENCE => "no_convergence",
        5 => "null_pointer",
        6 => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The status of a kind and an argument name: `kind + 256 * (position + 1)` for a known name.
fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params
        .iter()
        .position(|p| *p == name)
        .and_then(|position| i32::try_from(position + 1).ok())
        .and_then(|position| position.checked_mul(256))
        .and_then(|position| position.checked_add(kind))
        .unwrap_or(kind)
}

/// The C status, field and reason of a Rust error, with the arguments in C parameter order.
fn status_of(e: &Error, params: &[&str]) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (at(INVALID_INPUT, name, params), name, reason),
        Error::Unsupported { name, reason } => (at(UNSUPPORTED, name, params), name, reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        Error::NoConvergence { reason } => (NO_CONVERGENCE, "", reason),
        _ => (UNKNOWN_ERROR, "", ""),
    }
}

/// The exception for a full status, a field and a reason.
fn status_error(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyErr {
    let make = || -> PyResult<PyErr> {
        let module = py.import("pyrmellipticmodular._native_pyo3")?;
        let record = module.getattr("ErrorDetail")?;
        let detail = record.call1((code, field.as_bytes(), reason.as_bytes()))?;
        let errors = module.getattr("ERRORS")?.cast_into::<PyTuple>()?;
        let index = usize::try_from((code & 255) - 1).unwrap_or(usize::MAX);
        let class = match errors.get_item(index) {
            Ok(class) => class,
            Err(_) => module.getattr("UnknownError")?,
        };
        Ok(PyErr::from_value(class.call1((code, detail))?))
    };
    make().unwrap_or_else(|e| e)
}

/// The exception for a Rust error, with the arguments in C parameter order.
fn rust_error(py: Python<'_>, e: &Error, params: &[&str]) -> PyErr {
    let (code, field, reason) = status_of(e, params);
    status_error(py, code, field, reason)
}

/// The complete elliptic integral of the first kind `K(m)`.
#[pyfunction]
fn ellipk(py: Python<'_>, m: f64) -> PyResult<f64> {
    complete::ellipk(m).map_err(|e| rust_error(py, &e, &["m", "out"]))
}

/// Raise the exception of a full C status (a test hook for the status to class map).
#[pyfunction]
#[pyo3(name = "raise_status")]
fn raise_status(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, code, field, reason))
}

/// Raise the exception of one Rust error variant, with the parameters `["m", "out"]` (a test hook).
#[pyfunction]
#[pyo3(name = "raise_rust_error")]
fn raise_rust_error(py: Python<'_>, variant: &str) -> PyResult<()> {
    let e = match variant {
        "invalid_input" => Error::InvalidInput {
            name: "m",
            reason: "test reason",
        },
        "unsupported" => Error::Unsupported {
            name: "m",
            reason: "test reason",
        },
        "no_value" => Error::NoValue {
            reason: "test reason",
        },
        "no_convergence" => Error::NoConvergence {
            reason: "test reason",
        },
        _ => return Err(pyo3::exceptions::PyKeyError::new_err(variant.to_owned())),
    };
    Err(rust_error(py, &e, &["m", "out"]))
}

/// The module `pyrmellipticmodular._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let classes = PyModule::from_code(
        py,
        CLASSES,
        c"pyrmellipticmodular/_native_pyo3_errors.py",
        c"pyrmellipticmodular._native_pyo3_errors",
    )?;
    let kind_name = wrap_pyfunction!(error_kind_name, m)?;
    classes.setattr("error_kind_name", &kind_name)?;
    m.add_function(kind_name)?;
    for name in EXPORTS {
        m.add(name, classes.getattr(name)?)?;
    }
    m.add_function(wrap_pyfunction!(ellipk, m)?)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_rust_error, m)?)?;
    Ok(())
}
