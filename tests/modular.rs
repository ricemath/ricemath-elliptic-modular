//! Fixture replays (routes O and X) and modular identities (route P).
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_elliptic_modular::modular::{
    eisenstein_e4, eisenstein_e6, klein_j, modular_discriminant,
};
use ricemath_elliptic_modular::{Complex, Error};

#[test]
fn e4_f64_replay() {
    let r = common::replay_complex::<f64, _>("eisenstein_e4", |t, _| eisenstein_e4(t));
    assert_eq!((r.rows, r.error_rows), (24, 5));
}

#[test]
fn e4_f32_replay() {
    let r = common::replay_complex::<f32, _>("eisenstein_e4", |t, _| eisenstein_e4(t));
    assert_eq!((r.rows, r.error_rows), (24, 5));
}

#[test]
fn e6_f64_replay() {
    let r = common::replay_complex::<f64, _>("eisenstein_e6", |t, _| eisenstein_e6(t));
    assert_eq!((r.rows, r.error_rows), (24, 5));
}

#[test]
fn e6_f32_replay() {
    let r = common::replay_complex::<f32, _>("eisenstein_e6", |t, _| eisenstein_e6(t));
    assert_eq!((r.rows, r.error_rows), (22, 5));
}

#[test]
fn discriminant_f64_replay() {
    let r =
        common::replay_complex::<f64, _>("modular_discriminant", |t, _| modular_discriminant(t));
    assert_eq!((r.rows, r.error_rows), (22, 5));
}

#[test]
fn discriminant_f32_replay() {
    let r =
        common::replay_complex::<f32, _>("modular_discriminant", |t, _| modular_discriminant(t));
    assert_eq!((r.rows, r.error_rows), (20, 5));
}

#[test]
fn j_f64_replay() {
    let r = common::replay_complex::<f64, _>("klein_j", |t, _| klein_j(t));
    assert_eq!((r.rows, r.error_rows), (24, 7));
}

#[test]
fn j_f32_replay() {
    let r = common::replay_complex::<f32, _>("klein_j", |t, _| klein_j(t));
    assert_eq!((r.rows, r.error_rows), (24, 9));
}

#[test]
fn special_points() {
    let i = Complex::new(0.0_f64, 1.0);
    let rho = Complex::new(-0.5, 3.0_f64.sqrt() / 2.0);
    assert!(
        (klein_j(i).unwrap() - Complex::from_real(1728.0)).abs() <= 64.0 * f64::EPSILON * 1728.0
    );
    assert!(klein_j(rho).unwrap().abs() < 1e-9);
    assert!(eisenstein_e4(rho).unwrap().abs() < 64.0 * f64::EPSILON);
    assert!(eisenstein_e6(i).unwrap().abs() < 64.0 * f64::EPSILON);
}

#[test]
fn modular_transformations() {
    for (x, y) in [(0.1_f64, 0.8), (0.3, 0.2), (-0.4, 1.7)] {
        let t = Complex::new(x, y);
        let shifted = t + Complex::one();
        let inverted = -Complex::one() / t;
        let e4 = eisenstein_e4(t).unwrap();
        let j = klein_j(t).unwrap();
        assert!(
            (eisenstein_e4(shifted).unwrap() - e4).abs() <= 64.0 * f64::EPSILON * (1.0 + e4.abs())
        );
        assert!((klein_j(shifted).unwrap() - j).abs() <= 256.0 * f64::EPSILON * (1.0 + j.abs()));
        let t2 = t * t;
        let expected = t2 * t2 * e4;
        assert!(
            (eisenstein_e4(inverted).unwrap() - expected).abs()
                <= 256.0 * f64::EPSILON * (1.0 + expected.abs())
        );
        assert!((klein_j(inverted).unwrap() - j).abs() <= 256.0 * f64::EPSILON * (1.0 + j.abs()));
    }
}

#[test]
fn discriminant_identity() {
    for (x, y) in [(0.1_f64, 0.8), (0.0, 2.0)] {
        let t = Complex::new(x, y);
        let e4 = eisenstein_e4(t).unwrap();
        let e6 = eisenstein_e6(t).unwrap();
        let delta = modular_discriminant(t).unwrap();
        assert!(
            (delta.scale(1728.0) - (e4 * e4 * e4 - e6 * e6)).abs()
                <= 1e-12 * (e4.abs().powi(3) + e6.abs().powi(2))
        );
    }
}

#[test]
fn j_rejects_nonpositive_imaginary_part() {
    for y in [0.0, -1.0] {
        assert!(matches!(
            klein_j(Complex::new(0.3_f64, y)),
            Err(Error::InvalidInput { name: "tau", .. })
        ));
    }
}
