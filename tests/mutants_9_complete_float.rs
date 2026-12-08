//! Accuracy at the inputs where the three stop-rule mutants of `docs/mutants/9-complete-float.md`
//! take a different number of steps from the real code. These tests kill no mutant: the mutants are
//! equivalent. They check that `f32` results at those inputs agree with the `f64` results.
use ricemath_elliptic_modular::jacobi::jacobi_sn_cn_dn;
use ricemath_elliptic_modular::{ellipe, parameter_from_nome};

/// One `m` in each range where the stops `EPSILON * a` and `EPSILON / a` differ for `f32`.
const WINDOW_M: [f32; 6] = [4.768_371e-7, 0.002_759, 0.192, 0.86, 0.999, 0.999_999_8];

fn close(got: f32, wide: f64, ulps: f64, what: &str) {
    let bound = ulps * f64::from(f32::EPSILON) * wide.abs().max(1.0);
    let error = (f64::from(got) - wide).abs();
    assert!(error <= bound, "{what}: {got} against {wide}");
}

#[test]
fn jacobi_at_the_landen_stop_windows_agrees_with_f64() {
    for m in WINDOW_M {
        for u in [0.25_f32, 1.0, 2.75] {
            let (s, c, d) = jacobi_sn_cn_dn(u, m).unwrap();
            let wide = jacobi_sn_cn_dn(f64::from(u), f64::from(m)).unwrap();
            let what = format!("u = {u}, m = {m}");
            close(s, wide.0, 8.0, &what);
            close(c, wide.1, 8.0, &what);
            close(d, wide.2, 8.0, &what);
        }
    }
}

#[test]
fn ellipe_at_the_agm_stop_windows_agrees_with_f64() {
    // Negative m gives a mean above 1, so there the mutant stops later instead of earlier.
    for m in WINDOW_M.into_iter().chain([-0.002_764, -1.090_69e8]) {
        let wide = ellipe(f64::from(m)).unwrap();
        close(ellipe(m).unwrap(), wide, 8.0, &format!("m = {m}"));
    }
}

#[test]
fn parameter_from_a_large_nome_agrees_with_f64() {
    // The longest theta sums: just below the cut at 0.9 that returns exactly 1.
    for q in [0.5_f32, 0.8, 0.89, 0.899_999] {
        let wide = parameter_from_nome(f64::from(q)).unwrap();
        close(
            parameter_from_nome(q).unwrap(),
            wide,
            8.0,
            &format!("q = {q}"),
        );
    }
}
