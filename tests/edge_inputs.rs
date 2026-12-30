//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_elliptic_modular::complete::*;
use ricemath_elliptic_modular::eta::*;
use ricemath_elliptic_modular::jacobi::*;
use ricemath_elliptic_modular::modular::*;
use ricemath_elliptic_modular::modular_group::*;
use ricemath_elliptic_modular::jacobi_complex::*;
use ricemath_elliptic_modular::nome::*;
use ricemath_elliptic_modular::theta::*;
use ricemath_elliptic_modular::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn c(re: f64, im: f64) -> Complex<f64> {
    Complex::new(re, im)
}

#[test]
fn complete_and_carlson() {
    sweeps! {
        // name(argument = good value, ...) => call;
        ellipk(m = 0.5) => ellipk(m);
        ellipe(m = 0.5) => ellipe(m);
        carlson_rf(x = 1.0, y = 2.0, z = 3.0) => carlson_rf(x, y, z);
        carlson_rd(x = 1.0, y = 2.0, z = 3.0) => carlson_rd(x, y, z);
        carlson_rc(x = 1.0, y = 2.0) => carlson_rc(x, y);
        carlson_rj(x = 1.0, y = 2.0, z = 3.0, p = 4.0) => carlson_rj(x, y, z, p);
        carlson_rg(x = 1.0, y = 2.0, z = 3.0) => carlson_rg(x, y, z);
        ellipf(phi = 0.7, m = 0.5) => ellipf(phi, m);
        ellipe_incomplete(phi = 0.7, m = 0.5) => ellipe_incomplete(phi, m);
        ellippi(n = 0.3, m = 0.5) => ellippi(n, m);
        ellippi_incomplete(n = 0.3, phi = 0.7, m = 0.5) => ellippi_incomplete(n, phi, m);
    }
}

#[test]
fn jacobi_real() {
    sweeps! {
        jacobi_sn(u = 0.3, m = 0.2) => jacobi_sn(u, m);
        jacobi_cn(u = 0.3, m = 0.2) => jacobi_cn(u, m);
        jacobi_dn(u = 0.3, m = 0.2) => jacobi_dn(u, m);
        jacobi_am(u = 0.3, m = 0.2) => jacobi_am(u, m);
        jacobi_sn_cn_dn(u = 0.3, m = 0.2) => jacobi_sn_cn_dn(u, m);
        jacobi_sn_any_m(u = 0.3, m = 0.2) => jacobi_sn_any_m(u, m);
        jacobi_cn_any_m(u = 0.3, m = 0.2) => jacobi_cn_any_m(u, m);
        jacobi_dn_any_m(u = 0.3, m = 0.2) => jacobi_dn_any_m(u, m);
        jacobi_sn_cn_dn_any_m(u = 0.3, m = 0.2) => jacobi_sn_cn_dn_any_m(u, m);
        jacobi_arcsn(x = 0.3, m = 0.2) => jacobi_arcsn(x, m);
        jacobi_arccn(x = 0.3, m = 0.2) => jacobi_arccn(x, m);
        jacobi_arcdn(x = 0.9, m = 0.2) => jacobi_arcdn(x, m);
        jacobi_epsilon(u = 0.3, m = 0.2) => jacobi_epsilon(u, m);
        jacobi_zeta(u = 0.3, m = 0.2) => jacobi_zeta(u, m);
    }
}

#[test]
fn jacobi_complex_and_nome() {
    sweeps! {
        jacobi_sn_complex(a = 0.3, b = 0.2, m = 0.4) => jacobi_sn_complex(c(a, b), m);
        jacobi_cn_complex(a = 0.3, b = 0.2, m = 0.4) => jacobi_cn_complex(c(a, b), m);
        jacobi_dn_complex(a = 0.3, b = 0.2, m = 0.4) => jacobi_dn_complex(c(a, b), m);
        jacobi_sn_cn_dn_complex(a = 0.3, b = 0.2, m = 0.4) => jacobi_sn_cn_dn_complex(c(a, b), m);
        nome(m = 0.5) => nome(m);
        parameter_from_nome(q = 0.2) => parameter_from_nome(q);
    }
}

#[test]
fn theta_and_modular() {
    sweeps! {
        theta1(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta1(c(a, b), c(p, r));
        theta2(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta2(c(a, b), c(p, r));
        theta3(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta3(c(a, b), c(p, r));
        theta4(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta4(c(a, b), c(p, r));
        theta1_prime(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta1_prime(c(a, b), c(p, r));
        theta2_prime(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta2_prime(c(a, b), c(p, r));
        theta3_prime(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta3_prime(c(a, b), c(p, r));
        theta4_prime(a = 0.3, b = 0.1, p = 0.2, r = 0.1) => theta4_prime(c(a, b), c(p, r));
        theta_tau(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => theta_tau(c(a, b), c(p, r));
        theta1_tau(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => theta1_tau(c(a, b), c(p, r));
        theta2_tau(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => theta2_tau(c(a, b), c(p, r));
        theta3_tau(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => theta3_tau(c(a, b), c(p, r));
        theta4_tau(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => theta4_tau(c(a, b), c(p, r));
        dedekind_eta(p = 0.2, r = 1.1) => dedekind_eta(c(p, r));
        eisenstein_e2(p = 0.2, r = 1.1) => eisenstein_e2(c(p, r));
        eisenstein_e4(p = 0.2, r = 1.1) => eisenstein_e4(c(p, r));
        eisenstein_e6(p = 0.2, r = 1.1) => eisenstein_e6(c(p, r));
        modular_discriminant(p = 0.2, r = 1.1) => modular_discriminant(c(p, r));
        klein_j(p = 0.2, r = 1.1) => klein_j(c(p, r));
        reduce_tau(p = 0.2, r = 1.1) => reduce_tau(c(p, r));
        weierstrass_g2(p = 0.2, r = 1.1) => weierstrass_g2(c(p, r));
        weierstrass_g3(p = 0.2, r = 1.1) => weierstrass_g3(c(p, r));
        weierstrass_p(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => weierstrass_p(c(a, b), c(p, r));
        weierstrass_p_prime(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => weierstrass_p_prime(c(a, b), c(p, r));
        weierstrass_zeta(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => weierstrass_zeta(c(a, b), c(p, r));
        weierstrass_sigma(a = 0.3, b = 0.1, p = 0.2, r = 1.1) => weierstrass_sigma(c(a, b), c(p, r));
    }
}

// not here: abs: a method of Complex with no error to test
// not here: add: integer curve method, whole numbers only
// not here: arg: a method of Complex with no error to test
// not here: automorphy_factor: a method of the result of reduce_tau, no error type
// not here: check_correlation: a helper of the uncertainty code, covered by tests/uncertain_core.rs
// not here: coefficients: gives the curve coefficients, whole numbers
// not here: conj: a method of Complex with no error to test
// not here: curve_add: integer function of the C library, whole numbers
// not here: curve_discriminant: integer function of the C library
// not here: curve_double: integer function of the C library
// not here: curve_is_on_curve: integer function of the C library
// not here: curve_is_prime: integer function of the C library
// not here: curve_j_invariant: integer function of the C library
// not here: curve_j_invariant_fraction: integer function of the C library
// not here: curve_neg: integer function of the C library
// not here: curve_point_count: integer function of the C library
// not here: curve_point_count_bsgs: integer function of the C library
// not here: curve_point_count_legendre: integer function of the C library
// not here: curve_point_count_work_len: integer function of the C library
// not here: curve_scalar_mul: integer function of the C library
// not here: discriminant: integer curve method
// not here: error_kind: gives a whole number from an error
// not here: error_kind_name: gives a text
// not here: euler_factor: integer function; edge cases in tests/curve.rs
// not here: exp: a method of Complex with no error to test
// not here: frobenius_trace: integer function; edge cases in tests/curve.rs
// not here: from_real: a constructor of Complex
// not here: i: a constructor of Complex
// not here: is_finite: a method of Complex that gives a bool
// not here: is_on_curve: integer curve method
// not here: j_invariant: integer curve method
// not here: j_invariant_fraction: integer curve method
// not here: l_coefficients: integer function; edge cases in tests/curve.rs
// not here: l_series: tests/curve.rs gives the edge cases of the series
// not here: l_value_at_1: tests/curve.rs gives the edge cases of the series
// not here: ln: a method of Complex with no error to test
// not here: modulus: gives a whole number
// not here: near_limit: a helper of the uncertainty code
// not here: neg: integer curve method
// not here: norm_sqr: a method of Complex with no error to test
// not here: note_text: gives a text
// not here: point_count: integer curve method
// not here: point_count_bsgs: integer curve method
// not here: point_count_legendre: integer curve method
// not here: point_count_work_len: integer function
// not here: propagate_std_dev: a helper of the uncertainty code
// not here: reduce_max_steps: gives a constant whole number
// not here: require_slope: a helper of the uncertainty code
// not here: round_once: a helper of the uncertainty code
// not here: sato_tate_angle: tests/curve.rs gives the edge cases
// not here: scalar_mul: integer curve method
// not here: scale: a method of Complex with no error to test
// not here: seam: a helper of the uncertainty code
// not here: sqrt: a method of Complex with no error to test
// not here: theta_q_max: gives a constant
// not here: version: gives a text
// not here: zero: a constructor of Complex
// not here: double: integer curve method
// not here: one: a constructor of Complex
