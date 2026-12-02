//! Independent oracle replay and identities for zeta and sigma.
use ricemath_elliptic_modular::modular::{weierstrass_sigma as sigma, weierstrass_zeta as zeta};
use ricemath_elliptic_modular::{Complex, Error, Float, eta::eisenstein_e2};

fn properties<T: Float>() {
    let c = |x, y| Complex::new(T::from_f64(x), T::from_f64(y));
    let close = |a: Complex<T>, b: Complex<T>| {
        assert!(
            (a - b).abs() <= T::from_f64(2048.0) * T::EPSILON * (T::ONE + b.abs()),
            "{a:?} != {b:?}"
        );
    };
    for (x, y) in [
        (0.0, 1.0),
        (-0.5, 3.0_f64.sqrt() / 2.0),
        (0.3, 0.8),
        (0.0, 2.0),
        (0.01, 0.05),
    ] {
        let tau = c(x, y);
        let z = c(0.17, 0.11);
        let a = zeta(z, tau).unwrap();
        let e = eisenstein_e2(tau)
            .unwrap()
            .scale(T::PI * T::PI / T::from_f64(3.0));
        close(zeta(z + Complex::one(), tau).unwrap() - a, e);
        close(
            zeta(z + tau, tau).unwrap() - a,
            tau * e - c(0.0, 2.0 * core::f64::consts::PI),
        );
        close(zeta(-z, tau).unwrap(), -a);
        close(sigma(-z, tau).unwrap(), -sigma(z, tau).unwrap());
        let small = c(1e-6, 0.0);
        assert!(
            (sigma(small, tau).unwrap() / small - Complex::one()).abs()
                <= T::from_f64(1e-9) + T::from_f64(4.0) * T::EPSILON
        );
        for pole in [Complex::zero(), Complex::one(), tau, tau + Complex::one()] {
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

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        let num = |i: usize| fields[i].parse::<f64>().unwrap();
        let c = |i| Complex::new(T::from_f64(num(i)), T::from_f64(num(i + 1)));
        let pair = [zeta(c(1), c(3)), sigma(c(1), c(3))];
        if fields[5] != "ok" {
            counts[1] += 1;
            for result in pair {
                assert!(
                    matches!(result, Err(Error::InvalidInput { name, .. }) if name == fields[5])
                );
            }
            continue;
        }
        counts[0] += 1;
        for (j, result) in pair.into_iter().enumerate() {
            let offset = 6 + 6 * j;
            let bound = num(offset + 2) * num(offset + 3) * T::EPSILON.to_f64();
            let value = result.unwrap();
            for column in [offset, offset + 4] {
                let error = (value - c(column)).abs().to_f64();
                assert!(
                    error <= bound,
                    "{line}: component {j}, error {error}, bound {bound}"
                );
            }
        }
    }
    assert_eq!(counts, [20, 5]);
}
#[test]
fn oracle_replay_f64_and_f32() {
    replay::<f64>(include_str!("data/weierstrass_zeta.tsv"));
    replay::<f32>(include_str!("data/weierstrass_zeta_f32.tsv"));
}
