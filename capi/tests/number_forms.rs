//! The number forms of the C library: the coverage of docs/number-forms.tsv, and the values at the edges.
//! `number_forms_calls.rs` is written by `tools/gen_capi.py`: one call of each form with the example of the list.
#![cfg(test)]

use core::ptr;
use ricemath_elliptic_modular_capi::*;

/// The forms that a function of the list has in C but that no C binding carries, with the reason.
const NOT_CARRIED: [(&str, &str); 1] = [(
    "rm_elliptic_l_series_f32",
    "its result struct has only a double form",
)];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

#[test]
fn every_form_of_the_list_is_in_the_header_or_has_a_reason() {
    let text = read("include/ricemath_elliptic.h");
    let list = read("../docs/number-forms.tsv");
    let declared = |name: &str| text.contains(&format!("int32_t {name}("));
    let mut missing = Vec::new();
    let mut checked = 0;
    for row in list.lines().skip(1) {
        let cells: Vec<&str> = row.split('\t').collect();
        let plain = format!("rm_elliptic_{}", cells[1]);
        let Some(line) = text
            .lines()
            .find(|l| l.starts_with(&format!("int32_t {plain}(")))
        else {
            continue;
        };
        let takes_real = line.contains("double s,")
            || line.contains("double m,")
            || line.contains("double u,")
            || line.contains("double x,")
            || line.contains("double phi,")
            || line.contains("double n,")
            || line.contains("double q,")
            || line.contains("rm_elliptic_complex ") && line.contains("double ");
        for (column, ending) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            let wanted = cells[column] != "-" && (column == 3 || takes_real);
            if !wanted {
                continue;
            }
            checked += 1;
            let name = format!("{plain}{ending}");
            if !declared(&name) && !NOT_CARRIED.iter().any(|(n, _)| *n == name) {
                missing.push(name);
            }
        }
    }
    assert!(checked > 90, "the list was not read: {checked}");
    assert!(
        missing.is_empty(),
        "forms of the list that the header lacks: {missing:?}"
    );
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let mut out = 0.0_f32;
    // SAFETY: The call gets an aligned local and a null detail.
    let code = unsafe { rm_elliptic_ellipk_f32(f32::INFINITY, &raw mut out, ptr::null_mut()) };
    assert_ne!(code, 0);
    assert_eq!(out, 0.0, "an error leaves the output as it was");
}

#[test]
fn the_power_of_two_edge_of_the_integer_form() {
    let mut out = 0.0;
    let exact = 9_007_199_254_740_992_i64; // 2^53 is exact in a double
    // SAFETY: The call gets aligned locals and a null detail.
    let code = unsafe { rm_elliptic_carlson_rc_i64(exact, exact, &raw mut out, ptr::null_mut()) };
    assert_eq!(code, 0);
    // SAFETY: The same.
    let code =
        unsafe { rm_elliptic_carlson_rc_i64(exact + 1, exact, &raw mut out, ptr::null_mut()) };
    assert_eq!(code, RM_ELLIPTIC_INVALID_INPUT + 256);
}
