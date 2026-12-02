//! Boundary and exact-lattice regressions for the fourth mutation group.
use ricemath_elliptic_modular::modular::{
    weierstrass_p, weierstrass_p_prime, weierstrass_sigma, weierstrass_zeta,
};
use ricemath_elliptic_modular::theta::theta_tau;
use ricemath_elliptic_modular::{Complex, Error};

#[test]
fn exact_lattice_points_have_poles_and_sigma_zeros() {
    // Given dyadic lattice points, when evaluated, then poles and zeros are exact.
    for tau in [
        Complex::new(0.25_f64, 0.125),
        Complex::new(0.375, 0.25),
        Complex::new(-0.125, 0.375),
        Complex::new(0.25, 1.5),
    ] {
        for n in [-8.0, -3.0, -1.0, 1.0, 3.0, 8.0] {
            for k in [-2.0, 0.0, 1.0] {
                let z = tau.scale(n) + Complex::from_real(k);
                for f in [weierstrass_p, weierstrass_p_prime, weierstrass_zeta] {
                    assert!(
                        matches!(f(z, tau), Err(Error::NoValue { .. })),
                        "{z:?}, {tau:?}"
                    );
                }
                assert_eq!(weierstrass_sigma(z, tau).unwrap(), Complex::zero());
            }
        }
    }
}

#[test]
fn theta_reports_transformation_overflow() {
    // Given finite inputs whose S transform overflows, when evaluated, then return NoValue.
    for (z, tau) in [
        (Complex::new(f64::MAX, 0.0), Complex::new(0.0, 0.125)),
        (Complex::zero(), Complex::new(0.0, f64::from_bits(1))),
        (Complex::new(1.0, 0.0), Complex::new(0.0, f64::from_bits(1))),
    ] {
        assert!(matches!(
            theta_tau(z, tau),
            Err(Error::NoValue {
                reason: "theta transformation overflow"
            })
        ));
    }
}

// Two-component arithmetic keeps the independent defining-integral calculation
// accurate enough to resolve a single f64 rounding bit without fixture literals.
#[derive(Clone, Copy)]
struct Wide(f64, f64);
impl Wide {
    fn add(self, rhs: Self) -> Self {
        let sum = self.0 + rhs.0;
        let tail = sum - self.0;
        let error = (self.0 - (sum - tail)) + (rhs.0 - tail) + self.1 + rhs.1;
        Self(sum + error, error - ((sum + error) - sum))
    }
    fn neg(self) -> Self {
        Self(-self.0, -self.1)
    }
    fn mul(self, rhs: Self) -> Self {
        let product = self.0 * rhs.0;
        let error = libm::fma(self.0, rhs.0, -product) + self.0 * rhs.1 + self.1 * rhs.0;
        Self(product + error, error - ((product + error) - product))
    }
    fn div(self, rhs: Self) -> Self {
        let quotient = self.0 / rhs.0;
        let rest = self.add(rhs.mul(Self(quotient, 0.0)).neg());
        Self(quotient, 0.0).add(Self((rest.0 + rest.1) / rhs.0, 0.0))
    }
}

fn atan_reciprocal(n: f64) -> Wide {
    let x = Wide(1.0, 0.0).div(Wide(n, 0.0));
    let step = x.mul(x).neg();
    let (mut power, mut sum) = (x, x);
    for j in 1..80 {
        power = power.mul(step);
        sum = sum.add(power.div(Wide(f64::from(2 * j + 1), 0.0)));
    }
    sum
}

fn integral_series(m: Wide) -> Wide {
    // Expand (1 - m sin² t)^(-1/2), then integrate each even sine power.
    let (mut term, mut sum) = (Wide(1.0, 0.0), Wide(1.0, 0.0));
    for n in 1..256 {
        let ratio = Wide(f64::from(2 * n - 1), 0.0).div(Wide(f64::from(2 * n), 0.0));
        term = term.mul(m).mul(ratio).mul(ratio);
        sum = sum.add(term);
    }
    sum
}

fn defining_nome(m: f64) -> Wide {
    // Machin identity computes pi from rational arguments, without decimal references.
    let pi = atan_reciprocal(5.0)
        .mul(Wide(16.0, 0.0))
        .add(atan_reciprocal(239.0).mul(Wide(-4.0, 0.0)));
    let parameter = Wide(m, 0.0);
    let complement = Wide(1.0, 0.0).add(parameter.neg());
    let exponent = pi
        .neg()
        .mul(integral_series(complement).div(integral_series(parameter)));
    let reduced = exponent.div(Wide(16.0, 0.0));
    let (mut term, mut sum) = (Wide(1.0, 0.0), Wide(1.0, 0.0));
    for n in 1..80 {
        term = term.mul(reduced).div(Wide(f64::from(n), 0.0));
        sum = sum.add(term);
    }
    for _ in 0..4 {
        sum = sum.mul(sum);
    }
    sum
}

#[test]
fn nome_high_order_correction_matches_defining_integrals() {
    // Given an interior parameter, when rounded, then the defining-integral reference agrees.
    let m = 0.389_501;
    let expected = defining_nome(m);
    let actual = ricemath_elliptic_modular::nome(m).unwrap();
    let error = ((actual - expected.0) - expected.1).abs();
    assert!(
        error <= f64::EPSILON * expected.0,
        "{actual:?}, {}, {}, {error}",
        expected.0,
        expected.1
    );
}

#[test]
fn real_period_translation_preserves_weierstrass_values() {
    // Given an exactly representable translation, when evaluated, then periods cancel.
    let tau = Complex::new(0.25_f64, 1.25);
    let z = Complex::new(0.125, 0.125);
    for f in [weierstrass_p, weierstrass_p_prime] {
        let expected = f(z, tau).unwrap();
        let actual = f(z + Complex::from_real(1_048_576.0), tau).unwrap();
        assert_eq!(actual, expected);
    }
}

#[test]
fn tiny_jacobi_argument_has_unit_derivative() {
    // Given u so small that cubic terms cannot round, when evaluated, then sn(u)=u.
    let u = libm::scalbn(1.0, -500);
    let sn = ricemath_elliptic_modular::jacobi_sn(u, 0.138_145).unwrap();
    assert_eq!(sn.to_bits(), u.to_bits());
}
