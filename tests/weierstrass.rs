//! Oracle replay and lattice identities for the Weierstrass functions.
use ricemath_elliptic_modular::modular::{
    weierstrass_g2, weierstrass_g3, weierstrass_p, weierstrass_p_prime,
};
use ricemath_elliptic_modular::{Complex, Error, Float};
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 3];
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        let number = |i: usize| fields[i].parse::<f64>().unwrap();
        let complex = |i| Complex::new(T::from_f64(number(i)), T::from_f64(number(i + 1)));
        let (z, tau) = (complex(1), complex(3));
        let pair = if fields[0] == "weierstrass_g2" {
            counts[0] += 1;
            [weierstrass_g2(tau), weierstrass_g3(tau)]
        } else {
            [weierstrass_p(z, tau), weierstrass_p_prime(z, tau)]
        };
        if fields[5] != "ok" {
            counts[2] += 1;
            for result in pair {
                match fields[5] {
                    "NoValue" => assert!(matches!(result, Err(Error::NoValue { .. }))),
                    name => assert!(
                        matches!(result, Err(Error::InvalidInput { name: n, .. }) if n == name)
                    ),
                }
            }
            continue;
        }
        counts[1] += 1;
        for (j, result) in pair.into_iter().enumerate() {
            let offset = 6 + 4 * j;
            let error = (result.unwrap() - complex(offset)).abs().to_f64();
            let bound = number(offset + 2) * number(offset + 3) * T::EPSILON.to_f64();
            assert!(
                error <= bound,
                "{line}: component {j}, error {error}, bound {bound}"
            );
        }
    }
    assert_eq!(counts, [8, 24, 10]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/weierstrass.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/weierstrass_f32.tsv"));
}
fn close<T: Float>(a: Complex<T>, b: Complex<T>) {
    assert!((a - b).abs() <= T::from_f64(512.0) * T::EPSILON * (T::ONE + b.abs()));
}
fn identities<T: Float>() {
    let c = |x, y| Complex::new(T::from_f64(x), T::from_f64(y));
    for (x, y) in [(0.0, 1.0), (0.1, 1.2), (-0.45, 0.05), (0.3, 0.2)] {
        let tau = c(x, y);
        let z = c(0.17, 0.11);
        let p = weierstrass_p(z, tau).unwrap();
        let d = weierstrass_p_prime(z, tau).unwrap();
        for shift in [Complex::one(), tau] {
            close(weierstrass_p(z + shift, tau).unwrap(), p);
            close(weierstrass_p_prime(z + shift, tau).unwrap(), d);
        }
        close(weierstrass_p(-z, tau).unwrap(), p);
        close(weierstrass_p_prime(-z, tau).unwrap(), -d);
        let rhs = (p * p * p).scale(T::from_f64(4.0))
            - weierstrass_g2(tau).unwrap() * p
            - weierstrass_g3(tau).unwrap();
        close(d * d, rhs);
        for pole in [Complex::zero(), Complex::one(), tau] {
            assert!(matches!(
                weierstrass_p(pole, tau),
                Err(Error::NoValue { .. })
            ));
            assert!(matches!(
                weierstrass_p_prime(pole, tau),
                Err(Error::NoValue { .. })
            ));
        }
    }
    close(weierstrass_g3(c(0.0, 1.0)).unwrap(), Complex::zero());
    close(
        weierstrass_g2(c(-0.5, 3.0_f64.sqrt() / 2.0)).unwrap(),
        Complex::zero(),
    );
}
#[test]
fn lattice_identities() {
    identities::<f64>();
    identities::<f32>();
}
