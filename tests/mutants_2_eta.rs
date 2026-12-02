//! Regression coverage for the eta product stopping threshold.
use ricemath_elliptic_modular::{Complex, dedekind_eta};

#[test]
fn eta_imaginary_component_retains_small_product_terms() {
    // Given a reduced tau with a small imaginary eta component, when eta is
    // evaluated in f32, then that component agrees with the independent oracle.
    let fixtures = include_str!("fixtures/values_f32.tsv");
    let row = fixtures
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|fields| {
            fields.first() == Some(&"dedekind_eta")
                && fields.get(1) == Some(&"0.4000000059604645")
                && fields.get(2) == Some(&"0.8999999761581421")
        })
        .unwrap();
    let re = row[1].parse::<f32>().unwrap();
    let im = row[2].parse::<f32>().unwrap();
    let expected = row[6].parse::<f64>().unwrap();
    let actual = dedekind_eta(Complex::new(re, im)).unwrap();
    let error = (f64::from(actual.im) - expected).abs();
    let bound = 2.0 * f64::from(f32::EPSILON) * expected.abs();
    assert!(error <= bound, "{actual:?}: error {error:e}, bound {bound:e}");
}
