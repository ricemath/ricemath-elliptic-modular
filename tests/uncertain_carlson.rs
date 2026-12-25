//! The `_u` and `_propagate` forms of the five Carlson functions.

use ricemath_elliptic_modular::complete::*;
use ricemath_elliptic_modular::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-0.1_f64, f64::INFINITY, f64::NAN] {
        let e = Measured::new(1.0_f64, bad).unwrap_err();
        assert!(e.to_string().contains("std_dev"));
        for r in [
            carlson_rf_propagate([1.0, 2.0, 3.0], [0.1, bad, 0.1], None),
            carlson_rd_propagate([1.0, 2.0, 3.0], [0.1, bad, 0.1], None),
            carlson_rg_propagate([1.0, 2.0, 3.0], [bad, 0.1, 0.1], None),
        ] {
            let e = r.unwrap_err();
            assert!(matches!(e, UncertainError::BadStdDev { .. }));
            assert!(e.to_string().contains("std_dev"));
        }
        assert!(carlson_rc_propagate([1.0, 2.0], [bad, 0.1], None).is_err());
        let e = carlson_rj_propagate([1.0, 2.0, 3.0, 4.0], [0.1, 0.1, 0.1, bad], None).unwrap_err();
        assert!(e.to_string().contains("std_dev"));
    }
}

#[test]
fn exact_inputs_have_plain_bits_and_zero_std_dev() {
    let (x, y, z, p) = (1.0, 2.0, 3.5, 0.75);
    let rf = carlson_rf_u(m(x, 0.0), m(y, 0.0), m(z, 0.0)).unwrap();
    let rd = carlson_rd_u(m(x, 0.0), m(y, 0.0), m(z, 0.0)).unwrap();
    let rc = carlson_rc_u(m(x, 0.0), m(y, 0.0)).unwrap();
    let rj = carlson_rj_u(m(x, 0.0), m(y, 0.0), m(z, 0.0), m(p, 0.0)).unwrap();
    let rg = carlson_rg_u(m(x, 0.0), m(y, 0.0), m(z, 0.0)).unwrap();
    assert_eq!(rf.value.to_bits(), carlson_rf(x, y, z).unwrap().to_bits());
    assert_eq!(rd.value.to_bits(), carlson_rd(x, y, z).unwrap().to_bits());
    assert_eq!(rc.value.to_bits(), carlson_rc(x, y).unwrap().to_bits());
    assert_eq!(
        rj.value.to_bits(),
        carlson_rj(x, y, z, p).unwrap().to_bits()
    );
    assert_eq!(rg.value.to_bits(), carlson_rg(x, y, z).unwrap().to_bits());
    for s in [rf.std_dev, rd.std_dev, rc.std_dev, rj.std_dev, rg.std_dev] {
        assert_eq!(s, 0.0);
    }
    let f = carlson_rf_u(
        Measured::exact(x as f32),
        Measured::exact(2.0_f32),
        Measured::exact(3.5_f32),
    )
    .unwrap();
    assert_eq!(
        f.value.to_bits(),
        carlson_rf(1.0_f32, 2.0, 3.5).unwrap().to_bits()
    );
    assert_eq!(f.std_dev, 0.0);
}

#[test]
fn plain_errors_stay() {
    assert!(matches!(
        carlson_rf_u(m(-1.0, 0.1), m(1.0, 0.1), m(1.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        carlson_rc_u(m(1.0, 0.1), m(0.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        carlson_rj_u(m(1.0, 0.1), m(1.0, 0.1), m(1.0, 0.1), m(-1.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
}

fn unavailable_names(
    r: Result<ricemath_elliptic_modular::uncertain::Uncertain<f64>, UncertainError>,
    name: &str,
) {
    match r {
        Err(UncertainError::Unavailable(u)) => {
            assert!(u.reason.contains(&format!("`{name}`")), "{}", u.reason);
        }
        other => panic!("expected unavailable, got {other:?}"),
    }
}

#[test]
fn no_slope_at_zero() {
    unavailable_names(carlson_rf_u(m(0.0, 0.1), m(1.0, 0.1), m(2.0, 0.1)), "x");
    unavailable_names(carlson_rf_u(m(1.0, 0.1), m(2.0, 0.1), m(0.0, 0.1)), "z");
    unavailable_names(carlson_rd_u(m(0.0, 0.1), m(1.0, 0.1), m(2.0, 0.1)), "x");
    unavailable_names(carlson_rd_u(m(1.0, 0.1), m(0.0, 0.1), m(2.0, 0.1)), "y");
    unavailable_names(carlson_rc_u(m(0.0, 0.1), m(2.0, 0.1)), "x");
    unavailable_names(
        carlson_rj_u(m(0.0, 0.1), m(1.0, 0.1), m(2.0, 0.1), m(3.0, 0.1)),
        "x",
    );
    unavailable_names(carlson_rg_u(m(0.0, 0.1), m(1.0, 0.1), m(2.0, 0.1)), "x");
    // The zero input is exact: the other inputs still give a result, nothing is infinite.
    let r = carlson_rf_u(m(0.0, 0.0), m(1.0, 0.1), m(2.0, 0.1)).unwrap();
    assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
    let r = carlson_rd_u(m(0.0, 0.0), m(1.0, 0.1), m(2.0, 0.1)).unwrap();
    assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
    // All exact: the plain value with std_dev 0.
    let r = carlson_rc_u(m(0.0, 0.0), m(2.0, 0.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(r.value, carlson_rc(0.0, 2.0).unwrap());
    // `_propagate` refuses also when the input is exact.
    for r in [
        carlson_rf_propagate([0.0, 1.0, 2.0], [0.0, 0.1, 0.1], None).map(|p| p.output),
        carlson_rd_propagate([0.0, 1.0, 2.0], [0.0; 3], None).map(|p| p.output),
        carlson_rc_propagate([0.0, 2.0], [0.0; 2], None).map(|p| p.output),
        carlson_rj_propagate([0.0, 1.0, 2.0, 3.0], [0.0; 4], None).map(|p| p.output),
        carlson_rg_propagate([0.0, 1.0, 2.0], [0.0; 3], None).map(|p| p.output),
    ] {
        assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    }
}

#[test]
fn near_limit_names_the_input() {
    let w = |r: ricemath_elliptic_modular::uncertain::Uncertain<f64>| {
        let w = r.warning.expect("warning");
        assert_eq!(w.kind, WarningKind::NearLimit);
        assert!(r.std_dev.is_finite());
        w.input
    };
    assert_eq!(
        w(carlson_rf_u(m(0.15, 0.1), m(1.0, 0.0), m(2.0, 0.0)).unwrap()),
        "x"
    );
    assert_eq!(
        w(carlson_rf_u(m(1.0, 0.0), m(0.15, 0.1), m(2.0, 0.0)).unwrap()),
        "y"
    );
    assert_eq!(
        w(carlson_rd_u(m(1.0, 0.0), m(2.0, 0.0), m(0.15, 0.1)).unwrap()),
        "z"
    );
    assert_eq!(w(carlson_rc_u(m(1.0, 0.0), m(0.15, 0.1)).unwrap()), "y");
    assert_eq!(w(carlson_rc_u(m(0.15, 0.1), m(1.0, 0.0)).unwrap()), "x");
    assert_eq!(
        w(carlson_rj_u(m(1.0, 0.0), m(2.0, 0.0), m(3.0, 0.0), m(0.15, 0.1)).unwrap()),
        "p"
    );
    assert_eq!(
        w(carlson_rg_u(m(1.0, 0.0), m(2.0, 0.0), m(0.15, 0.1)).unwrap()),
        "z"
    );
    assert!(
        carlson_rf_u(m(1.0, 0.01), m(2.0, 0.01), m(3.0, 0.01))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn u_and_propagate_agree_and_bad_matrices_are_refused() {
    let r = [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p = carlson_rg_propagate([1.0, 2.0, 3.0], [0.1, 0.2, 0.3], Some(&r)).unwrap();
    let q = carlson_rg_propagate([1.0, 2.0, 3.0], [0.1, 0.2, 0.3], None).unwrap();
    assert_ne!(p.output.std_dev, q.output.std_dev);
    let u = carlson_rg_u(m(1.0, 0.1), m(2.0, 0.2), m(3.0, 0.3)).unwrap();
    assert_eq!(u.std_dev, q.output.std_dev);
    let g = q.gradient;
    let w = ((g[0] * 0.1).powi(2) + (g[1] * 0.2).powi(2) + (g[2] * 0.3).powi(2)).sqrt();
    assert!((w - u.std_dev).abs() <= 1e-12 * w);
    let bad = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(matches!(
        carlson_rf_propagate([1.0, 2.0, 3.0], [0.1; 3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let diag = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(carlson_rd_propagate([1.0, 2.0, 3.0], [0.1; 3], Some(&diag)).is_err());
    let indef = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    assert!(carlson_rg_propagate([1.0, 2.0, 3.0], [0.1; 3], Some(&indef)).is_err());
    // Exact input: the gradient is still given.
    let e = carlson_rj_propagate([1.0_f64, 2.0, 3.0, 4.0], [0.0; 4], None).unwrap();
    assert!(e.gradient.iter().all(|g| g.is_finite() && *g < 0.0));
}

#[test]
fn f32_forms_round_once() {
    let a = carlson_rd_u(
        Measured::new(1.0_f32, 0.01).unwrap(),
        Measured::new(2.0_f32, 0.01).unwrap(),
        Measured::new(3.0_f32, 0.01).unwrap(),
    )
    .unwrap();
    let b = carlson_rd_u(m(1.0, 0.01), m(2.0, 0.01), m(3.0, 0.01)).unwrap();
    assert!((f64::from(a.std_dev) - b.std_dev).abs() <= 1e-6 * b.std_dev);
}
