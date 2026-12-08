//! tmp
use ricemath_elliptic_modular::jacobi::jacobi_sn_cn_dn;
use ricemath_elliptic_modular::{ellipe, parameter_from_nome};
#[test]
fn dump() {
    for i in 1..=20000_u32 {
        let q = f64::from(i) / 22000.0;
        let a = parameter_from_nome(q).unwrap().to_bits();
        let b = parameter_from_nome(q as f32).unwrap().to_bits();
        let m = f64::from(i) / 20000.0 - 1e-9;
        let e = ellipe(m).unwrap().to_bits();
        let ef = ellipe(m as f32).unwrap().to_bits();
        let mut h = 0u64;
        for k in 0..8 {
            let u = f64::from(k) * 0.7 - 2.1;
            let (s, c, d) = jacobi_sn_cn_dn(u, m).unwrap();
            let (sf, cf, df) = jacobi_sn_cn_dn(u as f32, m as f32).unwrap();
            h = h.wrapping_mul(31).wrapping_add(s.to_bits() ^ c.to_bits().rotate_left(7) ^ d.to_bits().rotate_left(13));
            h = h.wrapping_mul(31).wrapping_add(u64::from(sf.to_bits() ^ cf.to_bits() ^ df.to_bits()));
        }
        println!("Q {i} {a} {b} E {e} {ef} J {h}");
    }
}
