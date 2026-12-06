//! Checks of the fixture files themselves: each file of a pair holds the same functions, every
//! function of the plan has rows, the tolerance factors have their floor, and the hard cases of
//! `PLAN.md` have rows.

pub mod common;

use common::{Table, num, opt};

fn names<T: ricemath_elliptic_modular::Float>(base: &str, column: &str) -> Vec<String> {
    let t = Table::read::<T>(base);
    let c = t.col(column);
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

const PLAN: [&str; 20] = [
    "dedekind_eta",
    "eisenstein_e4",
    "eisenstein_e6",
    "ellipe",
    "ellipk",
    "jacobi_am",
    "jacobi_cn",
    "jacobi_cn_complex",
    "jacobi_dn",
    "jacobi_dn_complex",
    "jacobi_sn",
    "jacobi_sn_complex",
    "klein_j",
    "modular_discriminant",
    "nome",
    "parameter_from_nome",
    "theta1",
    "theta2",
    "theta3",
    "theta4",
];

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>("values", "function"), PLAN, "values.tsv");
    assert_eq!(names::<f32>("values", "function"), PLAN, "values_f32.tsv");
}

#[test]
fn tolerance_factors_have_their_floor() {
    for t in [
        Table::read::<f64>("values"),
        Table::read::<f32>("values"),
        Table::read::<f64>("reduce"),
        Table::read::<f32>("reduce"),
    ] {
        let (k, e) = (t.col("k"), t.col("error"));
        assert!(
            t.rows.iter().all(|r| if r[e] == "-" {
                num(&r[k]) >= 16.0
            } else {
                r[k] == "-"
            }),
            "{}",
            t.name
        );
    }
}

fn has(t: &Table, function: &str, pred: impl Fn(f64, f64, f64, f64) -> bool) -> bool {
    let c = |n: &str| t.col(n);
    let g = |r: &Vec<String>, n: &str| opt(&r[c(n)]).unwrap_or(0.0);
    t.rows.iter().any(|r| {
        r[c("function")] == function
            && r[c("error")] == "-"
            && pred(g(r, "a"), g(r, "a_im"), g(r, "b"), g(r, "b_im"))
    })
}

/// The hard cases of `PLAN.md` ("Hard cases") have rows with a value in the f64 file.
#[test]
fn the_hard_cases_have_rows() {
    let t = Table::read::<f64>("values");
    for f in ["ellipk", "ellipe", "nome"] {
        assert!(
            has(&t, f, |m, _, _, _| m > 0.0 && m < 1e-200),
            "{f}: m near 0"
        );
        assert!(
            has(&t, f, |m, _, _, _| m < 1.0 && 1.0 - m < 1e-15),
            "{f}: m near 1"
        );
    }
    assert!(
        has(&t, "ellipk", |m, _, _, _| m < -1e10),
        "ellipk: large negative m"
    );
    assert!(has(&t, "parameter_from_nome", |q, _, _, _| q > 0.0
        && q < 1e-200));
    assert!(has(&t, "parameter_from_nome", |q, _, _, _| q > 0.85 && q < 0.9));
    for f in ["jacobi_sn", "jacobi_cn", "jacobi_dn", "jacobi_am"] {
        assert!(
            has(&t, f, |u, _, m, _| u.abs() >= 1e4 && m > 0.0 && m < 1.0),
            "{f}: large u"
        );
        assert!(
            has(&t, f, |u, _, m, _| u > 1.0 && m < 1.0 && 1.0 - m < 1e-11),
            "{f}: m near 1"
        );
    }
    assert!(has(&t, "jacobi_sn_complex", |_, y, m, _| y.abs() > 1.5
        && m > 0.0
        && m < 1.0));
    for f in ["theta1", "theta2", "theta3", "theta4"] {
        assert!(
            has(&t, f, |_, _, q, qi| q.hypot(qi) >= 0.6),
            "{f}: |q| at the limit"
        );
        assert!(
            has(&t, f, |_, zi, q, _| zi > 10.0 && q != 0.0),
            "{f}: large Im z"
        );
        assert!(has(&t, f, |z, _, _, _| z > 1e4), "{f}: large Re z");
    }
    for f in [
        "eisenstein_e4",
        "klein_j",
        "dedekind_eta",
        "modular_discriminant",
    ] {
        assert!(
            has(&t, f, |_, ti, _, _| ti > 0.0 && ti <= 1e-3),
            "{f}: tau near the real axis"
        );
        assert!(has(&t, f, |tr, _, _, _| tr >= 1e6), "{f}: large Re tau");
    }
}

#[test]
#[should_panic(expected = "bad number")]
fn malformed_numbers_are_rejected_before_a_default_can_be_used() {
    let _ = num("not a number");
}

#[test]
#[should_panic(expected = "missing column")]
fn missing_columns_are_rejected_before_a_default_can_be_used() {
    let _ = Table::read::<f64>("values").col("missing column");
}
