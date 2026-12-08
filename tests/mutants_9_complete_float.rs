//! Temporary search.
use ricemath_elliptic_modular::jacobi::jacobi_sn_cn_dn;
use ricemath_elliptic_modular::{ellipe, parameter_from_nome};

#[test]
fn search() {
    let mut rows: Vec<(String, u32, u32)> = Vec::new();
    let mut ms: Vec<f32> = (1..4000).map(|j| j as f32 / 4000.0).collect();
    for k in 1..24 {
        for j in 0..64 {
            ms.push(1.0 - (1.0 + j as f32 / 64.0) * 2f32.powi(-k - 1));
        }
    }
    for j in 0..3000u32 {
        ms.push(f32::from_bits(4.7683707e-7f32.to_bits() + j * 293));
        ms.push(-f32::from_bits(0.0027640606f32.to_bits() + j));
        ms.push(-f32::from_bits(109068970.0f32.to_bits() + j));
    }
    let pos: Vec<f32> = (0..40u32).map(|j| f32::from_bits(4.7683707e-7f32.to_bits() + j * 20000)).collect();
    for k in -3..40 {
        for j in 0..64 {
            ms.push(-(1.0 + j as f32 / 64.0) * 2f32.powi(k));
        }
    }
    for &m in &ms {
        let r = ellipe(f64::from(m)).unwrap() as f32;
        rows.push((
            format!("E m={m:?}"),
            ellipe(m).unwrap().to_bits(),
            r.to_bits(),
        ));
    }
    for &m in pos.iter() {
        for i in 1..60 {
            let u = i as f32 * 1.75;
            let a = jacobi_sn_cn_dn(u, m).unwrap();
            let b = jacobi_sn_cn_dn(f64::from(u), f64::from(m)).unwrap();
            for (n, x, y) in [("sn", a.0, b.0), ("cn", a.1, b.1), ("dn", a.2, b.2)] {
                rows.push((
                    format!("{n} u={u:?} m={m:?}"),
                    x.to_bits(),
                    (y as f32).to_bits(),
                ));
            }
        }
    }
    for i in 1..200000 {
        let q = i as f32 * (0.9 / 200000.0);
        rows.push((
            format!("q  q={q:?}"),
            parameter_from_nome(q).unwrap().to_bits(),
            0,
        ));
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/target/search9b.txt");
    let text: String = rows.iter().map(|r| format!("{};{}\n", r.0, r.1)).collect();
    match std::fs::read_to_string(path) {
        Err(_) => std::fs::write(path, text).unwrap(),
        Ok(old) => {
            let mut count = std::collections::BTreeMap::new();
            for (line, r) in old.lines().zip(&rows) {
                let was: u32 = line.rsplit(';').next().unwrap().parse().unwrap();
                if was != r.1 {
                    let key = (r.0[..2].to_string(), was == r.2, r.1 == r.2);
                    let c = count.entry(key).or_insert(0);
                    *c += 1;
                    if was == r.2 && *c <= 5 {
                        println!("{} real={was} mutant={} ref={}", r.0, r.1, r.2);
                    }
                }
            }
            println!("(fn, real==ref, mutant==ref): {count:?}");
        }
    }
}
