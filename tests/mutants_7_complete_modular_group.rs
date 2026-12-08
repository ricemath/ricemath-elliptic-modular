//! Observable regressions for the mutations of complete, modular-group, float, Jacobi and nome.
use ricemath_elliptic_modular::parameter_from_nome;

/// The distance in units in the last place between two positive finite `f32` values.
fn ulps_f32(a: f32, b: f32) -> u32 {
    a.to_bits().abs_diff(b.to_bits())
}

#[test]
fn f32_parameter_from_nome_keeps_every_series_term_above_the_stop() {
    // Given q in f32 where the theta sums need several terms, when m(q) is evaluated in f32,
    // then it is within a few ulps of the f64 value of the same q rounded to f32.
    let mut worst = 0;
    for i in 1..=400_u16 {
        let q = f32::from(i) / 450.0;
        let got = parameter_from_nome(q).unwrap();
        let wide = parameter_from_nome(f64::from(q)).unwrap() as f32;
        worst = worst.max(ulps_f32(got, wide));
    }
    assert!(worst <= 4, "worst f32 error {worst} ulps");
}
