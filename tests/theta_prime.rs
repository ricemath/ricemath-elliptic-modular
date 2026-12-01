//! Derivative oracle replay and independent theta identities (routes O and P).
use ricemath_elliptic_modular::theta::{
    theta1_prime, theta2, theta2_prime, theta3, theta3_prime, theta4, theta4_prime,
};
use ricemath_elliptic_modular::{Complex, Error, Float};

fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c[0], "theta1_prime");
        let number = |i: usize| T::from_f64(c[i].parse().unwrap());
        let z = Complex::new(number(1), number(2));
        let q = Complex::new(number(3), number(4));
        for (i, f) in [theta1_prime, theta2_prime, theta3_prime, theta4_prime]
            .into_iter()
            .enumerate()
        {
            let result = f(z, q);
            if c[5] == "ok" {
                assert_eq!(c.len(), 22);
                let offset = 6 + 4 * i;
                let expected = Complex::new(number(offset), number(offset + 1));
                let bound = number(offset + 2) * number(offset + 3) * T::EPSILON;
                let error = (result.unwrap() - expected).abs();
                assert!(
                    error <= bound,
                    "theta{}' {z:?} {q:?}: {error} > {bound}",
                    i + 1
                );
            } else {
                let valid = match (c[5], result) {
                    ("InvalidInput:q", Err(Error::InvalidInput { name: "q", .. }))
                    | ("InvalidInput:z", Err(Error::InvalidInput { name: "z", .. }))
                    | ("Unsupported:q", Err(Error::Unsupported { name: "q", .. }))
                    | ("NoValue", Err(Error::NoValue { .. })) => true,
                    _ => false,
                };
                assert!(valid, "{line}: {result:?}");
            }
        }
        if c[5] == "ok" {
            counts.0 += 1;
        } else {
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (24, 5));
}

#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/theta_prime.tsv"));
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/theta_prime_f32.tsv"));
}

fn identities<T: Float>() {
    let zero = Complex::zero();
    let close = |a: Complex<T>, b: Complex<T>| {
        assert!((a - b).abs() <= T::from_f64(256.0) * T::EPSILON * (T::ONE + b.abs()));
    };
    for (re, im) in [
        (0.1, 0.0),
        (-0.3, 0.0),
        (0.0, 0.4),
        (0.3, 0.3),
        (0.6, 0.0),
        (0.0, 0.6),
    ] {
        let q = Complex::new(T::from_f64(re), T::from_f64(im));
        close(
            theta1_prime(zero, q).unwrap(),
            theta2(zero, q).unwrap() * theta3(zero, q).unwrap() * theta4(zero, q).unwrap(),
        );
        for (x, y) in [(0.5, 0.5), (3.0, -2.0)] {
            let z = Complex::new(T::from_f64(x), T::from_f64(y));
            close(theta1_prime(-z, q).unwrap(), theta1_prime(z, q).unwrap());
            for f in [theta2_prime, theta3_prime, theta4_prime] {
                close(f(-z, q).unwrap(), -f(z, q).unwrap());
            }
            close(
                theta3_prime(z + Complex::from_real(T::PI), q).unwrap(),
                theta3_prime(z, q).unwrap(),
            );
        }
    }
    for f in [theta1_prime, theta2_prime, theta3_prime, theta4_prime] {
        assert_eq!(f(Complex::new(T::ONE, T::ONE), zero), Ok(zero));
        assert!(matches!(
            f(Complex::new(T::NAN, T::ZERO), zero),
            Err(Error::InvalidInput { name: "z", .. })
        ));
        assert!(matches!(
            f(Complex::new(T::NAN, T::ZERO), Complex::one()),
            Err(Error::InvalidInput { name: "q", .. })
        ));
    }
}
#[test]
fn properties_f64() {
    identities::<f64>();
}
#[test]
fn properties_f32() {
    identities::<f32>();
}
