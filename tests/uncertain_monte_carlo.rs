//! Fixed-seed Monte Carlo through the plain functions: the `_u` `std_dev` must agree.
//! No Carlson function has a seam (corner), so the "not less than 0.99 times" rule at a
//! corner has no case here; every case is away from a seam and uses the tolerance below.

use ricemath_elliptic_modular::complete::*;
use ricemath_elliptic_modular::uncertain::Measured;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        // xorshift64*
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

/// Standard deviation of `f` over `n` draws; `rho` links input 0 and input 1.
fn mc(f: &dyn Fn(&[f64]) -> f64, v: &[f64], s: &[f64], rho: f64, seed: u64) -> f64 {
    let mut rng = Rng(seed);
    let n = 40_000_u32;
    let nf = f64::from(n);
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let z0 = rng.normal();
        let mut x: Vec<f64> = v.iter().zip(s).map(|(a, b)| a + b * rng.normal()).collect();
        x[0] = v[0] + s[0] * z0;
        if rho != 0.0 {
            x[1] = v[1] + s[1] * (rho * z0 + (1.0 - rho * rho).sqrt() * rng.normal());
        }
        let y = f(&x);
        sum += y;
        sq += y * y;
    }
    let mean = sum / nf;
    ((sq / nf - mean * mean) * nf / (nf - 1.0)).sqrt()
}

fn check(name: &str, got: f64, mc: f64) {
    assert!(got >= 0.99 * mc, "{name}: u {got} below 0.99 * MC {mc}");
    assert!((got - mc).abs() <= 0.03 * mc, "{name}: u {got} vs MC {mc}");
}

#[test]
fn std_dev_agrees_with_monte_carlo() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let s = [0.03, 0.05, 0.04, 0.02];
    let v = [1.0, 2.0, 3.5, 0.8];
    let f = carlson_rf_u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2])).unwrap();
    let r = mc(
        &|x| carlson_rf(x[0], x[1], x[2]).unwrap(),
        &v[..3],
        &s[..3],
        0.0,
        11,
    );
    check("rf", f.std_dev, r);
    let f = carlson_rd_u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2])).unwrap();
    let r = mc(
        &|x| carlson_rd(x[0], x[1], x[2]).unwrap(),
        &v[..3],
        &s[..3],
        0.0,
        12,
    );
    check("rd", f.std_dev, r);
    let f = carlson_rc_u(m(v[0], s[0]), m(v[1], s[1])).unwrap();
    let r = mc(
        &|x| carlson_rc(x[0], x[1]).unwrap(),
        &v[..2],
        &s[..2],
        0.0,
        13,
    );
    check("rc", f.std_dev, r);
    let f = carlson_rj_u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2]), m(v[3], s[3])).unwrap();
    let r = mc(
        &|x| carlson_rj(x[0], x[1], x[2], x[3]).unwrap(),
        &v,
        &s,
        0.0,
        14,
    );
    check("rj", f.std_dev, r);
    // Correlated inputs (rho = 0.7 between x and y).
    let rho = 0.7;
    let corr = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p = carlson_rg_propagate([v[0], v[1], v[2]], [s[0], s[1], s[2]], Some(&corr)).unwrap();
    let r = mc(
        &|x| carlson_rg(x[0], x[1], x[2]).unwrap(),
        &v[..3],
        &s[..3],
        rho,
        15,
    );
    check("rg correlated", p.output.std_dev, r);
    let q = carlson_rg_propagate([v[0], v[1], v[2]], [s[0], s[1], s[2]], None).unwrap();
    assert!((q.output.std_dev - p.output.std_dev).abs() > 1e-4);
}
