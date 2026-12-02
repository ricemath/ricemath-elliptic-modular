//! Boundary and exact-lattice regressions for the fourth mutation group.
use ricemath_elliptic_modular::modular::{
    weierstrass_p, weierstrass_p_prime, weierstrass_sigma, weierstrass_zeta,
};
use ricemath_elliptic_modular::theta::theta_tau;
use ricemath_elliptic_modular::{Complex, Error};

#[test]
fn exact_lattice_points_have_poles_and_sigma_zeros() {
    // Given dyadic lattice points, when evaluated, then poles and zeros are exact.
    for tau in [
        Complex::new(0.25_f64, 0.125),
        Complex::new(0.375, 0.25),
        Complex::new(-0.125, 0.375),
        Complex::new(0.25, 1.5),
    ] {
        for n in [-8.0, -3.0, -1.0, 1.0, 3.0, 8.0] {
            for k in [-2.0, 0.0, 1.0] {
                let z = tau.scale(n) + Complex::from_real(k);
                for f in [weierstrass_p, weierstrass_p_prime, weierstrass_zeta] {
                    assert!(matches!(f(z, tau), Err(Error::NoValue { .. })), "{z:?}, {tau:?}");
                }
                assert_eq!(weierstrass_sigma(z, tau).unwrap(), Complex::zero());
            }
        }
    }
}

#[test]
fn theta_reports_transformation_overflow() {
    // Given finite inputs whose S transform overflows, when evaluated, then return NoValue.
    for (z, tau) in [
        (Complex::new(f64::MAX, 0.0), Complex::new(0.0, 0.125)),
        (Complex::zero(), Complex::new(0.0, f64::from_bits(1))),
        (Complex::new(1.0, 0.0), Complex::new(0.0, f64::from_bits(1))),
    ] {
        assert!(matches!(theta_tau(z, tau), Err(Error::NoValue { reason: "theta transformation overflow" })));
    }
}
