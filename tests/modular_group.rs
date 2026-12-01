//! `reduce_tau` against every row of `tests/fixtures/reduce.tsv` (see `replay_reduce` in
//! `tests/common/mod.rs`) and the properties of route P.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_elliptic_modular::Complex;
use ricemath_elliptic_modular::modular_group::reduce_tau;

#[test]
fn reduce_tau_replays_the_fixtures() {
    let r = common::replay_reduce::<f64, _>(reduce_tau);
    assert_eq!((r.rows, r.error_rows), (44, 5));
    let r = common::replay_reduce::<f32, _>(reduce_tau);
    assert_eq!((r.rows, r.error_rows), (44, 5));
}

/// Route P: a point of the fundamental domain is its own reduction (identity matrix, root 0);
/// `tau + n` gives the same reduced point with the root `-n` modulo 24; `-1 / tau` gives the
/// same reduced point.
#[test]
fn invariance() {
    let inside = [
        Complex::new(0.1_f64, 1.2),
        Complex::new(-0.4, 0.95),
        Complex::new(0.0, 3.0),
    ];
    for t in inside {
        let r = reduce_tau(t).unwrap();
        assert_eq!((r.tau, r.a, r.b, r.c, r.d, r.eta_root), (t, 1, 0, 0, 1, 0));
        for (n, shift) in [(1_i64, 1.0_f64), (5, 5.0), (-7, -7.0), (24, 24.0)] {
            let s = reduce_tau(Complex::new(t.re + shift, t.im)).unwrap();
            assert!((s.tau - t).abs() <= 1e-14, "{t:?} + {n}");
            assert_eq!(i64::from(s.eta_root), (-n).rem_euclid(24), "{t:?} + {n}");
        }
        let inv = Complex::new(-1.0, 0.0) / t;
        let s = reduce_tau(inv).unwrap();
        assert!((s.tau - t).abs() <= 1e-14, "-1 / {t:?}");
    }
}
