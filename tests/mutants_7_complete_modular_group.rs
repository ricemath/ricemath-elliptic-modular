//! Observable regressions for the mutations of complete, modular-group, float, Jacobi and nome.
use ricemath_elliptic_modular::{Complex, reduce_tau};

#[test]
fn reduction_of_a_translation_with_a_53_bit_integer() {
    // Given tau = n + i with n = 2^52 + 5 (the largest exponent where the matrix entry is
    // decoded without a shift), when reduced, then the matrix is the translation by -n and
    // eta(tau) = exp(i pi n / 12) eta(i) gives the root r = -n mod 24.
    let n: i64 = (1_i64 << 52) + 5;
    // 2^52 + 5 < 2^53 is exact in f64.
    let x = 2.0_f64.powi(52) + 5.0;
    let r = reduce_tau(Complex::new(x, 1.0)).unwrap();
    assert_eq!((r.a, r.b, r.c, r.d), (1, -n, 0, 1));
    assert_eq!(i64::from(r.eta_root), (-(n % 24)).rem_euclid(24));
    assert_eq!(r.tau, Complex::new(0.0, 1.0));
}
