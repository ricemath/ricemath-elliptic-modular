//! One numeric check for each group of functions that the source register closes with a derivation
//! (docs/methods/modular.md, eta.md and curve.md). The expected values come from the printed formulas.
use core::f64::consts::PI;
use ricemath_elliptic_modular::complete::{carlson_rf, ellipk};
use ricemath_elliptic_modular::nome::nome;
use ricemath_elliptic_modular::Complex;
use ricemath_elliptic_modular::curve::{
    Curve, CurveFp, Point, euler_factor, frobenius_trace, point_count_work_len, sato_tate_angle,
};
use ricemath_elliptic_modular::eta::eisenstein_e2;
use ricemath_elliptic_modular::modular::{
    eisenstein_e4, eisenstein_e6, modular_discriminant, weierstrass_g2, weierstrass_g3,
};

fn fl(x: i64) -> f64 {
    f64::from(i32::try_from(x).unwrap())
}

fn sigma(n: u64, k: i32) -> f64 {
    (1..=n)
        .filter(|d| n % d == 0)
        .map(|d| fl(i64::try_from(d).unwrap()).powi(k))
        .sum()
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

#[test]
fn eisenstein_and_weierstrass_invariants_follow_the_q_series() {
    let q = (-2.0 * PI * 1.2).exp();
    let (mut e4, mut e6) = (1.0, 1.0);
    for n in 1..12_u64 {
        e4 += 240.0 * sigma(n, 3) * q.powi(i32::try_from(n).unwrap());
        e6 -= 504.0 * sigma(n, 5) * q.powi(i32::try_from(n).unwrap());
    }
    let tau = Complex::new(0.0_f64, 1.2);
    assert!(rel(eisenstein_e4(tau).unwrap().re, e4) < 1e-13);
    assert!(rel(eisenstein_e6(tau).unwrap().re, e6) < 1e-13);
    assert!(rel(weierstrass_g2(tau).unwrap().re, 4.0 / 3.0 * PI.powi(4) * e4) < 1e-13);
    assert!(
        rel(
            weierstrass_g3(tau).unwrap().re,
            8.0 / 27.0 * PI.powi(6) * e6
        ) < 1e-13
    );
    // Delta = q prod (1 - q^n)^24 = (E4^3 - E6^2) / 1728 (Jacobi), without the factor (2 pi)^12.
    let mut prod = q;
    for n in 1..12 {
        prod *= (1.0 - q.powi(n)).powi(24);
    }
    let d = modular_discriminant(tau).unwrap().re;
    assert!(rel(d, prod) < 1e-13);
    assert!(rel(d, (e4.powi(3) - e6 * e6) / 1728.0) < 1e-8);
}

#[test]
fn e2_is_the_log_derivative_of_the_discriminant() {
    // (1 / (2 pi i)) Delta' / Delta = E2, checked by central differences at a point that needs the reduction.
    let (re, im, h) = (0.3_f64, 0.9_f64, 1e-5_f64);
    let dp = modular_discriminant(Complex::new(re + h, im)).unwrap();
    let dm = modular_discriminant(Complex::new(re - h, im)).unwrap();
    let d0 = modular_discriminant(Complex::new(re, im)).unwrap();
    let (nr, ni) = ((dp.re - dm.re) / (2.0 * h), (dp.im - dm.im) / (2.0 * h));
    let den = d0.re * d0.re + d0.im * d0.im;
    let (lr, li) = (
        (nr * d0.re + ni * d0.im) / den,
        (ni * d0.re - nr * d0.im) / den,
    );
    let e2 = eisenstein_e2(Complex::new(re, im)).unwrap();
    // 2 pi i E2 = (-2 pi E2.im) + i (2 pi E2.re)
    assert!((lr + 2.0 * PI * e2.im).abs() < 1e-6 * lr.abs().max(1.0));
    assert!((li - 2.0 * PI * e2.re).abs() < 1e-6 * li.abs().max(1.0));
}

#[test]
fn short_model_invariants_follow_the_b_invariants() {
    for (a, b) in [(-16_i64, 16_i64), (1, 1), (0, 7), (-3, 2 + 5), (10, -4)] {
        let (a4, a6) = (i128::from(a), i128::from(b));
        let (b2, b4, b6) = (0, 2 * a4, 4 * a6);
        let b8 = -a4 * a4;
        let delta = -b2 * b2 * b8 - 8 * b4 * b4 * b4 - 27 * b6 * b6 + 9 * b2 * b4 * b6;
        let c4 = b2 * b2 - 24 * b4;
        let Ok(c) = Curve::new(a, b) else { continue };
        assert_eq!(c.discriminant(), delta);
        let (n, d) = c.j_invariant_fraction().unwrap();
        assert_eq!(n * delta, c4 * c4 * c4 * d);
        assert!(d > 0);
    }
}

fn legendre(x: u64, p: u64) -> i64 {
    let (mut r, mut b, mut e) = (1_u128, u128::from(x % p), (p - 1) / 2);
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % u128::from(p);
        }
        b = b * b % u128::from(p);
        e >>= 1;
    }
    if r == 0 {
        0
    } else if r == 1 {
        1
    } else {
        -1
    }
}

#[test]
fn group_law_and_point_counts_over_a_prime_field() {
    let p = 97_u64;
    let c = CurveFp::new(2, 3, p).unwrap();
    let mut count = 98_i64;
    let mut pts = Vec::new();
    for x in 0..p {
        let f = (x * x % p * x + 2 * x + 3) % p;
        count += legendre(f, p);
        for y in 0..p {
            if y * y % p == f {
                pts.push(Point::Affine { x, y });
            }
        }
    }
    assert_eq!(i64::try_from(c.point_count_legendre()).unwrap(), count);
    assert_eq!(i64::try_from(pts.len()).unwrap() + 1, count);
    // Three points on a line have the sum 0: -(P+Q), P, Q are collinear.
    let (p1, q1) = (pts[3], pts[10]);
    let r = c.neg(c.add(p1, q1));
    if let (
        Point::Affine { x: x1, y: y1 },
        Point::Affine { x: x2, y: y2 },
        Point::Affine { x: x3, y: y3 },
    ) = (p1, q1, r)
    {
        let lhs = (y3 + p - y1) % p * ((x2 + p - x1) % p) % p;
        let rhs = (y2 + p - y1) % p * ((x3 + p - x1) % p) % p;
        assert_eq!(lhs, rhs);
    } else {
        panic!("expected affine points");
    }
    assert!(c.is_on_curve(c.double(p1)));
    // Lagrange: the order of the group kills every point.
    assert_eq!(
        c.scalar_mul(p1, u64::try_from(count).unwrap()),
        Point::Infinity
    );
    let a = frobenius_trace(p, u64::try_from(count).unwrap()).unwrap();
    assert_eq!(a, 98 - count);
    let t = sato_tate_angle(a, p).unwrap();
    assert!((2.0 * fl(97).sqrt() * t.cos() - fl(a)).abs() < 1e-9);
    let ef = euler_factor(a, p, true, 1.0).unwrap();
    assert!((ef - 1.0 / (1.0 - fl(a) / 97.0 + 1.0 / 97.0)).abs() < 1e-12);
    let bad = euler_factor(1, p, false, 1.0).unwrap();
    assert!((bad - 1.0 / (1.0 - 1.0 / 97.0)).abs() < 1e-12);
}

#[test]
fn baby_steps_and_giant_steps_agree_with_the_legendre_sum() {
    let p = 10_007_u64;
    let c = CurveFp::new(5, 7, p).unwrap();
    let mut work = vec![0_u64; point_count_work_len(p)];
    let n = c.point_count_bsgs(&mut work).unwrap();
    assert_eq!(n, c.point_count_legendre());
    let a = frobenius_trace(p, n).unwrap();
    assert!(a * a <= 4 * 10_007);
}


/// Arithmetic-geometric mean, DLMF 19.8.1 to 19.8.4.
fn agm(mut a: f64, mut b: f64) -> f64 {
    for _ in 0..40 {
        let t = f64::midpoint(a, b);
        b = (a * b).sqrt();
        a = t;
    }
    a
}

#[test]
fn ellipk_matches_agm_form_of_dlmf_19_8_5() {
    let m: f64 = 0.5;
    let want = core::f64::consts::PI / (2.0 * agm(1.0, (1.0 - m).sqrt()));
    let got = ellipk(m).unwrap();
    assert!((got - want).abs() <= 1e-14, "{got} vs {want}");
}

#[test]
fn nome_matches_dlmf_22_2_1_at_m_half() {
    // m = 1/2 gives K' = K, so q = exp(-pi) (DLMF 22.2.1).
    let want = (-core::f64::consts::PI).exp();
    let got = nome(0.5f64).unwrap();
    assert!((got - want).abs() <= 1e-15, "{got} vs {want}");
}

#[test]
fn carlson_rf_equal_arguments_dlmf_19_16_1() {
    // The integral of dt / (2 (t + x)^(3/2)) over 0..infinity is 1 / sqrt(x); x = 4 gives 1/2.
    let got = carlson_rf(4.0f64, 4.0, 4.0).unwrap();
    assert!((got - 0.5).abs() <= 1e-15, "{got}");
}
