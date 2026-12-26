//! Given a shared measured value of `ricemath-core`, when it goes into a `_u` function, then it
//! builds with no conversion; and the shared error becomes the error of this library with `?`.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_elliptic_modular::complete::ellipk_u;
use ricemath_elliptic_modular::uncertain::{Measured as Local, UncertainError};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let shared: Measured<f64> = Measured::new(0.5, 0.01).unwrap();
    let a = ellipk_u(shared).unwrap();
    let b = ellipk_u(Local::new(0.5_f64, 0.01).unwrap()).unwrap();
    assert_eq!(a, b);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let half = Fraction::new(1, 2).unwrap();
    let m = Measured::<f64>::from_fraction(half).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    let r = ellipk_u(m).unwrap();
    assert_eq!(r.std_dev, 0.0);
}

fn make(sd: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, sd)?)
}

#[test]
fn shared_error_text_is_unchanged() {
    let e = make(-1.0).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
