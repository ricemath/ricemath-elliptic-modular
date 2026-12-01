//! Dedekind eta fixture replay (route O) and transformation identities (route P).
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_elliptic_modular::eta::dedekind_eta;
use ricemath_elliptic_modular::{Complex, Error};

#[test]
fn dedekind_eta_replays_f64() {
    let r = common::replay_complex::<f64, _>("dedekind_eta", |t, _| dedekind_eta(t));
    assert_eq!((r.rows, r.error_rows), (23, 5));
}

#[test]
fn dedekind_eta_replays_f32() {
    let r = common::replay_complex::<f32, _>("dedekind_eta", |t, _| dedekind_eta(t));
    assert_eq!((r.rows, r.error_rows), (23, 5));
}

#[test]
fn translation_identity() {
    let phase = Complex::new(0.0, core::f64::consts::PI / 12.0).exp();
    for (re, im) in [(0.1, 0.8), (0.3, 0.2), (0.0, 2.0), (-0.45, 0.05)] {
        let tau = Complex::new(re, im);
        let expected = phase * dedekind_eta(tau).unwrap();
        let actual = dedekind_eta(tau + Complex::one()).unwrap();
        assert!(
            (actual - expected).abs() <= 64.0 * f64::EPSILON * (1.0 + expected.abs()),
            "tau = {tau:?}: actual = {actual:?}, expected = {expected:?}"
        );
    }
}

#[test]
fn inversion_identity() {
    for (re, im) in [(0.1, 0.8), (0.3, 0.2), (0.0, 2.0), (-0.45, 0.05)] {
        let tau = Complex::new(re, im);
        let expected = Complex::new(im, -re).sqrt() * dedekind_eta(tau).unwrap();
        let actual = dedekind_eta(-Complex::one() / tau).unwrap();
        assert!(
            (actual - expected).abs() <= 256.0 * f64::EPSILON * (1.0 + expected.abs()),
            "tau = {tau:?}: actual = {actual:?}, expected = {expected:?}"
        );
    }
}

#[test]
fn value_at_i() {
    let expected = 3.625_609_908_221_908 / (2.0 * libm::pow(core::f64::consts::PI, 0.75));
    let actual = dedekind_eta(Complex::new(0.0_f64, 1.0)).unwrap();
    assert!((actual.re - expected).abs() <= 16.0 * f64::EPSILON);
    assert!(actual.im.abs() <= 4.0 * f64::EPSILON);
}

#[test]
fn invalid_tau() {
    for tau in [Complex::new(0.0, 0.0), Complex::new(f64::NAN, 1.0)] {
        assert!(matches!(
            dedekind_eta(tau),
            Err(Error::InvalidInput { name: "tau", .. })
        ));
    }
}
