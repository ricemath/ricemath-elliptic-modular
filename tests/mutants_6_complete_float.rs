//! Boundary pins for the places in `src/complete.rs` and `src/float.rs` where the
//! mutation run found no failing test. Each of those mutants is equivalent (see
//! `docs/mutants/6-complete-float.md`); these tests pin the code facts that make them
//! equivalent, so a later change that breaks such a fact is seen.
use ricemath_elliptic_modular::complete::{
    carlson_rc, ellipe_incomplete, ellipf, ellippi_incomplete,
};
use ricemath_elliptic_modular::{Error, Float, ellipe};

/// The f64 value with the given biased exponent and fraction bits.
fn f64_parts(negative: bool, exponent: u64, fraction: u64) -> f64 {
    f64::from_bits((u64::from(negative) << 63) | (exponent << 52) | fraction)
}

/// The IEEE round-to-nearest-even f32 of `v`: `{:.800e}` prints the exact decimal value of
/// every f64 (at most 767 significant digits), and `str::parse` rounds it correctly.
fn ieee_f32(v: f64) -> f32 {
    format!("{v:.800e}").parse().unwrap()
}

/// Fraction patterns that hit the rounding cases: exact, below, at and above a tie, with
/// an even and an odd retained bit, and the all-ones carry case.
const FRACTIONS: [u64; 10] = [
    0,
    1,
    (1 << 28) - 1,
    1 << 28,
    (1 << 28) + 1,
    (1 << 29) | (1 << 28),
    (1 << 52) - 1,
    (1 << 51) | (1 << 28),
    0x000f_ffff_e000_0000,
    0x0005_5555_5555_5555,
];

#[test]
fn f32_from_f64_matches_ieee_rounding_at_the_subnormal_and_normal_boundary() {
    // Given exponents around 897 (f32 2^-126) and the subnormal range, when f32::from_f64
    // runs, then the bits equal the IEEE round-to-nearest-even conversion.
    let exponents = [872, 873, 874, 896, 897, 898, 899, 1023, 1149, 1150, 1151];
    for negative in [false, true] {
        for exponent in exponents {
            for fraction in FRACTIONS {
                let v = f64_parts(negative, exponent, fraction);
                assert_eq!(
                    f32::from_f64(v).to_bits(),
                    ieee_f32(v).to_bits(),
                    "v = {v:e} (exponent {exponent}, fraction {fraction:#x})"
                );
            }
        }
    }
}

#[test]
fn f32_from_f64_keeps_the_sign_of_zero_infinity_and_nan() {
    // Given signed zeros, infinities and NaN payloads, when f32::from_f64 runs, then the
    // sign bit is kept and the magnitude never sets the sign bit.
    for v in [0.0_f64, f64::INFINITY, f64::MAX, f64::MIN_POSITIVE, 1.0] {
        for s in [v, -v] {
            assert_eq!(f32::from_f64(s).to_bits(), ieee_f32(s).to_bits(), "{s:e}");
        }
    }
    for fraction in [1_u64, 1 << 51, (1 << 52) - 1, 0x0007_ffff_e000_0000] {
        for negative in [false, true] {
            let got = f32::from_f64(f64_parts(negative, 0x7ff, fraction));
            assert!(got.is_nan());
            assert_eq!(got.is_sign_negative(), negative, "fraction {fraction:#x}");
            assert_eq!(got.to_bits() & 0x7fc0_0000, 0x7fc0_0000, "quiet NaN");
        }
    }
}

fn zero_parameter_and_argument_pins<T: Float>() {
    let t = T::from_f64;
    // Given y at either signed zero, when R_C is called, then y is rejected.
    for y in [T::ZERO, -T::ZERO] {
        for x in [T::ZERO, t(0.5), T::ONE] {
            assert!(matches!(
                carlson_rc(x, y),
                Err(Error::InvalidInput { name: "y", .. })
            ));
        }
    }
    // Given m at either signed zero, when F or E is called, then the amplitude comes back.
    for m in [T::ZERO, -T::ZERO] {
        for phi in [t(0.3), t(-1.25), t(4.0)] {
            assert_eq!(ellipf(phi, m).unwrap(), phi);
            assert_eq!(ellipe_incomplete(phi, m).unwrap(), phi);
        }
    }
    // Given m at either signed zero, when Pi is called, then both zeros give the same bits
    // as each other, and n=0 gives F(phi|0) = phi to a few ulps.
    for n in [t(-2.0), t(0.0), t(0.5)] {
        for phi in [t(0.3), t(-1.25), t(4.0)] {
            let pos = ellippi_incomplete(n, phi, T::ZERO).unwrap();
            let neg = ellippi_incomplete(n, phi, -T::ZERO).unwrap();
            assert_eq!(pos, neg, "n={n}, phi={phi}");
        }
    }
    for phi in [t(0.3), t(-1.25)] {
        let got = ellippi_incomplete(T::ZERO, phi, T::ZERO).unwrap();
        assert!((got - phi).abs() <= t(4.0) * T::EPSILON * phi.abs());
    }
}

#[test]
fn signed_zero_parameters_take_the_same_branch_in_both_widths() {
    zero_parameter_and_argument_pins::<f64>();
    zero_parameter_and_argument_pins::<f32>();
}

fn ellipe_extreme_parameters<T: Float>() {
    let t = T::from_f64;
    // Given E(m) = pi/2 at m = 0 (exact mathematics), when ellipe runs at both signed
    // zeros, then the result is within two ulps of pi/2.
    for m in [T::ZERO, -T::ZERO] {
        let e = ellipe(m).unwrap();
        assert!((e - T::FRAC_PI_2).abs() <= t(2.0) * T::EPSILON * T::FRAC_PI_2);
    }
    // Given the AGM mean far above and far below one, when ellipe runs, then it converges
    // within its step limit and gives a finite value with 1 <= E(m) (for m <= 0) or
    // 1 - 2 eps <= E(m) <= pi/2 (for 0 <= m < 1).
    for m in [-T::MAX, t(-1.0e30), t(-1.0e6)] {
        let e = ellipe(m).unwrap();
        assert!(e.is_finite() && e >= T::ONE, "m={m}, E={e}");
    }
    for m in [T::ONE - T::EPSILON, T::ONE - T::EPSILON * T::HALF, t(0.5)] {
        let e = ellipe(m).unwrap();
        // Two ulps of slack below one: the f32 value at m = 1 - eps rounds one ulp low.
        let low = T::ONE - t(2.0) * T::EPSILON;
        assert!(e >= low && e <= T::FRAC_PI_2, "m={m}, E={e}");
    }
}

#[test]
fn ellipe_converges_at_extreme_agm_means_in_both_widths() {
    ellipe_extreme_parameters::<f64>();
    ellipe_extreme_parameters::<f32>();
}
