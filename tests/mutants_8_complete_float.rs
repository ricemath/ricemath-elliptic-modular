//! Pins for the code facts that make the 19 mutants of row 8 equivalent (see
//! `docs/mutants/8-complete-float.md`): the `m = 1` and `m = ±0` boundaries of the any-m Jacobi
//! functions and the sign normalisation of the matrix that `reduce_tau` returns.
use ricemath_elliptic_modular::jacobi::{jacobi_sn_cn_dn, jacobi_sn_cn_dn_any_m};
use ricemath_elliptic_modular::{Complex, reduce_tau};

const U64: [f64; 6] = [-3.5, -0.75, 0.0, 0.25, 1.0, 7.0];

fn bits64(t: (f64, f64, f64)) -> (u64, u64, u64) {
    (t.0.to_bits(), t.1.to_bits(), t.2.to_bits())
}

fn bits32(t: (f32, f32, f32)) -> (u32, u32, u32) {
    (t.0.to_bits(), t.1.to_bits(), t.2.to_bits())
}

#[test]
fn any_m_at_one_and_zero_equals_the_direct_path_in_f64() {
    // Given m exactly 1, 0 or -0, when the any-m function runs, then it returns the bits of the
    // direct [0, 1] function: the boundary is where the mutants `>=` and `<=` would reroute.
    for &u in &U64 {
        for &m in &[1.0_f64, 0.0, -0.0] {
            let any = jacobi_sn_cn_dn_any_m(u, m).unwrap();
            let direct = jacobi_sn_cn_dn(u, m).unwrap();
            assert_eq!(bits64(any), bits64(direct), "u = {u}, m = {m}");
        }
    }
}

#[test]
fn any_m_at_one_and_zero_equals_the_direct_path_in_f32() {
    for &u in &U64 {
        // The listed values are exact in f32.
        let u = u as f32;
        for &m in &[1.0_f32, 0.0, -0.0] {
            let any = jacobi_sn_cn_dn_any_m(u, m).unwrap();
            let direct = jacobi_sn_cn_dn(u, m).unwrap();
            assert_eq!(bits32(any), bits32(direct), "u = {u}, m = {m}");
        }
    }
}

#[test]
fn any_m_at_zero_gives_dn_exactly_one() {
    // Given m = 0 (dn(u | 0) = 1 exactly), when evaluated, then dn is exactly 1.
    for &u in &U64 {
        assert_eq!(jacobi_sn_cn_dn_any_m(u, 0.0_f64).unwrap().2, 1.0);
        assert_eq!(jacobi_sn_cn_dn_any_m(u, -0.0_f64).unwrap().2, 1.0);
    }
}

#[test]
fn reduced_matrix_has_unimodular_normalised_bottom_row() {
    // Given points inside and outside the fundamental domain, when reduced, then ad - bc = 1,
    // c >= 0, and c = 0 only with d = 1 (so `c == 0 && d == 0` never reaches the sign test).
    let points = [
        (0.0, 1.0),
        (0.5, 0.875),
        (-0.5, 0.875),
        (3.25, 0.5),
        (-7.0, 0.125),
        (0.1, 0.01),
        (12.0, 2.0),
        (-0.3, 0.05),
    ];
    for &(x, y) in &points {
        let r = reduce_tau(Complex::new(x, y)).unwrap();
        let (a, b, c, d) = (
            i128::from(r.a),
            i128::from(r.b),
            i128::from(r.c),
            i128::from(r.d),
        );
        assert_eq!(a * d - b * c, 1, "tau = {x} + {y} i");
        assert!(c >= 0, "tau = {x} + {y} i");
        if c == 0 {
            assert_eq!((a, d), (1, 1), "tau = {x} + {y} i");
        }
    }
}
