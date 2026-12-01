//! Fixture replay and route P properties for the nome and its inverse.
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::nome::{nome, parameter_from_nome};

#[test]
fn nome_replays_f64() {
    let r = common::replay_real::<f64, _>("nome", |m, _| nome(m));
    assert_eq!((r.rows, r.error_rows), (22, 4));
}

#[test]
fn nome_replays_f32() {
    let r = common::replay_real::<f32, _>("nome", |m, _| nome(m));
    assert_eq!((r.rows, r.error_rows), (17, 4));
}

#[test]
fn parameter_from_nome_replays_f64() {
    let r = common::replay_real::<f64, _>("parameter_from_nome", |q, _| parameter_from_nome(q));
    assert_eq!((r.rows, r.error_rows), (23, 3));
}

#[test]
fn parameter_from_nome_replays_f32() {
    let r = common::replay_real::<f32, _>("parameter_from_nome", |q, _| parameter_from_nome(q));
    assert_eq!((r.rows, r.error_rows), (22, 3));
}

#[test]
fn inverse_pair_and_monotonicity() {
    let mut previous = 0.0;
    for m in [1e-10_f64, 0.01, 0.3, 0.5, 0.51, 0.9, 0.999] {
        let q = nome(m).unwrap();
        let recovered = parameter_from_nome(q).unwrap();
        assert!((recovered - m).abs() <= 64.0 * f64::EPSILON * m, "m={m}");
        assert!(q > previous, "m={m}");
        previous = q;
    }
}

#[test]
fn tiny_parameter_limit() {
    let m = 1e-300_f64;
    let expected = m / 16.0;
    assert!((nome(m).unwrap() - expected).abs() <= 4.0 * f64::EPSILON * expected);
}

#[test]
fn endpoints_and_input_rules() {
    assert_eq!(nome(0.0_f64), Ok(0.0));
    assert_eq!(nome(1.0_f64), Ok(1.0));
    assert_eq!(parameter_from_nome(0.0_f64), Ok(0.0));
    assert_eq!(parameter_from_nome(0.95_f64), Ok(1.0));
    assert!(matches!(
        nome(-0.1_f64),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        parameter_from_nome(1.1_f64),
        Err(Error::InvalidInput { name: "q", .. })
    ));
}
