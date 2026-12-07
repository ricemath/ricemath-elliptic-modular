//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and the dod.md statements that had no test yet.

pub mod common;

use ricemath_elliptic_modular::{
    Complex, Error, Float, dedekind_eta, ellipe, ellipk, jacobi_am, jacobi_cn, jacobi_dn,
    jacobi_sn, klein_j, nome, parameter_from_nome, theta1, theta2, theta3, theta4,
    eisenstein_e4, eisenstein_e6, modular_discriminant, reduce_tau,
    jacobi_sn_complex, jacobi_cn_complex, jacobi_dn_complex, jacobi_sn_cn_dn_complex,
};

/// Bound factor of the fresh rows: `K * eps * scale`, `K` = the largest k of the fixture mirror bounds (16) times 4.
const K: f64 = 64.0;

type Row = Vec<String>;
type ThetaFn<T> = fn(Complex<T>, Complex<T>) -> Result<Complex<T>, Error>;
type ModularFn<T> = fn(Complex<T>) -> Result<Complex<T>, Error>;
type JacobiFn<T> = fn(Complex<T>, T) -> Result<Complex<T>, Error>;

fn rows(function: &str) -> Vec<Row> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let rows: Vec<Row> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect::<Row>())
        .filter(|r| r[0] == function)
        .collect();
    assert!(!rows.is_empty(), "no fresh rows for {function}");
    rows
}

/// Compares a result with the oracle, `|y - o| <= K eps scale`; returns the failures.
fn check<T: Float>(function: &str, got: &Result<T, Error>, r: &Row, out: &mut Vec<String>) {
    let (o, scale) = (common::num(&r[4]), common::num(&r[6]));
    let eps = T::EPSILON.to_f64();
    // the oracle is rounded to the type first: a value below the type's range is not compared
    match got {
        Ok(y) if (y.to_f64() - o).abs() <= K * eps * scale => {}
        other => out.push(format!(
            "{function} {:?}: got {other:?}, oracle {o}",
            &r[1..4]
        )),
    }
}

fn real<T: Float>(function: &str, f: impl Fn(T, T) -> Result<T, Error>) {
    let mut bad = Vec::new();
    for r in rows(function) {
        let a = T::from_f64(common::num(&r[1]));
        let b = if r[3] == "-" {
            T::ZERO
        } else {
            T::from_f64(common::num(&r[3]))
        };
        check(function, &f(a, b), &r, &mut bad);
    }
    common::finish(function, &bad);
}

fn complex<T: Float>(function: &str, f: impl Fn(Complex<T>) -> Result<Complex<T>, Error>) {
    complex2(function, |z, _| f(z));
}

fn complex2<T: Float>(
    function: &str,
    f: impl Fn(Complex<T>, Complex<T>) -> Result<Complex<T>, Error>,
) {
    let mut bad = Vec::new();
    for r in rows(function) {
        let tau = Complex {
            re: T::from_f64(common::num(&r[1])),
            im: T::from_f64(common::num(&r[2])),
        };
        let (o, oi, scale) = (common::num(&r[4]), common::num(&r[5]), common::num(&r[6]));
        let b = Complex::new(
            if r[3] == "-" { T::ZERO } else { T::from_f64(common::num(&r[3])) },
            if r[8] == "-" { T::ZERO } else { T::from_f64(common::num(&r[8])) },
        );
        match f(tau, b) {
            Ok(y)
                if (y.re.to_f64() - o).hypot(y.im.to_f64() - oi)
                    <= K * T::EPSILON.to_f64() * scale => {}
            other => bad.push(format!(
                "{function} {:?}: got {other:?}, oracle {o} {oi}",
                &r[1..3]
            )),
        }
    }
    common::finish(function, &bad);
}

macro_rules! fresh {
    ($name:ident, $fname:literal, $f:ident) => {
        #[test]
        fn $name() {
            real::<f64>($fname, |a, _| $f(a));
            real::<f32>($fname, |a, _| $f(a));
        }
    };
    ($name:ident, $fname:literal, $f:ident, 2) => {
        #[test]
        fn $name() {
            real::<f64>($fname, |a, b| $f(a, b));
            real::<f32>($fname, |a, b| $f(a, b));
        }
    };
}

fresh!(fresh_ellipk, "ellipk", ellipk);
fresh!(fresh_ellipe, "ellipe", ellipe);
fresh!(fresh_nome, "nome", nome);
fresh!(
    fresh_parameter_from_nome,
    "parameter_from_nome",
    parameter_from_nome
);
fresh!(fresh_jacobi_sn, "jacobi_sn", jacobi_sn, 2);
fresh!(fresh_jacobi_cn, "jacobi_cn", jacobi_cn, 2);
fresh!(fresh_jacobi_dn, "jacobi_dn", jacobi_dn, 2);
fresh!(fresh_jacobi_am, "jacobi_am", jacobi_am, 2);

#[test]
fn fresh_dedekind_eta() {
    complex::<f64>("dedekind_eta", dedekind_eta);
    complex::<f32>("dedekind_eta", dedekind_eta);
}

#[test]
fn fresh_klein_j() {
    complex::<f64>("klein_j", klein_j);
    complex::<f32>("klein_j", klein_j);
}

/// Special values and error variants of the complete integrals and the nome.
#[test]
fn special_values_and_errors() {
    assert!(matches!(ellipk(1.0_f64), Err(Error::NoValue { .. })));
    assert_eq!(ellipe(1.0_f64).unwrap(), 1.0);
    assert!((ellipk(0.0_f64).unwrap() - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
    assert!(ellipk(f64::NAN).is_err());
    assert!(ellipk(f32::NAN).is_err());
    assert_eq!(nome(0.0_f64).unwrap(), 0.0);
    assert_eq!(nome(1.0_f64).unwrap(), 1.0);
    assert!(matches!(
        nome(1.5_f64),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        nome(-0.5_f64),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        parameter_from_nome(1.5_f64),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert_eq!(parameter_from_nome(0.0_f64).unwrap(), 0.0);
}

/// Properties: the round trip of the nome and the Jacobi identities.
#[test]
fn properties() {
    for i in 1..50 {
        let m = f64::from(i) / 50.0;
        let back = parameter_from_nome(nome(m).unwrap()).unwrap();
        assert!((back - m).abs() <= 64.0 * f64::EPSILON, "m = {m}: {back}");
        let u = 0.37 * f64::from(i) / 10.0;
        let (s, c, d) = (
            jacobi_sn(u, m).unwrap(),
            jacobi_cn(u, m).unwrap(),
            jacobi_dn(u, m).unwrap(),
        );
        assert!(
            (s * s + c * c - 1.0).abs() <= 64.0 * f64::EPSILON,
            "u = {u}, m = {m}"
        );
        assert!(
            (d * d + m * s * s - 1.0).abs() <= 64.0 * f64::EPSILON,
            "u = {u}, m = {m}"
        );
    }
    for m in [0.0_f64, 0.5, 0.9] {
        assert_eq!(jacobi_sn(0.0, m).unwrap(), 0.0);
        assert_eq!(jacobi_cn(0.0, m).unwrap(), 1.0);
        assert_eq!(jacobi_dn(0.0, m).unwrap(), 1.0);
    }
}

/// Theta functions: the nome limit of the series is exported and an out-of-range nome is refused.
#[test]
fn theta_nome_limit() {
    assert!((ricemath_elliptic_modular::THETA_Q_MAX - 0.6).abs() < 1e-15);
    let z = Complex {
        re: 0.1_f64,
        im: 0.0,
    };
    let q = Complex {
        re: 0.99_f64,
        im: 0.0,
    };
    assert!(theta3(z, q).is_err());
}

// Given fresh route O rows, when each public API runs, then both types meet the
// declared scale bound (D1.2/10/12/16, D2.2/10/12/16 of docs/sverif/dod.md).
#[test]
fn fresh_theta() {
    for (name, f) in [("theta1", theta1::<f64> as ThetaFn<f64>), ("theta2", theta2),
        ("theta3", theta3), ("theta4", theta4)] {
        complex2(name, f);
    }
    for (name, f) in [("theta1", theta1::<f32> as ThetaFn<f32>), ("theta2", theta2),
        ("theta3", theta3), ("theta4", theta4)] {
        complex2(name, f);
    }
}

#[test]
fn fresh_modular_forms() {
    for (name, f) in [("eisenstein_e4", eisenstein_e4::<f64> as ModularFn<f64>),
        ("eisenstein_e6", eisenstein_e6), ("modular_discriminant", modular_discriminant)] {
        complex(name, f);
    }
    for (name, f) in [("eisenstein_e4", eisenstein_e4::<f32> as ModularFn<f32>),
        ("eisenstein_e6", eisenstein_e6), ("modular_discriminant", modular_discriminant)] {
        complex(name, f);
    }
}

fn fresh_complex_jacobi<T: Float>() {
    for (name, f) in [("jacobi_sn_complex", jacobi_sn_complex::<T> as JacobiFn<T>),
        ("jacobi_cn_complex", jacobi_cn_complex), ("jacobi_dn_complex", jacobi_dn_complex)] {
        complex2(name, |z, m| f(z, m.re));
        // The tuple API must meet the oracle too, not just agree with the wrappers.
        complex2(name, |z, m| {
            let (s, c, d) = jacobi_sn_cn_dn_complex(z, m.re)?;
            Ok(match name { "jacobi_sn_complex" => s, "jacobi_cn_complex" => c, _ => d })
        });
    }
}

#[test]
fn fresh_jacobi_complex() {
    fresh_complex_jacobi::<f64>();
    fresh_complex_jacobi::<f32>();
}
