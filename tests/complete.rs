//! `ellipk` and `ellipe` against every fixture row (routes O and X; see `tests/common/mod.rs`)
//! and the properties of route P.

#[expect(
    dead_code,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::complete::{ellipe, ellipk};

#[test]
fn ellipk_replays_the_fixtures() {
    let r = common::replay_real::<f64, _>("ellipk", |m, _| ellipk(m));
    assert_eq!((r.rows, r.error_rows), (30, 6));
    let r = common::replay_real::<f32, _>("ellipk", |m, _| ellipk(m));
    assert_eq!((r.rows, r.error_rows), (25, 6));
}

#[test]
fn ellipe_replays_the_fixtures() {
    let r = common::replay_real::<f64, _>("ellipe", |m, _| ellipe(m));
    assert_eq!((r.rows, r.error_rows), (30, 5));
    let r = common::replay_real::<f32, _>("ellipe", |m, _| ellipe(m));
    assert_eq!((r.rows, r.error_rows), (25, 5));
}

/// Route P: the Legendre relation `E K' + E' K - K K' = pi / 2` (`K' = K(1 - m)`) within
/// `32 eps K K'`, for `m` in `(0, 1)`.
#[test]
fn legendre_relation() {
    for i in 1..200 {
        let m = f64::from(i) / 200.0;
        let (k, e) = (ellipk(m).unwrap(), ellipe(m).unwrap());
        let (k1, e1) = (ellipk(1.0 - m).unwrap(), ellipe(1.0 - m).unwrap());
        let lhs = e * k1 + e1 * k - k * k1;
        assert!(
            (lhs - core::f64::consts::FRAC_PI_2).abs() <= 32.0 * f64::EPSILON * k * k1,
            "m = {m}: {lhs}"
        );
    }
}

/// Route P: `K(0) = E(0) = pi / 2`; `K` rises and `E` falls with `m` on a grid from -100
/// to `1 - 2^-40`; `E <= pi / 2 <= K` for `m` in `[0, 1)`.
#[test]
fn values_at_zero_and_monotonic() {
    let half_pi = core::f64::consts::FRAC_PI_2;
    assert!((ellipk(0.0_f64).unwrap() - half_pi).abs() <= 2.0 * f64::EPSILON);
    assert!((ellipe(0.0_f64).unwrap() - half_pi).abs() <= 2.0 * f64::EPSILON);
    assert!((ellipk(0.0_f32).unwrap() - core::f32::consts::FRAC_PI_2).abs() <= 2.0 * f32::EPSILON);
    let mut grid: Vec<f64> = (0..100).map(|i| -100.0 + 1.01 * f64::from(i)).collect();
    grid.extend([
        0.0,
        0.5,
        0.9,
        1.0 - 1e-4,
        1.0 - 1e-8,
        1.0 - 2.0_f64.powi(-40),
    ]);
    let (mut pk, mut pe) = (0.0, f64::INFINITY);
    for m in grid {
        let (k, e) = (ellipk(m).unwrap(), ellipe(m).unwrap());
        assert!(k > pk && e < pe, "m = {m}");
        if m >= 0.0 {
            assert!(e <= half_pi + 1e-15 && k >= half_pi - 1e-15, "m = {m}");
        }
        (pk, pe) = (k, e);
    }
}

/// The f32 functions agree with the f64 functions at the same input within a few f32 eps.
#[test]
fn f32_agrees_with_f64() {
    for m in [-50.0_f32, -1.0, 0.0, 0.3, 0.9, 0.999, 1.0 - 1e-6] {
        let k = f64::from(ellipk(m).unwrap());
        let k64 = ellipk(f64::from(m)).unwrap();
        assert!(
            (k - k64).abs() <= 8.0 * f64::from(f32::EPSILON) * k64,
            "m = {m}"
        );
        let e = f64::from(ellipe(m).unwrap());
        let e64 = ellipe(f64::from(m)).unwrap();
        assert!(
            (e - e64).abs() <= 64.0 * f64::from(f32::EPSILON) * e64,
            "m = {m}"
        );
    }
    assert!(matches!(
        ellipk(2.0_f32),
        Err(Error::InvalidInput { name: "m", .. })
    ));
}
