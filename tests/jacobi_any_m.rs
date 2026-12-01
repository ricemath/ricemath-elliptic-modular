//! `jacobi_*_any_m` against every row of `tests/data/jacobi_any_m*.tsv` (route O) and route P.

use ricemath_elliptic_modular::jacobi::{
    jacobi_cn_any_m, jacobi_dn_any_m, jacobi_sn_any_m, jacobi_sn_cn_dn, jacobi_sn_cn_dn_any_m,
};
use ricemath_elliptic_modular::{Error, Float};

const F64_ROWS: &str = include_str!("data/jacobi_any_m.tsv");
const F32_ROWS: &str = include_str!("data/jacobi_any_m_f32.tsv");

/// Replays one data file; `to` rounds an input to the type, `back` widens a result.
fn replay<T: Float>(text: &str, eps: f64, to: fn(f64) -> T, back: fn(T) -> f64) {
    let num = |s: &str| s.parse::<f64>().unwrap();
    let (mut values, mut errors) = (0, 0);
    for line in text.lines().filter(|l| l.starts_with("jacobi_sn_any_m\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 13, "{line}");
        let (u, m) = (to(num(f[1])), to(num(f[2])));
        let triple = jacobi_sn_cn_dn_any_m(u, m);
        let parts = [
            jacobi_sn_any_m(u, m),
            jacobi_cn_any_m(u, m),
            jacobi_dn_any_m(u, m),
        ];
        if let Some(name) = f[12].strip_prefix("InvalidInput:") {
            errors += 1;
            for e in parts.map(Result::err).into_iter().chain([triple.err()]) {
                assert!(
                    matches!(e, Some(Error::InvalidInput { name: n, .. }) if n == name),
                    "{line}"
                );
            }
            continue;
        }
        values += 1;
        let (sn, cn, dn) = triple.unwrap();
        for (i, y) in [sn, cn, dn].into_iter().enumerate() {
            assert_eq!(back(parts[i].unwrap()), back(y), "{line}");
            let (o, scale, k) = (num(f[3 + 3 * i]), num(f[4 + 3 * i]), num(f[5 + 3 * i]));
            let diff = (back(y) - o).abs();
            assert!(
                diff <= k * eps * scale,
                "function {i}: y={} diff={diff} {line}",
                back(y)
            );
        }
    }
    assert_eq!((values, errors), (24, 4));
}

#[test]
fn jacobi_any_m_replays_f64() {
    replay::<f64>(F64_ROWS, f64::EPSILON, |v| v, |v| v);
}

#[test]
fn jacobi_any_m_replays_f32() {
    replay::<f32>(F32_ROWS, f64::from(f32::EPSILON), |v| v as f32, f64::from);
}

const US: [f64; 5] = [0.0, 0.3, 2.0, 7.5, 40.0];

/// Route P: `sn^2 + cn^2 = 1` and `dn^2 + m sn^2 = 1`.
#[test]
fn jacobi_any_m_identities() {
    for m in [-5.0_f64, -0.5, 2.0, 10.0] {
        for u in US {
            let (sn, cn, dn) = jacobi_sn_cn_dn_any_m(u, m).unwrap();
            let tol = 16.0 * f64::EPSILON * (1.0 + m.abs());
            assert!((sn * sn + cn * cn - 1.0).abs() <= tol, "u={u} m={m}");
            assert!((dn * dn + m * sn * sn - 1.0).abs() <= tol, "u={u} m={m}");
        }
    }
}

/// Route P: on `[0, 1]` the results are those of `jacobi_sn_cn_dn`.
#[test]
fn jacobi_any_m_equals_the_unit_interval_functions() {
    for m in [0.0_f64, 1e-8, 0.5, 0.99, 1.0] {
        for u in US {
            assert_eq!(jacobi_sn_cn_dn_any_m(u, m), jacobi_sn_cn_dn(u, m));
        }
    }
}

/// Route P: `sn` is odd, `cn` and `dn` are even in `u`.
#[test]
fn jacobi_any_m_parity() {
    for m in [-1e6_f64, -5.0, -0.5, 0.5, 2.0, 10.0] {
        for u in US {
            let (sn, cn, dn) = jacobi_sn_cn_dn_any_m(u, m).unwrap();
            let minus = jacobi_sn_cn_dn_any_m(-u, m).unwrap();
            assert_eq!(minus, (-sn, cn, dn), "u={u} m={m}");
        }
    }
}
