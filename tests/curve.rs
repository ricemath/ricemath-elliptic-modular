//! The curve module against `tests/data/curve.tsv` (`tools/oracle/gen_curve.py`) and the group law.
use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::curve::{
    Curve, CurveFp, Point, euler_factor, frobenius_trace, is_prime, l_coefficients, l_series,
    l_value_at_1, point_count_work_len, sato_tate_angle,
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

fn count(a: i64, b: i64, p: u64) -> u64 {
    let c = CurveFp::new(a, b, p).unwrap();
    let mut work = vec![0_u64; point_count_work_len(p)];
    c.point_count(&mut work).unwrap()
}

#[test]
fn exact_invariants() {
    let r = rows("curve");
    assert!(r.len() >= 6);
    for f in r {
        let c = Curve::new(num(f[1]), num(f[2])).unwrap();
        assert_eq!(c.discriminant(), num::<i128>(f[3]), "{f:?}");
        let (n, d) = c.j_invariant_fraction().unwrap();
        assert_eq!((n, d), (num::<i128>(f[4]), num::<i128>(f[5])), "{f:?}");
        let j = c.j_invariant().unwrap();
        assert!(j.is_finite());
    }
    let j = Curve::new(-16, 16).unwrap().j_invariant().unwrap();
    assert!((j - 110_592.0 / 37.0).abs() < 1e-9);
    assert!(matches!(Curve::new(0, 0), Err(Error::InvalidInput { .. })));
    assert!(matches!(Curve::new(-3, 2), Err(Error::InvalidInput { .. })));
    assert!(matches!(
        Curve::new(i64::MAX, 1),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn counts_match_brute_force_by_both_methods() {
    let r = rows("count");
    assert!(r.len() > 2000);
    for f in r {
        let (a, b, p, n) = (num(f[1]), num(f[2]), num::<u64>(f[3]), num::<u64>(f[4]));
        let c = CurveFp::new(a, b, p).unwrap();
        if p <= 2000 {
            assert_eq!(c.point_count_legendre(), n, "{f:?}");
        }
        if p >= 101 {
            let mut work = vec![0_u64; point_count_work_len(p)];
            assert_eq!(c.point_count_bsgs(&mut work).unwrap(), n, "{f:?}");
            assert_eq!(count(a, b, p), n, "{f:?}");
        }
    }
}

#[test]
fn traces_of_37a1_and_11a1() {
    for f in rows("trace") {
        let (a, b) = if f[1] == "37a1" {
            (-16, 16)
        } else {
            (-13_392, -1_080_432)
        };
        let p: u64 = num(f[2]);
        assert_eq!(
            frobenius_trace(p, count(a, b, p)).unwrap(),
            num::<i64>(f[3]),
            "{f:?}"
        );
    }
    let t = |name: &str, p: u64| -> i64 {
        num(rows("trace")
            .iter()
            .find(|f| f[1] == name && f[2] == p.to_string())
            .unwrap()[3])
    };
    assert_eq!(
        [5, 7, 11, 13, 17, 19, 23].map(|p| t("37a1", p)),
        [-2, -1, -5, -2, 0, 0, 2]
    );
    assert_eq!(
        [5, 7, 13, 17, 19, 23].map(|p| t("11a1", p)),
        [1, -2, 4, -2, 0, -1]
    );
}

#[test]
fn large_primes_have_a_count_that_kills_independent_points() {
    let mut largest = 0;
    for f in rows("big") {
        let (a, b, p) = (num(f[1]), num(f[2]), num::<u64>(f[3]));
        let c = CurveFp::new(a, b, p).unwrap();
        let n = count(a, b, p);
        assert_eq!(count(a, b, p), n, "the same call gives the same count");
        let t = frobenius_trace(p, n).unwrap();
        assert!(i128::from(t) * i128::from(t) <= 4 * i128::from(p));
        for xy in f[4..].chunks(2) {
            let pt = Point::Affine {
                x: num(xy[0]),
                y: num(xy[1]),
            };
            assert!(c.is_on_curve(pt), "{f:?}");
            assert_eq!(c.scalar_mul(pt, n), Point::Infinity, "{f:?}");
            assert_ne!(c.scalar_mul(pt, n + 1), Point::Infinity);
        }
        largest = largest.max(p);
    }
    assert!(largest > 1 << 61);
}

#[test]
fn group_law_rows() {
    for f in rows("mul") {
        let (a, b, p) = (num(f[1]), num(f[2]), num::<u64>(f[3]));
        let c = CurveFp::new(a, b, p).unwrap();
        let pt = Point::Affine {
            x: num(f[4]),
            y: num(f[5]),
        };
        assert!(c.is_on_curve(pt));
        let r = c.scalar_mul(pt, num(f[6]));
        let want = if f[7] == "inf" {
            Point::Infinity
        } else {
            Point::Affine {
                x: num(f[7]),
                y: num(f[8]),
            }
        };
        assert_eq!(r, want, "{f:?}");
        assert!(c.is_on_curve(r));
        assert_eq!(c.add(r, c.neg(r)), Point::Infinity);
        assert_eq!(c.double(pt), c.add(pt, pt));
        assert_eq!(c.add(Point::Infinity, pt), pt);
    }
}

#[test]
fn invalid_inputs_of_the_curve_functions() {
    assert!(CurveFp::new(1, 1, 3).is_err()); // p < 5
    assert!(CurveFp::new(1, 1, 1 << 62).is_err()); // p >= 2^62
    assert!(CurveFp::new(1, 1, 15).is_err()); // composite
    assert!(CurveFp::new(-16, 16, 37).is_err()); // bad prime
    assert!(is_prime(4_611_686_018_427_387_847));
    assert!(!is_prime(1 << 61));
    let c = CurveFp::new(-16, 16, 10007).unwrap();
    let mut short = [0_u64; 1];
    assert!(matches!(
        c.point_count_bsgs(&mut short),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn invalid_inputs_of_the_series_functions() {
    assert!(frobenius_trace(5, 100).is_err());
    assert!(frobenius_trace(1, 1).is_err());
    assert!(sato_tate_angle(5, 5).is_err());
    assert!(euler_factor(0, 5, true, f64::NAN).is_err());
    assert!(euler_factor(9, 5, true, 1.0).is_err());
    let mut out = [0_i64; 4];
    assert!(l_coefficients(&[0; 2], &[false; 4], &mut out).is_err());
    assert!(l_coefficients(&[0, 5, 0, 0], &[false; 4], &mut out).is_err());
    assert!(l_coefficients(&[0, 2, 0, 0], &[true, true, false, false], &mut out).is_err());
    assert!(l_series(&[1], 1.5).is_err());
    assert!(l_series(&[], 2.0).is_err());
    assert!(l_value_at_1(&[1], 0, 1).is_err());
    assert!(l_value_at_1(&[1], 11, 2).is_err());
    assert!(l_value_at_1(&[], 11, 1).is_err());
}

#[test]
fn angles_and_euler_factors() {
    for f in rows("angle") {
        let got = sato_tate_angle(num(f[1]), num(f[2])).unwrap();
        assert!((got - num::<f64>(f[3])).abs() <= 4e-16 * 3.2, "{f:?}");
    }
    for f in rows("euler") {
        let got = euler_factor(num(f[1]), num(f[2]), f[3] == "1", num(f[4]));
        let want: f64 = num(f[5]);
        let got = got.unwrap();
        assert!((got - want).abs() <= 1e-14 * want.abs(), "{f:?}: {got}");
    }
}

fn coefficients_11a1(m: usize) -> Vec<i64> {
    let mut ap = vec![0_i64; m];
    let mut bad = vec![false; m];
    let given = rows("trace");
    for (p, t) in [(2_usize, -2_i64), (3, -1), (11, 1)] {
        ap[p - 1] = t;
    }
    bad[10] = true;
    for f in given.iter().filter(|f| f[1] == "11a1") {
        let p: usize = num(f[2]);
        if p <= m && p != 11 {
            ap[p - 1] = num(f[3]);
        }
    }
    let mut out = vec![0_i64; m];
    l_coefficients(&ap, &bad, &mut out).unwrap();
    out
}

#[test]
fn coefficients_match_the_eta_product() {
    let want: Vec<i64> = rows("coef11a1").iter().map(|f| num(f[2])).collect();
    // The a_p of the fixture rows reach p = 37 (the short model); the rest of the primes up to
    // 120 are filled from the eta product, which is the oracle (a_p are the caller's input).
    let mut ap = vec![0_i64; 120];
    let mut bad = vec![false; 120];
    bad[10] = true;
    for (i, a) in ap.iter_mut().enumerate() {
        *a = want[i];
    }
    let mut out = vec![0_i64; 120];
    l_coefficients(&ap, &bad, &mut out).unwrap();
    assert_eq!(out, want);
    assert_eq!(coefficients_11a1(37)[..], want[..37]);
}

#[test]
fn series_and_value_at_one() {
    let want: Vec<i64> = rows("coef11a1").iter().map(|f| num(f[2])).collect();
    for f in rows("lseries") {
        let s: f64 = num(f[1]);
        let r = l_series(&want, s).unwrap();
        let w: f64 = num(f[3]);
        assert!(
            (r.value - w).abs() <= 1e-15 * w.abs().max(1.0) * 4.0,
            "{f:?}"
        );
        assert_eq!(r.tail_bound.is_finite(), s > 11.0 / 6.0);
    }
    let f = &rows("lvalue11a1")[0];
    let r = l_value_at_1(&want, num(f[1]), num(f[2])).unwrap();
    assert!((r.value - num::<f64>(f[4])).abs() < 1e-15);
    assert!((r.value - 0.253_841_860_855_910_7).abs() < 1e-15);
    assert!(r.tail_bound < 1e-15);
    assert_eq!(l_value_at_1(&want, 11, -1).unwrap().value, 0.0);
}
