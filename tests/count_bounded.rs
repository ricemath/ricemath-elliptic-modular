//! `point_count_bsgs` ends for every curve over every accepted prime up to 101: it returns the
//! direct count or a named error. The input a = 24, b = 5, p = 5 used to loop forever, because
//! the quadratic twist of that curve has no `x` with a nonzero square right side.
use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::curve::{CurveFp, is_prime, point_count_work_len};

/// `x` as the signed input of `CurveFp::new`; the values here are below 101.
fn sg(x: u64) -> i64 {
    i64::try_from(x).unwrap_or(0)
}

#[test]
fn a24_b5_p5_returns_the_direct_count() {
    let c = CurveFp::new(24, 5, 5).unwrap();
    let mut work = [0_u64; 8];
    assert_eq!(
        c.point_count_bsgs(&mut work).unwrap(),
        c.point_count_legendre()
    );
}

#[test]
fn every_curve_over_each_prime_up_to_101_gives_count_or_named_error() {
    let mut checked = 0_usize;
    for p in 5_u64..=101 {
        if !is_prime(p) {
            continue;
        }
        for a in 0..p {
            for b in 0..p {
                let Ok(c) = CurveFp::new(sg(a), sg(b), p) else {
                    continue;
                };
                let mut work = [0_u64; 8];
                match c.point_count_bsgs(&mut work) {
                    Ok(n) => assert_eq!(n, c.point_count_legendre(), "a={a} b={b} p={p}"),
                    Err(Error::NoConvergence { .. } | Error::NoValue { .. }) => {}
                    Err(e) => panic!("a={a} b={b} p={p}: unexpected error {e:?}"),
                }
                // The public entry point sizes its own slice and must agree as well.
                let mut sized = vec![0_u64; point_count_work_len(p)];
                if let Ok(n) = c.point_count(&mut sized) {
                    assert_eq!(n, c.point_count_legendre(), "a={a} b={b} p={p}");
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 1000);
}
