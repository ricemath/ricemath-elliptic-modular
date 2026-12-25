//! Coverage of the Excel (Office.js) and Excel XLL folders against the C header.
//!
//! Each folder must offer every function of `capi/include/ricemath_elliptic.h`, or the
//! exception list below names the function with its reason. A folder copy without one of
//! the functions makes the check fail and names the function.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const HEADER: &str = "capi/include/ricemath_elliptic.h";
const EXCEL_SOURCE: &str = "excel/src/functions.ts";
const XLL_LIST: &str = "excel-xll/src/udf_list.h";

/// Functions that a folder does not offer, with the reason. Each reason is on the function page.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "automorphy_factor",
        "needs a Reduced value from reduce_tau (a struct with a, b, c, d and eta_root), which a cell cannot hold",
    ),
    (
        "theta_q_max",
        "returns a library limit, not an elliptic value",
    ),
    (
        "reduce_max_steps",
        "returns a library limit, not an elliptic value",
    ),
    (
        "error_kind",
        "maps an error code to its kind, takes no elliptic input",
    ),
    (
        "error_kind_name",
        "maps an error code to its name, takes no elliptic input",
    ),
    (
        "curve_add",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_discriminant",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_double",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_is_on_curve",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_is_prime",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_j_invariant",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_j_invariant_fraction",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_neg",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_point_count",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_point_count_bsgs",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_point_count_legendre",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_point_count_work_len",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "curve_scalar_mul",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "euler_factor",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "frobenius_trace",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "l_coefficients",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "l_series",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "l_value_at_1",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "sato_tate_angle",
        "curve function, not yet offered in the Excel folders (a later task)",
    ),
    (
        "version",
        "returns the library version string, takes no elliptic input",
    ),
];

/// Names of the double-precision functions in the C header, without the `rm_elliptic_` prefix.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in header.lines() {
        let Some(start) = line.find("rm_elliptic_") else {
            continue;
        };
        let rest = &line[start + "rm_elliptic_".len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let after = &rest[name.len()..];
        if after.starts_with('(') && !name.ends_with("_f32") && !name.is_empty() {
            names.insert(name);
        }
    }
    names
}

/// Names of the Excel functions: `export function NAME(`.
fn excel_names(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("export function "))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

/// Names of the XLL functions: `UDF(NAME, ...`.
fn xll_names(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("UDF("))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

/// Returns the header functions that the folder neither offers nor lists as an exception.
fn missing(header: &BTreeSet<String>, folder: &BTreeSet<String>) -> Vec<String> {
    header
        .iter()
        .filter(|name| !folder.contains(*name))
        .filter(|name| !EXCEPTIONS.iter().any(|(exception, _)| exception == name))
        .cloned()
        .collect()
}

/// Returns the exceptions that the folder already offers, so that they are not stale.
fn stale_exceptions(folder: &BTreeSet<String>) -> Vec<String> {
    EXCEPTIONS
        .iter()
        .filter(|(name, _)| folder.contains(*name))
        .map(|(name, _)| (*name).to_string())
        .collect()
}

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

#[test]
fn excel_folder_offers_every_header_function() {
    let header = header_names(&read(HEADER));
    let folder = excel_names(&read(EXCEL_SOURCE));
    let missing = missing(&header, &folder);
    assert!(missing.is_empty(), "excel/ does not offer: {missing:?}");
    assert!(
        stale_exceptions(&folder).is_empty(),
        "excel/ offers an exception: {:?}",
        stale_exceptions(&folder)
    );
}

#[test]
fn xll_folder_offers_every_header_function() {
    let header = header_names(&read(HEADER));
    let folder = xll_names(&read(XLL_LIST));
    let missing = missing(&header, &folder);
    assert!(missing.is_empty(), "excel-xll/ does not offer: {missing:?}");
    assert!(
        stale_exceptions(&folder).is_empty(),
        "excel-xll/ offers an exception: {:?}",
        stale_exceptions(&folder)
    );
}

#[test]
fn copy_without_a_function_fails_and_names_it() {
    let header = header_names(&read(HEADER));
    let mut folder = excel_names(&read(EXCEL_SOURCE));
    assert!(
        folder.remove("eisenstein_e2"),
        "the test needs eisenstein_e2 in the folder"
    );
    let missing = missing(&header, &folder);
    assert_eq!(missing, vec!["eisenstein_e2".to_string()]);
}

#[test]
fn every_exception_has_a_reason() {
    for (name, reason) in EXCEPTIONS {
        assert!(!reason.trim().is_empty(), "exception {name} has no reason");
    }
}
