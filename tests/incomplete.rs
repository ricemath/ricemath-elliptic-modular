//! Reference replay and defining identities for incomplete integrals.
use ricemath_elliptic_modular::complete::{
    carlson_rc, carlson_rd, carlson_rf, ellipe_incomplete, ellipf,
};
use ricemath_elliptic_modular::{Error, Float, ellipe, ellipk};

fn call<T: Float>(key: &str, a: T, b: T, c: T) -> Result<T, Error> {
    match key {
        "carlson_rf" => carlson_rf(a, b, c),
        "carlson_rd" => carlson_rd(a, b, c),
        "carlson_rc" => carlson_rc(a, b),
        "ellipf" => ellipf(a, b),
        "ellipe_incomplete" => ellipe_incomplete(a, b),
        _ => panic!("unknown function"),
    }
}
fn replay<T: Float>(data: &str) {
    let mut counts = [0; 5];
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<_> = line.split('\t').collect();
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let result = call(
            f[0],
            T::from_f64(n(1)),
            T::from_f64(n(2)),
            T::from_f64(n(3)),
        );
        if f[4] != "ok" {
            match f[4] {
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
        let index = [
            "carlson_rf",
            "carlson_rd",
            "carlson_rc",
            "ellipf",
            "ellipe_incomplete",
        ]
        .iter()
        .position(|k| *k == f[0])
        .unwrap();
        counts[index] += 1;
        let got = result.unwrap().to_f64();
        assert!(
            (got - n(5)).abs() <= n(6) * n(7) * T::EPSILON.to_f64(),
            "{line}: got {got}"
        );
        if T::MANTISSA_DIGITS == 53 && n(8).is_finite() {
            assert!((got - n(8)).abs() <= 1e-9 * n(6), "route X: {line}: {got}");
        }
    }
    assert!(counts.iter().all(|n| *n >= 50), "{counts:?}");
}
fn properties<T: Float>() {
    let t = T::from_f64;
    let close = |a: T, b: T| {
        assert!(
            (a - b).abs() <= t(128.0) * T::EPSILON * (T::ONE + b.abs()),
            "{a} {b}"
        );
    };
    for m in [-1e6, -2.0, 0.0, 0.5, 0.99] {
        close(ellipf(T::FRAC_PI_2, t(m)).unwrap(), ellipk(t(m)).unwrap());
        close(
            ellipe_incomplete(T::FRAC_PI_2, t(m)).unwrap(),
            ellipe(t(m)).unwrap(),
        );
        for phi in [0.2, 1.2, 3.0, 20.0] {
            close(
                ellipf(-t(phi), t(m)).unwrap(),
                -ellipf(t(phi), t(m)).unwrap(),
            );
            close(
                ellipe_incomplete(-t(phi), t(m)).unwrap(),
                -ellipe_incomplete(t(phi), t(m)).unwrap(),
            );
        }
    }
    for x in [0.001, 1.0, 1e6] {
        close(carlson_rf(t(x), t(x), t(x)).unwrap(), T::ONE / t(x).sqrt());
        for y in [0.01, 1.0, 100.0] {
            close(
                carlson_rc(t(x), t(y)).unwrap(),
                carlson_rf(t(x), t(y), t(y)).unwrap(),
            );
        }
    }
}
#[test]
fn oracle_f64_and_f32() {
    replay::<f64>(include_str!("data/incomplete.tsv"));
    replay::<f32>(include_str!("data/incomplete_f32.tsv"));
}
#[test]
fn defining_properties() {
    properties::<f64>();
    properties::<f32>();
}
