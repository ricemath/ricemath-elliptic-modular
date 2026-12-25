//! Measured accuracy of the real-valued curve functions against `tests/data/curve.tsv`; run
//! with `--nocapture` to see the measured values that `docs/expansion/curves-over-prime-fields.md` quotes.
use ricemath_elliptic_modular::curve::{
    CurveFp, euler_factor, l_series, l_value_at_1, point_count_work_len, sato_tate_angle,
};

const DATA: &str = include_str!("data/curve.tsv");

fn rows(key: &str) -> Vec<Vec<&'static str>> {
    DATA.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == key)
        .collect()
}

fn num<T: core::str::FromStr>(s: &str) -> T
where
    T::Err: core::fmt::Debug,
{
    s.parse().unwrap()
}

#[test]
fn measured_errors_are_small() {
    let mut angle = 0_f64;
    for f in rows("angle") {
        let g = sato_tate_angle(num(f[1]), num(f[2])).unwrap();
        angle = angle.max((g - num::<f64>(f[3])).abs());
    }
    let mut euler = 0_f64;
    for f in rows("euler") {
        let w: f64 = num(f[5]);
        let g = euler_factor(num(f[1]), num(f[2]), f[3] == "1", num(f[4])).unwrap();
        euler = euler.max(((g - w) / w).abs());
    }
    let want: Vec<i64> = rows("coef11a1").iter().map(|f| num(f[2])).collect();
    let mut series = 0_f64;
    for f in rows("lseries") {
        let w: f64 = num(f[3]);
        let r = l_series(&want, num(f[1])).unwrap();
        series = series.max(((r.value - w) / w).abs());
    }
    let f = &rows("lvalue11a1")[0];
    let value = (l_value_at_1(&want, 11, 1).unwrap().value - num::<f64>(f[4])).abs();
    println!("MEAS angle {angle:e} euler {euler:e} lseries_rel {series:e} l1 {value:e}");
    assert!(angle < 1e-15 && euler < 1e-14 && series < 1e-14 && value < 1e-15);
}

#[test]
fn big_primes_are_counted_in_time() {
    for f in rows("big") {
        let p: u64 = num(f[3]);
        let c = CurveFp::new(num(f[1]), num(f[2]), p).unwrap();
        let mut w = vec![0_u64; point_count_work_len(p)];
        let t = std::time::Instant::now();
        let n = c.point_count(&mut w).unwrap();
        println!("BIG p={p} n={n} work={} t={:?}", w.len(), t.elapsed());
        assert!(t.elapsed().as_secs() < 30);
    }
}
