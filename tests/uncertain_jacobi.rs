//! Tests of the uncertain forms of `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`,
//! `jacobi_am`, `jacobi_epsilon` and `jacobi_zeta` (`_u` and `_propagate`).

use ricemath_elliptic_modular::jacobi::*;
use ricemath_elliptic_modular::uncertain::UncertainError;

type Prop = fn(
    [f64; 2],
    [f64; 2],
    Option<&[[f64; 2]; 2]>,
) -> Result<ricemath_elliptic_modular::uncertain::Propagated<f64, 2>, UncertainError>;
type Plain = fn(f64, f64) -> Result<f64, ricemath_elliptic_modular::Error>;

fn funcs() -> Vec<(&'static str, Prop, Plain)> {
    vec![
        ("jacobi_sn", jacobi_sn_propagate::<f64>, jacobi_sn::<f64>),
        ("jacobi_cn", jacobi_cn_propagate::<f64>, jacobi_cn::<f64>),
        ("jacobi_dn", jacobi_dn_propagate::<f64>, jacobi_dn::<f64>),
        ("jacobi_am", jacobi_am_propagate::<f64>, jacobi_am::<f64>),
        (
            "jacobi_epsilon",
            jacobi_epsilon_propagate::<f64>,
            jacobi_epsilon::<f64>,
        ),
        (
            "jacobi_zeta",
            jacobi_zeta_propagate::<f64>,
            jacobi_zeta::<f64>,
        ),
    ]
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
            assert!((p.gradient[i] - g[i]).abs() <= 1e-9 * g[i].abs().max(1e-12));
        }
        // the _u form agrees
        let (u, m) = (
            Measured::new(a[0], sd[0]).unwrap(),
            Measured::new(a[1], sd[1]).unwrap(),
        );
        let r = match name.as_str() {
            "jacobi_sn" => jacobi_sn_u(u, m),
            "jacobi_cn" => jacobi_cn_u(u, m),
            "jacobi_dn" => jacobi_dn_u(u, m),
            "jacobi_am" => jacobi_am_u(u, m),
            "jacobi_epsilon" => jacobi_epsilon_u(u, m),
            _ => jacobi_zeta_u(u, m),
        }
        .unwrap();
        assert_eq!(r.std_dev.to_bits(), p.output.std_dev.to_bits());
        rows += 1;
    }
    assert_eq!(rows, 42);
    // the triple has the sn, cn and dn rows
    let t = jacobi_sn_cn_dn_propagate([0.7_f64, 0.05], [0.002, 0.004], None).unwrap();
    let plain = jacobi_sn_cn_dn(0.7_f64, 0.05).unwrap();
    assert_eq!(t[0].unwrap().output.value.to_bits(), plain.0.to_bits());
    assert_eq!(t[1].unwrap().output.value.to_bits(), plain.1.to_bits());
    assert_eq!(t[2].unwrap().output.value.to_bits(), plain.2.to_bits());
    let sn = jacobi_sn_propagate([0.7_f64, 0.05], [0.002, 0.004], None).unwrap();
    assert_eq!(
        t[0].unwrap().output.std_dev.to_bits(),
        sn.output.std_dev.to_bits()
    );
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0_f64, f64::INFINITY, f64::NAN] {
        assert!(Measured::new(0.3_f64, bad).is_err());
        for (_, prop, _) in funcs() {
            for s in [[bad, 0.01], [0.01, bad]] {
                let e = prop([0.3, 0.5], s, None).unwrap_err();
                assert!(matches!(e, UncertainError::BadStdDev { .. }));
                assert!(e.to_string().contains("std_dev"));
            }
        }
        let e = jacobi_sn_cn_dn_propagate([0.3, 0.5], [bad, 0.0], None).unwrap_err();
        assert!(e.to_string().contains("std_dev"));
    }
}

#[test]
fn correlation_checked_and_used() {
    let bad = [
        [[1.0, 0.3], [0.5, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.5], [1.5, 1.0]],
    ];
    for (_, prop, _) in funcs() {
        for r in &bad {
            let e = prop([0.3, 0.5], [0.01, 0.01], Some(r)).unwrap_err();
            assert!(matches!(e, UncertainError::BadCorrelation { .. }));
        }
        let r = [[1.0, 0.6], [0.6, 1.0]];
        let p = prop([0.3, 0.5], [0.01, 0.02], Some(&r)).unwrap();
        let (g, u) = (p.gradient, [0.01, 0.02]);
        let var =
            (g[0] * u[0]).powi(2) + (g[1] * u[1]).powi(2) + 2.0 * 0.6 * g[0] * g[1] * u[0] * u[1];
        assert!((p.output.std_dev - var.sqrt()).abs() <= 1e-12 * var.sqrt());
    }
    assert!(jacobi_sn_cn_dn_propagate([0.3, 0.5], [0.01, 0.01], Some(&bad[0])).is_err());
}

#[test]
fn exact_inputs_give_zero_std_dev_and_full_gradient() {
    for (name, a, g) in reference() {
        let (_, prop, _) = funcs().into_iter().find(|f| f.0 == name).unwrap();
        let p = prop(a, [0.0, 0.0], None).unwrap();
        assert_eq!(p.output.std_dev, 0.0);
        assert!(p.output.warning.is_none());
        for i in 0..2 {
            assert!((p.gradient[i] - g[i]).abs() <= 1e-9 * g[i].abs().max(1e-12));
        }
    }
    let r = jacobi_sn_u(Measured::exact(0.3_f64), Measured::exact(0.5)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let t = jacobi_sn_cn_dn_u(Measured::exact(0.3_f64), Measured::exact(0.5)).unwrap();
    assert_eq!(t.2.unwrap().std_dev, 0.0);
}

#[test]
fn near_limit_warning_and_range_error() {
    for (_, prop, _) in funcs() {
        for m in [0.995, 0.005] {
            let p = prop([0.3, m], [0.0, 0.01], None).unwrap();
            let w = p.output.warning.unwrap();
            assert_eq!(w.input, "m");
            assert!(w.to_string().contains("near_limit: m"));
        }
        assert!(
            prop([0.3, 0.5], [0.0, 0.01], None)
                .unwrap()
                .output
                .warning
                .is_none()
        );
        for m in [1.5, -0.1] {
            assert!(matches!(
                prop([0.3, m], [0.0, 0.01], None),
                Err(UncertainError::Plain(_))
            ));
        }
        assert!(matches!(
            prop([f64::NAN, 0.5], [0.0, 0.01], None),
            Err(UncertainError::Plain(_))
        ));
    }
    let t = jacobi_sn_cn_dn_u(
        Measured::new(0.3_f64, 0.0).unwrap(),
        Measured::new(0.999, 0.01).unwrap(),
    )
    .unwrap();
    assert!(t.0.unwrap().warning.is_some() && t.1.unwrap().warning.is_some());
}

/// Fixed-seed generator (an LCG), uniform in (0, 1).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next(), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn mc_std(plain: Plain, a: [f64; 2], s: [f64; 2], rho: f64) -> f64 {
    let mut rng = Lcg(12345);
    let n = 40_000;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let z1 = rng.normal();
        let z2 = rho * z1 + (1.0 - rho * rho).sqrt() * rng.normal();
        let y = plain(a[0] + s[0] * z1, a[1] + s[1] * z2).unwrap();
        sum += y;
        sq += y * y;
    }
    let mean = sum / f64::from(n);
    ((sq / f64::from(n) - mean * mean) * f64::from(n) / f64::from(n - 1)).sqrt()
}

#[test]
fn monte_carlo_one_several_and_linked_inputs() {
    // Points near the m = 1 seam (m + 2 s < 1 so that every sample is valid) and away from it.
    let cases = [
        ([0.5, 0.9], [0.0, 0.005], 0.0),
        ([0.5, 0.9], [0.02, 0.0], 0.0),
        ([0.5, 0.9], [0.02, 0.005], 0.0),
        ([2.0, 0.95], [0.02, 0.003], 0.7),
        ([1.2, 0.3], [0.02, 0.03], -0.6),
    ];
    for (name, prop, plain) in funcs() {
        for (a, s, rho) in cases {
            let r = [[1.0, rho], [rho, 1.0]];
            let p = prop(a, s, if rho == 0.0 { None } else { Some(&r) }).unwrap();
            let mc = mc_std(plain, a, s, rho);
            assert!(
                p.output.std_dev >= 0.99 * mc,
                "{name} {a:?} {s:?}: {} < {mc}",
                p.output.std_dev
            );
            assert!(
                p.output.std_dev <= 1.05 * mc,
                "{name} {a:?} {s:?}: {} > {mc}",
                p.output.std_dev
            );
        }
    }
}

#[test]
fn seam_at_m_one_and_unavailable_zeta() {
    // The closed forms at m = 1 continue the general branch: the slope in u is sech^2.
    let u = 0.5_f64;
    let p = jacobi_sn_propagate([u, 1.0], [0.01, 0.0], None).unwrap();
    assert!((p.gradient[0] - 1.0 / u.cosh().powi(2)).abs() < 1e-12);
    assert!(p.output.warning.is_none());
    let w = jacobi_sn_u(
        Measured::new(u, 0.01).unwrap(),
        Measured::new(1.0, 0.01).unwrap(),
    )
    .unwrap();
    assert!(w.warning.is_some());
    assert!(w.std_dev >= 0.01 / u.cosh().powi(2));
    // Both sides of the seam agree.
    let lo = jacobi_sn_propagate([u, 1.0 - 1e-9], [0.01, 0.0], None).unwrap();
    assert!((lo.gradient[0] - p.gradient[0]).abs() < 1e-6);
    // zeta at m = 1: infinite slope in m.
    let e = jacobi_zeta_u(
        Measured::new(u, 0.0).unwrap(),
        Measured::new(1.0, 0.01).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    assert!(e.to_string().contains("`m`"));
    let ok = jacobi_zeta_u(Measured::new(u, 0.01).unwrap(), Measured::exact(1.0)).unwrap();
    assert!(ok.std_dev.is_finite());
    assert!(jacobi_zeta_propagate([u, 1.0], [0.0, 0.0], None).is_err());
    let z = jacobi_zeta_u(Measured::exact(u), Measured::exact(1.0)).unwrap();
    assert_eq!(z.std_dev, 0.0);
    // Other outputs at m = 1 stay available.
    let t = jacobi_sn_cn_dn_propagate([u, 1.0], [0.01, 0.01], None).unwrap();
    assert!(t.iter().all(Result::is_ok));
}

#[test]
fn f32_forms_round_once() {
    let (a, b) = (0.7_f32, 0.3_f32);
    let (sa, sb) = (0.01_f32, 0.02_f32);
    let p = jacobi_cn_propagate([a, b], [sa, sb], None).unwrap();
    assert_eq!(p.output.value.to_bits(), jacobi_cn(a, b).unwrap().to_bits());
    let q = jacobi_cn_propagate(
        [f64::from(a), f64::from(b)],
        [f64::from(sa), f64::from(sb)],
        None,
    )
    .unwrap();
    assert_eq!(
        p.output.std_dev.to_bits(),
        <f32 as ricemath_elliptic_modular::Float>::from_f64(q.output.std_dev).to_bits()
    );
    let r = jacobi_zeta_u(Measured::new(a, sa).unwrap(), Measured::new(b, sb).unwrap()).unwrap();
    assert_eq!(r.value.to_bits(), jacobi_zeta(a, b).unwrap().to_bits());
    let t =
        jacobi_sn_cn_dn_u(Measured::new(a, sa).unwrap(), Measured::new(b, sb).unwrap()).unwrap();
    assert_eq!(
        t.0.unwrap().value.to_bits(),
        jacobi_sn_cn_dn(a, b).unwrap().0.to_bits()
    );
}
