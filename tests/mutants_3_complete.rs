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
        16.0,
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
