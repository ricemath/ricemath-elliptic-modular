//! Boundary regressions for the first elliptic mutation group.
use ricemath_elliptic_modular::modular::{weierstrass_p, weierstrass_p_prime};
use ricemath_elliptic_modular::{
    Complex, ellipe, jacobi_sn_cn_dn, nome, parameter_from_nome, reduce_tau, theta1, theta2,
    theta3, theta4,
};

#[test]
fn landen_equality_keeps_a_finite_large_argument() {
    // Given c0 = epsilon, when no Landen step is needed, then no doubling overflows.
    let u = f64::MAX;
    let (sn, cn, dn) = jacobi_sn_cn_dn(u, f64::EPSILON * f64::EPSILON).unwrap();
    assert_eq!(sn.to_bits(), libm::sin(u).to_bits());
    assert_eq!(cn.to_bits(), libm::cos(u).to_bits());
    assert_eq!(dn, 1.0);
}

#[test]
fn reduction_at_the_inversion_threshold_is_identity() {
    // Given |tau|^2 = 1 - 8 epsilon, when reduced, then equality does not invert.
    let y = 1.0 - 4.0 * f64::EPSILON;
    assert_eq!(y * y, 1.0 - 8.0 * f64::EPSILON);
    let r = reduce_tau(Complex::new(0.0, y)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d, r.eta_root), (1, 0, 0, 1, 0));
    let y = 1.0 - 4.0 * f32::EPSILON;
    let r = reduce_tau(Complex::new(0.0, y)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d, r.eta_root), (1, 0, 0, 1, 0));
}

#[test]
fn reduction_preserves_the_sign_of_the_identity_matrix() {
    // Given c = 0 and d = 1, when canonicalized, then the identity stays positive.
    let r = reduce_tau(Complex::new(0.0_f64, 2.0)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d), (1, 0, 0, 1));
}

#[test]
fn nome_at_the_self_complementary_parameter() {
    // Given m = 1-m, when forming the nome, then K(1-m)/K(m) is exactly one.
    let expected = libm::exp(-core::f64::consts::PI);
    assert!((nome(0.5_f64).unwrap() - expected).abs() <= f64::EPSILON * expected);
    let expected = libm::expf(-core::f32::consts::PI);
    assert!((nome(0.5_f32).unwrap() - expected).abs() <= 8.0 * f32::EPSILON * expected);
    assert!(
        (parameter_from_nome(libm::exp(-core::f64::consts::PI)).unwrap() - 0.5).abs()
            <= 4.0 * f64::EPSILON
    );
}

#[test]
fn complete_integral_at_zero_and_one() {
    // Given the exact endpoint integrals, when evaluated, then E(0)=pi/2 and E(1)=1.
    assert_eq!(ellipe(0.0_f64).unwrap(), core::f64::consts::FRAC_PI_2);
    assert_eq!(ellipe(1.0_f64).unwrap(), 1.0);
}

#[test]
fn theta_half_period_and_quasi_period_for_every_order() {
    // Given a period shift, when evaluating each theta order, then its sign and multiplier agree.
    let q = Complex::new(0.3_f64, 0.2);
    let z = Complex::new(0.125, 0.25);
    let period = Complex::new(0.0, -1.0) * q.ln();
    let functions: [fn(_, _) -> _; 4] = [theta1, theta2, theta3, theta4];
    for (f, sign) in functions.into_iter().zip([-1.0, 1.0, 1.0, -1.0]) {
        let expected = (Complex::new(0.0, -2.0) * z).exp() * f(z, q).unwrap() / q;
        let actual = f(z + period, q).unwrap().scale(sign);
        assert!((actual - expected).abs() <= 32.0 * f64::EPSILON * expected.abs());
    }
    let half = Complex::from_real(core::f64::consts::FRAC_PI_2);
    assert!((theta1(z + half, q).unwrap() - theta2(z, q).unwrap()).abs() < 1e-14);
    assert!((theta3(z + half, q).unwrap() - theta4(z, q).unwrap()).abs() < 1e-14);
}

#[test]
fn weierstrass_translated_poles_remain_errors() {
    // Given exact nonzero lattice points, when p or p' is evaluated, then each is a pole.
    for tau in [
        Complex::new(0.25_f64, 1.25),
        Complex::new(0.3, 0.2),
        Complex::new(-0.7, 0.1),
    ] {
        for z in [tau, -tau, tau.scale(2.0), tau + Complex::one()] {
            assert!(weierstrass_p(z, tau).is_err(), "{z:?}");
            assert!(weierstrass_p_prime(z, tau).is_err(), "{z:?}");
        }
    }
}

#[test]
fn landen_nontrivial_parameter_satisfies_both_identities() {
    // Given an interior parameter, when Landen descent finishes, then both Jacobi identities hold.
    let (sn, cn, dn) = jacobi_sn_cn_dn(1.0_f64, 0.5).unwrap();
    assert!((sn * sn + cn * cn - 1.0).abs() <= 4.0 * f64::EPSILON);
    assert!((dn * dn + 0.5 * sn * sn - 1.0).abs() <= 4.0 * f64::EPSILON);
}
