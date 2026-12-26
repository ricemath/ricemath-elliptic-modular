//! Values from the formulas of DLMF places that the register cites (computed here from the printed formula).
use ricemath_elliptic_modular::complete::{carlson_rf, ellipk};
use ricemath_elliptic_modular::nome::nome;

/// Arithmetic-geometric mean, DLMF 19.8.1 to 19.8.4.
fn agm(mut a: f64, mut b: f64) -> f64 {
    for _ in 0..40 {
        let t = f64::midpoint(a, b);
        b = (a * b).sqrt();
        a = t;
    }
    a
}

#[test]
fn ellipk_matches_agm_form_of_dlmf_19_8_5() {
    let m: f64 = 0.5;
    let want = core::f64::consts::PI / (2.0 * agm(1.0, (1.0 - m).sqrt()));
    let got = ellipk(m).unwrap();
    assert!((got - want).abs() <= 1e-14, "{got} vs {want}");
}

#[test]
fn nome_matches_dlmf_22_2_1_at_m_half() {
    // m = 1/2 gives K' = K, so q = exp(-pi) (DLMF 22.2.1).
    let want = (-core::f64::consts::PI).exp();
    let got = nome(0.5f64).unwrap();
    assert!((got - want).abs() <= 1e-15, "{got} vs {want}");
}

#[test]
fn carlson_rf_equal_arguments_dlmf_19_16_1() {
    // The integral of dt / (2 (t + x)^(3/2)) over 0..infinity is 1 / sqrt(x); x = 4 gives 1/2.
    let got = carlson_rf(4.0f64, 4.0, 4.0).unwrap();
    assert!((got - 0.5).abs() <= 1e-15, "{got}");
}
