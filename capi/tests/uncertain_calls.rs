//! The uncertain C calls: `_u`, `_f32_u` and `_propagate` of every in-scope function.
#![cfg(test)]

use core::ptr::{null, null_mut};
use ricemath_elliptic_modular_capi::*;

const NAN: f64 = f64::NAN;

macro_rules! call {
    ($e:expr) => {{
        // SAFETY: Tests pass writable aligned locals, valid arrays or explicit nulls.
        unsafe { $e }
    }};
}

fn header() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{root}/include/ricemath_elliptic_uncertain.h")).unwrap()
}

fn plain_header() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{root}/include/ricemath_elliptic.h")).unwrap()
}

fn m(value: f64, std_dev: f64) -> RmMeasured<f64> {
    RmMeasured { value, std_dev }
}

fn blank() -> RmMeasuredOut<f64> {
    RmMeasuredOut {
        value: -123.0,
        std_dev: -123.0,
        note: -123,
    }
}

fn untouched(o: &RmMeasuredOut<f64>) -> bool {
    o.value.to_bits() == (-123.0_f64).to_bits()
        && o.std_dev.to_bits() == (-123.0_f64).to_bits()
        && o.note == -123
}

/// The parameter names of the declaration `name(` in a header text.
fn params(text: &str, name: &str) -> Vec<String> {
    let key = format!(" {name}(");
    let start = text
        .find(&key)
        .unwrap_or_else(|| panic!("{name} is not declared"))
        + key.len();
    let end = start + text[start..].find(')').unwrap();
    text[start..end]
        .split(',')
        .map(|p| p.trim().rsplit([' ', '*']).next().unwrap().to_string())
        .collect()
}

#[test]
fn every_in_scope_function_has_the_three_forms_in_parameter_order() {
    // Given the scope page, when the headers are read, then each in-scope function has all forms.
    let root = env!("CARGO_MANIFEST_DIR");
    let scope = std::fs::read_to_string(format!("{root}/../docs/uncertainty-scope.md")).unwrap();
    let (uncertain, plain) = (header(), plain_header());
    let mut count = 0;
    for line in scope.lines().take_while(|l| !l.starts_with("## Seams")) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.len() < 4 || cells[2] != "yes" {
            continue;
        }
        let name = cells[1].trim_matches('`');
        let base = format!("rm_elliptic_{name}");
        let want = params(&plain, &base);
        let inputs = &want[..want.len() - 2]; // drop out and detail
        for form in [format!("{base}_u"), format!("{base}_f32_u")] {
            let got = params(&uncertain, &form);
            assert_eq!(&got[..got.len() - 2], inputs, "{form}");
            assert_eq!(got.last().unwrap(), "detail");
        }
        let got = params(&uncertain, &format!("{base}_propagate"));
        assert_eq!(got[0], "value");
        assert_eq!(got[2], "corr");
        assert_eq!(got.last().unwrap(), "detail");
        count += 1;
    }
    assert_eq!(count, 27);
}

#[test]
fn exact_inputs_give_the_plain_bits_and_zero_std_dev() {
    // Given inputs with std_dev 0, when _u runs, then value has the plain bits and std_dev is 0.
    let mut plain = 0.0_f64;
    let mut o = blank();
    assert_eq!(
        call!(rm_elliptic_ellipf(0.7, 0.5, &raw mut plain, null_mut())),
        0
    );
    assert_eq!(
        call!(rm_elliptic_ellipf_u(
            m(0.7, 0.0),
            m(0.5, 0.0),
            &raw mut o,
            null_mut()
        )),
        0
    );
    assert_eq!(o.value.to_bits(), plain.to_bits());
    assert_eq!(o.std_dev, 0.0);
    assert_eq!(o.note, 0);
    let mut pf = 0.0_f32;
    let mut of = RmMeasuredOut::<f32> {
        value: 0.0,
        std_dev: 1.0,
        note: 5,
    };
    let fm = |value| RmMeasured::<f32> {
        value,
        std_dev: 0.0,
    };
    assert_eq!(
        call!(rm_elliptic_ellipk_f32(0.25, &raw mut pf, null_mut())),
        0
    );
    assert_eq!(
        call!(rm_elliptic_ellipk_f32_u(fm(0.25), &raw mut of, null_mut())),
        0
    );
    assert_eq!(of.value.to_bits(), pf.to_bits());
    assert_eq!(of.std_dev, 0.0);
    let mut t = RmEllipticSnCnDn {
        sn: 0.0,
        cn: 0.0,
        dn: 0.0,
    };
    let mut tu = RmEllipticSnCnDnMeasured {
        sn: blank(),
        cn: blank(),
        dn: blank(),
    };
    assert_eq!(
        call!(rm_elliptic_jacobi_sn_cn_dn(
            0.3,
            0.5,
            &raw mut t,
            null_mut()
        )),
        0
    );
    assert_eq!(
        call!(rm_elliptic_jacobi_sn_cn_dn_u(
            m(0.3, 0.0),
            m(0.5, 0.0),
            &raw mut tu,
            null_mut()
        )),
        0
    );
    assert_eq!(tu.sn.value.to_bits(), t.sn.to_bits());
    assert_eq!(tu.cn.value.to_bits(), t.cn.to_bits());
    assert_eq!(tu.dn.value.to_bits(), t.dn.to_bits());
}

fn propagate(v: [f64; 2], s: [f64; 2], r: Option<[f64; 4]>) -> (f64, f64, i32, [f64; 2]) {
    let (mut val, mut sd, mut note, mut g) = (0.0, 0.0, 0, [0.0; 2]);
    let corr = r.as_ref().map_or(null(), |c| c.as_ptr());
    let code = call!(rm_elliptic_ellipf_propagate(
        v.as_ptr(),
        s.as_ptr(),
        corr,
        &raw mut val,
        &raw mut sd,
        &raw mut note,
        g.as_mut_ptr(),
        null_mut()
    ));
    assert_eq!(code, 0);
    (val, sd, note, g)
}

#[test]
fn independent_inputs_follow_the_root_sum_of_squares() {
    // Given two independent inputs, when _propagate runs with corr NULL, then std_dev is sqrt(sum g^2 u^2).
    let s = [0.01, 0.02];
    let (_, sd, _, g) = propagate([0.7, 0.5], s, None);
    let want = (g[0] * g[0] * s[0] * s[0] + g[1] * g[1] * s[1] * s[1]).sqrt();
    assert!((sd - want).abs() <= 1e-12 * want);
    // An exact input still has its partial derivative.
    let (_, _, _, g0) = propagate([0.7, 0.5], [0.0, 0.0], None);
    assert!(g0.iter().all(|x| x.is_finite() && *x != 0.0));
}

#[test]
fn linked_inputs_follow_the_double_sum() {
    // Given a corr matrix, when _propagate runs, then std_dev follows the sum over i and j.
    let (s, rho) = ([0.01, 0.02], 0.6);
    let r = [1.0, rho, rho, 1.0];
    let (_, sd, _, g) = propagate([0.7, 0.5], s, Some(r));
    let mut var = 0.0;
    for i in 0..2 {
        for j in 0..2 {
            var += g[i] * g[j] * s[i] * s[j] * r[i * 2 + j];
        }
    }
    assert!((sd - var.sqrt()).abs() <= 1e-12 * sd);
    let bad = [1.0, 2.0, 2.0, 1.0];
    let (mut a, mut b, mut c) = (7.0, 7.0, 7);
    let code = call!(rm_elliptic_ellipf_propagate(
        [0.7, 0.5].as_ptr(),
        s.as_ptr(),
        bad.as_ptr(),
        &raw mut a,
        &raw mut b,
        &raw mut c,
        null_mut(),
        null_mut()
    ));
    assert_eq!(code & 255, 9);
    assert_eq!((a, b, c), (7.0, 7.0, 7));
}

#[test]
fn near_limit_names_the_input_and_keeps_status_zero() {
    // Given m + 2 std_dev above 1, when _u runs, then status 0 and a kind 1 note names m.
    let mut o = blank();
    let code = call!(rm_elliptic_ellipk_u(m(0.99, 0.01), &raw mut o, null_mut()));
    assert_eq!(code, 0);
    assert_eq!(o.note, 1 + 256);
    assert!(o.value.is_finite() && o.std_dev > 0.0);
    // Two inputs: the note names the second one.
    let code = call!(rm_elliptic_ellipf_u(
        m(0.7, 0.01),
        m(0.99, 0.01),
        &raw mut o,
        null_mut()
    ));
    assert_eq!(code, 0);
    assert_eq!(o.note, 1 + 256 * 2);
    let code = call!(rm_elliptic_ellipf_u(
        m(0.7, 0.01),
        m(0.2, 0.01),
        &raw mut o,
        null_mut()
    ));
    assert_eq!((code, o.note), (0, 0));
}

#[test]
fn nominal_outside_the_range_is_the_plain_error() {
    // Given a nominal value outside the range, when _u runs, then it is the plain error and no output.
    let mut plain = 0.0_f64;
    let want = call!(rm_elliptic_jacobi_sn(0.3, 1.5, &raw mut plain, null_mut()));
    assert_ne!(want, 0);
    let mut o = blank();
    let code = call!(rm_elliptic_jacobi_sn_u(
        m(0.3, 0.0),
        m(1.5, 0.1),
        &raw mut o,
        null_mut()
    ));
    assert_eq!(code, want);
    assert!(untouched(&o));
}

#[test]
fn seam_corner_scales_the_gradient_with_the_std_dev() {
    // Given a corner seam (jacobi_sn_any_m at m = 0), when run, then near_limit and std_dev agree with out_grad.
    let (v, s) = ([0.7, 0.0], [0.01, 0.01]);
    let (mut val, mut sd, mut note, mut g) = (0.0, 0.0, 0, [0.0; 2]);
    let code = call!(rm_elliptic_jacobi_sn_any_m_propagate(
        v.as_ptr(),
        s.as_ptr(),
        null(),
        &raw mut val,
        &raw mut sd,
        &raw mut note,
        g.as_mut_ptr(),
        null_mut()
    ));
    assert_eq!(code, 0);
    assert_eq!(note & 255, 1);
    let from_grad = (g[0] * g[0] * s[0] * s[0] + g[1] * g[1] * s[1] * s[1]).sqrt();
    assert!((sd - from_grad).abs() <= 1e-9 * sd, "{sd} {from_grad}");
    let mut o = blank();
    let code = call!(rm_elliptic_jacobi_sn_any_m_u(
        m(0.7, 0.01),
        m(0.0, 0.01),
        &raw mut o,
        null_mut()
    ));
    assert_eq!(code, 0);
    assert_eq!(o.std_dev.to_bits(), sd.to_bits());
}

#[test]
fn bad_std_dev_and_null_pointers_are_errors_that_write_nothing() {
    // Given a bad std_dev or a NULL pointer, when the call runs, then an error and no output.
    for bad in [-0.1, f64::INFINITY, NAN] {
        let mut o = blank();
        let mut d: RmEllipticErrorDetail = call!(core::mem::zeroed());
        let code = call!(rm_elliptic_ellipf_u(
            m(0.7, 0.0),
            m(0.5, bad),
            &raw mut o,
            &raw mut d
        ));
        assert_eq!(code, 8 + 256 * 2);
        assert!(untouched(&o));
        let field: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        assert_eq!(field, b"std_dev");
        let (mut a, mut b, mut c) = (7.0, 7.0, 7);
        let code = call!(rm_elliptic_ellipk_propagate(
            [0.5].as_ptr(),
            [bad].as_ptr(),
            null(),
            &raw mut a,
            &raw mut b,
            &raw mut c,
            null_mut(),
            null_mut()
        ));
        assert_eq!(code, 8 + 256 * 2);
        assert_eq!((a, b, c), (7.0, 7.0, 7));
    }
    let code = call!(rm_elliptic_ellipk_u(m(0.5, 0.0), null_mut(), null_mut()));
    assert_eq!(code, 5 + 256 * 2);
    let (mut a, mut b, mut c) = (7.0, 7.0, 7);
    let code = call!(rm_elliptic_ellipk_propagate(
        null(),
        [0.0].as_ptr(),
        null(),
        &raw mut a,
        &raw mut b,
        &raw mut c,
        null_mut(),
        null_mut()
    ));
    assert_eq!(code, 5 + 256);
    let code = call!(rm_elliptic_ellipk_propagate(
        [0.5].as_ptr(),
        [0.0].as_ptr(),
        null(),
        &raw mut a,
        &raw mut b,
        null_mut(),
        null_mut(),
        null_mut()
    ));
    assert_eq!(code & 255, 5);
}
