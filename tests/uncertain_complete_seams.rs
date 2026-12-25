//! Seams of the six elliptic integrals: `phi = pi/2 + k pi` (`ellipf`, `ellipe_incomplete`,
//! `ellippi_incomplete`) and the `m = 0` shortcut (`ellipf`, `ellipe_incomplete`).
//! None of the six has a jump: every seam is a corner.

use core::f64::consts::FRAC_PI_2;
use ricemath_elliptic_modular::complete::*;
use ricemath_elliptic_modular::uncertain::{Measured, WarningKind};

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// Standard deviation of `f` over a fixed-seed sample; `rho` links input 0 and input 1.
fn mc(f: &dyn Fn(f64, f64) -> f64, v: [f64; 2], s: [f64; 2], rho: f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 20_000_u32;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let (z0, z1) = (rng.normal(), rng.normal());
        let w1 = rho * z0 + (1.0 - rho * rho).sqrt() * z1;
        let y = f(v[0] + s[0] * z0, v[1] + s[1] * w1);
        sum += y;
        sq += y * y;
    }
    let mean = sum / f64::from(n);
    ((sq / f64::from(n) - mean * mean).max(0.0)).sqrt()
}

fn check(std_dev: f64, mc_std: f64) {
    assert!(
        std_dev >= 0.99 * mc_std,
        "std_dev {std_dev} < 0.99 * MC {mc_std}"
    );
    assert!(
        std_dev <= 1.05 * mc_std,
        "std_dev {std_dev} far above MC {mc_std}"
    );
}

const RHOS: [f64; 3] = [0.0, 0.7, -0.5];

#[test]
fn phi_seam_ellipf_and_ellipe_incomplete() {
    for offset in [-0.0004, 0.0003] {
        for k in [0.0, -1.0] {
            let phi = FRAC_PI_2 + k * core::f64::consts::PI + offset;
            let (sp, sm) = (0.001, 0.01);
            // one uncertain input
            let u = ellipf_u(Measured::new(phi, sp).unwrap(), Measured::exact(0.5)).unwrap();
            check(
                u.std_dev,
                mc(&|p, _| ellipf(p, 0.5).unwrap(), [phi, 0.5], [sp, 0.0], 0.0),
            );
            let w = u.warning.unwrap();
            assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "phi"));
            for rho in RHOS {
                // several and linked inputs
                let r = [[1.0, rho], [rho, 1.0]];
                let p = ellipf_propagate([phi, 0.5], [sp, sm], Some(&r)).unwrap();
                check(
                    p.output.std_dev,
                    mc(&|a, b| ellipf(a, b).unwrap(), [phi, 0.5], [sp, sm], rho),
                );
                assert_eq!(p.output.warning.unwrap().input, "phi");
                let p = ellipe_incomplete_propagate([phi, 0.5], [sp, sm], Some(&r)).unwrap();
                let want = mc(
                    &|a, b| ellipe_incomplete(a, b).unwrap(),
                    [phi, 0.5],
                    [sp, sm],
                    rho,
                );
                check(p.output.std_dev, want);
            }
        }
    }
}

#[test]
fn phi_seam_ellippi_incomplete() {
    for offset in [-0.0004, 0.0003] {
        let phi = 3.0 * FRAC_PI_2 + offset;
        for rho in RHOS {
            let r = [[1.0, 0.0, 0.0], [0.0, 1.0, rho], [0.0, rho, 1.0]];
            let (sn, sp, sm) = (0.01, 0.001, 0.01);
            let p = ellippi_incomplete_propagate([0.3, phi, 0.4], [sn, sp, sm], Some(&r)).unwrap();
            let want = mc(
                &|a, b| ellippi_incomplete(0.3, a, b).unwrap(),
                [phi, 0.4],
                [sp, sm],
                rho,
            );
            // n is uncertain too but not linked: remove its part before the comparison.
            let g = p.gradient;
            let without_n = (p.output.std_dev.powi(2) - (g[0] * sn).powi(2)).sqrt();
            check(without_n, want);
            assert_eq!(p.output.warning.unwrap().input, "phi");
        }
    }
}

#[test]
fn m_zero_seam_of_the_shortcut() {
    let (phi, m, sm) = (1.0, 1e-4, 1e-3);
    let u = ellipf_u(Measured::exact(phi), Measured::new(m, sm).unwrap()).unwrap();
    check(
        u.std_dev,
        mc(&|_, b| ellipf(phi, b).unwrap(), [phi, m], [0.0, sm], 0.0),
    );
    assert_eq!(u.warning.unwrap().input, "m");
    let u = ellipe_incomplete_u(
        Measured::new(phi, 0.01).unwrap(),
        Measured::new(-1e-4, sm).unwrap(),
    )
    .unwrap();
    check(
        u.std_dev,
        mc(
            &|a, b| ellipe_incomplete(a, b).unwrap(),
            [phi, -1e-4],
            [0.01, sm],
            0.0,
        ),
    );
    // At exactly m = 0 the std_dev still uses the slope of the formula, not the shortcut slope 0.
    let u = ellipf_u(Measured::exact(phi), Measured::new(0.0, sm).unwrap()).unwrap();
    assert!(u.std_dev > 0.1 * sm);
}

#[test]
fn f32_forms_round_once() {
    let a = ellipf_propagate([1.6_f32, 0.5], [0.001, 0.01], None).unwrap();
    let b = ellipf_propagate(
        [f64::from(1.6_f32), 0.5],
        [f64::from(0.001_f32), f64::from(0.01_f32)],
        None,
    )
    .unwrap();
    // One rounding at the end: within half an f32 ulp of the f64 calculation.
    assert!((f64::from(a.output.std_dev) - b.output.std_dev).abs() <= 6.0e-8 * b.output.std_dev);
    assert_eq!(
        a.output.value.to_bits(),
        ellipf(1.6_f32, 0.5).unwrap().to_bits()
    );
}
