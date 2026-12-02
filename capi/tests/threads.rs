//! Compare concurrent C boundary calls, output bits and caller-owned details with serial calls.
#![cfg(test)]

use core::ptr;
use ricemath_elliptic_modular_capi::{
    RmEllipticComplex, RmEllipticErrorDetail, rm_elliptic_ellipk, rm_elliptic_jacobi_sn,
    rm_elliptic_klein_j, rm_elliptic_theta3,
};

fn call(k: usize) -> (i32, Vec<u64>, RmEllipticErrorDetail) {
    let input = f64::from(u32::try_from(k).unwrap()) / 128.0;
    let mut out = 123.0_f64;
    let mut value = RmEllipticComplex {
        re: 123.0,
        im: 456.0,
    };
    let mut detail = RmEllipticErrorDetail {
        code: -99,
        set: 99,
        expected: 99,
        found: 99,
        index: 99,
        expected_value: 99.0,
        found_value: 99.0,
        field: [65; 32],
        reason: [66; 128],
    };
    let code = match k % 4 {
        0 => {
            let m = match k {
                0 => 1.0,
                4 => 2.0,
                _ => input,
            };
            // SAFETY: Both output and detail point to distinct, live, aligned structs.
            unsafe { rm_elliptic_ellipk(m, &raw mut out, &raw mut detail) }
        }
        1 => {
            let m = if k == 1 { 1.5 } else { input };
            let output = if k == 5 {
                ptr::null_mut()
            } else {
                &raw mut out
            };
            // SAFETY: The output is live or null (per the API); detail is distinct and live.
            unsafe { rm_elliptic_jacobi_sn(input, m, output, &raw mut detail) }
        }
        2 => {
            let z = RmEllipticComplex {
                re: if k == 6 { f64::NAN } else { input },
                im: 0.1,
            };
            let q = RmEllipticComplex {
                re: if k == 2 { 0.7 } else { 0.1 },
                im: 0.0,
            };
            // SAFETY: Both output and detail point to distinct, live, aligned structs.
            unsafe { rm_elliptic_theta3(z, q, &raw mut value, &raw mut detail) }
        }
        _ => {
            let tau = RmEllipticComplex {
                re: if k == 3 { 0.3 } else { input },
                im: if k == 3 { 0.0 } else { 1.2 },
            };
            // SAFETY: Both output and detail point to distinct, live, aligned structs.
            unsafe { rm_elliptic_klein_j(tau, &raw mut value, &raw mut detail) }
        }
    };
    let bits = if k % 4 < 2 {
        vec![out.to_bits()]
    } else {
        vec![value.re.to_bits(), value.im.to_bits()]
    };
    (code, bits, detail)
}

#[test]
fn concurrent_calls_match_serial_outputs_and_details() {
    let serial: Vec<_> = (0..64).map(call).collect();
    let errors = [
        (0, 3),
        (4, 257),
        (1, 513),
        (5, 773),
        (2, 514),
        (6, 257),
        (3, 257),
    ];
    for (k, expected) in errors {
        let (code, bits, detail) = &serial[k];
        assert_eq!(*code, expected, "call {k}");
        assert_eq!(detail.code, expected, "call {k}");
        let marker = if k % 4 < 2 {
            vec![123.0_f64.to_bits()]
        } else {
            vec![123.0_f64.to_bits(), 456.0_f64.to_bits()]
        };
        assert_eq!(*bits, marker, "error call {k} changed output");
    }
    assert_eq!(serial.iter().filter(|result| result.0 != 0).count(), 7);
    std::thread::scope(|scope| {
        for start in [0, 17, 34, 51] {
            let reference = &serial;
            scope.spawn(move || {
                for round in 0..3 {
                    for offset in 0..64 {
                        let k = (start + offset) % 64;
                        assert_eq!(
                            call(k),
                            reference[k],
                            "start {start}, round {round}, call {k}"
                        );
                    }
                }
            });
        }
    });
}
