//! The `_u` and `_propagate` forms of the six elliptic integrals (rows of the definition of done).

use ricemath_elliptic_modular::complete::*;
use ricemath_elliptic_modular::uncertain::{Measured, UncertainError, WarningKind};

const MS: [f64; 6] = [-2.0, -0.5, 0.1, 0.5, 0.8, 0.95];
const PHIS: [f64; 5] = [0.3, 1.0, 2.0, 4.0, -1.2];
const NS: [f64; 4] = [-1.0, 0.2, 0.6, 0.0];

fn d4(f: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-4 * (1.0 + x.abs());
    (8.0 * (f(x + h) - f(x - h)) - (f(x + 2.0 * h) - f(x - 2.0 * h))) / (12.0 * h)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()) + 1e-11
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0_f64, f64::INFINITY, f64::NAN] {
        let e = Measured::new(0.5_f64, bad).unwrap_err();
        assert!(e.to_string().contains("std_dev"));
        let e = ellipk_propagate([0.5_f64], [bad], None).unwrap_err();
        assert!(matches!(e, UncertainError::BadStdDev { input: "m" }));
        assert!(e.to_string().contains("std_dev"));
        let e =
            ellippi_incomplete_propagate([0.1_f64, 0.5, 0.5], [0.0, bad, 0.0], None).unwrap_err();
        assert!(matches!(e, UncertainError::BadStdDev { input: "phi" }));
        assert!(ellipe_propagate([0.5_f64], [bad], None).is_err());
        assert!(ellipf_propagate([0.5_f64, 0.5], [0.0, bad], None).is_err());
        assert!(ellipe_incomplete_propagate([0.5_f64, 0.5], [bad, 0.0], None).is_err());
        assert!(ellippi_propagate([0.5_f64, 0.5], [0.0, bad], None).is_err());
    }
}

#[test]
fn exact_inputs_have_plain_bits_and_zero_std_dev() {
    for &m in &MS {
        let x = Measured::exact(m);
        assert_eq!(
            ellipk_u(x).unwrap().value.to_bits(),
            ellipk(m).unwrap().to_bits()
        );
        assert_eq!(ellipk_u(x).unwrap().std_dev, 0.0);
        assert_eq!(
            ellipe_u(x).unwrap().value.to_bits(),
            ellipe(m).unwrap().to_bits()
        );
        assert_eq!(ellipe_u(x).unwrap().std_dev, 0.0);
        for &p in &PHIS {
            let r = ellipf_u(Measured::exact(p), x).unwrap();
            assert_eq!(
                (r.value.to_bits(), r.std_dev),
                (ellipf(p, m).unwrap().to_bits(), 0.0)
            );
            let r = ellipe_incomplete_u(Measured::exact(p), x).unwrap();
            assert_eq!(
                r.value.to_bits(),
                ellipe_incomplete(p, m).unwrap().to_bits()
            );
            assert_eq!(r.std_dev, 0.0);
            let n = Measured::exact(0.3);
            let r = ellippi_incomplete_u(n, Measured::exact(p), x).unwrap();
            assert_eq!(
                r.value.to_bits(),
                ellippi_incomplete(0.3, p, m).unwrap().to_bits()
            );
            assert_eq!(r.std_dev, 0.0);
        }
        let r = ellippi_u(Measured::exact(0.3), x).unwrap();
        assert_eq!(r.value.to_bits(), ellippi(0.3, m).unwrap().to_bits());
    }
    // f32: the value is the plain f32 result.
    let r = ellipk_u(Measured::new(0.4_f32, 0.01).unwrap()).unwrap();
    assert_eq!(r.value.to_bits(), ellipk(0.4_f32).unwrap().to_bits());
    let r = ellippi_incomplete_u(
        Measured::new(0.2_f32, 0.01).unwrap(),
        Measured::new(0.9_f32, 0.01).unwrap(),
        Measured::new(0.3_f32, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        ellippi_incomplete(0.2_f32, 0.9, 0.3).unwrap().to_bits()
    );
    assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
}

#[test]
fn gradients_agree_with_independent_derivatives() {
    for &m in &MS {
        let p = ellipk_propagate([m], [0.01], None).unwrap();
        assert_eq!(p.output.value.to_bits(), ellipk(m).unwrap().to_bits());
        assert!(
            close(p.gradient[0], d4(&|x| ellipk(x).unwrap(), m)),
            "K m={m}"
        );
        let p = ellipe_propagate([m], [0.01], None).unwrap();
        assert!(
            close(p.gradient[0], d4(&|x| ellipe(x).unwrap(), m)),
            "E m={m}"
        );
        for &ph in &PHIS {
            let p = ellipf_propagate([ph, m], [0.01, 0.01], None).unwrap();
            assert!(
                close(p.gradient[0], d4(&|x| ellipf(x, m).unwrap(), ph)),
                "F phi {ph} {m}"
            );
            assert!(
                close(p.gradient[1], d4(&|x| ellipf(ph, x).unwrap(), m)),
                "F m {ph} {m}"
            );
            let p = ellipe_incomplete_propagate([ph, m], [0.01, 0.01], None).unwrap();
            assert!(
                close(p.gradient[0], d4(&|x| ellipe_incomplete(x, m).unwrap(), ph)),
                "Ei phi"
            );
            assert!(
                close(p.gradient[1], d4(&|x| ellipe_incomplete(ph, x).unwrap(), m)),
                "Ei m {ph} {m}"
            );
            for &n in &NS {
                let p = ellippi_incomplete_propagate([n, ph, m], [0.01; 3], None).unwrap();
                let g = p.gradient;
                assert!(
                    close(g[0], d4(&|x| ellippi_incomplete(x, ph, m).unwrap(), n)),
                    "Pi_i n {n} {ph} {m}"
                );
                assert!(
                    close(g[1], d4(&|x| ellippi_incomplete(n, x, m).unwrap(), ph)),
                    "Pi_i phi {n} {ph} {m}"
                );
                assert!(
                    close(g[2], d4(&|x| ellippi_incomplete(n, ph, x).unwrap(), m)),
                    "Pi_i m {n} {ph} {m}"
                );
            }
        }
        for &n in &NS {
            let p = ellippi_propagate([n, m], [0.01, 0.01], None).unwrap();
            assert!(
                close(p.gradient[0], d4(&|x| ellippi(x, m).unwrap(), n)),
                "Pi n {n} {m}"
            );
            assert!(
                close(p.gradient[1], d4(&|x| ellippi(n, x).unwrap(), m)),
                "Pi m {n} {m}"
            );
        }
    }
}

#[test]
fn u_and_propagate_agree_and_bad_matrices_are_refused() {
    let (v, s) = ([0.7_f64, 0.4], [0.01, 0.02]);
    let u = ellipf_u(
        Measured::new(v[0], s[0]).unwrap(),
        Measured::new(v[1], s[1]).unwrap(),
    )
    .unwrap();
    let id = [[1.0, 0.0], [0.0, 1.0]];
    let p = ellipf_propagate(v, s, Some(&id)).unwrap();
    assert_eq!(p.output.value.to_bits(), u.value.to_bits());
    assert_eq!(p.output.std_dev.to_bits(), u.std_dev.to_bits());
    assert_eq!(ellipf_propagate(v, s, None).unwrap().output, u);
    let g = p.gradient;
    let want = ((g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2)).sqrt();
    assert!((u.std_dev - want).abs() < 1e-14);
    // Linked: the standard deviation follows the sum with the covariance term.
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let l = ellipf_propagate(v, s, Some(&r)).unwrap().output.std_dev;
    let w2 = (g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2) + 2.0 * 0.8 * g[0] * g[1] * s[0] * s[1];
    assert!((l - w2.sqrt()).abs() < 1e-14);
    for bad in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[1.1, 0.0], [0.0, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
    ] {
        assert!(matches!(
            ellipf_propagate(v, s, Some(&bad)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    assert!(matches!(
        ellippi_propagate([0.1_f64, 0.5], [0.1, 0.1], Some(&[[1.0, 1.5], [1.5, 1.0]])),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn near_limit_names_the_input_and_range_errors_stay() {
    let r = ellipk_u(Measured::new(0.99_f64, 0.01).unwrap()).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "m"));
    assert!(r.std_dev.is_finite());
    assert!(
        ellipk_u(Measured::new(0.5_f64, 0.01).unwrap())
            .unwrap()
            .warning
            .is_none()
    );
    let r = ellippi_u(
        Measured::new(0.99_f64, 0.01).unwrap(),
        Measured::new(0.1, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "n");
    let r = ellipf_u(
        Measured::new(0.5_f64, 0.01).unwrap(),
        Measured::new(0.995, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "m");
    let r = ellippi_incomplete_u(
        Measured::new(0.1_f64, 0.01).unwrap(),
        Measured::new(0.5, 0.01).unwrap(),
        Measured::new(0.999, 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "m");
    // A nominal value outside the range gives the plain error.
    let e = ellipk_u(Measured::new(1.5_f64, 0.01).unwrap()).unwrap_err();
    assert_eq!(e, UncertainError::Plain(ellipk(1.5_f64).unwrap_err()));
    let e = ellippi_u(Measured::new(1.0_f64, 0.0).unwrap(), Measured::exact(0.5)).unwrap_err();
    assert_eq!(e, UncertainError::Plain(ellippi(1.0_f64, 0.5).unwrap_err()));
    assert!(
        ellipe_incomplete_u(Measured::exact(0.5_f64), Measured::new(2.0, 0.1).unwrap()).is_err()
    );
}

#[test]
fn no_slope_is_unavailable_and_never_infinite() {
    // E has an infinite slope at m = 1 (edge of the range).
    let p = Measured::new(1.0_f64, 0.01).unwrap();
    let e = ellipe_u(p).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(u) if u.reason.contains("`m`")));
    // Exact: the plain value with std_dev 0 in `_u`; `_propagate` is unavailable.
    let r = ellipe_u(Measured::exact(1.0_f64)).unwrap();
    assert_eq!((r.value, r.std_dev), (1.0, 0.0));
    assert!(matches!(
        ellipe_propagate([1.0_f64], [0.0], None),
        Err(UncertainError::Unavailable(_))
    ));
    // Incomplete E with a period at m = 1 has the same infinite slope.
    let e = ellipe_incomplete_u(
        Measured::new(4.0_f64, 0.01).unwrap(),
        Measured::new(1.0, 0.01).unwrap(),
    );
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    // Inside the range near the edge: a normal, finite result with the warning.
    let r = ellipe_u(Measured::new(0.999_f64, 0.001).unwrap()).unwrap();
    assert!(r.std_dev.is_finite() && r.warning.is_some());
    // Over a grid, std_dev and gradient are always finite.
    for &m in &[-5.0_f64, 0.0, 0.5, 0.999, 1.0] {
        if let Ok(p) = ellipe_propagate([m], [0.01], None) {
            assert!(p.output.std_dev.is_finite() && p.gradient[0].is_finite());
        }
    }
}
