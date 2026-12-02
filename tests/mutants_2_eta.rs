//! Regression coverage for the eta product stopping threshold.
use ricemath_elliptic_modular::{Complex, dedekind_eta, modular_discriminant};

#[test]
fn eta_imaginary_component_retains_small_product_terms() {
    // Given tau near the imaginary axis in the fundamental domain, when eta is
    // evaluated in f32, then its small imaginary component satisfies eta^24 = Delta.
    // Here Delta's principal 24th root selects eta without a phase ambiguity.
    let tau = Complex::new(1.0_f64 / 256.0, 1.0);
    let expected = (modular_discriminant(tau).unwrap().ln().scale(1.0 / 24.0)).exp();
    let actual = dedekind_eta(Complex::new(1.0_f32 / 256.0, 1.0)).unwrap();
    let error = (f64::from(actual.im) - expected.im).abs();
    let bound = 2.0 * f64::from(f32::EPSILON) * expected.im.abs();
    assert!(
        error <= bound,
        "{actual:?}: error {error:e}, bound {bound:e}"
    );
}
