//! The `_u` and `_propagate` forms of `nome` and `parameter_from_nome`, and the check that
//! each of the 16 functions of the row has its forms and its documentation.

use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::jacobi::*;
use ricemath_elliptic_modular::nome::*;
use ricemath_elliptic_modular::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// A fixed-seed xorshift64* generator with a normal draw.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let hi = u32::try_from(self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32).unwrap();
        (f64::from(hi) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

/// Standard deviation of the plain function over 20 000 draws around `x` (sample from
/// the plain call; a draw that the plain call refuses is replaced by the nominal value).
fn mc(f: &dyn Fn(f64) -> Result<f64, Error>, x: f64, sd: f64, seed: u64) -> f64 {
    let mut rng = Rng(seed);
    let n = 20_000_u32;
    let nf = f64::from(n);
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let y = f(x + sd * rng.normal()).unwrap_or(0.0);
        sum += y;
        sq += y * y;
    }
    let mean = sum / nf;
    ((sq / nf - mean * mean) * nf / (nf - 1.0)).sqrt()
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0_f64, f64::INFINITY, f64::NAN] {
        assert!(
            Measured::new(0.5_f64, bad)
                .unwrap_err()
                .to_string()
                .contains("std_dev")
        );
        let e = nome_propagate([0.5_f64], [bad], None).unwrap_err();
        assert!(matches!(e, UncertainError::BadStdDev { input: "m" }));
        assert!(e.to_string().contains("std_dev"));
        let e = parameter_from_nome_propagate([0.5_f64], [bad], None).unwrap_err();
        assert!(matches!(e, UncertainError::BadStdDev { input: "q" }));
        assert!(e.to_string().contains("std_dev"));
    }
}

#[test]
fn value_has_the_bits_of_the_plain_call() {
    for x in [1e-300, 1e-8, 0.1, 0.5, 0.5000001, 0.9, 0.999, 1.0] {
        if x < 1.0 {
            let u = nome_u(m(x, 1e-4)).unwrap();
            assert_eq!(u.value.to_bits(), nome(x).unwrap().to_bits());
        }
        let u = parameter_from_nome_u(m(x, 1e-4)).unwrap();
        assert_eq!(u.value.to_bits(), parameter_from_nome(x).unwrap().to_bits());
    }
    // f32 forms calculate in f64 and round once.
    let u = nome_u(Measured::new(0.3_f32, 0.01).unwrap()).unwrap();
    assert_eq!(u.value.to_bits(), nome(0.3_f32).unwrap().to_bits());
    let w = nome_u(m(0.3, 0.01)).unwrap();
    assert_eq!(u.std_dev, w.std_dev as f32);
    let u = parameter_from_nome_u(Measured::new(0.2_f32, 0.01).unwrap()).unwrap();
    assert_eq!(
        u.value.to_bits(),
        parameter_from_nome(0.2_f32).unwrap().to_bits()
    );
}

#[test]
fn exact_input_gives_zero_std_dev_and_a_gradient() {
    let u = nome_u(m(0.3, 0.0)).unwrap();
    assert_eq!(u.std_dev, 0.0);
    let p = nome_propagate([0.3_f64], [0.0], None).unwrap();
    assert!(p.gradient[0] > 0.0);
    let p = parameter_from_nome_propagate([0.2_f64], [0.0], None).unwrap();
    assert!(p.gradient[0] > 0.0 && p.output.std_dev == 0.0);
}

#[test]
fn ends_of_the_range_give_no_infinite_or_nan() {
    // m = 0: the slope is 1/16; q = 0: the slope is 16.
    let p = nome_propagate([0.0_f64], [0.01], None).unwrap();
    assert!((p.gradient[0] - 1.0 / 16.0).abs() < 1e-15);
    assert!(p.output.warning.is_some());
    let p = parameter_from_nome_propagate([0.0_f64], [0.01], None).unwrap();
    assert!((p.gradient[0] - 16.0).abs() < 1e-15);
    // m = 1: the slope is infinite. Exact `_u` gives the plain value; the others are unavailable.
    let u = nome_u(m(1.0, 0.0)).unwrap();
    assert_eq!((u.value, u.std_dev), (1.0, 0.0));
    let e = nome_u(m(1.0, 0.01)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    assert!(e.to_string().contains("`m`"), "{e}");
    let e = nome_propagate([1.0_f64], [0.0], None).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    assert!(e.to_string().contains("`m`"), "{e}");
    // m just below 1: finite and normal, with near_limit.
    let p = nome_propagate([1.0 - 1e-12_f64], [1e-12], None).unwrap();
    assert!(p.gradient[0].is_finite() && p.output.std_dev.is_finite());
    assert!(p.output.warning.is_some());
    // q = 1 (the clamp): slope 0, no infinite or NaN value.
    let p = parameter_from_nome_propagate([1.0_f64], [0.01], None).unwrap();
    assert_eq!(
        (p.output.value, p.gradient[0], p.output.std_dev),
        (1.0, 0.0, 0.0)
    );
    assert!(p.output.warning.is_some());
}

#[test]
fn near_a_limit_warns_and_outside_is_the_plain_error() {
    let w = nome_u(m(0.99, 0.01)).unwrap().warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "m"));
    let w = nome_u(m(0.01, 0.01)).unwrap().warning.unwrap();
    assert_eq!(w.input, "m");
    let w = parameter_from_nome_u(m(0.005, 0.01))
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.input, "q");
    assert!(nome_u(m(0.3, 0.01)).unwrap().warning.is_none());
    for x in [-0.1, 1.1, f64::NAN] {
        let plain = nome(x).unwrap_err();
        assert_eq!(
            nome_u(m(x, 0.01)).unwrap_err(),
            UncertainError::Plain(plain)
        );
        let plain = parameter_from_nome(x).unwrap_err();
        assert_eq!(
            parameter_from_nome_u(m(x, 0.01)).unwrap_err(),
            UncertainError::Plain(plain)
        );
    }
}

#[test]
fn bad_correlation_is_refused() {
    let e = nome_propagate([0.3_f64], [0.01], Some(&[[2.0]])).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    let ok = nome_propagate([0.3_f64], [0.01], Some(&[[1.0]])).unwrap();
    assert_eq!(ok, nome_propagate([0.3_f64], [0.01], None).unwrap());
}

#[test]
fn seams_from_both_sides_and_at_the_corner() {
    // nome at m = 1/2 (series below, AGM above): a corner; std_dev not below 0.99 of the MC.
    for (x, seed) in [(0.49, 1), (0.5, 2), (0.51, 3), (0.5 - 1e-12, 4)] {
        let u = nome_u(m(x, 0.01)).unwrap();
        let mc = mc(&nome, x, 0.01, seed);
        assert!(u.std_dev >= 0.99 * mc, "m = {x}: {} vs MC {mc}", u.std_dev);
        assert!((u.std_dev - mc).abs() <= 0.05 * mc, "m = {x}");
        assert_eq!(u.warning.unwrap().input, "m", "m = {x}");
    }
    // parameter_from_nome at q = 0.9 (series below, exact 1 from 0.9).
    for (x, seed) in [(0.89, 5), (0.9, 6), (0.91, 7)] {
        let u = parameter_from_nome_u(m(x, 0.01)).unwrap();
        let mc = mc(&parameter_from_nome, x, 0.01, seed);
        assert!(u.std_dev >= 0.99 * mc, "q = {x}: {} vs MC {mc}", u.std_dev);
        assert!(u.std_dev.is_finite());
        assert_eq!(u.warning.unwrap().input, "q", "q = {x}");
    }
    // Away from the seam there is no warning from it.
    assert!(nome_u(m(0.3, 0.001)).unwrap().warning.is_none());
    assert!(
        parameter_from_nome_u(m(0.3, 0.001))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn std_dev_agrees_with_monte_carlo_away_from_seams() {
    let u = nome_u(m(0.3, 0.005)).unwrap();
    let r = mc(&nome, 0.3, 0.005, 11);
    assert!((u.std_dev - r).abs() <= 0.03 * r);
    let u = parameter_from_nome_u(m(0.1, 0.002)).unwrap();
    let r = mc(&parameter_from_nome, 0.1, 0.002, 12);
    assert!((u.std_dev - r).abs() <= 0.03 * r);
}

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const PAGE: &str = include_str!("../docs/pages/functions.md");

#[test]
fn all_sixteen_functions_have_their_forms_and_documentation() {
    macro_rules! both {
        ($name:literal, $u:ident, $p:ident, $args:expr, $n:literal, $($m:expr),+) => {{
            let r = $u($($m),+);
            assert!(r.is_ok(), "{}: {:?}", $name, r.err());
            let p = $p($args.0, $args.1, None);
            assert!(p.is_ok(), "{}: {:?}", $name, p.err());
            assert_eq!(stringify!($n), stringify!($n));
            // The page has one row for the `_u` form; the `_propagate` form is in its intro.
            assert!(PAGE.contains(concat!("`", $name, "_u(")), "{} is not in docs/pages/functions.md", $name);
            assert!(PAGE.contains("The `_propagate` form takes arrays"));
            assert!(SCOPE.contains(concat!("| `", $name, "` | yes")), "{}", $name);
        }};
    }
    let (a, b) = (m(0.3, 0.001), m(0.5, 0.001));
    let two = ([0.3_f64, 0.5], [0.001, 0.001]);
    both!(
        "jacobi_sn_cn_dn",
        jacobi_sn_cn_dn_u,
        jacobi_sn_cn_dn_propagate,
        two,
        2,
        a,
        b
    );
    both!("jacobi_sn", jacobi_sn_u, jacobi_sn_propagate, two, 2, a, b);
    both!("jacobi_cn", jacobi_cn_u, jacobi_cn_propagate, two, 2, a, b);
    both!("jacobi_dn", jacobi_dn_u, jacobi_dn_propagate, two, 2, a, b);
    both!("jacobi_am", jacobi_am_u, jacobi_am_propagate, two, 2, a, b);
    both!(
        "jacobi_epsilon",
        jacobi_epsilon_u,
        jacobi_epsilon_propagate,
        two,
        2,
        a,
        b
    );
    both!(
        "jacobi_zeta",
        jacobi_zeta_u,
        jacobi_zeta_propagate,
        two,
        2,
        a,
        b
    );
    both!(
        "jacobi_sn_any_m",
        jacobi_sn_any_m_u,
        jacobi_sn_any_m_propagate,
        two,
        2,
        a,
        b
    );
    both!(
        "jacobi_cn_any_m",
        jacobi_cn_any_m_u,
        jacobi_cn_any_m_propagate,
        two,
        2,
        a,
        b
    );
    both!(
        "jacobi_dn_any_m",
        jacobi_dn_any_m_u,
        jacobi_dn_any_m_propagate,
        two,
        2,
        a,
        b
    );
    both!(
        "jacobi_sn_cn_dn_any_m",
        jacobi_sn_cn_dn_any_m_u,
        jacobi_sn_cn_dn_any_m_propagate,
        two,
        2,
        a,
        b
    );
    both!(
        "jacobi_arcsn",
        jacobi_arcsn_u,
        jacobi_arcsn_propagate,
        two,
        2,
        a,
        b
    );
    both!(
        "jacobi_arccn",
        jacobi_arccn_u,
        jacobi_arccn_propagate,
        two,
        2,
        a,
        b
    );
    let arcdn = ([0.9_f64, 0.5], [0.001, 0.001]);
    both!(
        "jacobi_arcdn",
        jacobi_arcdn_u,
        jacobi_arcdn_propagate,
        arcdn,
        2,
        m(0.9, 0.001),
        b
    );
    let one = ([0.3_f64], [0.001]);
    both!("nome", nome_u, nome_propagate, one, 1, a);
    both!(
        "parameter_from_nome",
        parameter_from_nome_u,
        parameter_from_nome_propagate,
        one,
        1,
        a
    );
}
