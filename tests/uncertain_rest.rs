//! Measured forms preserve values and propagate independent real fields.
use ricemath_elliptic_modular::curve::{euler_factor, euler_factor_u};
use ricemath_elliptic_modular::jacobi_complex::*;
use ricemath_elliptic_modular::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_elliptic_modular::{Complex, Float};

fn measured<T: Float>(v: T, s: T) -> Measured<T> {
    Measured::new(v, s).unwrap()
}

#[test]
fn euler_factor_matches_analytic_derivative_and_plain_bits() {
    // Given exact prime data and measured s, propagation uses d(1/D)/ds = -D'/D².
    for good in [false, true] {
        for s in [-0.5_f64, 0.0, 1.0, 2.0, 5.0] {
            let r = euler_factor_u(-2, 5, good, measured(s, 0.01)).unwrap();
            let v = euler_factor(-2, 5, good, s).unwrap();
            let t = -2.0 * 5.0_f64.powf(-s);
            let q = if good {
                5.0_f64.powf(1.0 - 2.0 * s)
            } else {
                0.0
            };
            let slope = -5.0_f64.ln() * (t - 2.0 * q) * v * v;
            assert_eq!(r.value.to_bits(), v.to_bits());
            assert!((r.std_dev - slope.abs() * 0.01).abs() <= 1e-6 * r.std_dev);
        }
    }
    assert_eq!(
        euler_factor_u(-2, 5, true, measured(2.0, 0.0))
            .unwrap()
            .std_dev,
        0.0
    );
    assert!(matches!(
        euler_factor_u(0, 1, true, measured(2.0, 0.1)),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn complex_values_and_single_forms_match_plain_bits() {
    for (x, y, m) in [(0.2_f64, 0.1, 0.3), (-1.2, 0.4, 0.7), (0.0, 0.0, 0.5)] {
        let args = [measured(x, 0.001), measured(y, 0.002), measured(m, 0.001)];
        let r = jacobi_sn_cn_dn_complex_u(args[0], args[1], args[2]).unwrap();
        let (sn, cn, dn) = jacobi_sn_cn_dn_complex(Complex::new(x, y), m).unwrap();
        let singles = [
            jacobi_sn_complex_u(args[0], args[1], args[2]).unwrap(),
            jacobi_cn_complex_u(args[0], args[1], args[2]).unwrap(),
            jacobi_dn_complex_u(args[0], args[1], args[2]).unwrap(),
        ];
        for ((pair, plain), single) in r.chunks_exact(2).zip([sn, cn, dn]).zip(singles) {
            assert_eq!(pair[0].value.to_bits(), plain.re.to_bits());
            assert_eq!(pair[1].value.to_bits(), plain.im.to_bits());
            assert_eq!(pair, single);
        }
    }
    let r = jacobi_sn_cn_dn_complex_u(
        measured(0.2_f32, 0.001),
        measured(0.1, 0.001),
        measured(0.3, 0.001),
    )
    .unwrap();
    let (sn, cn, dn) = jacobi_sn_cn_dn_complex(Complex::new(0.2_f32, 0.1), 0.3).unwrap();
    for (pair, plain) in r.chunks_exact(2).zip([sn, cn, dn]) {
        assert_eq!(pair[0].value.to_bits(), plain.re.to_bits());
        assert_eq!(pair[1].value.to_bits(), plain.im.to_bits());
    }
}

#[test]
fn complex_slopes_match_analytic_argument_derivatives() {
    // Given independent real and imaginary inputs, use the holomorphic derivatives
    // sn'=cn*dn, cn'=-sn*dn, dn'=-m*sn*cn and the Cauchy-Riemann equations.
    for m in [0.0, 0.3, 0.8, 1.0] {
        let (sn, cn, dn) = jacobi_sn_cn_dn_complex(Complex::new(0.4, 0.2), m).unwrap();
        let derivatives = [cn * dn, -(sn * dn), (sn * cn).scale(-m)];
        let r =
            jacobi_sn_cn_dn_complex_u(measured(0.4, 0.002), measured(0.2, 0.003), measured(m, 0.0))
                .unwrap();
        for (pair, g) in r.chunks_exact(2).zip(derivatives) {
            let expected = [
                (g.re * 0.002).hypot(g.im * 0.003),
                (g.im * 0.002).hypot(g.re * 0.003),
            ];
            for (a, b) in pair.iter().zip(expected) {
                assert!(
                    (a.std_dev - b).abs() <= 1e-6 * b.max(1e-15),
                    "{} {b}",
                    a.std_dev
                );
            }
        }
    }
}

#[test]
fn parameter_slope_at_zero_argument_and_domain_edges() {
    // sn(0,m)=0, cn(0,m)=dn(0,m)=1 independently of m.
    for m in [0.0, 0.5, 1.0] {
        let r =
            jacobi_sn_cn_dn_complex_u(measured(0.0, 0.0), measured(0.0, 0.0), measured(m, 0.01))
                .unwrap();
        assert!(r.iter().all(|o| o.std_dev == 0.0));
        if m != 0.5 {
            assert_eq!(r[0].warning.unwrap().kind, WarningKind::NearLimit);
        }
    }
    let r = jacobi_sn_cn_dn_complex_u(measured(0.2, 0.0), measured(0.1, 0.0), measured(0.5, 0.0))
        .unwrap();
    assert!(r.iter().all(|o| o.std_dev == 0.0 && o.warning.is_none()));
    assert!(matches!(
        jacobi_sn_complex_u(
            measured(f64::NAN, 0.1),
            measured(0.1, 0.0),
            measured(0.5, 0.0)
        ),
        Err(UncertainError::Plain(_))
    ));
    assert!(matches!(
        jacobi_sn_complex_u(measured(0.1, 0.0), measured(0.1, 0.0), measured(1.1, 0.01)),
        Err(UncertainError::Plain(_))
    ));
}
