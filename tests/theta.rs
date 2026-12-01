//! Oracle replay and independent identities for the Jacobi theta functions.
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_elliptic_modular::theta::{theta1, theta2, theta3, theta4};
use ricemath_elliptic_modular::{Complex, Error};

#[test]
fn theta1_f64() {
    let r = common::replay_complex::<f64, _>("theta1", theta1);
    assert_eq!((r.rows, r.error_rows), (119, 9));
}
#[test]
fn theta1_f32() {
    let r = common::replay_complex::<f32, _>("theta1", theta1);
    assert_eq!((r.rows, r.error_rows), (119, 16));
}
#[test]
fn theta2_f64() {
    let r = common::replay_complex::<f64, _>("theta2", theta2);
    assert_eq!((r.rows, r.error_rows), (119, 9));
}
#[test]
fn theta2_f32() {
    let r = common::replay_complex::<f32, _>("theta2", theta2);
    assert_eq!((r.rows, r.error_rows), (119, 16));
}
#[test]
fn theta3_f64() {
    let r = common::replay_complex::<f64, _>("theta3", theta3);
    assert_eq!((r.rows, r.error_rows), (119, 9));
}
#[test]
fn theta3_f32() {
    let r = common::replay_complex::<f32, _>("theta3", theta3);
    assert_eq!((r.rows, r.error_rows), (119, 16));
}
#[test]
fn theta4_f64() {
    let r = common::replay_complex::<f64, _>("theta4", theta4);
    assert_eq!((r.rows, r.error_rows), (119, 9));
}
#[test]
fn theta4_f32() {
    let r = common::replay_complex::<f32, _>("theta4", theta4);
    assert_eq!((r.rows, r.error_rows), (119, 16));
}

fn fourth(z: Complex<f64>) -> Complex<f64> {
    let z2 = z * z;
    z2 * z2
}

#[test]
fn jacobi_identity_and_theta1_zero() {
    for (re, im) in [(0.1, 0.0), (0.5, 0.0), (0.3, 0.4), (-0.2, 0.55)] {
        let q = Complex::new(re, im);
        let z = Complex::zero();
        let a = theta2(z, q).unwrap();
        let b = theta3(z, q).unwrap();
        let c = theta4(z, q).unwrap();
        assert!((fourth(a) + fourth(c) - fourth(b)).abs() <= 64.0 * f64::EPSILON * b.abs().powi(4));
        assert_eq!(theta1(z, q).unwrap(), Complex::zero());
    }
}

#[test]
fn periods_and_quasi_period() {
    let z = Complex::new(0.4, 0.3);
    let q = Complex::new(0.3, 0.4);
    let shifted = z + Complex::from_real(core::f64::consts::PI);
    let a = theta3(z, q).unwrap();
    let b = theta1(z, q).unwrap();
    assert!((theta3(shifted, q).unwrap() - a).abs() <= 64.0 * f64::EPSILON * (1.0 + a.abs()));
    assert!((theta1(shifted, q).unwrap() + b).abs() <= 64.0 * f64::EPSILON * (1.0 + b.abs()));
    let pi_tau = Complex::new(0.0, -1.0) * q.ln();
    let expected = (Complex::new(0.0, -2.0) * z).exp() * a / q;
    assert!(
        (theta3(z + pi_tau, q).unwrap() - expected).abs()
            <= 64.0 * f64::EPSILON * (1.0 + expected.abs())
    );
}

#[test]
fn real_inputs_have_real_values() {
    for q in [0.1_f64, 0.5] {
        for z in [0.2, 1.3] {
            for f in [theta1, theta2, theta3, theta4] {
                let v = f(Complex::from_real(z), Complex::from_real(q)).unwrap();
                assert!(v.im.abs() <= 4.0 * f64::EPSILON);
            }
        }
    }
}

#[test]
fn input_errors_and_order() {
    let z = Complex::new(0.4, 0.3);
    assert!(matches!(
        theta3(z, Complex::from_real(0.7)),
        Err(Error::Unsupported { name: "q", .. })
    ));
    assert!(matches!(
        theta3(z, Complex::one()),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    let nan = Complex::new(f64::NAN, 0.0);
    assert!(matches!(
        theta3(nan, Complex::from_real(0.5)),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert!(matches!(
        theta3(nan, Complex::one()),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        theta3(nan, Complex::from_real(0.7)),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}
