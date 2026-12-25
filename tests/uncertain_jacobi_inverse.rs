//! Tests of the uncertain forms of `jacobi_sn_cn_dn_any_m`, `jacobi_sn_any_m`, `jacobi_cn_any_m`,
//! `jacobi_dn_any_m`, `jacobi_arcsn`, `jacobi_arccn` and `jacobi_arcdn` (`_u` and `_propagate`).

use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::jacobi::*;
use ricemath_elliptic_modular::uncertain::{Propagated, UncertainError, WarningKind};

type Prop =
    fn([f64; 2], [f64; 2], Option<&[[f64; 2]; 2]>) -> Result<Propagated<f64, 2>, UncertainError>;
type Plain = fn(f64, f64) -> Result<f64, Error>;

fn funcs() -> Vec<(&'static str, Prop, Plain)> {
    vec![
        (
            "jacobi_sn_any_m",
            jacobi_sn_any_m_propagate::<f64>,
            jacobi_sn_any_m::<f64>,
        ),
        (
            "jacobi_cn_any_m",
            jacobi_cn_any_m_propagate::<f64>,
            jacobi_cn_any_m::<f64>,
        ),
        (
            "jacobi_dn_any_m",
            jacobi_dn_any_m_propagate::<f64>,
            jacobi_dn_any_m::<f64>,
        ),
        (
            "jacobi_arcsn",
            jacobi_arcsn_propagate::<f64>,
            jacobi_arcsn::<f64>,
        ),
        (
            "jacobi_arccn",
            jacobi_arccn_propagate::<f64>,
            jacobi_arccn::<f64>,
        ),
        (
            "jacobi_arcdn",
            jacobi_arcdn_propagate::<f64>,
            jacobi_arcdn::<f64>,
        ),
    ]
}

fn mk(a: f64, b: f64, c: f64, d: f64) -> (Measured<f64>, Measured<f64>) {
    (Measured::new(a, b).unwrap(), Measured::new(c, d).unwrap())
}

fn call_u(
    name: &str,
    a: Measured<f64>,
    b: Measured<f64>,
) -> Result<ricemath_elliptic_modular::uncertain::Uncertain<f64>, UncertainError> {
    match name {
        "jacobi_sn_any_m" => jacobi_sn_any_m_u(a, b),
        "jacobi_cn_any_m" => jacobi_cn_any_m_u(a, b),
        "jacobi_dn_any_m" => jacobi_dn_any_m_u(a, b),
        "jacobi_arcsn" => jacobi_arcsn_u(a, b),
        "jacobi_arccn" => jacobi_arccn_u(a, b),
        _ => jacobi_arcdn_u(a, b),
    }
}

fn reference() -> Vec<(String, [f64; 2], [f64; 2])> {
    include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|l| funcs().iter().any(|f| l.split('\t').next() == Some(f.0)))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let p = |i: usize| c[i].parse::<f64>().unwrap();
            (c[0].to_string(), [p(1), p(2)], [p(5), p(6)])
        })
        .collect()
}

#[test]
fn reference_rows_bits_and_std_dev() {
    let sd = [0.002, 0.004];
    let mut rows = 0;
    for (name, a, g) in reference() {
        let (_, prop, plain) = funcs().into_iter().find(|f| f.0 == name).unwrap();
        let p = prop(a, sd, None).unwrap();
        assert_eq!(
            p.output.value.to_bits(),
            plain(a[0], a[1]).unwrap().to_bits()
        );
        let want = ((g[0] * sd[0]).powi(2) + (g[1] * sd[1]).powi(2)).sqrt();
        assert!(
            (p.output.std_dev - want).abs() <= 1e-9 * want,
            "{name} {a:?}: {} vs {want}",
            p.output.std_dev
        );
        for i in 0..2 {
            assert!(
                (p.gradient[i] - g[i]).abs() <= 1e-9 * g[i].abs().max(1e-12),
                "{name} {a:?} grad {i}"
            );
        }
        let (u, m) = mk(a[0], sd[0], a[1], sd[1]);
        let r = call_u(&name, u, m).unwrap();
        assert_eq!(r.std_dev.to_bits(), p.output.std_dev.to_bits());
        rows += 1;
    }
    assert_eq!(rows, 8 * 3 + 12);
}

#[test]
fn triple_matches_single_outputs() {
    for (u0, m0) in [(0.3, 2.5), (0.5, -0.5), (0.7, 0.4)] {
        let (u, m) = mk(u0, 0.01, m0, 0.02);
        let (s, c, d) = jacobi_sn_cn_dn_any_m_u(u, m).unwrap();
        let plain = jacobi_sn_cn_dn_any_m(u0, m0).unwrap();
        for (got, want, single) in [
            (s.unwrap(), plain.0, jacobi_sn_any_m_u(u, m).unwrap()),
            (c.unwrap(), plain.1, jacobi_cn_any_m_u(u, m).unwrap()),
            (d.unwrap(), plain.2, jacobi_dn_any_m_u(u, m).unwrap()),
        ] {
            assert_eq!(got.value.to_bits(), want.to_bits());
            assert_eq!(got.std_dev.to_bits(), single.std_dev.to_bits());
        }
        let all = jacobi_sn_cn_dn_any_m_propagate([u0, m0], [0.0, 0.0], None).unwrap();
        for o in all {
            let o = o.unwrap();
            assert_eq!(o.output.std_dev, 0.0);
            assert!(o.gradient.iter().all(|g| g.is_finite()));
        }
    }
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let e = Measured::new(0.3_f64, bad).unwrap_err();
        assert!(e.to_string().contains("std_dev"), "{e}");
        for (name, prop, _) in funcs() {
            for s in [[bad, 0.0], [0.0, bad]] {
                let e = prop([0.9, 0.5], s, None).unwrap_err();
                assert!(matches!(e, UncertainError::BadStdDev { .. }), "{name}");
                assert!(e.to_string().contains("std_dev"), "{name}: {e}");
            }
        }
        assert!(jacobi_sn_cn_dn_any_m_propagate([0.3_f64, 0.5], [bad, 0.0], None).is_err());
    }
}

#[test]
fn correlation_matrix_checks_and_formula() {
    let bad: [[[f64; 2]; 2]; 4] = [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.5], [1.5, 1.0]],
        [[1.0, 0.0], [0.0, 0.9]],
    ];
    for (name, prop, _) in funcs() {
        for r in &bad {
            let e = prop([0.9, 0.5], [0.01, 0.01], Some(r)).unwrap_err();
            assert!(matches!(e, UncertainError::BadCorrelation { .. }), "{name}");
        }
        let r = [[1.0, 0.6], [0.6, 1.0]];
        let p = prop([0.9, 0.5], [0.01, 0.02], Some(&r)).unwrap();
        let (g, u) = (p.gradient, [0.01, 0.02]);
        let var =
            (g[0] * u[0]).powi(2) + (g[1] * u[1]).powi(2) + 2.0 * 0.6 * g[0] * g[1] * u[0] * u[1];
        assert!(
            (p.output.std_dev - var.sqrt()).abs() <= 1e-12 * var.sqrt().max(1e-300),
            "{name}"
        );
    }
    let r = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        jacobi_sn_cn_dn_any_m_propagate([0.3_f64, 0.5], [0.1, 0.1], Some(&r)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn no_slope_at_the_ends_of_x() {
    for (name, x, m) in [
        ("jacobi_arcsn", 1.0, 0.5),
        ("jacobi_arcsn", -1.0, 0.5),
        ("jacobi_arccn", 1.0, 0.5),
        ("jacobi_arcdn", 1.0, 0.5),
        ("jacobi_arcdn", 0.5_f64.sqrt(), 0.5),
    ] {
        let (_, prop, plain) = funcs().into_iter().find(|f| f.0 == name).unwrap();
        // all inputs exact: plain value, std_dev 0
        let (a, b) = mk(x, 0.0, m, 0.0);
        let r = call_u(name, a, b).unwrap();
        assert_eq!(r.value.to_bits(), plain(x, m).unwrap().to_bits());
        assert_eq!(r.std_dev, 0.0);
        // uncertain x: unavailable, names the input
        let (a, b) = mk(x, 0.01, m, 0.0);
        match call_u(name, a, b) {
            Err(UncertainError::Unavailable(u)) => {
                assert!(u.reason.contains("`x`"), "{}", u.reason);
            }
            other => panic!("{name} {x}: {other:?}"),
        }
        // propagate: unavailable also with exact inputs
        assert!(
            matches!(
                prop([x, m], [0.0, 0.0], None),
                Err(UncertainError::Unavailable(_))
            ),
            "{name} {x}"
        );
    }
}

#[test]
fn near_limit_and_range_errors() {
    for (name, x, m) in [
        ("jacobi_arcsn", 0.999, 0.5),
        ("jacobi_arccn", -0.999, 0.5),
        ("jacobi_arcdn", 0.999, 0.5),
        ("jacobi_arcdn", 0.7075, 0.5),
        ("jacobi_arcsn", 0.3, 0.999),
        ("jacobi_arcsn", 0.3, 0.001),
    ] {
        let (a, b) = mk(x, 0.001, m, 0.001);
        let r = call_u(name, a, b).unwrap();
        assert!(r.std_dev.is_finite() && r.std_dev > 0.0, "{name}");
        let w = r
            .warning
            .unwrap_or_else(|| panic!("{name} {x} {m}: no warning"));
        assert_eq!(w.kind, WarningKind::NearLimit);
        assert!(w.input == "x" || w.input == "m");
    }
    let (a, b) = mk(0.999, 0.001, 0.5, 0.0);
    assert_eq!(
        call_u("jacobi_arcsn", a, b).unwrap().warning.unwrap().input,
        "x"
    );
    let (a, b) = mk(0.3, 0.0, 0.999, 0.001);
    assert_eq!(
        call_u("jacobi_arcsn", a, b).unwrap().warning.unwrap().input,
        "m"
    );
    let (a, b) = mk(0.3, 0.001, 0.5, 0.001);
    assert!(call_u("jacobi_arcsn", a, b).unwrap().warning.is_none());
    // outside the range: the plain error
    for (name, x, m) in [
        ("jacobi_arcsn", 1.5, 0.5),
        ("jacobi_arccn", 0.5, 1.5),
        ("jacobi_arcdn", 0.5, 0.5),
        ("jacobi_arcdn", 0.5, 0.0),
    ] {
        let (_, _, plain) = funcs().into_iter().find(|f| f.0 == name).unwrap();
        let (a, b) = mk(x, 0.01, m, 0.01);
        let e = call_u(name, a, b).unwrap_err();
        assert_eq!(e, UncertainError::Plain(plain(x, m).unwrap_err()));
    }
    let e =
        jacobi_sn_any_m_u(Measured::new(f64::NAN, 0.1).unwrap(), Measured::exact(0.5)).unwrap_err();
    assert_eq!(
        e,
        UncertainError::Plain(jacobi_sn_any_m(f64::NAN, 0.5).unwrap_err())
    );
}

fn r32(v: f64) -> f32 {
    <f32 as ricemath_elliptic_modular::Float>::from_f64(v)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn gauss(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn monte_carlo(plain: Plain, v: [f64; 2], s: [f64; 2], rho: f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000_u32;
    let nf = f64::from(n);
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let (z1, z2) = (rng.gauss(), rng.gauss());
        let a = v[0] + s[0] * z1;
        let b = v[1] + s[1] * (rho * z1 + (1.0 - rho * rho).sqrt() * z2);
        let y = plain(a, b).unwrap();
        sum += y;
        sq += y * y;
    }
    let mean = sum / nf;
    ((sq / nf - mean * mean) * nf / (nf - 1.0)).sqrt()
}

#[test]
fn seams_of_any_m_against_monte_carlo() {
    // Seams at m = 0 and m = 1: the step is 0, so every output stays available and carries the warning.
    for (name, _, plain) in funcs().into_iter().take(3) {
        for m0 in [0.0, 1.0] {
            for (m_nom, rho, su) in [
                (m0 - 0.0004, 0.0, 0.0),
                (m0 + 0.0004, 0.0, 0.001),
                (m0, 0.7, 0.001),
                (m0 + 0.0003, -0.5, 0.001),
            ] {
                let v = [0.7, m_nom];
                let s = [su, 0.001];
                let r = [[1.0, rho], [rho, 1.0]];
                let (_, prop, _) = funcs().into_iter().find(|f| f.0 == name).unwrap();
                let p = prop(v, s, Some(&r)).unwrap();
                let w = p
                    .output
                    .warning
                    .unwrap_or_else(|| panic!("{name}: no warning"));
                assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "m"));
                let mc = monte_carlo(plain, v, s, rho);
                assert!(
                    p.output.std_dev >= 0.99 * mc,
                    "{name} m={m_nom}: {} vs mc {mc}",
                    p.output.std_dev
                );
                assert!(
                    p.output.std_dev <= 1.03 * mc,
                    "{name} m={m_nom}: {} vs mc {mc}",
                    p.output.std_dev
                );
            }
        }
    }
    // the three outputs of the triple are all available at a seam
    let all = jacobi_sn_cn_dn_any_m_propagate([0.7_f64, 1.0], [0.001, 0.001], None).unwrap();
    assert!(all.iter().all(Result::is_ok));
    // the value is continuous across the seam, from both sides
    for m0 in [0.0_f64, 1.0] {
        for dm in [-1e-9, 1e-9] {
            let a = jacobi_sn_any_m(0.7_f64, m0 + dm).unwrap();
            let b = jacobi_sn_any_m(0.7_f64, m0).unwrap();
            assert!((a - b).abs() < 1e-8);
        }
    }
}

#[test]
fn inverse_against_monte_carlo() {
    for (name, v) in [
        ("jacobi_arcsn", [0.4, 0.5]),
        ("jacobi_arccn", [0.4, 0.5]),
        ("jacobi_arcdn", [0.9, 0.5]),
    ] {
        let (_, prop, plain) = funcs().into_iter().find(|f| f.0 == name).unwrap();
        for rho in [0.0, 0.8] {
            let s = [0.001, 0.002];
            let p = prop(v, s, Some(&[[1.0, rho], [rho, 1.0]])).unwrap();
            let mc = monte_carlo(plain, v, s, rho);
            assert!(
                p.output.std_dev >= 0.99 * mc && p.output.std_dev <= 1.03 * mc,
                "{name} rho {rho}: {} vs {mc}",
                p.output.std_dev
            );
        }
    }
}

#[test]
fn f32_forms_round_once() {
    let (u, m) = (
        Measured::new(0.3_f32, 0.01).unwrap(),
        Measured::new(-0.5_f32, 0.02).unwrap(),
    );
    let r = jacobi_sn_any_m_u(u, m).unwrap();
    assert_eq!(
        r.value.to_bits(),
        jacobi_sn_any_m(0.3_f32, -0.5).unwrap().to_bits()
    );
    let p = jacobi_sn_any_m_propagate(
        [f64::from(0.3_f32), -0.5],
        [f64::from(0.01_f32), f64::from(0.02_f32)],
        None,
    )
    .unwrap();
    assert_eq!(r.std_dev.to_bits(), r32(p.output.std_dev).to_bits());
    let (x, m) = (
        Measured::new(0.8_f32, 0.01).unwrap(),
        Measured::new(0.5_f32, 0.01).unwrap(),
    );
    for (got, plain, name) in [
        (
            jacobi_arcsn_u(x, m).unwrap(),
            jacobi_arcsn(0.8_f32, 0.5).unwrap(),
            "jacobi_arcsn",
        ),
        (
            jacobi_arccn_u(x, m).unwrap(),
            jacobi_arccn(0.8_f32, 0.5).unwrap(),
            "jacobi_arccn",
        ),
        (
            jacobi_arcdn_u(x, m).unwrap(),
            jacobi_arcdn(0.8_f32, 0.5).unwrap(),
            "jacobi_arcdn",
        ),
    ] {
        assert_eq!(got.value.to_bits(), plain.to_bits());
        let f = funcs().into_iter().find(|f| f.0 == name).unwrap().1;
        let want = f(
            [f64::from(0.8_f32), 0.5],
            [f64::from(0.01_f32), f64::from(0.01_f32)],
            None,
        )
        .unwrap();
        assert_eq!(got.std_dev.to_bits(), r32(want.output.std_dev).to_bits());
    }
    let neg = Measured::new(-0.5_f32, 0.02).unwrap();
    let (s, _, _) = jacobi_sn_cn_dn_any_m_u(u, neg).unwrap();
    assert_eq!(
        s.unwrap().value.to_bits(),
        jacobi_sn_cn_dn_any_m(0.3_f32, -0.5).unwrap().0.to_bits()
    );
}
