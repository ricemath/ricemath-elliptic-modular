//! Tests of the propagation core of `uncertain`.
use ricemath_elliptic_modular::uncertain::{
    Seam, UncertainError, check_correlation, near_limit, propagate_std_dev, require_slope,
    round_once, seam,
};

#[test]
fn correlation_checks() {
    let bad = |r| matches!(r, Err(UncertainError::BadCorrelation { .. }));
    assert!(check_correlation(&[[1.0_f64, 0.0], [0.0, 1.0]]).is_ok());
    assert!(check_correlation(&[[1.0_f64, 0.9], [0.9, 1.0]]).is_ok());
    assert!(check_correlation(&[[1.0_f64, 1.0], [1.0, 1.0]]).is_ok());
    assert!(bad(check_correlation(&[[1.0_f64, 0.5], [0.4, 1.0]])));
    assert!(bad(check_correlation(&[[2.0_f64, 0.0], [0.0, 1.0]])));
    assert!(bad(check_correlation(&[[1.0_f64, 1.5], [1.5, 1.0]])));
    // three inputs, each pair 0.9 and -0.9: not positive semidefinite
    let m = [[1.0_f64, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    assert!(bad(check_correlation(&m)));
    assert!(bad(check_correlation(&[
        [1.0_f64, f64::NAN],
        [f64::NAN, 1.0]
    ])));
    assert!(check_correlation(&[[1.0_f32, 0.3], [0.3, 1.0]]).is_ok());
}

#[test]
fn propagation_formula() {
    let g = [1.5_f64, -2.0, 0.5];
    let u = [0.1, 0.2, 0.3];
    let r = [[1.0, 0.3, -0.2], [0.3, 1.0, 0.1], [-0.2, 0.1, 1.0]];
    check_correlation(&r).unwrap();
    let mut sum = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            sum += g[i] * g[j] * u[i] * u[j] * r[i][j];
        }
    }
    let got = propagate_std_dev(&g, &u, Some(&r)).unwrap();
    assert!((got - sum.sqrt()).abs() <= 1e-12 * sum.sqrt());
    let id = propagate_std_dev(&g, &u, None).unwrap();
    let want = (2.25 * 0.01 + 4.0 * 0.04 + 0.25 * 0.09_f64).sqrt();
    assert!((id - want).abs() <= 1e-12 * want);
}

#[test]
fn exact_and_non_finite() {
    assert_eq!(
        propagate_std_dev(&[1.0_f64, 2.0], &[0.0, 0.0], None).unwrap(),
        0.0
    );
    // exact input with an infinite slope adds nothing
    assert_eq!(
        propagate_std_dev(&[f64::INFINITY], &[0.0], None).unwrap(),
        0.0
    );
    assert!(propagate_std_dev(&[f64::INFINITY], &[1.0], None).is_err());
    assert!(propagate_std_dev(&[f64::NAN], &[1.0], None).is_err());
    assert!(propagate_std_dev(&[1.0_f64], &[f64::NAN], None).is_err());
    assert!(propagate_std_dev(&[1e300_f64], &[1e300], None).is_err());
    // f32 result beyond range is refused
    assert!(propagate_std_dev(&[1e30_f32], &[1e30], None).is_err());
    // perfect anti-correlation cancels: never NaN
    let r = [[1.0_f64, -1.0], [-1.0, 1.0]];
    let s = propagate_std_dev(&[1.0, 1.0], &[1.0, 1.0], Some(&r)).unwrap();
    assert!(s.is_finite() && s.abs() < 1e-12);
}

#[test]
fn seam_corner_and_jump() {
    match seam("m", 0.005_f64, 1.0) {
        Seam::Corner {
            std_dev,
            scale,
            warning,
        } => {
            assert_eq!(std_dev, 1.005);
            assert_eq!(scale, 1.005);
            assert_eq!(warning.input, "m");
        }
        Seam::Jump(_) => panic!("expected corner"),
    }
    assert!(matches!(seam("m", 0.01_f64, 1.0), Seam::Corner { .. }));
    assert!(matches!(seam("m", 0.011_f64, 1.0), Seam::Jump(_)));
    assert!(matches!(seam("m", 0.5_f64, 1.0), Seam::Jump(u) if !u.reason.is_empty()));
    assert!(matches!(seam("m", f64::NAN, 1.0), Seam::Jump(_)));
}

#[test]
fn near_limit_warning_and_error() {
    let w = near_limit("m", 0.99_f64, 0.01, 0.0, 1.0).unwrap().unwrap();
    assert_eq!(w.input, "m");
    assert!(near_limit("m", 0.5_f64, 0.01, 0.0, 1.0).unwrap().is_none());
    assert!(near_limit("m", 0.5_f64, 0.0, 0.0, 1.0).unwrap().is_none());
    assert!(near_limit("m", 0.01_f32, 0.01, 0.0, 1.0).unwrap().is_some());
    assert!(matches!(
        near_limit("m", 1.5_f64, 0.01, 0.0, 1.0),
        Err(UncertainError::Plain(_))
    ));
    assert!(near_limit("m", f64::NAN, 0.01, 0.0, 1.0).is_err());
}

#[test]
fn slope_and_rounding() {
    assert!(require_slope("m", 0.1_f64, 1.0).is_ok());
    let e = require_slope("m", 0.1_f64, f64::NAN).unwrap_err();
    assert!(e.reason.contains("`m`"));
    assert!(require_slope("m", 0.0_f64, f64::INFINITY).is_ok());
    assert_eq!(round_once::<f32>(1.0 / 3.0), (1.0_f64 / 3.0) as f32);
}
