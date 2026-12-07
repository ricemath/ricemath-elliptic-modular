//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and the dod.md statements that had no test yet.

pub mod common;

use ricemath_elliptic_modular::{
    Complex, Error, Float, dedekind_eta, eisenstein_e4, eisenstein_e6, ellipe, ellipk, jacobi_am,
    jacobi_cn, jacobi_cn_complex, jacobi_dn, jacobi_dn_complex, jacobi_sn, jacobi_sn_cn_dn_complex,
    jacobi_sn_complex, klein_j, modular_discriminant, nome, parameter_from_nome, reduce_tau,
    theta1, theta2, theta3, theta4,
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
        let eta4 = fourth(dedekind_eta(t).unwrap());
        let eta8 = eta4 * eta4;
        close(delta, eta8 * eta8 * eta8, delta.abs());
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
