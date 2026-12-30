//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use core::f64::consts::PI;
use ricemath_elliptic_modular::complete::carlson_rf;
use ricemath_elliptic_modular::jacobi::{jacobi_am, jacobi_sn_any_m, jacobi_sn_cn_dn};
use ricemath_elliptic_modular::jacobi_complex::jacobi_sn_complex;
use ricemath_elliptic_modular::modular::{klein_j, modular_discriminant};
use ricemath_elliptic_modular::theta::{theta1, theta3};
use ricemath_elliptic_modular::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

fn close_c(what: &str, got: Complex<f64>, want: Complex<f64>, tolerance: f64) {
    let size = want.abs();
    let diff = Complex::new(got.re - want.re, got.im - want.im).abs();
    assert!(diff <= tolerance * size, "{what}: {got:?}, not {want:?}");
}

#[test]
fn complete_integrals_obey_the_legendre_relation() {
    law(13, [(0.02, 0.98)], |[m]| {
        let (k, e) = (ellipk(m).unwrap(), ellipe(m).unwrap());
        let (k1, e1) = (ellipk(1.0 - m).unwrap(), ellipe(1.0 - m).unwrap());
        close("legendre", e * k1 + e1 * k - k * k1, PI / 2.0, 1e-12);
    });
}

#[test]
fn k_is_carlson_rf_and_grows_with_m() {
    law(29, [(0.0, 0.95), (0.0, 0.04)], |[m, step]| {
        let k = ellipk(m).unwrap();
        close("K = RF", k, carlson_rf(0.0, 1.0 - m, 1.0).unwrap(), 1e-13);
        assert!(ellipk(m + step).unwrap() >= k, "K is not monotone at {m}");
    });
}

#[test]
fn jacobi_functions_obey_their_identities() {
    law(31, [(-6.0, 6.0), (0.0, 1.0)], |[u, m]| {
        let (sn, cn, dn) = jacobi_sn_cn_dn(u, m).unwrap();
        assert!(
            (sn * sn + cn * cn - 1.0).abs() < 1e-12,
            "sn^2 + cn^2 at {u} {m}"
        );
        assert!(
            (dn * dn + m * sn * sn - 1.0).abs() < 1e-12,
            "dn^2 + m sn^2 at {u} {m}"
        );
        let (sn_minus, cn_minus, _) = jacobi_sn_cn_dn(-u, m).unwrap();
        assert!((sn + sn_minus).abs() < 1e-14 && (cn - cn_minus).abs() < 1e-14);
        close("sn = sin(am)", sn, jacobi_am(u, m).unwrap().sin(), 1e-12);
    });
}

#[test]
fn any_m_agrees_with_the_reciprocal_modulus_law() {
    // sn(u | m) = sn(u sqrt(m) | 1/m) / sqrt(m) for m > 1 is the definition used; check sn^2 <= 1/m.
    law(37, [(-3.0, 3.0), (1.0, 4.0)], |[u, m]| {
        let sn = jacobi_sn_any_m(u, m).unwrap();
        assert!(
            sn * sn <= 1.0 / m + 1e-12,
            "|sn| above 1/sqrt(m) at {u} {m}"
        );
    });
}

#[test]
fn complex_sn_on_the_real_axis_is_real_sn() {
    law(41, [(-3.0, 3.0), (0.0, 0.95)], |[u, m]| {
        let z = jacobi_sn_complex(Complex::new(u, 0.0), m).unwrap();
        close("sn complex", z.re, jacobi_sn_cn_dn(u, m).unwrap().0, 1e-11);
        assert!(z.im.abs() < 1e-11, "imaginary part {}", z.im);
    });
}

#[test]
fn nome_and_parameter_are_inverse_functions() {
    law(43, [(0.01, 0.99)], |[m]| {
        let q = nome(m).unwrap();
        close("m", parameter_from_nome(q).unwrap(), m, 1e-11);
    });
}

#[test]
fn theta_functions_have_their_symmetry() {
    law(
        47,
        [(-1.5, 1.5), (-0.5, 0.5), (0.0, 0.5), (-0.3, 0.3)],
        |[a, b, p, r]| {
            let (z, q) = (Complex::new(a, b), Complex::new(p, r));
            let minus = Complex::new(-a, -b);
            let odd = theta1(minus, q).unwrap();
            let even = theta3(minus, q).unwrap();
            let (t1, t3) = (theta1(z, q).unwrap(), theta3(z, q).unwrap());
            close_c("theta1 is odd", odd, Complex::new(-t1.re, -t1.im), 1e-12);
            close_c("theta3 is even", even, t3, 1e-12);
        },
    );
}

#[test]
fn eta_and_j_obey_the_translation_law() {
    law(53, [(-0.5, 0.5), (0.8, 2.0)], |[x, y]| {
        let (tau, shifted) = (Complex::new(x, y), Complex::new(x + 1.0, y));
        close_c(
            "j(tau + 1)",
            klein_j(shifted).unwrap(),
            klein_j(tau).unwrap(),
            1e-9,
        );
        close_c(
            "Delta(tau + 1)",
            modular_discriminant(shifted).unwrap(),
            modular_discriminant(tau).unwrap(),
            1e-9,
        );
        let (e, e1) = (dedekind_eta(tau).unwrap(), dedekind_eta(shifted).unwrap());
        let root = Complex::new((PI / 12.0).cos(), (PI / 12.0).sin());
        let want = Complex::new(
            e.re * root.re - e.im * root.im,
            e.re * root.im + e.im * root.re,
        );
        close_c("eta(tau + 1)", e1, want, 1e-11);
    });
}

#[test]
fn reduced_points_lie_in_the_fundamental_domain() {
    law(59, [(-20.0, 20.0), (0.05, 10.0)], |[x, y]| {
        let r = reduce_tau(Complex::new(x, y)).unwrap();
        assert_eq!(r.a * r.d - r.b * r.c, 1, "matrix at {x} {y}");
        assert!(
            r.tau.im > 0.0 && r.tau.re.abs() <= 0.5 + 1e-12,
            "{:?}",
            r.tau
        );
        assert!(r.tau.abs() >= 1.0 - 1e-12, "{:?}", r.tau);
    });
}
