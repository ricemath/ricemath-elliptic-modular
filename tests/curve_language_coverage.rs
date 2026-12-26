//! The Fortran folder offers every curve function of the C header; a missing one is named.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const HEADER: &str = "capi/include/ricemath_elliptic.h";
const FORTRAN: &str = "fortran/src/ricemath_elliptic.f90";
/// The curve and L-series functions of the header (the work-length helper stays internal).
const LISTED: &[&str] = &[
    "curve_add",
    "curve_discriminant",
    "curve_double",
    "curve_is_on_curve",
    "curve_is_prime",
    "curve_j_invariant",
    "curve_j_invariant_fraction",
    "curve_neg",
    "curve_point_count",
    "curve_point_count_bsgs",
    "curve_point_count_legendre",
    "curve_scalar_mul",
    "euler_factor",
    "frobenius_trace",
    "l_coefficients",
    "l_series",
    "l_value_at_1",
    "sato_tate_angle",
];

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

fn header_names(header: &str) -> BTreeSet<String> {
    header
        .lines()
        .filter_map(|l| l.split("rm_elliptic_").nth(1))
        .map(|r| {
            r.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .collect()
}

/// Returns the listed functions that the header has and the Fortran module does not make public.
fn missing_in_fortran(header: &BTreeSet<String>, source: &str) -> Vec<String> {
    LISTED
        .iter()
        .filter(|n| header.contains(**n))
        .filter(|n| {
            !source.lines().any(|l| {
                l.trim_start().starts_with("public ::") && l.split([' ', ',']).any(|w| w == **n)
            })
        })
        .map(|n| (*n).to_string())
        .collect()
}

#[test]
fn header_has_every_listed_function() {
    let header = header_names(&read(HEADER));
    for n in LISTED {
        assert!(header.contains(*n), "the header lacks {n}");
    }
}

#[test]
fn fortran_offers_every_curve_function() {
    let missing = missing_in_fortran(&header_names(&read(HEADER)), &read(FORTRAN));
    assert!(missing.is_empty(), "fortran/ does not offer: {missing:?}");
}

#[test]
fn fortran_copy_without_a_function_fails_and_names_it() {
    let source = read(FORTRAN).replace("public :: frobenius_trace, ", "public :: ");
    let missing = missing_in_fortran(&header_names(&read(HEADER)), &source);
    assert_eq!(missing, vec!["frobenius_trace".to_string()]);
}
