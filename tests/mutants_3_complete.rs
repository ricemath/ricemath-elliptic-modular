//! Boundary and exact-identity regressions for complete-integral mutations.
use ricemath_elliptic_modular::complete::{
    carlson_rc, carlson_rg, carlson_rj, ellipe_incomplete, ellipf, ellippi, ellippi_incomplete,
};
use ricemath_elliptic_modular::{Error, Float, ellipe, ellipk};

fn close<T: Float>(got: T, expected: T, ulps: f64) {
    assert!(
        (got - expected).abs() <= T::from_f64(ulps) * T::EPSILON * expected.abs(),
        "got {got}, expected {expected}"
    );
}

fn boundaries<T: Float>() {
    let t = T::from_f64;
    // Given n at or above one, when either Pi API is called, then n is rejected first.
    for n in [T::ONE, T::ONE + T::EPSILON, t(2.0)] {
        for result in [ellippi(n, T::ZERO), ellippi_incomplete(n, t(0.2), T::ZERO)] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "n", .. })));
        }
    }
    // Given m=1 across a pole, when F is called, then even a reduced t=0 is singular.
    for phi in [T::FRAC_PI_2, T::PI, -T::PI] {
        assert!(matches!(ellipf(phi, T::ONE), Err(Error::NoValue { .. })));
    }
    // Given a full period plus a local amplitude, E(phi|1) is the integral of |cos|.
    for phi in [T::PI + t(0.25), -T::PI - t(0.25)] {
        let expected = if phi > T::ZERO {
            t(2.0) + t(0.25).sin()
        } else {
            -t(2.0) - t(0.25).sin()
        };
        close(ellipe_incomplete(phi, T::ONE).unwrap(), expected, 8.0);
    }
    // Given m just below one at pi/2, the incomplete values equal complete integrals.
    let near_one = T::ONE - T::EPSILON * T::HALF;
    close(
        ellipf(T::FRAC_PI_2, near_one).unwrap(),
        ellipk(near_one).unwrap(),
        2_000_000.0,
    );
    close(
        ellippi_incomplete(T::ZERO, T::FRAC_PI_2, near_one).unwrap(),
        ellipk(near_one).unwrap(),
        2_000_000.0,
    );
    // Given m=0, the defining Pi integral has the elementary endpoint value.
    close(
        ellippi_incomplete(near_one, T::FRAC_PI_2, T::ZERO).unwrap(),
        T::FRAC_PI_2 / (T::ONE - near_one).sqrt(),
        32_000_000.0,
    );
    // Given m=n=0, Pi is exactly the amplitude, including period restoration.
    close(
        ellippi_incomplete(T::ZERO, T::PI + t(0.25), T::ZERO).unwrap(),
        T::PI + t(0.25),
        4.0,
    );
}

#[test]
fn singularities_periods_and_near_one_endpoints() {
    boundaries::<f64>();
    boundaries::<f32>();
}

fn principal_values<T: Float>() {
    let t = T::from_f64;
    // Given y=-x, RC has the elementary principal value ln(1+sqrt(2))/sqrt(2x).
    // Rescale analytically to avoid overflow in the reference expression.
    for x in [t(0.25), T::ONE, T::MAX * t(0.25), T::MAX * T::HALF, T::MAX] {
        let expected = (T::ONE + T::TWO.sqrt()).ln() / T::TWO.sqrt() / x.sqrt();
        close(carlson_rc(x, -x).unwrap(), expected, 16.0);
    }
    // Given -y alone exceeds the scaling threshold, the principal value stays finite.
    let x = T::MAX * t(0.25);
    let y = -T::MAX;
    let expected =
        (t(0.5) + t(1.25).sqrt()).ln() / (x * T::HALF - y * T::HALF).sqrt() / T::TWO.sqrt();
    close(carlson_rc(x, y).unwrap(), expected, 16.0);
}

#[test]
fn rc_principal_values_at_overflow_scaling_boundaries() {
    principal_values::<f64>();
    principal_values::<f32>();
}

#[test]
fn rg_positive_argument_lost_only_during_normalization() {
    // Given a positive subnormal y and maximal z, y/z rounds to zero.
    // Then RG rounds to the exact one-nonzero-argument limit sqrt(z)/2.
    assert_eq!(
        carlson_rg(0.0, f64::from_bits(1), f64::MAX).unwrap(),
        libm::sqrt(f64::MAX) * 0.5
    );
    assert_eq!(
        carlson_rg(0.0, f32::from_bits(1), f32::MAX).unwrap(),
        libm::sqrtf(f32::MAX) * 0.5
    );
}

#[test]
fn carlson_tails_near_equal_arguments() {
    // Given three unit arguments, RJ reduces to an elementary logarithmic integral.
    let p = 1.0_f32 / 1024.0;
    let d = 1.0 - f64::from(p);
    let root = libm::sqrt(d);
    let reference = 3.0 * (libm::atanh(root) / root - 1.0) / d;
    assert_eq!(
        carlson_rj(1.0_f32, 1.0, 1.0, p).unwrap().to_bits(),
        f32::from_f64(reference).to_bits()
    );
    // Given RC(0,y)=pi/(2 sqrt(y)), the f64 reference fixes the f32 rounding.
    let y = 3.0_f32 / 128.0;
    assert_eq!(
        carlson_rc(0.0_f32, y).unwrap().to_bits(),
        f32::from_f64(core::f64::consts::FRAC_PI_2 / libm::sqrt(f64::from(y))).to_bits()
    );
    // Given RC(0,y), its defining integral is pi/(2 sqrt(y)).
    for y in [0.125_f32, 0.5, 2.0, 13.0] {
        close(
            carlson_rc(0.0, y).unwrap(),
            core::f32::consts::FRAC_PI_2 / libm::sqrtf(y),
            2.0,
        );
    }
    // Given equal first three arguments, RJ is elementary by u=sqrt(t+x).
    for p in [0.125_f32, 0.5, 2.0, 13.0] {
        let expected = 3.0 * (1.0 - carlson_rc(1.0, p).unwrap()) / (p - 1.0);
        close(carlson_rj(1.0, 1.0, 1.0, p).unwrap(), expected, 8.0);
    }
    // Given m=0, E is exactly pi/2.
    assert_eq!(ellipe(0.0_f64).unwrap(), core::f64::consts::FRAC_PI_2);
}

#[test]
fn zero_amplitude_has_canonical_positive_zero() {
    // Given signed zero amplitudes, reduction subtracts equal signed zeros.
    // Then each incomplete integral returns positive zero bits.
    for phi in [0.0_f64, -0.0] {
        assert_eq!(ellipf(phi, 0.5).unwrap().to_bits(), 0);
        assert_eq!(ellipe_incomplete(phi, 0.5).unwrap().to_bits(), 0);
        assert_eq!(ellippi_incomplete(0.5, phi, 0.5).unwrap().to_bits(), 0);
    }
    for phi in [0.0_f32, -0.0] {
        assert_eq!(ellipf(phi, 0.5).unwrap().to_bits(), 0);
        assert_eq!(ellipe_incomplete(phi, 0.5).unwrap().to_bits(), 0);
        assert_eq!(ellippi_incomplete(0.5, phi, 0.5).unwrap().to_bits(), 0);
    }
}

#[test]
fn rc_rejects_both_zero_denominators_before_principal_value() {
    // Given either signed zero y, when RC is called, then y is rejected even at x=0.
    for x in [0.0_f64, 1.0, f64::MAX] {
        for y in [0.0, -0.0] {
            assert!(matches!(
                carlson_rc(x, y),
                Err(Error::InvalidInput { name: "y", .. })
            ));
        }
    }
    for x in [0.0_f32, 1.0, f32::MAX] {
        for y in [0.0, -0.0] {
            assert!(matches!(
                carlson_rc(x, y),
                Err(Error::InvalidInput { name: "y", .. })
            ));
        }
    }
}

#[test]
fn e_agm_stopping_preserves_f32_accuracy() {
    // Given smooth defining integrands, composite Simpson quadrature in f64
    // independently bounds the f32 AGM result; doubling the grid checks the reference.
    let integral = |m: f64, intervals: u32| {
        let h = core::f64::consts::FRAC_PI_2 / f64::from(intervals);
        let mut sum = 1.0 + libm::sqrt(1.0 - m);
        for i in 1..intervals {
            let s = libm::sin(f64::from(i) * h);
            sum += if i % 2 == 0 { 2.0 } else { 4.0 } * libm::sqrt(1.0 - m * s * s);
        }
        sum * h / 3.0
    };
    for m in [-10000.0_f32, -100.0, -3.0, -0.125, 0.125, 0.5, 0.875] {
        let reference = integral(f64::from(m), 4096);
        assert!((reference - integral(f64::from(m), 8192)).abs() < 1e-10 * reference);
        let got = f64::from(ellipe(m).unwrap());
        assert!(
            (got - reference).abs()
                <= if m < -3.0 { 8.0 } else { 1.0 } * f64::from(f32::EPSILON) * reference,
            "m={m}: {got} {reference}"
        );
    }
}

#[test]
fn negative_parameters_at_small_amplitudes_remain_bounded() {
    // Given negative parameters, both defining first/third-kind integrands lie in (0,1].
    // When cos(phi) rounds to one, evaluation must still retain the sin contribution.
    let phi = 1e-9_f64;
    for got in [
        ellipf(phi, -1e20),
        ellippi_incomplete(0.0, phi, -1e20),
        ellippi_incomplete(-1e20, phi, 0.0),
    ] {
        let got = got.unwrap();
        assert!(got > 0.0 && got <= phi, "{got}");
    }
    let phi = 1e-5_f32;
    for got in [
        ellipf(phi, -1e12),
        ellippi_incomplete(0.0, phi, -1e12),
        ellippi_incomplete(-1e12, phi, 0.0),
    ] {
        let got = got.unwrap();
        assert!(got > 0.0 && got <= phi, "{got}");
    }
}

#[test]
fn rc_exact_threshold_respects_power_of_four_homogeneity_bits() {
    // Given arguments exactly at the scaling threshold, scaling both by four
    // changes every duplication iterate by four and the square roots by two.
    let x = f64::MAX * 0.5;
    assert_eq!(
        carlson_rc(x, -x).unwrap().to_bits(),
        (carlson_rc(x * 0.25, -x * 0.25).unwrap() * 0.5).to_bits()
    );
    let x = f32::MAX * 0.5;
    assert_eq!(
        carlson_rc(x, -x).unwrap().to_bits(),
        (carlson_rc(x * 0.25, -x * 0.25).unwrap() * 0.5).to_bits()
    );
}

#[test]
fn singular_period_reports_the_crossed_pole() {
    // Given a full period, when F(phi|1) is evaluated, then reduction reports the pole.
    assert_eq!(
        ellipf(core::f64::consts::PI, 1.0),
        Err(Error::NoValue {
            reason: "F crosses a singularity at m=1",
        })
    );
}

#[test]
fn endpoint_complements_survive_sine_rounding() {
    // Given a near-endpoint amplitude, when F and Pi are evaluated, then
    // independent quadrature after theta=asin(tanh(u)) retains the complement.
    for (phi, m, eps) in [
        (
            core::f64::consts::FRAC_PI_2 - libm::sqrt(f64::EPSILON) * 0.25,
            1.0 - f64::EPSILON * 0.5,
            f64::EPSILON,
        ),
        (
            f64::from(core::f32::consts::FRAC_PI_2 - libm::sqrtf(f32::EPSILON) * 0.25),
            f64::from(1.0_f32 - f32::EPSILON * 0.5),
            f64::from(f32::EPSILON),
        ),
    ] {
        let upper = libm::asinh(libm::tan(phi));
        let integral = |steps: u32| {
            let h = upper / f64::from(steps);
            let f = |u: f64| 1.0 / libm::sqrt(1.0 + (1.0 - m) * libm::sinh(u).powi(2));
            let mut sum = f(0.0) + f(upper);
            for i in 1..steps {
                sum += if i % 2 == 0 { 2.0 } else { 4.0 } * f(f64::from(i) * h);
            }
            sum * h / 3.0
        };
        let reference = integral(16384);
        assert!((reference - integral(8192)).abs() < 1e-10);
        let results = if eps < 1e-10 {
            [
                ellipf(phi, m).unwrap(),
                ellippi_incomplete(0.0, phi, m).unwrap(),
            ]
        } else {
            [
                f64::from(ellipf(f32::from_f64(phi), f32::from_f64(m)).unwrap()),
                f64::from(
                    ellippi_incomplete(0.0_f32, f32::from_f64(phi), f32::from_f64(m)).unwrap(),
                ),
            ]
        };
        for got in results {
            assert!(
                (got - reference).abs() <= 32.0 * eps * reference + 1e-10,
                "{phi} {got} {reference}"
            );
        }
        // Given m=0, Pi has an elementary antiderivative independent of Carlson duplication.
        let reference =
            libm::atan2(libm::sqrt(1.0 - m) * libm::sin(phi), libm::cos(phi)) / libm::sqrt(1.0 - m);
        let got = if eps < 1e-10 {
            ellippi_incomplete(m, phi, 0.0).unwrap()
        } else {
            f64::from(ellippi_incomplete(f32::from_f64(m), f32::from_f64(phi), 0.0_f32).unwrap())
        };
        assert!((got - reference).abs() <= 32.0 * eps * reference);
    }
}
