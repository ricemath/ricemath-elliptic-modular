//! Generated number forms preserve the plain API and validate exact-number inputs.

use ricemath_elliptic_modular::{Complex, Error, ellipk, ellipk_ratio, jacobi_sn_ratio};

#[test]
fn ratios_and_integer_widths_use_the_existing_public_paths() {
    // Given exact inputs, when called through root and curve exports, then plain results agree.
    assert_eq!(ellipk_ratio((1_i64, 2_i64)), ellipk(0.5_f64));
    assert_eq!(ellipk_ratio(0_i64), ellipk(0.0_f64));
    assert_eq!(
        jacobi_sn_ratio(1_i32, (1_i64, 2_i64)),
        ricemath_elliptic_modular::jacobi_sn(1.0_f64, 0.5)
    );
    let z = Complex::new(0.2_f64, 0.1);
    assert_eq!(
        ricemath_elliptic_modular::jacobi_sn_complex_ratio(z, (1, 2)),
        ricemath_elliptic_modular::jacobi_sn_complex(z, 0.5)
    );
    assert_eq!(
        ricemath_elliptic_modular::curve::euler_factor_ratio(-2, 5, false, 2_i32),
        ricemath_elliptic_modular::curve::euler_factor(-2, 5, false, 2.0)
    );
    assert_eq!(
        ricemath_elliptic_modular::curve::sato_tate_angle_f32(0, 17)
            .unwrap()
            .to_bits(),
        <f32 as ricemath_elliptic_modular::Float>::from_f64(
            ricemath_elliptic_modular::curve::sato_tate_angle(0, 17).unwrap()
        )
        .to_bits()
    );
}

#[test]
fn invalid_exact_inputs_preserve_conversion_and_domain_errors() {
    // Given invalid ratios or inputs, when converted, then conversion and plain domain checks fail.
    for input in [(1_i64, 0_i64), (9_007_199_254_740_993, 1)] {
        assert!(matches!(
            ellipk_ratio(input),
            Err(Error::InvalidInput { name: "m", .. })
        ));
    }
    assert_eq!(ellipk_ratio((3, 2)), ellipk(1.5_f64));
    assert_eq!(ellipk_ratio((-1, -2)), ellipk(0.5_f64));
    assert_eq!(ellipk_ratio(1_i32), ellipk(1.0_f64));
    assert!(ricemath_elliptic_modular::curve::l_series_ratio(&[], 3_i64).is_err());
    assert!(ricemath_elliptic_modular::curve::l_series_ratio(&[1], (3, 2)).is_err());
}
