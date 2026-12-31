//! The exact input types: the refusal of an integer that `f64` cannot hold, and the equality of a pair and a ratio.

use ricemath_elliptic_modular::{ExactNumber, Fraction};

#[test]
fn given_2_pow_53_plus_1_when_read_as_f64_then_refused() {
    // Given the integer 2^53 + 1, when it is changed to f64, then the result is an error (None), not a rounded number.
    let x = 9_007_199_254_740_993_i64;
    assert_eq!(x.to_f64(), None);
}

#[test]
fn given_pair_1_3_and_fraction_1_3_when_read_then_equal() {
    // Given the pair (1, 3) and the Fraction 1/3, when both are read, then they are equal.
    assert_eq!((1_i64, 3_i64).to_fraction(), Fraction::new(1, 3));
    assert_eq!(
        (1_i64, 3_i64).to_fraction(),
        Some(Fraction::new(1, 3).unwrap())
    );
}
