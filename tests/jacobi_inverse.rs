//! Reference replay and defining identities for the inverse Jacobi functions, epsilon and zeta.
use ricemath_elliptic_modular::jacobi::{
    jacobi_arccn, jacobi_arcdn, jacobi_arcsn, jacobi_epsilon, jacobi_zeta,
};
use ricemath_elliptic_modular::{Error, Float, ellipe, ellipk, jacobi_cn, jacobi_dn, jacobi_sn};

const KEYS: [&str; 5] = [
    "jacobi_arcsn",
    "jacobi_arccn",
    "jacobi_arcdn",
    "jacobi_epsilon",
    "jacobi_zeta",
];

fn call<T: Float>(key: &str, a: T, b: T) -> Result<T, Error> {
    match key {
        "jacobi_arcsn" => jacobi_arcsn(a, b),
        "jacobi_arccn" => jacobi_arccn(a, b),
        "jacobi_arcdn" => jacobi_arcdn(a, b),
        "jacobi_epsilon" => jacobi_epsilon(a, b),
        "jacobi_zeta" => jacobi_zeta(a, b),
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
        let result = call(f[0], T::from_f64(n(1)), T::from_f64(n(2)));
        if f[3] != "ok" {
            match f[3] {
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
        counts[KEYS.iter().position(|k| *k == f[0]).unwrap()] += 1;
        let got = result.unwrap().to_f64();
        assert!(
            (got - n(4)).abs() <= n(6) * n(5) * T::EPSILON.to_f64(),
            "{line}: got {got}"
        );
        if T::MANTISSA_DIGITS == 53 && n(7).is_finite() {
            assert!((got - n(7)).abs() <= 1e-9 * n(5), "route X: {line}: {got}");
        }
    }
    assert!(counts.iter().all(|n| *n >= 10), "{counts:?}");
}
fn properties<T: Float>() {
    let t = T::from_f64;
    let tol = |b: T| t(256.0) * T::EPSILON * (T::ONE + b.abs());
    let close = |a: T, b: T| assert!((a - b).abs() <= tol(b), "{a} {b}");
    for m in [0.0, 0.3, 0.9] {
        let k = ellipk(t(m)).unwrap();
        let e = ellipe(t(m)).unwrap();
        close(jacobi_arcsn(T::ONE, t(m)).unwrap(), k);
        close(jacobi_arcsn(-T::ONE, t(m)).unwrap(), -k);
        close(jacobi_arccn(-T::ONE, t(m)).unwrap(), t(2.0) * k);
        close(jacobi_arccn(T::ONE, t(m)).unwrap(), T::ZERO);
        close(jacobi_arcsn(T::ZERO, t(m)).unwrap(), T::ZERO);
        if m > 0.0 {
            close(jacobi_arcdn((T::ONE - t(m)).sqrt(), t(m)).unwrap(), k);
            close(jacobi_arcdn(T::ONE, t(m)).unwrap(), T::ZERO);
        }
        close(jacobi_zeta(k, t(m)).unwrap(), T::ZERO);
        close(jacobi_epsilon(k, t(m)).unwrap(), e);
        for u in [0.2, 1.1, 2.5, 7.0] {
            let (a, b) = (t(u), t(m));
            close(
                jacobi_epsilon(-a, b).unwrap(),
                -jacobi_epsilon(a, b).unwrap(),
            );
            close(jacobi_zeta(-a, b).unwrap(), -jacobi_zeta(a, b).unwrap());
            close(
                jacobi_zeta(a + t(2.0) * k, b).unwrap(),
                jacobi_zeta(a, b).unwrap(),
            );
        }
        for x in [-0.7, 0.2, 0.9] {
            let w = jacobi_arcsn(t(x), t(m)).unwrap();
            close(jacobi_sn(w, t(m)).unwrap(), t(x));
            let w = jacobi_arccn(t(x), t(m)).unwrap();
            close(jacobi_cn(w, t(m)).unwrap(), t(x));
        }
        if m > 0.0 {
            let x = (T::ONE + (T::ONE - t(m)).sqrt()) / t(2.0);
            let w = jacobi_arcdn(x, t(m)).unwrap();
            close(jacobi_dn(w, t(m)).unwrap(), x);
        }
    }
}
#[test]
fn oracle_f64_and_f32() {
    replay::<f64>(include_str!("data/jacobi_inverse.tsv"));
    replay::<f32>(include_str!("data/jacobi_inverse_f32.tsv"));
}
#[test]
fn defining_properties() {
    properties::<f64>();
    properties::<f32>();
}
