//! The curve module against `tests/data/curve.tsv` (tools/oracle/gen_curve.py) and the group law.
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

fn num<T: std::str::FromStr>(s: &str) -> T
where
    T::Err: std::fmt::Debug,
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
        assert!((j - n as f64 / d as f64).abs() <= 1e-15 * j.abs());
    }
    assert!(matches!(Curve::new(0, 0), Err(Error::InvalidInput { .. })));
    assert!(matches!(Curve::new(-3, 2), Err(Error::InvalidInput { .. })));
    assert!(matches!(Curve::new(i64::MAX, 1), Err(Error::NoValue { .. })));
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
        let (a, b) = if f[1] == "37a1" { (-16, 16) } else { (-13392, -1080432) };
        let p: u64 = num(f[2]);
        assert_eq!(frobenius_trace(p, count(a, b, p)).unwrap(), num::<i64>(f[3]), "{f:?}");
    }
    let t = |name: &str, p: u64| -> i64 {
        num(rows("trace").iter().find(|f| f[1] == name && f[2] == p.to_string()).unwrap()[3])
    };
    assert_eq!([5, 7, 11, 13, 17, 19, 23].map(|p| t("37a1", p)), [-2, -1, -5, -2, 0, 0, 2]);
    assert_eq!([5, 7, 13, 17, 19, 23].map(|p| t("11a1", p)), [1, -2, 4, -2, 0, -1]);
}

#[test]
fn large_primes_have_a_count_that_kills_random_points() {
    let mut largest = 0;
    for f in rows("big") {
        let (a, b, p) = (num(f[1]), num(f[2]), num::<u64>(f[3]));
        let c = CurveFp::new(a, b, p).unwrap();
        let n = count(a, b, p);
        assert_eq!(count(a, b, p), n, "the same call gives the same count");
        let t = frobenius_trace(p, n).unwrap();
        assert!(i128::from(t) * i128::from(t) <= 4 * i128::from(p));
        // Independent points: x = 2, 3, ... with a square right side, found by the caller.
        let mut checked = 0;
        for x in 2..400_u64 {
            for y in 0..1 {
                let _ = y;
            }
            if let Some(pt) = find_y(&c, x) {
                assert!(c.is_on_curve(pt));
                assert_eq!(c.scalar_mul(pt, n), Point::Infinity, "{f:?} x={x}");
                checked += 1;
            }
        }
        assert!(checked > 50);
        largest = largest.max(p);
    }
    assert!(largest > 1 << 61);
}

/// A point with abscissa `x`, by the group law test only: tries `y` from the square root of
/// the right side found with the Euler test and a naive search through the public API.
fn find_y(c: &CurveFp, x: u64) -> Option<Point> {
    let p = c.modulus();
    // y^2 = rhs: use the point count itself is not allowed; use Euler and Cipolla-free search
    // through exponentiation with p = 3 mod 4, else skip the abscissa.
    if p % 4 != 3 {
        let _ = x;
        return random_via_halving(c, x);
    }
    let rhs = rhs_of(c, x)?;
    let y = pow(rhs, p.div_ceil(4), p);
    c.is_on_curve(Point::Affine { x, y }).then_some(Point::Affine { x, y })
}

fn pow(a: u64, mut e: u64, p: u64) -> u64 {
    let (mut acc, mut b) = (1_u128, u128::from(a));
    let m = u128::from(p);
    while e > 0 {
        if e & 1 == 1 {
            acc = acc * b % m;
        }
        b = b * b % m;
        e >>= 1;
    }
    acc as u64
}

fn rhs_of(c: &CurveFp, x: u64) -> Option<u64> {
    let p = u128::from(c.modulus());
    let (a, b) = (c.coefficients_mod(), ());
    let _ = b;
    let x = u128::from(x);
    Some(((x * x % p * x + u128::from(a.0) * x + u128::from(a.1)) % p) as u64)
}

fn random_via_halving(_c: &CurveFp, _x: u64) -> Option<Point> {
    None
}
