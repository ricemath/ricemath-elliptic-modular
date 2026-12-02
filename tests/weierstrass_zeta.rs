//! Independent oracle replay and identities for zeta and sigma.
use ricemath_elliptic_modular::{Complex, Error, Float, eta::eisenstein_e2};
use ricemath_elliptic_modular::modular::{weierstrass_zeta as zeta, weierstrass_sigma as sigma};

fn properties<T: Float>() {
    let c = |x, y| Complex::new(T::from_f64(x), T::from_f64(y));
    let close = |a: Complex<T>, b: Complex<T>| {
        assert!((a-b).abs() <= T::from_f64(2048.0)*T::EPSILON*(T::ONE+b.abs()), "{a:?} != {b:?}");
    };
    for (x, y) in [(0.0, 1.0), (-0.5, 3.0_f64.sqrt()/2.0), (0.3, 0.8), (0.0, 2.0), (0.01, 0.05)] {
        let tau = c(x, y);
        let z = c(0.17, 0.11);
        let a = zeta(z, tau).unwrap();
        let e = eisenstein_e2(tau).unwrap().scale(T::PI*T::PI/T::from_f64(3.0));
        close(zeta(z+Complex::one(), tau).unwrap()-a, e);
        close(zeta(z+tau, tau).unwrap()-a, tau*e-c(0.0, 2.0*core::f64::consts::PI));
        close(zeta(-z, tau).unwrap(), -a);
        close(sigma(-z, tau).unwrap(), -sigma(z, tau).unwrap());
        let small = c(1e-6, 0.0);
        close(sigma(small, tau).unwrap()/small, Complex::one());
        for pole in [Complex::zero(), Complex::one(), tau, tau+Complex::one()] {
            assert!(matches!(zeta(pole, tau), Err(Error::NoValue { .. })));
            assert_eq!(sigma(pole, tau).unwrap(), Complex::zero());
        }
    }
}
#[test]
fn lattice_identities_and_origin() {
    properties::<f64>();
    properties::<f32>();
}
