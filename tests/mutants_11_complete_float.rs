//! Boundary checks for the places named in `docs/mutants/11-complete-float.md`.
//! They pass with the real code and pin the code facts that make those mutants equivalent.
use ricemath_elliptic_modular::jacobi::{jacobi_sn_cn_dn, jacobi_sn_cn_dn_any_m};
use ricemath_elliptic_modular::{ellipe, ellipk};

#[test]
fn any_m_at_one_has_the_bits_of_the_direct_path() {
    for u in [0.0_f64, 0.5, 1.25, -2.0] {
        let direct = jacobi_sn_cn_dn(u, 1.0).unwrap();
        let any = jacobi_sn_cn_dn_any_m(u, 1.0).unwrap();
        assert_eq!(direct.0.to_bits(), any.0.to_bits());
        assert_eq!(direct.1.to_bits(), any.1.to_bits());
        assert_eq!(direct.2.to_bits(), any.2.to_bits());
        assert_eq!(any.1.to_bits(), any.2.to_bits());
    }
}

#[test]
fn any_m_at_zero_gives_circular_functions_and_dn_one() {
    for u in [0.0_f64, 0.5, 1.25, -2.0] {
        let (s, c, d) = jacobi_sn_cn_dn_any_m(u, 0.0).unwrap();
        let direct = jacobi_sn_cn_dn(u, 0.0).unwrap();
        assert_eq!(s.to_bits(), direct.0.to_bits());
        assert_eq!(c.to_bits(), direct.1.to_bits());
        assert_eq!(d, 1.0);
        let (s, c, d) = jacobi_sn_cn_dn_any_m(u, -0.0).unwrap();
        assert_eq!(s.to_bits(), direct.0.to_bits());
        assert_eq!(c.to_bits(), direct.1.to_bits());
        assert_eq!(d, 1.0);
    }
}

#[test]
fn complete_integrals_at_the_ends() {
    assert_eq!(ellipe(1.0_f64).unwrap(), 1.0);
    assert_eq!(ellipe(1.0_f32).unwrap(), 1.0);
    assert_eq!(ellipe(0.0_f64).unwrap(), core::f64::consts::FRAC_PI_2);
    assert_eq!(ellipk(0.0_f64).unwrap(), core::f64::consts::FRAC_PI_2);
}
