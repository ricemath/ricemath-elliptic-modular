//! Complex Jacobi fixture replays (routes O and X) and route P identities.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_elliptic_modular::jacobi::{jacobi_cn, jacobi_dn, jacobi_sn};
use ricemath_elliptic_modular::jacobi_complex::{
    jacobi_cn_complex, jacobi_dn_complex, jacobi_sn_cn_dn_complex, jacobi_sn_complex,
};
use ricemath_elliptic_modular::{Complex, Error};

const ZS: [(f64, f64); 3] = [(0.3, 0.2), (1.5, -1.0), (-2.2, 0.7)];
const MS: [f64; 4] = [0.0, 0.3, 0.7, 1.0];

#[test]
fn sn_f64_replay() {
    let r =
        common::replay_complex::<f64, _>("jacobi_sn_complex", |z, m| jacobi_sn_complex(z, m.re));
    assert_eq!((r.rows, r.error_rows), (131, 4));
}

#[test]
fn sn_f32_replay() {
    let r =
        common::replay_complex::<f32, _>("jacobi_sn_complex", |z, m| jacobi_sn_complex(z, m.re));
    assert_eq!((r.rows, r.error_rows), (131, 4));
}

#[test]
fn cn_f64_replay() {
    let r =
        common::replay_complex::<f64, _>("jacobi_cn_complex", |z, m| jacobi_cn_complex(z, m.re));
    assert_eq!((r.rows, r.error_rows), (131, 4));
}

#[test]
fn cn_f32_replay() {
    let r =
        common::replay_complex::<f32, _>("jacobi_cn_complex", |z, m| jacobi_cn_complex(z, m.re));
    assert_eq!((r.rows, r.error_rows), (131, 4));
}

#[test]
fn dn_f64_replay() {
    let r =
        common::replay_complex::<f64, _>("jacobi_dn_complex", |z, m| jacobi_dn_complex(z, m.re));
    assert_eq!((r.rows, r.error_rows), (131, 4));
}

#[test]
fn dn_f32_replay() {
    let r =
        common::replay_complex::<f32, _>("jacobi_dn_complex", |z, m| jacobi_dn_complex(z, m.re));
    assert_eq!((r.rows, r.error_rows), (131, 4));
}

#[test]
fn complex_identities() {
    for (x, y) in ZS {
        for m in MS {
            let (sn, cn, dn) = jacobi_sn_cn_dn_complex(Complex::new(x, y), m).unwrap();
            let bound = 64.0 * f64::EPSILON * (1.0 + sn.abs().powi(2));
            assert!(
                (sn * sn + cn * cn - Complex::one()).abs() <= bound,
                "z=({x},{y}) m={m}"
            );
            assert!(
                (dn * dn + (sn * sn).scale(m) - Complex::one()).abs() <= bound,
                "z=({x},{y}) m={m}"
            );
        }
    }
}

#[test]
fn real_axis_matches_real_functions() {
    for x in [0.3, -2.2] {
        for m in MS {
            let z = Complex::new(x, 0.0);
            assert_eq!(
                jacobi_sn_complex(z, m).unwrap(),
                Complex::from_real(jacobi_sn(x, m).unwrap())
            );
            assert_eq!(
                jacobi_cn_complex(z, m).unwrap(),
                Complex::from_real(jacobi_cn(x, m).unwrap())
            );
            assert_eq!(
                jacobi_dn_complex(z, m).unwrap(),
                Complex::from_real(jacobi_dn(x, m).unwrap())
            );
        }
    }
}

#[test]
fn conjugate_symmetry_bits() {
    for (x, y) in ZS {
        for m in MS {
            let z = Complex::new(x, y);
            let actual = jacobi_sn_complex(z.conj(), m).unwrap();
            let expected = jacobi_sn_complex(z, m).unwrap().conj();
            assert_eq!(actual.re.to_bits(), expected.re.to_bits());
            assert_eq!(actual.im.to_bits(), expected.im.to_bits());
        }
    }
}

#[test]
fn triple_matches_single_functions() {
    for (x, y) in ZS {
        for m in MS {
            let z = Complex::new(x, y);
            assert_eq!(
                jacobi_sn_cn_dn_complex(z, m).unwrap(),
                (
                    jacobi_sn_complex(z, m).unwrap(),
                    jacobi_cn_complex(z, m).unwrap(),
                    jacobi_dn_complex(z, m).unwrap(),
                )
            );
        }
    }
}

#[test]
fn rejects_invalid_inputs_in_order() {
    for f in [jacobi_sn_complex, jacobi_cn_complex, jacobi_dn_complex] {
        for m in [-0.1, 1.5, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                f(Complex::new(f64::NAN, 0.0), m),
                Err(Error::InvalidInput { name: "m", .. })
            ));
        }
        for z in [
            Complex::new(f64::NAN, 0.0),
            Complex::new(0.0, f64::INFINITY),
        ] {
            assert!(matches!(
                f(z, 0.3),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
    }
}
