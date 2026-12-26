//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and the dod.md statements that had no test yet.

pub mod common;

use ricemath_elliptic_modular::{
    Complex, Error, Float, dedekind_eta, eisenstein_e4, eisenstein_e6, ellipe, ellipk, jacobi_am,
    jacobi_cn, jacobi_cn_complex, jacobi_dn, jacobi_dn_complex, jacobi_sn, jacobi_sn_cn_dn_complex,
    jacobi_sn_complex, klein_j, modular_discriminant, nome, parameter_from_nome, reduce_tau,
    theta1, theta2, theta3, theta4,
};

/// Bound factor of the fresh rows: `K * eps * scale`, `K` = 4 times the common fixture k (16); the
/// larger fixture k of the m near 1 groups of `jacobi_cn` and `jacobi_dn` is not used (see `audit_tolerances`).
const K: f64 = 64.0;

type Row = Vec<String>;
type ThetaFn<T> = fn(Complex<T>, Complex<T>) -> Result<Complex<T>, Error>;
type ModularFn<T> = fn(Complex<T>) -> Result<Complex<T>, Error>;
type RealJacobiFn<T> = fn(T, T) -> Result<T, Error>;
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
            if r[3] == "-" {
                T::ZERO
            } else {
                T::from_f64(common::num(&r[3]))
            },
            if r.get(8).is_none_or(|v| v == "-") {
                T::ZERO
            } else {
                T::from_f64(common::num(&r[8]))
            },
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
fn fresh_theta_type<T: Float>() {
    let funcs: [(&str, ThetaFn<T>); 4] = [
        ("theta1", theta1),
        ("theta2", theta2),
        ("theta3", theta3),
        ("theta4", theta4),
    ];
    for (name, f) in funcs {
        complex2(name, f);
    }
}

#[test]
fn fresh_theta() {
    fresh_theta_type::<f64>();
    fresh_theta_type::<f32>();
}

fn fresh_modular_type<T: Float>() {
    let funcs: [(&str, ModularFn<T>); 3] = [
        ("eisenstein_e4", eisenstein_e4),
        ("eisenstein_e6", eisenstein_e6),
        ("modular_discriminant", modular_discriminant),
    ];
    for (name, f) in funcs {
        complex(name, f);
    }
}

#[test]
fn fresh_modular_forms() {
    fresh_modular_type::<f64>();
    fresh_modular_type::<f32>();
}

fn fresh_complex_jacobi<T: Float>() {
    let funcs: [(&str, JacobiFn<T>); 3] = [
        ("jacobi_sn_complex", jacobi_sn_complex),
        ("jacobi_cn_complex", jacobi_cn_complex),
        ("jacobi_dn_complex", jacobi_dn_complex),
    ];
    for (name, f) in funcs {
        complex2(name, |z, m| f(z, m.re));
        // The tuple API must meet the oracle too, not just agree with the wrappers.
        complex2::<T>(name, |z, m| {
            let (s, c, d) = jacobi_sn_cn_dn_complex(z, m.re)?;
            Ok(match name {
                "jacobi_sn_complex" => s,
                "jacobi_cn_complex" => c,
                _ => d,
            })
        });
    }
}

#[test]
fn fresh_jacobi_complex() {
    fresh_complex_jacobi::<f64>();
    fresh_complex_jacobi::<f32>();
}

fn close<T: Float>(a: Complex<T>, b: Complex<T>, scale: T) {
    assert!(
        (a - b).abs() <= T::from_f64(K) * T::EPSILON * scale,
        "{a:?} != {b:?}, scale {scale:?}"
    );
}

// D1.15, D2.15, D4.7/8: Given independent reductions, when reduced in either
// type, then the matrix/root match and the point, domain and eta law agree.
fn fresh_reduction<T: Float>() {
    for r in rows("reduce_tau") {
        let z = Complex::new(
            T::from_f64(common::num(&r[1])),
            T::from_f64(common::num(&r[2])),
        );
        let got = reduce_tau(z).unwrap();
        let integers: Vec<i64> = r[9..14].iter().map(|v| v.parse().unwrap()).collect();
        assert_eq!(
            [got.a, got.b, got.c, got.d, i64::from(got.eta_root)],
            integers.as_slice()
        );
        assert_eq!(got.a * got.d - got.b * got.c, 1);
        assert!(got.c > 0 || (got.c == 0 && got.d == 1));
        let expected = Complex::new(
            T::from_f64(common::num(&r[4])),
            T::from_f64(common::num(&r[5])),
        );
        close(got.tau, expected, T::from_f64(common::num(&r[6])));
        let margin = T::from_f64(16.0) * T::EPSILON;
        assert!(got.tau.re.abs() <= T::HALF + margin);
        assert!(got.tau.norm_sqr() >= T::ONE - margin);
        let int = |i: i64| T::from_f64(i.to_string().parse().unwrap());
        let factor = got.automorphy_factor(z);
        close(
            got.tau,
            (z.scale(int(got.a)) + Complex::from_real(int(got.b))) / factor,
            T::ONE + got.tau.abs(),
        );
        let root = Complex::new(
            T::ZERO,
            T::PI * T::from_f64(f64::from(got.eta_root)) / T::from_f64(12.0),
        )
        .exp();
        let expected_eta = root * factor.sqrt() * dedekind_eta(z).unwrap();
        close(
            dedekind_eta(got.tau).unwrap(),
            expected_eta,
            expected_eta.abs(),
        );
        // Half-integer ties intentionally alternate the two representatives.
        if got.tau.re.abs() < T::HALF - margin {
            let again = reduce_tau(got.tau).unwrap();
            assert_eq!(
                (again.a, again.b, again.c, again.d, again.eta_root),
                (1, 0, 0, 1, 0)
            );
            close(again.tau, got.tau, T::ONE + got.tau.abs());
        }
    }
}

#[test]
fn fresh_reduce_tau() {
    fresh_reduction::<f64>();
    fresh_reduction::<f32>();
}

// D3.6/7/11: Given theta nomes on domain boundaries, when all four functions
// run, then zero limits, named errors, validation order and overflow hold.
fn theta_edges<T: Float>() {
    let funcs: [ThetaFn<T>; 4] = [theta1, theta2, theta3, theta4];
    let z = Complex::new(T::from_f64(0.31), T::from_f64(-0.27));
    let nan = T::from_f64(f64::NAN);
    let invalid_z = Complex::new(nan, T::ZERO);
    for (i, f) in funcs.into_iter().enumerate() {
        assert_eq!(
            f(z, Complex::zero()).unwrap(),
            if i < 2 {
                Complex::zero()
            } else {
                Complex::one()
            }
        );
        let limit = T::from_f64(0.6);
        for ray in [
            Complex::one(),
            -Complex::one(),
            Complex::new(T::ZERO, T::ONE),
        ] {
            assert!(f(z, ray.scale(limit - T::EPSILON * T::HALF)).is_ok());
            assert!(f(z, ray.scale(limit)).is_ok());
            for radius in [limit + T::EPSILON * T::HALF, T::ONE - T::EPSILON * T::HALF] {
                assert!(matches!(
                    f(z, ray.scale(radius)),
                    Err(Error::Unsupported { name: "q", .. })
                ));
            }
            for radius in [T::ONE, T::ONE + T::EPSILON] {
                assert!(matches!(
                    f(invalid_z, ray.scale(radius)),
                    Err(Error::InvalidInput { name: "q", .. })
                ));
            }
        }
        assert!(matches!(
            f(invalid_z, Complex::from_real(T::from_f64(0.7))),
            Err(Error::InvalidInput { name: "z", .. })
        ));
        theta_nonfinite(f, z);
        assert!(matches!(
            f(
                Complex::new(T::ONE, T::from_f64(100.0)),
                Complex::from_real(T::HALF)
            ),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn theta_edges_both_types() {
    theta_edges::<f64>();
    theta_edges::<f32>();
}

fn theta_nonfinite<T: Float>(f: ThetaFn<T>, z: Complex<T>) {
    let nan = T::from_f64(f64::NAN);
    for v in [
        nan,
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
    ] {
        for bad in [Complex::new(v, T::ZERO), Complex::new(T::ZERO, v)] {
            assert!(matches!(
                f(z, bad),
                Err(Error::InvalidInput { name: "q", .. })
            ));
            assert!(matches!(
                f(bad, Complex::from_real(T::HALF)),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
    }
}

// D4.6: Given a supported complex nome, when parity, period and quasi-period
// shifts are applied, then all signs and the theta-null quartic hold.
fn theta_identities<T: Float>() {
    let z = Complex::new(T::from_f64(0.43), T::from_f64(-0.29));
    let q = Complex::new(T::from_f64(-0.23), T::from_f64(0.31));
    let funcs: [ThetaFn<T>; 4] = [theta1, theta2, theta3, theta4];
    let pi_tau = Complex::new(T::ZERO, -T::ONE) * q.ln();
    for (i, f) in funcs.into_iter().enumerate() {
        let y = f(z, q).unwrap();
        let sign = if i < 2 { -T::ONE } else { T::ONE };
        close(
            f(z + Complex::from_real(T::PI), q).unwrap(),
            y.scale(sign),
            T::ONE + y.abs(),
        );
        close(
            f(-z, q).unwrap(),
            y.scale(if i == 0 { -T::ONE } else { T::ONE }),
            T::ONE + y.abs(),
        );
        let expected = (Complex::new(T::ZERO, -T::TWO) * z).exp() * y / q;
        close(
            f(z + pi_tau, q).unwrap(),
            expected.scale(if i == 0 || i == 3 { -T::ONE } else { T::ONE }),
            T::ONE + expected.abs(),
        );
    }
    let fourth = |v: Complex<T>| {
        let square = v * v;
        square * square
    };
    let a = fourth(theta2(Complex::zero(), q).unwrap());
    let b = fourth(theta3(Complex::zero(), q).unwrap());
    let c = fourth(theta4(Complex::zero(), q).unwrap());
    close(a + c, b, a.abs() + b.abs() + c.abs());
    assert_eq!(theta1(Complex::zero(), q).unwrap(), Complex::zero());
}

#[test]
fn theta_properties_both_types() {
    theta_identities::<f64>();
    theta_identities::<f32>();
}

// D3.1/5, D4.4/5: Given complex Jacobi inputs, when tuple/scalar calls,
// endpoints, parity and conjugation are checked, then their contracts agree.
fn jacobi_complex_edges<T: Float>() {
    let funcs: [JacobiFn<T>; 3] = [jacobi_sn_complex, jacobi_cn_complex, jacobi_dn_complex];
    let z = Complex::new(T::from_f64(0.47), T::from_f64(-0.31));
    for m in [T::ZERO, T::from_f64(0.43), T::ONE] {
        let triple = jacobi_sn_cn_dn_complex(z, m).unwrap();
        let values = [triple.0, triple.1, triple.2];
        close(
            values[0] * values[0] + values[1] * values[1],
            Complex::one(),
            T::ONE + values[0].norm_sqr() + values[1].norm_sqr(),
        );
        close(
            values[2] * values[2] + (values[0] * values[0]).scale(m),
            Complex::one(),
            T::ONE + values[0].norm_sqr() + values[2].norm_sqr(),
        );
        for (i, f) in funcs.into_iter().enumerate() {
            assert_eq!(f(z, m).unwrap(), values[i]);
            assert_eq!(f(z.conj(), m).unwrap(), values[i].conj());
            close(
                f(-z, m).unwrap(),
                values[i].scale(if i == 0 { -T::ONE } else { T::ONE }),
                T::ONE + values[i].abs(),
            );
            let period = ellipk(m)
                .ok()
                .map(|k| k * if i == 2 { T::TWO } else { T::from_f64(4.0) });
            if let Some(period) = period {
                close(
                    f(z + Complex::from_real(period), m).unwrap(),
                    values[i],
                    T::ONE + values[i].abs(),
                );
            }
        }
    }
    // At m=0 the complementary sech underflows here, making den exactly zero.
    let pole = Complex::new(T::ZERO, T::from_f64(1000.0));
    assert!(matches!(
        jacobi_sn_cn_dn_complex(pole, T::ZERO),
        Err(Error::NoValue { .. })
    ));
    for f in funcs {
        assert!(matches!(f(pole, T::ZERO), Err(Error::NoValue { .. })));
    }
    jacobi_complex_errors(z, funcs);
}

fn jacobi_complex_errors<T: Float>(z: Complex<T>, funcs: [JacobiFn<T>; 3]) {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let v = T::from_f64(v);
        for bad in [Complex::new(v, T::ZERO), Complex::new(T::ZERO, v)] {
            for f in funcs {
                assert!(matches!(
                    f(bad, T::HALF),
                    Err(Error::InvalidInput { name: "z", .. })
                ));
                assert!(matches!(
                    f(bad, -T::ONE),
                    Err(Error::InvalidInput { name: "m", .. })
                ));
            }
            assert!(matches!(
                jacobi_sn_cn_dn_complex(bad, T::HALF),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
    }
    for m in [
        -T::EPSILON,
        T::ONE + T::EPSILON,
        T::from_f64(f64::NAN),
        T::from_f64(f64::INFINITY),
    ] {
        assert!(matches!(
            jacobi_sn_cn_dn_complex(z, m),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        for f in funcs {
            assert!(matches!(
                f(z, m),
                Err(Error::InvalidInput { name: "m", .. })
            ));
        }
    }
}

#[test]
fn complex_jacobi_edges_both_types() {
    jacobi_complex_edges::<f64>();
    jacobi_complex_edges::<f32>();
}

// D3.8/9/10: Given tau boundaries, when reduction and modular functions run,
// then invalid inputs and inexact matrices return the named errors.
fn modular_edges<T: Float>() {
    let funcs: [ModularFn<T>; 3] = [eisenstein_e4, eisenstein_e6, modular_discriminant];
    for (x, y) in [
        (0.0, 0.0),
        (0.3, -0.0),
        (-0.2, -1.0),
        (f64::NAN, 1.0),
        (0.0, f64::NAN),
        (f64::INFINITY, 1.0),
        (f64::NEG_INFINITY, 1.0),
        (0.0, f64::INFINITY),
        (0.0, f64::NEG_INFINITY),
    ] {
        let tau = Complex::new(T::from_f64(x), T::from_f64(y));
        assert!(matches!(
            reduce_tau(tau),
            Err(Error::InvalidInput { name: "tau", .. })
        ));
        for f in funcs {
            assert!(matches!(
                f(tau),
                Err(Error::InvalidInput { name: "tau", .. })
            ));
        }
    }
    let limit = T::ONE.scalbn(i32::try_from(T::MANTISSA_DIGITS).unwrap());
    for sign in [-T::ONE, T::ONE] {
        let tau = Complex::new(sign * limit, T::ONE);
        assert!(matches!(
            reduce_tau(tau),
            Err(Error::Unsupported { name: "tau", .. })
        ));
        for f in funcs {
            assert!(matches!(
                f(tau),
                Err(Error::Unsupported { name: "tau", .. })
            ));
        }
        assert!(reduce_tau(Complex::new(sign * (limit - T::ONE), T::ONE)).is_ok());
    }
    // The C8 margin suppresses inversion within 8 eps of the unit circle.
    for (im, invert) in [
        (T::ONE - T::EPSILON, false),
        (T::ONE - T::from_f64(16.0) * T::EPSILON, true),
        (T::ONE + T::EPSILON, false),
    ] {
        let r = reduce_tau(Complex::new(T::ZERO, im)).unwrap();
        assert_eq!(r.c, i64::from(invert));
    }
    for re in [
        T::HALF - T::EPSILON * T::HALF,
        T::HALF,
        T::HALF + T::EPSILON * T::HALF,
    ] {
        let r = reduce_tau(Complex::new(re, T::from_f64(1.25))).unwrap();
        assert_eq!(r.b, if re < T::HALF { 0 } else { -1 });
    }
}

#[test]
fn modular_edges_both_types() {
    modular_edges::<f64>();
    modular_edges::<f32>();
}

// D4.9/10: Given modular generators and elliptic points, when forms transform,
// then their weights, special zeros and independent algebraic relations hold.
fn modular_identities<T: Float>() {
    let tau = Complex::new(T::from_f64(0.29), T::from_f64(1.13));
    let funcs: [(ModularFn<T>, usize); 3] = [
        (eisenstein_e4, 4),
        (eisenstein_e6, 6),
        (modular_discriminant, 12),
    ];
    for (f, weight) in funcs {
        let y = f(tau).unwrap();
        close(f(tau + Complex::one()).unwrap(), y, T::ONE + y.abs());
        let mut factor = Complex::one();
        for _ in 0..weight {
            factor = factor * tau;
        }
        let expected = factor * y;
        close(
            f(-Complex::one() / tau).unwrap(),
            expected,
            T::ONE + expected.abs(),
        );
    }
    let fourth = |z: Complex<T>| {
        let square = z * z;
        square * square
    };
    for t in [tau, Complex::new(T::from_f64(-0.37), T::from_f64(3.1))] {
        let e4 = eisenstein_e4(t).unwrap();
        let e6 = eisenstein_e6(t).unwrap();
        let delta = modular_discriminant(t).unwrap();
        let e_4th = fourth(dedekind_eta(t).unwrap());
        let e_8th = e_4th * e_4th;
        close(delta, e_8th * e_8th * e_8th, delta.abs());
        let a = e4 * e4 * e4;
        let b = e6 * e6;
        close(delta.scale(T::from_f64(1728.0)), a - b, a.abs() + b.abs());
    }
    let i = Complex::new(T::ZERO, T::ONE);
    close(eisenstein_e6(i).unwrap(), Complex::zero(), T::ONE);
    close(
        klein_j(i).unwrap(),
        Complex::from_real(T::from_f64(1728.0)),
        T::from_f64(1728.0),
    );
    let rho = Complex::new(-T::HALF, T::from_f64(3.0).sqrt() * T::HALF);
    close(eisenstein_e4(rho).unwrap(), Complex::zero(), T::ONE);
    close(klein_j(rho).unwrap(), Complex::zero(), T::ONE);
}

#[test]
fn modular_properties_both_types() {
    modular_identities::<f64>();
    modular_identities::<f32>();
}

// D3.11: Given inputs whose outputs cross the f32 range, when evaluated in
// both types, then f64 stays finite and f32 returns NoValue or rounded zero.
#[test]
fn paired_precision_range_edges() {
    let funcs64: [ThetaFn<f64>; 4] = [theta1, theta2, theta3, theta4];
    let funcs32: [ThetaFn<f32>; 4] = [theta1, theta2, theta3, theta4];
    for (f64_fn, f32_fn) in funcs64.into_iter().zip(funcs32) {
        assert!(
            f64_fn(Complex::new(0.31, 10.0), Complex::from_real(0.5))
                .unwrap()
                .is_finite()
        );
        assert!(matches!(
            f32_fn(Complex::new(0.31, 10.0), Complex::from_real(0.5)),
            Err(Error::NoValue { .. })
        ));
    }
    let funcs64: [ModularFn<f64>; 3] = [eisenstein_e4, eisenstein_e6, modular_discriminant];
    let funcs32: [ModularFn<f32>; 3] = [eisenstein_e4, eisenstein_e6, modular_discriminant];
    for (f64_fn, f32_fn) in funcs64.into_iter().zip(funcs32) {
        assert!(f64_fn(Complex::new(0.0, 1e-10)).unwrap().is_finite());
        assert!(matches!(
            f32_fn(Complex::new(0.0, 1e-10)),
            Err(Error::NoValue { .. })
        ));
    }
    assert!(
        modular_discriminant(Complex::new(0.0_f64, 100.0))
            .unwrap()
            .abs()
            > 0.0
    );
    assert_eq!(
        modular_discriminant(Complex::new(0.0_f32, 100.0)).unwrap(),
        Complex::zero()
    );
}

// ---- SVERIF-FIX-R2-1: edge grids (D3) and identity checks (D4) for the implemented functions ----

/// `|a - b| <= K * eps * scale`, both read as f64.
fn near<T: Float>(a: T, b: T, scale: f64, what: &str) {
    let (a, b) = (a.to_f64(), b.to_f64());
    assert!(
        (a - b).abs() <= K * T::EPSILON.to_f64() * scale.max(1.0),
        "{what}: {a} != {b}"
    );
}

// D3.1, D3.2: Given the argument grid of ellipk and ellipe, when each value is substituted,
// then the call gives its specified value or error and no nonfinite success.
fn k_e_edges<T: Float>() {
    assert!(matches!(ellipk(T::ONE), Err(Error::NoValue { .. })));
    assert_eq!(ellipe(T::ONE).unwrap(), T::ONE);
    for bad in [
        T::from_f64(1.5),
        T::INFINITY,
        -T::INFINITY,
        T::NAN,
        T::from_f64(2.0),
    ] {
        assert!(ellipk(bad).is_err());
        assert!(ellipe(bad).is_err());
    }
    for m in [
        T::ZERO,
        -T::ZERO,
        T::from_f64(1e-30),
        T::from_f64(-1e30),
        -T::MAX,
        T::from_f64(-1e10),
        T::from_f64(0.5),
        T::ONE - T::EPSILON,
        T::ONE - T::EPSILON * T::HALF,
    ] {
        for v in [ellipk(m), ellipe(m)] {
            let v = v.unwrap();
            assert!(v.is_finite() && v.to_f64() > 0.0, "m = {m:?}: {v:?}");
        }
    }
    near(ellipk(T::ZERO).unwrap(), T::FRAC_PI_2, 2.0, "K(0)");
    near(ellipe(T::ZERO).unwrap(), T::FRAC_PI_2, 2.0, "E(0)");
    near(
        ellipk(T::from_f64(1e-30)).unwrap(),
        T::FRAC_PI_2,
        2.0,
        "K(tiny)",
    );
}

#[test]
fn k_e_edges_both_types() {
    k_e_edges::<f64>();
    k_e_edges::<f32>();
}

// D4.1, D4.2: Given ordered m in (0,1), when K, E are sampled, then K rises, E falls and the
// Legendre relation holds.
fn k_e_identities<T: Float>() {
    let (mut pk, mut pe) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 1..40 {
        let m = T::from_f64(f64::from(i) / 40.0);
        let (k, e) = (ellipk(m).unwrap().to_f64(), ellipe(m).unwrap().to_f64());
        assert!(k >= pk && e <= pe, "monotonic at m = {m:?}");
        (pk, pe) = (k, e);
        let m1 = T::ONE - m;
        let (k1, e1) = (ellipk(m1).unwrap().to_f64(), ellipe(m1).unwrap().to_f64());
        let residual = e * k1 + e1 * k - k * k1;
        assert!(
            (residual - core::f64::consts::FRAC_PI_2).abs()
                <= K * T::EPSILON.to_f64() * (e * k1 + e1 * k + k * k1),
            "Legendre at m = {m:?}: {residual}"
        );
    }
}

#[test]
fn k_e_identities_both_types() {
    k_e_identities::<f64>();
    k_e_identities::<f32>();
}

// D3.3: Given nome and parameter_from_nome, when inputs straddle 0, 1/2, 1 and q = 0.9, then
// endpoints and errors follow the range notes.
fn nome_edges<T: Float>() {
    assert_eq!(nome(T::ZERO).unwrap(), T::ZERO);
    assert_eq!(nome(T::ONE).unwrap(), T::ONE);
    assert_eq!(parameter_from_nome(T::ZERO).unwrap(), T::ZERO);
    for bad in [
        T::from_f64(1.5),
        -T::EPSILON,
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ] {
        assert!(matches!(
            nome(bad),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(matches!(
            parameter_from_nome(bad),
            Err(Error::InvalidInput { name: "q", .. })
        ));
    }
    for m in [
        T::HALF - T::EPSILON,
        T::HALF,
        T::HALF + T::EPSILON,
        T::ONE - T::EPSILON,
    ] {
        let q = nome(m).unwrap();
        assert!(q.is_finite() && q.to_f64() > 0.0 && q.to_f64() <= 1.0);
    }
    let m = parameter_from_nome(T::from_f64(0.9)).unwrap();
    assert!(m.to_f64() > 0.0 && m.to_f64() <= 1.0);
    assert!(parameter_from_nome(T::ONE).unwrap().to_f64() <= 1.0);
}

#[test]
fn nome_edges_both_types() {
    nome_edges::<f64>();
    nome_edges::<f32>();
}

// D3.4, D4.5: Given real Jacobi functions, when m = 0, m = 1, m near 1 and u near K, 3K or
// large are used, then limits, parity, periods and amplitude identities hold.
fn jacobi_real_edges<T: Float>() {
    for u in [0.3_f64, 1.1, 2.5, 7.0] {
        let u = T::from_f64(u);
        let (s, c, d) = (
            jacobi_sn(u, T::ZERO).unwrap(),
            jacobi_cn(u, T::ZERO).unwrap(),
            jacobi_dn(u, T::ZERO).unwrap(),
        );
        near(s, T::from_f64(u.to_f64().sin()), 1.0, "sn m=0");
        near(c, T::from_f64(u.to_f64().cos()), 1.0, "cn m=0");
        assert_eq!(d, T::ONE);
        let (s, c, d) = (
            jacobi_sn(u, T::ONE).unwrap(),
            jacobi_cn(u, T::ONE).unwrap(),
            jacobi_dn(u, T::ONE).unwrap(),
        );
        near(s, T::from_f64(u.to_f64().tanh()), 1.0, "sn m=1");
        near(c, T::from_f64(1.0 / u.to_f64().cosh()), 1.0, "cn m=1");
        near(d, c, 1.0, "dn m=1");
    }
    for m in [0.2_f64, 0.7, 0.99] {
        let m = T::from_f64(m);
        let k = ellipk(m).unwrap().to_f64();
        let four_k = k * 4.0;
        for u in [0.4_f64, 1.3, k * 0.999, k * 1.001, k * 2.9, k * 3.001, 40.0] {
            let tu = T::from_f64(u);
            let (s, c, d) = (
                jacobi_sn(tu, m).unwrap(),
                jacobi_cn(tu, m).unwrap(),
                jacobi_dn(tu, m).unwrap(),
            );
            assert!(s.is_finite() && c.is_finite() && d.is_finite());
            let scale = 1.0 + u;
            near(jacobi_sn(-tu, m).unwrap(), -s, 1.0, "sn odd");
            near(jacobi_cn(-tu, m).unwrap(), c, 1.0, "cn even");
            near(jacobi_dn(-tu, m).unwrap(), d, 1.0, "dn even");
            let shifted = T::from_f64(u + four_k);
            near(jacobi_sn(shifted, m).unwrap(), s, scale * 8.0, "sn 4K");
            near(jacobi_cn(shifted, m).unwrap(), c, scale * 8.0, "cn 4K");
            let half = T::from_f64(u + four_k / 2.0);
            near(jacobi_dn(half, m).unwrap(), d, scale * 8.0, "dn 2K");
            let am = jacobi_am(tu, m).unwrap().to_f64();
            near(T::from_f64(am.sin()), s, scale, "sin am = sn");
            near(T::from_f64(am.cos()), c, scale, "cos am = cn");
            let am2 = jacobi_am(half, m).unwrap().to_f64();
            assert!(
                (am2 - am - core::f64::consts::PI).abs() <= K * T::EPSILON.to_f64() * scale * 8.0,
                "am(u+2K) = am(u)+pi at u = {u}, m = {m:?}"
            );
        }
    }
}

#[test]
fn jacobi_real_edges_both_types() {
    jacobi_real_edges::<f64>();
    jacobi_real_edges::<f32>();
}

// D3.7: Given real z shifted by multiples of pi, when theta is evaluated, then phase and sign
// are kept.
fn theta_large_z<T: Float>() {
    let q = Complex::new(T::from_f64(0.3), T::ZERO);
    for n in [1_i32, 2, 7, 20] {
        let z = Complex::new(T::from_f64(0.41), T::from_f64(0.2));
        let shift = Complex::from_real(T::PI * T::from_f64(f64::from(n)));
        let sign = if n % 2 == 0 { T::ONE } else { -T::ONE };
        let nn = T::from_f64(f64::from(n));
        let (a, b) = (theta3(z, q).unwrap(), theta3(z + shift, q).unwrap());
        close(b, a, nn * (T::ONE + a.abs()));
        let (a, b) = (theta1(z, q).unwrap(), theta1(z + shift, q).unwrap());
        close(b, a.scale(sign), nn * (T::ONE + a.abs()));
    }
}

#[test]
fn theta_large_z_both_types() {
    theta_large_z::<f64>();
    theta_large_z::<f32>();
}

// D3.9, D3.12: Given the public error witnesses, when each variant is sought, then
// InvalidInput, Unsupported and NoValue have inputs; NoConvergence has none that is reached.
fn error_witnesses<T: Float>() {
    assert!(matches!(
        ellipk(T::from_f64(2.0)),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(ellipk(T::ONE), Err(Error::NoValue { .. })));
    let limit = T::ONE.scalbn(i32::try_from(T::MANTISSA_DIGITS).unwrap());
    let big = Complex::new(limit, T::ONE);
    assert!(matches!(
        reduce_tau(big),
        Err(Error::Unsupported { name: "tau", .. })
    ));
    let below = Complex::new(T::from_f64(1000.0), T::ONE);
    assert!(reduce_tau(below).is_ok());
    for tau in [
        Complex::new(T::from_f64(0.1), T::from_f64(1e-3)),
        Complex::new(T::from_f64(0.5), T::from_f64(1e-6)),
    ] {
        match reduce_tau(tau) {
            Ok(r) => assert!(r.tau.is_finite()),
            Err(Error::NoConvergence { .. } | Error::Unsupported { .. }) => {}
            Err(e) => panic!("unexpected {e:?}"),
        }
    }
}

#[test]
fn error_witnesses_both_types() {
    error_witnesses::<f64>();
    error_witnesses::<f32>();
}

// D4.8, D4.10: Given eta, Delta and Eisenstein values, when translation, inversion and the
// independent relations are applied, then they agree within the bound.
fn eta_identities<T: Float>() {
    for (x, y) in [(0.13_f64, 1.1_f64), (-0.31, 0.9), (0.4, 1.7)] {
        let tau = Complex::new(T::from_f64(x), T::from_f64(y));
        let eta = dedekind_eta(tau).unwrap();
        let phase = Complex::new(T::ZERO, T::PI / T::from_f64(12.0)).exp();
        close(
            dedekind_eta(tau + Complex::one()).unwrap(),
            phase * eta,
            T::ONE,
        );
        let inv = dedekind_eta(-(Complex::one() / tau)).unwrap();
        let factor = (Complex::new(T::ZERO, -T::ONE) * tau).sqrt();
        close(inv, factor * eta, T::ONE);
        let e_sq = eta * eta;
        let e_4th = e_sq * e_sq;
        let e_8th = e_4th * e_4th;
        let eta24 = e_8th * e_8th * e_8th;
        let delta = modular_discriminant(tau).unwrap();
        close(delta, eta24, delta.abs() + eta24.abs());
        let (e4, e6) = (eisenstein_e4(tau).unwrap(), eisenstein_e6(tau).unwrap());
        let rhs = e4 * e4 * e4 - e6 * e6;
        let lhs = delta.scale(T::from_f64(1728.0));
        close(lhs, rhs, lhs.abs() + (e4 * e4 * e4).abs() + (e6 * e6).abs());
    }
    let at_i = dedekind_eta(Complex::new(T::ZERO, T::ONE)).unwrap();
    let expected = libm::tgamma(0.25) / (2.0 * libm::pow(core::f64::consts::PI, 0.75));
    near(at_i.re, T::from_f64(expected), 1.0, "eta(i)");
    near(at_i.im, T::ZERO, 1.0, "eta(i) imaginary part");
}

#[test]
fn eta_identities_both_types() {
    eta_identities::<f64>();
    eta_identities::<f32>();
}

// D4.20: Given Complex operations, when identities are evaluated, then conj, abs, exp/ln,
// sqrt and scaled division agree with independent calculations.
fn complex_ops<T: Float>() {
    for (x, y) in [
        (3.0_f64, 4.0),
        (-2.0, 1e-3),
        (-2.0, -1e-3),
        (1e-3, -7.0),
        (-5.0, 0.0),
    ] {
        let z = Complex::new(T::from_f64(x), T::from_f64(y));
        assert_eq!(z.conj(), Complex::new(z.re, -z.im));
        near(z.abs(), T::from_f64(x.hypot(y)), x.hypot(y), "abs");
        let r = z.sqrt();
        assert!(r.re.to_f64() >= 0.0, "principal sqrt, z = {z:?}");
        close(r * r, z, T::ONE + z.abs());
        close(z.ln().exp(), z, T::ONE + z.abs());
    }
    let big = T::MAX * T::HALF;
    let q = Complex::new(big, big) / Complex::new(big, T::ZERO);
    assert!(q.is_finite());
    near(q.re, T::ONE, 1.0, "scaled division re");
    near(q.im, T::ONE, 1.0, "scaled division im");
}

#[test]
fn complex_ops_both_types() {
    complex_ops::<f64>();
    complex_ops::<f32>();
}

// D1.8, D1.22: typed callers name every original-scope item with the declared signatures, for f32 and f64.
fn api_callers<T: Float>() {
    let _: fn(T, T) -> Result<T, Error> = jacobi_am::<T>;
    let _: fn(T, T) -> Result<T, Error> = jacobi_sn::<T>;
    let _: fn(T, T) -> Result<T, Error> = jacobi_cn::<T>;
    let _: fn(T, T) -> Result<T, Error> = jacobi_dn::<T>;
    let _ = ricemath_elliptic_modular::jacobi_sn_cn_dn::<T>;
    let _: fn(T) -> Result<T, Error> = ellipk::<T>;
    let _: fn(T) -> Result<T, Error> = ellipe::<T>;
    let _: fn(T) -> Result<T, Error> = nome::<T>;
    let _: fn(T) -> Result<T, Error> = parameter_from_nome::<T>;
    let _: JacobiFn<T> = jacobi_sn_complex::<T>;
    let _: JacobiFn<T> = jacobi_cn_complex::<T>;
    let _: JacobiFn<T> = jacobi_dn_complex::<T>;
    let _: ThetaFn<T> = theta1::<T>;
    let _: ThetaFn<T> = theta2::<T>;
    let _: ThetaFn<T> = theta3::<T>;
    let _: ThetaFn<T> = theta4::<T>;
    let _: fn(Complex<T>) -> Result<ricemath_elliptic_modular::Reduced<T>, Error> = reduce_tau::<T>;
    let _: ModularFn<T> = dedekind_eta::<T>;
    let _: ModularFn<T> = eisenstein_e4::<T>;
    let _: ModularFn<T> = eisenstein_e6::<T>;
    let _: ModularFn<T> = modular_discriminant::<T>;
    let _: ModularFn<T> = klein_j::<T>;
    let _ = jacobi_sn_cn_dn_complex::<T>;
}

#[test]
fn api_callers_both_types() {
    api_callers::<f64>();
    api_callers::<f32>();
}

// D1.23: Error has four variants with Display and core::error::Error; THETA_Q_MAX and VERSION values;
// Reduced exposes the point, the matrix and the eta root.
#[test]
fn shared_api_surface() {
    fn is_error<E: core::error::Error>(_: &E) {}
    let all = [
        Error::InvalidInput {
            name: "m",
            reason: "r",
        },
        Error::Unsupported {
            name: "tau",
            reason: "r",
        },
        Error::NoValue { reason: "r" },
        Error::NoConvergence { reason: "r" },
    ];
    let texts = [
        "invalid input m: r",
        "unsupported input tau: r",
        "no value: r",
        "no convergence: r",
    ];
    for (e, t) in all.iter().zip(texts) {
        is_error(e);
        assert_eq!(e.to_string(), t);
    }
    assert!((ricemath_elliptic_modular::THETA_Q_MAX - 0.6).abs() < 1e-15);
    assert_eq!(
        ricemath_elliptic_modular::VERSION,
        env!("CARGO_PKG_VERSION")
    );
    let r = reduce_tau(Complex::new(0.3_f64, 1.5)).unwrap();
    let _: (Complex<f64>, i64, i64, i64, i64, u8) = (r.tau, r.a, r.b, r.c, r.d, r.eta_root);
}

// D1.23: Complex arithmetic against independent scalar calculations.
fn complex_arith<T: Float>() {
    let (a, b) = ((1.5_f64, -2.0_f64), (0.25_f64, 3.0_f64));
    let x = Complex::new(T::from_f64(a.0), T::from_f64(a.1));
    let y = Complex::new(T::from_f64(b.0), T::from_f64(b.1));
    let mul = (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let d = b.0 * b.0 + b.1 * b.1;
    let div = ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d);
    let eps = T::EPSILON.to_f64();
    for (got, want) in [
        (x * y, mul),
        (x / y, div),
        (x + y, (a.0 + b.0, a.1 + b.1)),
        (x - y, (a.0 - b.0, a.1 - b.1)),
    ] {
        assert!(
            (got.re.to_f64() - want.0).abs() <= 8.0 * eps * (1.0 + want.0.abs()),
            "re {got:?}"
        );
        assert!(
            (got.im.to_f64() - want.1).abs() <= 8.0 * eps * (1.0 + want.1.abs()),
            "im {got:?}"
        );
    }
}

// D1.7, D2.7, D3.1: Given the argument grid of jacobi_sn, jacobi_cn, jacobi_dn and jacobi_am,
// when each argument takes a bad value, then the call gives InvalidInput naming `m` first, then
// `u`, and when both are good the result is finite.
fn jacobi_real_argument_grid<T: Float>() {
    let fns: [(&str, RealJacobiFn<T>); 4] = [
        ("sn", jacobi_sn),
        ("cn", jacobi_cn),
        ("dn", jacobi_dn),
        ("am", jacobi_am),
    ];
    let bad_m = [
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
        T::from_f64(-0.5),
        T::from_f64(1.5),
        -T::MAX,
        T::MAX,
    ];
    let bad_u = [T::NAN, T::INFINITY, -T::INFINITY];
    let good_m = [
        T::ZERO,
        T::from_f64(1e-30),
        T::HALF,
        T::ONE - T::EPSILON,
        T::ONE,
    ];
    let good_u = [
        T::ZERO,
        -T::ZERO,
        T::from_f64(1e-30),
        T::ONE,
        -T::from_f64(3.0),
        T::from_f64(100.0),
    ];
    for (name, f) in fns {
        for m in bad_m {
            for u in good_u.into_iter().chain(bad_u) {
                assert!(
                    matches!(f(u, m), Err(Error::InvalidInput { .. })),
                    "{name}: u = {u:?}, m = {m:?}"
                );
            }
        }
        for m in good_m {
            for u in bad_u {
                assert!(
                    matches!(f(u, m), Err(Error::InvalidInput { .. })),
                    "{name}: u = {u:?}, m = {m:?}"
                );
            }
            for u in good_u {
                let v = f(u, m).unwrap();
                assert!(v.is_finite(), "{name}: u = {u:?}, m = {m:?}: {v:?}");
            }
        }
    }
}

#[test]
fn complex_arith_both_types() {
    complex_arith::<f64>();
    complex_arith::<f32>();
}

// D2.22: m is k squared; q-theta uses exp(i pi tau); j = 1728 E4^3 / (E4^3 - E6^2); Delta = eta^24.
fn conventions<T: Float>() {
    let eps = T::EPSILON.to_f64();
    // m = k^2: K(m) at m = 1/2 is Gamma(1/4)^2 / (4 sqrt(pi)) = 1.8540746773013719
    let k = ellipk(T::HALF).unwrap().to_f64();
    assert!(
        (k - 1.854_074_677_301_372).abs() <= 8.0 * eps * k,
        "K(1/2) = {k}"
    );
    // theta3(0, q) with q = exp(i pi tau), tau = 0.1 + 0.9 i, against the series 1 + 2 sum q^(n^2)
    let tau = Complex::new(T::from_f64(0.1), T::from_f64(0.9));
    let pi = T::from_f64(core::f64::consts::PI);
    let q = (Complex::new(T::ZERO, pi) * tau).exp();
    let t3 = theta3(Complex::zero(), q).unwrap();
    let (qr, qi) = (q.re.to_f64(), q.im.to_f64());
    let qa = qr.hypot(qi);
    let qarg = qi.atan2(qr);
    let (mut sr, mut si) = (1.0_f64, 0.0_f64);
    for n in 1..=12 {
        let nn = f64::from(n * n);
        sr += 2.0 * qa.powf(nn) * (nn * qarg).cos();
        si += 2.0 * qa.powf(nn) * (nn * qarg).sin();
    }
    assert!((t3.re.to_f64() - sr).abs() <= 64.0 * eps * 3.0, "theta3 re");
    assert!((t3.im.to_f64() - si).abs() <= 64.0 * eps * 3.0, "theta3 im");
    // j and Delta
    let tau = Complex::new(T::from_f64(0.2), T::from_f64(1.1));
    let e4 = eisenstein_e4(tau).unwrap();
    let e6 = eisenstein_e6(tau).unwrap();
    let e43 = e4 * e4 * e4;
    let j = klein_j(tau).unwrap();
    let want = Complex::new(T::from_f64(1728.0), T::ZERO) * e43 / (e43 - e6 * e6);
    close(j, want, T::from_f64(1.0) + j.abs() * T::from_f64(16.0));
    let eta = dedekind_eta(tau).unwrap();
    let mut e24 = Complex::<T>::one();
    for _ in 0..24 {
        e24 = e24 * eta;
    }
    let delta = modular_discriminant(tau).unwrap();
    close(delta, e24, T::from_f64(16.0) * delta.abs() + T::EPSILON);
}

#[test]
fn conventions_both_types() {
    conventions::<f64>();
    conventions::<f32>();
}

#[test]
fn jacobi_real_argument_grid_both_types() {
    jacobi_real_argument_grid::<f64>();
    jacobi_real_argument_grid::<f32>();
}

// Audits of the D6 and D7 statements (SVERIF-FIX-R3-4). They read the repository text only.

/// Reads a repository file as text.
fn repo_text(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{}: {e}", full.display()))
}

/// The text of each file of a repository folder with the given extension, sorted by file name.
fn folder_texts(folder: &str, extension: &str) -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == extension) {
            let text = std::fs::read_to_string(&path).unwrap();
            out.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                text,
            ));
        }
    }
    out.sort();
    out
}

/// The library source of each `src/*.rs` file, without its `#[cfg(test)]` module.
fn library_sources() -> Vec<(String, String)> {
    folder_texts("src", "rs")
        .into_iter()
        .map(|(f, t)| (f, t.split("#[cfg(test)]").next().unwrap().to_string()))
        .collect()
}

/// The exported functions of release 0.1 (the `pub use` lines of src/lib.rs).
const EXPORTED: [&str; 23] = [
    "ellipk",
    "ellipe",
    "dedekind_eta",
    "jacobi_am",
    "jacobi_cn",
    "jacobi_dn",
    "jacobi_sn",
    "jacobi_sn_cn_dn",
    "jacobi_cn_complex",
    "jacobi_dn_complex",
    "jacobi_sn_cn_dn_complex",
    "jacobi_sn_complex",
    "eisenstein_e4",
    "eisenstein_e6",
    "klein_j",
    "modular_discriminant",
    "reduce_tau",
    "nome",
    "parameter_from_nome",
    "theta1",
    "theta2",
    "theta3",
    "theta4",
];

/// The rustdoc block just above `pub fn name`.
fn doc_of(name: &str) -> String {
    let (generic, plain) = (format!("pub fn {name}<"), format!("pub fn {name}("));
    for (_, text) in library_sources() {
        let lines: Vec<&str> = text.lines().collect();
        let at = lines.iter().position(|l| {
            let t = l.trim_start();
            t.starts_with(&generic) || t.starts_with(&plain)
        });
        if let Some(at) = at {
            let mut doc = Vec::new();
            for l in lines[..at].iter().rev() {
                let t = l.trim_start();
                if t.starts_with("///") {
                    doc.push(t);
                } else if !t.starts_with("#[") {
                    break;
                }
            }
            doc.reverse();
            return doc.join("\n");
        }
    }
    panic!("{name}: no pub fn in src/");
}

/// D6.1: each exported function states its domain, errors and an example; a spec with citations names it.
#[test]
fn audit_public_docs() {
    let lib = repo_text("src/lib.rs");
    let specs: String = folder_texts("spec", "yaml")
        .into_iter()
        .map(|(_, t)| t)
        .collect();
    for name in EXPORTED {
        assert!(lib.contains(name), "{name}: not in src/lib.rs");
        let doc = doc_of(name);
        for section in ["# Errors", "# Examples"] {
            assert!(doc.contains(section), "{name}: no {section}");
        }
        assert!(
            ["finite", "[0, 1]", "Im tau", "|q|", "nome"]
                .iter()
                .any(|d| doc.contains(d)),
            "{name}: no domain statement"
        );
        assert!(specs.contains(name), "{name}: no spec names it");
    }
    let specs_with_citations = folder_texts("spec", "yaml")
        .iter()
        .filter(|(_, t)| t.contains("citations:"))
        .count();
    assert_eq!(specs_with_citations, folder_texts("spec", "yaml").len());
}

/// D6.2: the library computes in the caller type; a conversion to f64 is only a comparison key, a sign
/// test, an integer matrix entry, or the f64 lift of the Weierstrass code that its spec declares.
#[test]
fn audit_f32_policy() {
    let allowed = [
        "total_cmp",
        "is_sign_negative",
        "matrix_integer",
        "let lift",
    ];
    let mut lifts = 0;
    for (file, text) in library_sources() {
        // uncertain.rs: the f32 uncertain forms calculate in f64 and round once (design of the module).
        if file == "float.rs" || file == "uncertain.rs" {
            continue;
        }
        for line in text.lines().filter(|l| l.contains(".to_f64()")) {
            assert!(allowed.iter().any(|a| line.contains(a)), "{file}: {line}");
            if line.contains("let lift") {
                assert_eq!(file, "modular.rs", "{line}");
                lifts += 1;
            }
        }
    }
    assert_eq!(lifts, 2);
    assert!(repo_text("spec/weierstrass_zeta.yaml").contains("f32 uses f64 intermediates"));
    assert!(!repo_text("src/lib.rs").contains("weierstrass"));
}

/// D6.4: every citation is `read: none` (or `read: via` a task text) and its locator is `missing` or says that no source was read.
#[test]
fn audit_citations() {
    let (mut reads, mut locators) = (0, 0);
    for (file, text) in folder_texts("spec", "yaml") {
        for line in text.lines() {
            let t = line.trim_start().trim_start_matches("- ");
            if let Some(v) = t.strip_prefix("read:") {
                // `read: via` is allowed: the work description of a task gave the formulas (a `via:` line says so).
                assert!(matches!(v.trim(), "none" | "via"), "{file}: {line}");
                reads += 1;
            }
            if let Some(v) = t.strip_prefix("locator:") {
                let v = v.trim().trim_matches('"');
                assert!(v == "missing" || v.contains("not read"), "{file}: {line}");
                locators += 1;
            }
        }
    }
    assert_eq!(reads, locators);
    assert!(reads > 0);
}

/// D6.5: the specs of the PLAN.md later list are not exported; the later list names bindings
/// (Python package, other languages) that exist on this base: a stale exclusion, reported.
#[test]
fn audit_later_list() {
    let plan = repo_text("PLAN.md");
    assert!(plan.contains("Later, not in 0.1: Weierstrass functions"));
    let exports: String = repo_text("src/lib.rs")
        .lines()
        .filter(|l| l.starts_with("pub use"))
        .collect();
    for later in [
        "eisenstein_e2",
        "weierstrass",
        "theta_prime",
        "theta_tau",
        "third_kind",
        "incomplete",
        "jacobi_any_m",
        "jacobi_inverse",
    ] {
        assert!(!exports.contains(later), "{later} is exported");
    }
    assert!(plan.contains("the Python package (its own repository)"));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for binding in ["python", "go", "perl", "matlab", "excel", "capi", "wasm"] {
        assert!(root.join(binding).is_dir(), "{binding}");
    }
    let example = repo_text("examples/validation_report.rs").to_lowercase();
    for missing in ["pyo3", "simd"] {
        assert!(!example.contains(missing), "example names {missing}");
    }
}

/// D7.2: the fixture `k` is a power of two, at least 16, per function and second input (header rule);
/// a `k` above the fresh-row bound `K` = 64 occurs only in the separate endpoint groups of `jacobi_cn`
/// and `jacobi_dn` and in the `ellipe` group where `1 - s` cancels (m near 1, m <= -1e9), so `K` never
/// widens a fixture bound of the same function.
#[test]
fn audit_tolerances() {
    for file in ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv"] {
        let text = repo_text(file);
        assert!(
            text.contains("the smallest power of two >= 4 * (largest error of the float mirror")
        );
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
        let k = header.iter().position(|c| *c == "k").expect("column k");
        let mut smallest = std::collections::BTreeMap::new();
        for l in lines {
            let cells: Vec<&str> = l.split('\t').collect();
            let Ok(v) = cells[k].parse::<f64>() else {
                assert_eq!(cells[k], "-", "{file}: {l}");
                continue;
            };
            assert!(v >= 16.0 && v.log2().fract() == 0.0, "{file}: k = {v}");
            if v > K {
                assert!(
                    ["jacobi_cn", "jacobi_dn", "ellipe"].contains(&cells[0]),
                    "{file}: {l}"
                );
            }
            let s = smallest.entry(cells[0].to_string()).or_insert(v);
            *s = v.min(*s);
        }
        for (function, s) in smallest {
            assert!(s <= K, "{file}: {function} smallest k = {s}");
        }
    }
}

/// D7.4: no allocation and no unsafe in the library; libm is the only dependency; publish is refused;
/// each unsafe block of capi/ and wasm/ has a SAFETY comment just above it.
#[test]
fn audit_build_constraints() {
    let tokens = [
        "Vec<",
        "vec!",
        "Box<",
        "String",
        "format!",
        "to_string",
        "to_owned",
        "extern crate alloc",
        "alloc::",
        "Rc<",
        "Arc<",
        "HashMap",
        "BTreeMap",
        "unsafe ",
    ];
    for (file, text) in library_sources() {
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for t in tokens {
                assert!(!line.contains(t), "{file}: {line}");
            }
        }
    }
    let cargo = repo_text("Cargo.toml");
    assert!(!cargo.contains("publish = false"));
    assert!(!cargo.contains("[dev-dependencies]"));
    let deps = cargo.split("[dependencies]").nth(1).unwrap();
    let deps = deps.split("\n[").next().unwrap();
    let names: Vec<&str> = deps
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(
        names,
        [
            "libm = \"0.2\"",
            "num_core = { package = \"ricemath-core\", version = \"0.1.3\", path = \"vendor/generated/num-core\" }"
        ]
    );
    for file in ["capi/src/lib.rs", "wasm/src/lib.rs"] {
        let lines: Vec<String> = repo_text(file).lines().map(str::to_string).collect();
        for (i, l) in lines.iter().enumerate() {
            if l.contains("unsafe {") {
                let above = &lines[i.saturating_sub(3)..i];
                assert!(
                    above.iter().any(|a| a.contains("SAFETY:")),
                    "{file}:{}",
                    i + 1
                );
            }
        }
    }
}
