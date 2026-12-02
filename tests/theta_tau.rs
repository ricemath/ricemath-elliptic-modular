//! Given finite z and upper-half-plane tau, replay route O and test route P.
use ricemath_elliptic_modular::theta::{
    theta_tau, theta1, theta1_tau, theta2, theta2_tau, theta3, theta3_tau, theta4, theta4_tau,
};
use ricemath_elliptic_modular::{Complex, Error, Float};

fn properties<T: Float>() {
    let c = |r, i| Complex::new(T::from_f64(r), T::from_f64(i));
    let close = |a: Complex<T>, b: Complex<T>| {
        assert!(
            (a - b).abs() <= T::from_f64(4096.0) * T::EPSILON * (T::ONE + b.abs()),
            "{a:?} != {b:?}"
        );
    };
    for tau in [c(0.0, 1.0), c(0.3, 0.02), c(-2.7, 0.08), c(0.5, 0.17)] {
        let zero = theta_tau(Complex::zero(), tau).unwrap();
        let fourth = |v: Complex<T>| v * v * v * v;
        close(fourth(zero[2]), fourth(zero[1]) + fourth(zero[3]));
        let z = c(0.2, -0.1);
        let values = theta_tau(z, tau).unwrap();
        for (i, f) in [theta1_tau, theta2_tau, theta3_tau, theta4_tau]
            .into_iter()
            .enumerate()
        {
            close(f(z, tau).unwrap(), values[i]);
            close(
                f(z + c(core::f64::consts::PI, 0.0), tau).unwrap(),
                values[i].scale(if i < 2 { -T::ONE } else { T::ONE }),
            );
            let factor = (c(0.0, -1.0) * (tau.scale(T::PI) + z.scale(T::TWO))).exp();
            close(
                f(z + tau.scale(T::PI), tau).unwrap(),
                factor * values[i].scale(if i == 0 || i == 3 { -T::ONE } else { T::ONE }),
            );
        }
    }
    for tau in [c(0.0, 0.17), c(0.4, 0.5), c(-0.8, 3.0)] {
        let z = c(0.3, 0.2);
        let q = (c(0.0, core::f64::consts::PI) * tau).exp();
        for (f, g) in [theta1_tau, theta2_tau, theta3_tau, theta4_tau]
            .into_iter()
            .zip([theta1, theta2, theta3, theta4])
        {
            close(f(z, tau).unwrap(), g(z, q).unwrap());
        }
    }
    for f in [theta1, theta2, theta3, theta4] {
        assert!(matches!(
            f(c(0.0, 0.0), c(0.7, 0.0)),
            Err(Error::Unsupported { name: "q", .. })
        ));
    }
}

#[test]
fn given_tau_when_evaluated_then_identities_hold() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c[0], "theta1_tau");
        let number = |i: usize| T::from_f64(c[i].parse().unwrap());
        let z = Complex::new(number(1), number(2));
        let tau = Complex::new(number(3), number(4));
        let all = theta_tau(z, tau);
        for (i, f) in [theta1_tau, theta2_tau, theta3_tau, theta4_tau]
            .into_iter()
            .enumerate()
        {
            let result = f(z, tau);
            if c[5] == "ok" {
                assert_eq!(c.len(), 22);
                let offset = 6 + 4 * i;
                let expected = Complex::new(number(offset), number(offset + 1));
                let bound = number(offset + 2) * number(offset + 3) * T::EPSILON;
                assert!(bound.is_finite() && bound > T::ZERO);
                let value = result.unwrap();
                assert_eq!(all.unwrap()[i], value);
                let error = (value - expected).abs();
                assert!(
                    error <= bound,
                    "theta{} {z:?} {tau:?}: {error} > {bound}",
                    i + 1
                );
            } else {
                let matches = |result| {
                    matches!(
                        (c[5], result),
                        (
                            "InvalidInput:tau",
                            Err(Error::InvalidInput { name: "tau", .. })
                        ) | ("InvalidInput:z", Err(Error::InvalidInput { name: "z", .. }))
                            | ("NoValue", Err(Error::NoValue { .. }))
                    )
                };
                assert!(matches(result), "{line}: {result:?}");
                assert!(matches(all.map(|a| a[i])), "{line}: {all:?}");
            }
        }
        counts.0 += usize::from(c[5] == "ok");
        counts.1 += usize::from(c[5] != "ok");
    }
    assert_eq!(counts, (50, 7));
}

#[test]
fn given_generated_rows_when_replayed_then_bounds_hold() {
    replay::<f64>(include_str!("data/theta_tau.tsv"));
    replay::<f32>(include_str!("data/theta_tau_f32.tsv"));
}
