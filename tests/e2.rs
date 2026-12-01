//! E2 oracle replay and quasi-modular identities for both floating-point types.
use ricemath_elliptic_modular::eta::eisenstein_e2 as e2;
use ricemath_elliptic_modular::{Complex, Error, Float};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 2];
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 11);
        assert_eq!(fields[0], "eisenstein_e2");
        let number = |i: usize| fields[i].parse::<f64>().unwrap();
        let tau = Complex::new(T::from_f64(number(1)), T::from_f64(number(2)));
        let result = e2(tau);
        if fields[10] != "-" {
            counts[1] += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "tau", .. })),
                "{line}"
            );
            continue;
        }
        counts[0] += 1;
        let value = Complex::new(T::from_f64(number(5)), T::from_f64(number(6)));
        let error = (result.unwrap() - value).abs().to_f64();
        let bound = number(7) * number(8) * T::EPSILON.to_f64();
        assert!(error <= bound, "{line}: error {error}, bound {bound}");
    }
    assert_eq!(counts, [20, 5]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/e2.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/e2_f32.tsv"));
}

fn transformations<T: Float>() {
    let c = |re, im| Complex::new(T::from_f64(re), T::from_f64(im));
    let close = |a: Complex<T>, b: Complex<T>| {
        assert!((a - b).abs() <= T::from_f64(512.0) * T::EPSILON * (T::ONE + b.abs()));
    };
    for (re, im) in [
        (0.0, 1.0),
        (0.1, 0.8),
        (-0.4, 0.05),
        (0.3, 0.2),
        (0.25, 40.0),
    ] {
        let tau = c(re, im);
        let value = e2(tau).unwrap();
        close(e2(tau + Complex::one()).unwrap(), value);
        close(
            e2(-Complex::one() / tau).unwrap(),
            tau * tau * value - c(0.0, 6.0) * tau.scale(T::ONE / T::PI),
        );
    }
    close(
        e2(c(0.0, 1.0)).unwrap(),
        Complex::new(T::from_f64(3.0) / T::PI, T::ZERO),
    );
}

#[test]
fn quasi_modular_transformations_and_value_at_i() {
    transformations::<f64>();
    transformations::<f32>();
}
