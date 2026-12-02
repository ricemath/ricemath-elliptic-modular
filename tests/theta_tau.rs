//! Given finite z and upper-half-plane tau, replay route O and test route P.
use ricemath_elliptic_modular::theta::{
    theta1, theta1_tau, theta2, theta2_tau, theta3, theta3_tau, theta4, theta4_tau,
    theta_tau,
};
use ricemath_elliptic_modular::{Complex, Error, Float};

fn properties<T: Float>() {
    let c = |r, i| Complex::new(T::from_f64(r), T::from_f64(i));
    let close = |a: Complex<T>, b: Complex<T>| {
        assert!((a - b).abs() <= T::from_f64(4096.0) * T::EPSILON * (T::ONE + b.abs()), "{a:?} != {b:?}");
    };
    for tau in [c(0.0, 1.0), c(0.3, 0.02), c(-2.7, 0.08), c(0.5, 0.17)] {
        let zero = theta_tau(Complex::zero(), tau).unwrap();
        let fourth = |v: Complex<T>| v * v * v * v;
        close(fourth(zero[2]), fourth(zero[1]) + fourth(zero[3]));
        let z = c(0.2, -0.1);
        let values = theta_tau(z, tau).unwrap();
        for (i, f) in [theta1_tau, theta2_tau, theta3_tau, theta4_tau].into_iter().enumerate() {
            close(f(z, tau).unwrap(), values[i]);
            close(f(z + c(core::f64::consts::PI, 0.0), tau).unwrap(), values[i].scale(if i < 2 { -T::ONE } else { T::ONE }));
            let factor = (c(0.0, -1.0) * (tau.scale(T::PI) + z.scale(T::TWO))).exp();
            close(f(z + tau.scale(T::PI), tau).unwrap(), factor * values[i].scale(if i == 0 || i == 3 { -T::ONE } else { T::ONE }));
        }
    }
    for tau in [c(0.0, 0.17), c(0.4, 0.5), c(-0.8, 3.0)] {
        let z = c(0.3, 0.2);
        let q = (c(0.0, core::f64::consts::PI) * tau).exp();
        for (f, g) in [theta1_tau, theta2_tau, theta3_tau, theta4_tau].into_iter().zip([theta1, theta2, theta3, theta4]) {
            close(f(z, tau).unwrap(), g(z, q).unwrap());
        }
    }
    for f in [theta1, theta2, theta3, theta4] {
        assert!(matches!(f(c(0.0, 0.0), c(0.7, 0.0)), Err(Error::Unsupported { name: "q", .. })));
    }
}

#[test]
fn given_tau_when_evaluated_then_identities_hold() {
    properties::<f64>();
    properties::<f32>();
}
