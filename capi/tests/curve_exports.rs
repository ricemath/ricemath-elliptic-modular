//! The C exports of the curve functions give the same results as the Rust functions
//! (exact for whole numbers, bit for bit for doubles) and report one invalid input each.
#![cfg(test)]

use core::ptr;
use ricemath_elliptic_modular::curve::{self, Curve, CurveFp, Point};
use ricemath_elliptic_modular_capi::*;

/// One FFI call; the arguments are aligned locals, buffers of the stated length, or null on purpose.
macro_rules! ffi {
    ($e:expr) => {{
        // SAFETY: Every call below passes aligned locals, buffers of the length given, or a tested null.
        unsafe { $e }
    }};
}

const CURVES: [(i64, i64, u64); 4] = [(-1, 0, 13), (2, 3, 97), (-4, 1, 1009), (0, 7, 4099)];

fn pt(p: Point) -> RmEllipticPoint {
    match p {
        Point::Infinity => RmEllipticPoint {
            infinity: 1,
            x: 0,
            y: 0,
        },
        Point::Affine { x, y } => RmEllipticPoint { infinity: 0, x, y },
    }
}

fn some_point(c: &CurveFp, p: u64) -> Point {
    for x in 0..p {
        for y in 0..p {
            let q = Point::Affine { x, y };
            if c.is_on_curve(q) {
                return q;
            }
        }
    }
    Point::Infinity
}

#[test]
fn counts_traces_and_points_match_rust() {
    for (a, b, p) in CURVES {
        let c = CurveFp::new(a, b, p).unwrap();
        let mut work = vec![0_u64; curve::point_count_work_len(p).max(1)];
        let want = c.point_count(&mut work).unwrap();
        let mut n = 0_u64;
        assert_eq!(
            ffi!(rm_elliptic_curve_point_count(
                a,
                b,
                p,
                work.as_mut_ptr(),
                work.len(),
                &raw mut n,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(n, want);
        assert_eq!(
            ffi!(rm_elliptic_curve_point_count_legendre(
                a,
                b,
                p,
                &raw mut n,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(n, c.point_count_legendre());
        let code = ffi!(rm_elliptic_curve_point_count_bsgs(
            a,
            b,
            p,
            work.as_mut_ptr(),
            work.len(),
            &raw mut n,
            ptr::null_mut(),
        ));
        match c.point_count_bsgs(&mut work) {
            Ok(v) => assert_eq!((code, n), (0, v)),
            Err(_) => assert_ne!(code, 0),
        }
    }
}

#[test]
fn traces_and_points_match_rust() {
    for (a, b, p) in CURVES {
        let c = CurveFp::new(a, b, p).unwrap();
        let mut work = vec![0_u64; curve::point_count_work_len(p).max(1)];
        let want = c.point_count(&mut work).unwrap();
        let mut t = 0_i64;
        assert_eq!(
            ffi!(rm_elliptic_frobenius_trace(
                p,
                want,
                &raw mut t,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(t, curve::frobenius_trace(p, want).unwrap());
        let mut ang = 0.0_f64;
        assert_eq!(
            ffi!(rm_elliptic_sato_tate_angle(
                t,
                p,
                &raw mut ang,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(
            ang.to_bits(),
            curve::sato_tate_angle(t, p).unwrap().to_bits()
        );
        let mut ef = 0.0_f64;
        assert_eq!(
            ffi!(rm_elliptic_euler_factor(
                t,
                p,
                1,
                2.0,
                &raw mut ef,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(
            ef.to_bits(),
            curve::euler_factor(t, p, true, 2.0).unwrap().to_bits()
        );
    }
}

#[test]
fn point_arithmetic_matches_rust() {
    for (a, b, p) in CURVES {
        let c = CurveFp::new(a, b, p).unwrap();
        let want = c.point_count_legendre();
        let g = some_point(&c, p);
        let (mut r, mut on) = (pt(Point::Infinity), -1_i32);
        assert_eq!(
            ffi!(rm_elliptic_curve_is_on_curve(
                a,
                b,
                p,
                pt(g),
                &raw mut on,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(on, 1);
        assert_eq!(
            ffi!(rm_elliptic_curve_add(
                a,
                b,
                p,
                pt(g),
                pt(g),
                &raw mut r,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(r, pt(c.add(g, g)));
        assert_eq!(
            ffi!(rm_elliptic_curve_double(
                a,
                b,
                p,
                pt(g),
                &raw mut r,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(r, pt(c.double(g)));
        assert_eq!(
            ffi!(rm_elliptic_curve_neg(
                a,
                b,
                p,
                pt(g),
                &raw mut r,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(r, pt(c.neg(g)));
        assert_eq!(
            ffi!(rm_elliptic_curve_scalar_mul(
                a,
                b,
                p,
                pt(g),
                want,
                &raw mut r,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(r, pt(Point::Infinity));
    }
    assert_eq!(rm_elliptic_curve_is_prime(97), 1);
    assert_eq!(rm_elliptic_curve_is_prime(91), 0);
    assert_eq!(
        rm_elliptic_curve_point_count_work_len(1009),
        curve::point_count_work_len(1009)
    );
}

#[test]
fn discriminant_and_j_match_rust() {
    for (a, b) in [(-1_i64, 0_i64), (2, 3), (-4, 1)] {
        let c = Curve::new(a, b).unwrap();
        let mut d = RmEllipticI128 { lo: 0, hi: 0 };
        let mut f = RmEllipticFraction { num: d, den: d };
        let mut j = 0.0_f64;
        assert_eq!(
            ffi!(rm_elliptic_curve_discriminant(
                a,
                b,
                &raw mut d,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(
            (i128::from(d.hi) << 64) | i128::from(d.lo),
            c.discriminant()
        );
        assert_eq!(
            ffi!(rm_elliptic_curve_j_invariant_fraction(
                a,
                b,
                &raw mut f,
                ptr::null_mut()
            )),
            0
        );
        let (n, den) = c.j_invariant_fraction().unwrap();
        assert_eq!((i128::from(f.num.hi) << 64) | i128::from(f.num.lo), n);
        assert_eq!((i128::from(f.den.hi) << 64) | i128::from(f.den.lo), den);
        assert_eq!(
            ffi!(rm_elliptic_curve_j_invariant(
                a,
                b,
                &raw mut j,
                ptr::null_mut()
            )),
            0
        );
        assert_eq!(j.to_bits(), c.j_invariant().unwrap().to_bits());
    }
}

#[test]
fn l_series_matches_rust() {
    let ap = [-2_i64, -1, 1, -2, 1, 4, -2, 0, -1, 3];
    let bad = [1_u8, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut out = [0_i64; 10];
    let mut want = [0_i64; 10];
    let flags: Vec<bool> = bad.iter().map(|b| *b == 1).collect();
    curve::l_coefficients(&ap, &flags, &mut want).unwrap();
    assert_eq!(
        ffi!(rm_elliptic_l_coefficients(
            ap.as_ptr(),
            bad.as_ptr(),
            10,
            out.as_mut_ptr(),
            10,
            ptr::null_mut()
        )),
        0
    );
    assert_eq!(out, want);
    let mut v = RmEllipticLValue {
        value: 0.0,
        tail_bound: 0.0,
    };
    assert_eq!(
        ffi!(rm_elliptic_l_series(
            want.as_ptr(),
            10,
            3.0,
            &raw mut v,
            ptr::null_mut()
        )),
        0
    );
    let w = curve::l_series(&want, 3.0).unwrap();
    assert_eq!(v.value.to_bits(), w.value.to_bits());
    assert_eq!(v.tail_bound.to_bits(), w.tail_bound.to_bits());
    assert_eq!(
        ffi!(rm_elliptic_l_value_at_1(
            want.as_ptr(),
            10,
            11,
            1,
            &raw mut v,
            ptr::null_mut()
        )),
        0
    );
    assert_eq!(
        v.value.to_bits(),
        curve::l_value_at_1(&want, 11, 1).unwrap().value.to_bits()
    );
}

#[test]
fn invalid_inputs_report_code_and_detail() {
    let mut n = 77_u64;
    let mut d = RmEllipticErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    // p = 15 is not prime: invalid_input at argument 3.
    let code = ffi!(rm_elliptic_curve_point_count_legendre(
        1, 1, 15, &raw mut n, &raw mut d
    ));
    assert_eq!(code & 255, RM_ELLIPTIC_INVALID_INPUT);
    assert_eq!(n, 77);
    assert_eq!(d.code, code);
    // The output pointer is null: null_pointer at position 4.
    let code = ffi!(rm_elliptic_curve_point_count_legendre(
        1,
        1,
        13,
        ptr::null_mut(),
        ptr::null_mut()
    ));
    assert_eq!(code, RM_ELLIPTIC_NULL_POINTER + 256 * 4);
    // A bad flag other than 0 or 1.
    let (ap, bad) = ([1_i64], [7_u8]);
    let mut out = [0_i64; 1];
    let code = ffi!(rm_elliptic_l_coefficients(
        ap.as_ptr(),
        bad.as_ptr(),
        1,
        out.as_mut_ptr(),
        1,
        ptr::null_mut(),
    ));
    assert_eq!(code & 255, RM_ELLIPTIC_INVALID_INPUT);
}
