//! Given the function pages and the validation report, when compared, then each documented
//! function is in the report or in `NOT_IN_REPORT` with a reason, and never in both.

use std::collections::BTreeSet;

/// Documented functions that are not in `docs/validation-report.json`, each with the reason.
/// A function in this list must not be in the report, and must have a section in the pages.
const NOT_IN_REPORT: [(&str, &str); 24] = [
    (
        "Curve::new",
        "integer curve method; checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "CurveFp::new",
        "integer curve method; checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "CurveFp::point_count",
        "integer result; checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "CurveFp::add",
        "integer point arithmetic; checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "frobenius_trace",
        "integer result; checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "sato_tate_angle",
        "checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "euler_factor",
        "checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "l_coefficients",
        "integer result; checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "l_series",
        "checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "l_value_at_1",
        "checked against tests/data/curve.tsv by tests/curve.rs, a format the report does not read",
    ),
    (
        "curve_add",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_discriminant",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_double",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_is_on_curve",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_is_prime",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_j_invariant",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_j_invariant_fraction",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_neg",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_point_count",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_point_count_bsgs",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_point_count_legendre",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_point_count_work_len",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "curve_scalar_mul",
        "C-library function over integers; checked against tests/data/curve.tsv by the C and language tests, a format the report does not read",
    ),
    (
        "Reduced::automorphy_factor",
        "a method of the result of reduce_tau; checked only by properties, it has no reference rows",
    ),
];

/// The names of the `###` sections of `docs/pages/functions.md`.
fn documented() -> BTreeSet<String> {
    let text = include_str!("../docs/pages/functions.md");
    text.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

/// The function names of `docs/validation-report.json`.
fn reported() -> BTreeSet<String> {
    let text = include_str!("../docs/validation-report.json");
    text.lines()
        .filter_map(|l| l.split_once("\"name\": \""))
        .filter_map(|(_, rest)| rest.split_once('"'))
        .map(|(name, _)| name.to_string())
        .collect()
}

/// Each name in the report has an `f64` entry and an `f32` entry.
fn types_of(name: &str) -> Vec<&'static str> {
    let text = include_str!("../docs/validation-report.json");
    let key = format!("\"name\": \"{name}\", \"type\": \"");
    ["f64", "f32"]
        .into_iter()
        .filter(|ty| text.contains(&format!("{key}{ty}\"")))
        .collect()
}

#[test]
fn each_documented_function_is_in_the_report_or_in_the_list() {
    let (docs, report) = (documented(), reported());
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    let missing: Vec<&String> = docs
        .iter()
        .filter(|n| !report.contains(*n) && !listed.contains(n.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "documented, but neither in the report nor in NOT_IN_REPORT: {missing:?}"
    );
}

#[test]
fn a_function_in_the_list_is_not_in_the_report_and_has_a_reason() {
    let (docs, report) = (documented(), reported());
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name}: no reason");
        assert!(
            !report.contains(name),
            "{name} is in NOT_IN_REPORT and in the report"
        );
        assert!(
            docs.contains(name),
            "{name} is in NOT_IN_REPORT but has no section in docs/pages/functions.md"
        );
    }
}

#[test]
fn each_reported_function_has_f64_and_f32_entries() {
    for name in reported() {
        assert_eq!(types_of(&name), ["f64", "f32"], "{name}");
    }
}
