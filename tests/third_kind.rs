//! Given real inputs, when evaluated, then reference values and identities hold.
use ricemath_elliptic_modular::complete::{
    carlson_rd, carlson_rg, carlson_rj, ellipf, ellippi, ellippi_incomplete,
};
use ricemath_elliptic_modular::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 4];
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<_> = line.split('\t').collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let a = [1, 2, 3, 4].map(|i| T::from_f64(n(i)));
        let result = match f[0] {
            "carlson_rj" => carlson_rj(a[0], a[1], a[2], a[3]),
            "carlson_rg" => carlson_rg(a[0], a[1], a[2]),
            "ellippi" => ellippi(a[0], a[1]),
            "ellippi_incomplete" => ellippi_incomplete(a[0], a[1], a[2]),
            _ => panic!("unknown function"),
        };
        if f[5] != "ok" {
            match f[5] {
                "NoValue" => assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{line}: {result:?}"
                ),
                name => assert!(
                    matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                    "{line}: {result:?}"
                ),
            }
            continue;
        }
        let index = ["carlson_rj", "carlson_rg", "ellippi", "ellippi_incomplete"]
            .iter()
            .position(|k| *k == f[0])
            .unwrap();
        counts[index] += 1;
        let got = result.unwrap().to_f64();
        assert!(
            (got - n(6)).abs() <= n(7) * n(8) * T::EPSILON.to_f64(),
            "{line}: {got}"
        );
        if T::MANTISSA_DIGITS == 53 && n(9).is_finite() {
            assert!((got - n(9)).abs() <= n(7) * 1e-9, "route X: {line}: {got}");
        }
    }
    assert!(counts.iter().all(|n| *n >= 12), "{counts:?}");
}
fn properties<T: Float>() {
    let t = T::from_f64;
    let close = |a: T, b: T| {
        assert!(
            (a - b).abs() <= t(128.0) * T::EPSILON * (T::ONE + b.abs()),
            "{a} {b}"
        );
    };
    for x in [0.001, 1.0, 1e6] {
        close(carlson_rg(t(x), t(x), t(x)).unwrap(), t(x).sqrt());
        for y in [0.0, 0.1, 100.0] {
            close(
                carlson_rj(t(x), t(y), T::ONE, T::ONE).unwrap(),
                carlson_rd(t(x), t(y), T::ONE).unwrap(),
            );
        }
    }
    // Given the greatest representable n below one, both Pi forms remain valid.
    let n = T::ONE - T::EPSILON * T::HALF;
    assert!(ellippi(n, T::ZERO).is_ok());
    assert!(ellippi_incomplete(n, t(0.2), T::ZERO).is_ok());
    for n in [-2.0, 0.0, 0.5, 0.99] {
        close(
            ellippi(t(n), T::ZERO).unwrap(),
            T::FRAC_PI_2 / (T::ONE - t(n)).sqrt(),
        );
        for m in [-2.0, 0.0, 0.5, 0.99] {
            close(
                ellippi_incomplete(t(n), T::FRAC_PI_2, t(m)).unwrap(),
                ellippi(t(n), t(m)).unwrap(),
            );
            for phi in [0.0, 0.2, 1.2, 3.0, 10.0] {
                close(
                    ellippi_incomplete(T::ZERO, t(phi), t(m)).unwrap(),
                    ellipf(t(phi), t(m)).unwrap(),
                );
                close(
                    ellippi_incomplete(t(n), -t(phi), t(m)).unwrap(),
                    -ellippi_incomplete(t(n), t(phi), t(m)).unwrap(),
                );
            }
        }
    }
}
#[test]
fn defining_properties() {
    properties::<f64>();
    properties::<f32>();
}
#[test]
fn oracle_f64_and_f32() {
    replay::<f64>(include_str!("data/third_kind.tsv"));
    replay::<f32>(include_str!("data/third_kind_f32.tsv"));
}
