//! Observable boundary regressions for complete, Jacobi, reduction and nome mutations.
use ricemath_elliptic_modular::jacobi::{jacobi_am, jacobi_sn_cn_dn_any_m};
use ricemath_elliptic_modular::{Complex, ellipe, parameter_from_nome, reduce_tau};

#[test]
fn reduction_at_the_exact_inversion_threshold() {
    // Given a norm exactly at the documented threshold, when reduced, then no inversion occurs.
    let y = 1.0 - 4.0 * f64::EPSILON;
    assert_eq!(y * y, 1.0 - 8.0 * f64::EPSILON);
    let r = reduce_tau(Complex::new(0.0, y)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d, r.eta_root), (1, 0, 0, 1, 0));
    assert_eq!(r.tau.im.to_bits(), y.to_bits());
    // Given the adjacent point inside the threshold, then inversion is required.
    let r = reduce_tau(Complex::new(0.0, y - f64::EPSILON)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d), (0, -1, 1, 0));
    let y = 1.0 - 4.0 * f32::EPSILON;
    assert_eq!(y * y, 1.0 - 8.0 * f32::EPSILON);
    let r = reduce_tau(Complex::new(0.0, y)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d, r.eta_root), (1, 0, 0, 1, 0));
    let r = reduce_tau(Complex::new(0.0, y - f32::EPSILON)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d), (0, -1, 1, 0));
}

#[test]
fn jacobi_endpoint_bits() {
    // Given zero parameter, when evaluated, then the circular limit preserves signed zero.
    for u in [0.0_f64, -0.0, 0.5, -0.5] {
        let (s, c, d) = jacobi_sn_cn_dn_any_m(u, 0.0).unwrap();
        assert_eq!(s.to_bits(), libm::sin(u).to_bits());
        assert_eq!(c.to_bits(), libm::cos(u).to_bits());
        assert_eq!(d.to_bits(), 1.0_f64.to_bits());
        assert_eq!(jacobi_am(u, 0.0).unwrap().to_bits(), u.to_bits());
    }
}

fn simpson(f: impl Fn(f64) -> f64, upper: f64, steps: u32) -> f64 {
    let h = upper / f64::from(steps);
    let mut sum = f(0.0) + f(upper);
    for i in 1..steps {
        sum += if i % 2 == 0 { 2.0 } else { 4.0 } * f(f64::from(i) * h);
    }
    sum * h / 3.0
}

#[test]
fn complete_e_and_amplitude_against_defining_integrals() {
    // Given regular parameters, when evaluated, then independent quadrature matches E and F(am)=u.
    for m in [-3.0_f64, -0.125, 0.125, 0.5, 0.875] {
        let integral = |n| {
            simpson(
                |x| libm::sqrt(1.0 - m * libm::sin(x).powi(2)),
                core::f64::consts::FRAC_PI_2,
                n,
            )
        };
        let reference = integral(4096);
        assert!((reference - integral(2048)).abs() < 64.0 * f64::EPSILON * reference);
        assert!((ellipe(m).unwrap() - reference).abs() < 64.0 * f64::EPSILON * reference);
    }
    for m in [0.125_f64, 0.5, 0.875] {
        let phi = jacobi_am(0.75, m).unwrap();
        let integral = |n| simpson(|x| 1.0 / libm::sqrt(1.0 - m * libm::sin(x).powi(2)), phi, n);
        assert!((integral(4096) - integral(2048)).abs() < 64.0 * f64::EPSILON);
        assert!((integral(4096) - 0.75).abs() < 64.0 * f64::EPSILON);
    }
}

#[test]
fn tiny_nome_rounds_to_its_linear_limit() {
    // Given a nome whose quadratic correction is below half an ulp, then m rounds to 16q.
    for q in [f64::EPSILON / 64.0, f64::EPSILON / 32.0] {
        assert_eq!(
            parameter_from_nome(q).unwrap().to_bits(),
            (16.0 * q).to_bits()
        );
    }
    for q in [f32::EPSILON / 64.0, f32::EPSILON / 32.0] {
        assert_eq!(
            parameter_from_nome(q).unwrap().to_bits(),
            (16.0 * q).to_bits()
        );
    }
}

#[test]
fn zero_parameter_and_characteristic_boundaries() {
    use ricemath_elliptic_modular::complete::{
        carlson_rc, ellipe_incomplete, ellipf, ellippi_incomplete,
    };
    // Given either signed zero, when RC is called, then validation rejects y before its sign branch.
    for zero in [0.0_f64, -0.0] {
        assert!(matches!(
            carlson_rc(1.0, zero),
            Err(ricemath_elliptic_modular::Error::InvalidInput { name: "y", .. })
        ));
        // Given m=0, when F or E is evaluated, then the integral is exactly phi.
        for phi in [-4.0_f64, -0.0, 0.0, 0.75, 4.0] {
            assert_eq!(ellipf(phi, zero).unwrap().to_bits(), phi.to_bits());
            assert_eq!(
                ellipe_incomplete(phi, zero).unwrap().to_bits(),
                phi.to_bits()
            );
        }
        // Given n=0, when Pi is evaluated, then it agrees with F.
        let got = ellippi_incomplete(zero, 0.75, 0.5).unwrap();
        assert_eq!(got.to_bits(), ellipf(0.75_f64, 0.5).unwrap().to_bits());
    }
}
