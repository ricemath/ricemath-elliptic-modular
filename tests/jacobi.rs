//! `jacobi_sn`, `jacobi_cn`, `jacobi_dn` and `jacobi_am` against every fixture row
//! (routes O and X) and the properties of route P.

mod common;

use ricemath_elliptic_modular::complete::ellipk;
use ricemath_elliptic_modular::jacobi::{jacobi_am, jacobi_cn, jacobi_dn, jacobi_sn, jacobi_sn_cn_dn};
use ricemath_elliptic_modular::{Error, Float};

const US: [f64; 4] = [0.3, 2.0, 7.5, -4.0];
const MS: [f64; 5] = [0.0, 0.2, 0.7, 0.99, 1.0];

#[test]
fn jacobi_sn_replays_f64() {
    let r = common::replay_real::<f64, _>("jacobi_sn", |u, m| jacobi_sn(u, m));
    assert_eq!((r.rows, r.error_rows), (129, 5));
}

#[test]
fn jacobi_sn_replays_f32() {
    let r = common::replay_real::<f32, _>("jacobi_sn", |u, m| jacobi_sn(u, m));
    assert_eq!((r.rows, r.error_rows), (115, 5));
}

#[test]
fn jacobi_cn_replays_f64() {
    let r = common::replay_real::<f64, _>("jacobi_cn", |u, m| jacobi_cn(u, m));
    assert_eq!((r.rows, r.error_rows), (128, 5));
}

#[test]
fn jacobi_cn_replays_f32() {
    let r = common::replay_real::<f32, _>("jacobi_cn", |u, m| jacobi_cn(u, m));
    assert_eq!((r.rows, r.error_rows), (113, 5));
}

#[test]
fn jacobi_dn_replays_f64() {
    let r = common::replay_real::<f64, _>("jacobi_dn", |u, m| jacobi_dn(u, m));
    assert_eq!((r.rows, r.error_rows), (128, 5));
}

#[test]
fn jacobi_dn_replays_f32() {
    let r = common::replay_real::<f32, _>("jacobi_dn", |u, m| jacobi_dn(u, m));
    assert_eq!((r.rows, r.error_rows), (113, 5));
}

#[test]
fn jacobi_am_replays_f64() {
    let r = common::replay_real::<f64, _>("jacobi_am", |u, m| jacobi_am(u, m));
    assert_eq!((r.rows, r.error_rows), (129, 5));
}

#[test]
fn jacobi_am_replays_f32() {
    let r = common::replay_real::<f32, _>("jacobi_am", |u, m| jacobi_am(u, m));
    assert_eq!((r.rows, r.error_rows), (115, 5));
}

/// Route P: `sn^2 + cn^2 = 1` and `dn^2 + m sn^2 = 1` within `8 eps`.
#[test]
fn jacobi_identities() {
    for u in US {
        for m in MS {
            let sn = jacobi_sn(u, m).unwrap();
            let cn = jacobi_cn(u, m).unwrap();
            let dn = jacobi_dn(u, m).unwrap();
            assert!(
                (sn * sn + cn * cn - 1.0).abs() <= 8.0 * f64::EPSILON,
                "sn^2 + cn^2 at u={u} m={m}"
            );
            assert!(
                (dn * dn + m * sn * sn - 1.0).abs() <= 8.0 * f64::EPSILON,
                "dn^2 + m sn^2 at u={u} m={m}"
            );
        }
    }
}

/// Route P: `sn(K(m) | m) = 1` within `16 eps`.
#[test]
fn jacobi_sn_at_complete_k() {
    for m in [0.1_f64, 0.5, 0.9] {
        let k = ellipk(m).unwrap();
        let sn = jacobi_sn(k, m).unwrap();
        assert!(
            (sn - 1.0).abs() <= 16.0 * f64::EPSILON,
            "m={m}: sn(K)={sn}"
        );
    }
}

/// Route P: the triple equals the three functions, bit for bit.
#[test]
fn jacobi_triple_matches_the_parts() {
    for u in US {
        for m in MS {
            assert_eq!(
                jacobi_sn_cn_dn(u, m).unwrap(),
                (
                    jacobi_sn(u, m).unwrap(),
                    jacobi_cn(u, m).unwrap(),
                    jacobi_dn(u, m).unwrap()
                ),
                "u={u} m={m}"
            );
        }
    }
}

/// Route P: `am` is odd, and `sin(am) = sn` bit for bit (`Float::sin` is the libm sine).
#[test]
fn jacobi_am_is_odd_and_sine_is_sn() {
    for u in US {
        for m in MS {
            assert_eq!(jacobi_am(-u, m), jacobi_am(u, m).map(|v| -v), "u={u} m={m}");
            let phi = jacobi_am(u, m).unwrap();
            assert_eq!(Float::sin(phi), jacobi_sn(u, m).unwrap(), "u={u} m={m}");
        }
    }
}

/// Route P: `am(u + 2 K) = am(u) + pi` within `64 eps (1 + |u| + K)`.
#[test]
fn jacobi_am_advances_by_pi() {
    let pi = std::f64::consts::PI;
    for m in [0.1_f64, 0.5, 0.9] {
        let k = ellipk(m).unwrap();
        for u in [0.3_f64, 2.0] {
            let am = jacobi_am(u, m).unwrap();
            let am2 = jacobi_am(u + 2.0 * k, m).unwrap();
            let tol = 64.0 * f64::EPSILON * (1.0 + u.abs() + k);
            assert!(
                (am2 - (am + pi)).abs() <= tol,
                "u={u} m={m}: am2={am2} am+pi={}",
                am + pi
            );
        }
    }
}

/// Route P: a parameter outside `[0, 1]` is `"m"`; a non-finite argument is `"u"`.
#[test]
fn jacobi_rejects_bad_inputs() {
    assert!(matches!(
        jacobi_sn(0.5_f64, 1.5),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        jacobi_sn(f64::NAN, 0.5),
        Err(Error::InvalidInput { name: "u", .. })
    ));
}
