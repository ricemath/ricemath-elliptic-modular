//! Remaining L-series marks and analytic propagation of a measured exponent.
#![cfg(test)]

use ricemath_elliptic_modular::curve::{l_series, l_series_u};
use ricemath_elliptic_modular::uncertain::{Measured, UncertainError, WarningKind};

#[test]
fn named_functions_have_resolved_uncertainty_marks() {
    // Given the task's names, when their lists are read, then no reason remains open.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("number-form lists are absent from the unpacked package");
        return;
    }
    for (module, name) in [
        ("curve/lseries", "euler_factor"),
        ("curve/lseries", "l_series"),
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|s| s == "reason")
            .unwrap();
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("missing {module}::{name}"));
        assert!(
            !row.split('\t').nth(reason).unwrap().contains("to do"),
            "{module}::{name}"
        );
    }
}

#[test]
fn measured_series_matches_plain_bits_and_analytic_derivative() {
    // Given exact coefficients, when s is measured, then sum(-a_n ln(n) n^-s) is its slope.
    for coeffs in [&[1, -2, -1, 2][..], &[0, 3][..], &[1][..], &[0, 0][..]] {
        for s in [1.6_f64, 2.0, 3.0, 20.0] {
            let out = l_series_u(coeffs, Measured::new(s, 0.001).unwrap()).unwrap();
            let plain = l_series(coeffs, s).unwrap();
            let mut n = 0.0_f64;
            let mut derivative = 0.0;
            for &a in coeffs {
                n += 1.0;
                derivative -= f64::from(i32::try_from(a).unwrap()) * n.ln() * n.powf(-s);
            }
            let expected = derivative.abs() * 0.001;
            assert_eq!(out.value.value.to_bits(), plain.value.to_bits());
            assert_eq!(out.tail_bound.to_bits(), plain.tail_bound.to_bits());
            assert!((out.value.std_dev - expected).abs() <= 1e-6 * expected);
            assert!(out.value.warning.is_none());
        }
    }
}

#[test]
fn measured_series_handles_exact_inputs_limits_and_plain_errors() {
    // Given exact or invalid inputs and a nearby boundary, propagation preserves their semantics.
    let exact = l_series_u(&[1, -2], Measured::new(2.0, 0.0).unwrap()).unwrap();
    assert_eq!(exact.value.std_dev, 0.0);
    assert!(exact.value.warning.is_none());
    let near = l_series_u(&[1, -2], Measured::new(1.6, 0.1).unwrap()).unwrap();
    let warning = near.value.warning.unwrap();
    assert_eq!(warning.kind, WarningKind::NearLimit);
    assert_eq!(warning.input, "s");
    for s in [1.5, 0.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            l_series_u(&[1], Measured::new(s, 0.01).unwrap()),
            Err(UncertainError::Plain(_))
        ));
    }
    assert!(matches!(
        l_series_u(&[], Measured::new(2.0, 0.01).unwrap()),
        Err(UncertainError::Plain(_))
    ));
}
