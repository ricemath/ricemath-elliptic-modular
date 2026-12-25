//! Ada coverage of the elliptic functions named in the C header.
//!
//! Each entry names a C function of `capi/include/ricemath_elliptic.h`, the Ada
//! source file of `ada/src/` that must declare it, and the Ada identifier. The
//! test fails and names the function when the header declares it and the Ada
//! folder does not declare it. A copy of the Ada source without one of the
//! functions fails the same way (see `copy_without_a_function_fails_and_names_it`).

use std::fs;

/// (C name without the prefix `rm_elliptic_`, Ada file under `ada/src/`, Ada identifier)
const ADA_FUNCTIONS: &[(&str, &str, &str)] = &[
    (
        "theta_tau",
        "ricemath_elliptic_modular-theta.ads",
        "function Theta_Tau (",
    ),
    (
        "weierstrass_p_prime",
        "ricemath_elliptic_modular-weierstrass.ads",
        "function P_Prime (",
    ),
    (
        "weierstrass_zeta",
        "ricemath_elliptic_modular-weierstrass.ads",
        "function Zeta (",
    ),
    (
        "weierstrass_sigma",
        "ricemath_elliptic_modular-weierstrass.ads",
        "function Sigma (",
    ),
];

fn read(path: &str) -> String {
    let full = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {full}: {e}"))
}

/// Returns the names of the ADA_FUNCTIONS that the header declares and the Ada
/// source (given as `(file name, text)` pairs) does not declare.
fn missing(header: &str, ada: &[(&str, String)]) -> Vec<String> {
    ADA_FUNCTIONS
        .iter()
        .filter(|(c_name, _, _)| header.contains(&format!("rm_elliptic_{c_name}(")))
        .filter(|(_, file, ident)| {
            !ada.iter()
                .any(|(name, text)| *name == *file && text.contains(ident))
        })
        .map(|(c_name, _, _)| (*c_name).to_string())
        .collect()
}

fn ada_sources(text_for: impl Fn(&str) -> String) -> Vec<(&'static str, String)> {
    let mut files: Vec<&'static str> = ADA_FUNCTIONS.iter().map(|(_, file, _)| *file).collect();
    files.sort();
    files.dedup();
    files.into_iter().map(|f| (f, text_for(f))).collect()
}

#[test]
fn ada_folder_declares_every_named_header_function() {
    let header = read("capi/include/ricemath_elliptic.h");
    let ada = ada_sources(|f| read(&format!("ada/src/{f}")));
    let missing = missing(&header, &ada);
    assert!(
        missing.is_empty(),
        "ada/ does not declare these header functions: {missing:?}"
    );
}

#[test]
fn copy_without_a_function_fails_and_names_it() {
    let header = read("capi/include/ricemath_elliptic.h");
    let ada = ada_sources(|f| read(&format!("ada/src/{f}")));
    // Simulate a copy of the folder without the Zeta function.
    let copy: Vec<(&str, String)> = ada
        .into_iter()
        .map(|(f, t)| (f, t.replace("function Zeta (", "function Gone (")))
        .collect();
    let missing = missing(&header, &copy);
    assert_eq!(missing, vec!["weierstrass_zeta".to_string()]);
}

#[test]
fn every_named_function_is_in_the_header() {
    let header = read("capi/include/ricemath_elliptic.h");
    for (c_name, _, _) in ADA_FUNCTIONS {
        assert!(
            header.contains(&format!("rm_elliptic_{c_name}(")),
            "header lacks {c_name}"
        );
    }
}
