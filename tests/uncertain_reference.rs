//! Checks `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py`):
//! the value of each propagate form has the bits of the plain call, and each `std_dev` agrees
//! with the one from the 50-digit reference gradient within 1e-9 (relative).

use ricemath_elliptic_modular::complete::*;
use ricemath_elliptic_modular::nome::{
    nome, nome_propagate, parameter_from_nome, parameter_from_nome_propagate,
};

const TOL: f64 = 1e-9;

fn num(s: &str) -> Option<f64> {
    s.parse().ok()
}

/// Calls the plain function and the propagate form of `name`; gives (plain, value, `std_dev`).
fn run(name: &str, a: &[f64], sd: &[f64]) -> (f64, f64, f64) {
    macro_rules! go {
        ($plain:expr, $prop:ident, $n:expr) => {{
            let mut v = [0.0_f64; $n];
            let mut s = [0.0_f64; $n];
            v.copy_from_slice(&a[..$n]);
            s.copy_from_slice(&sd[..$n]);
            let p = $prop(v, s, None).unwrap();
            ($plain.unwrap(), p.output.value, p.output.std_dev)
        }};
    }
    match name {
        "ellipk" => go!(ellipk(a[0]), ellipk_propagate, 1),
        "ellipe" => go!(ellipe(a[0]), ellipe_propagate, 1),
        "ellipf" => go!(ellipf(a[0], a[1]), ellipf_propagate, 2),
        "ellipe_incomplete" => go!(
            ellipe_incomplete(a[0], a[1]),
            ellipe_incomplete_propagate,
            2
        ),
        "ellippi" => go!(ellippi(a[0], a[1]), ellippi_propagate, 2),
        "ellippi_incomplete" => go!(
            ellippi_incomplete(a[0], a[1], a[2]),
            ellippi_incomplete_propagate,
            3
        ),
        "carlson_rf" => go!(carlson_rf(a[0], a[1], a[2]), carlson_rf_propagate, 3),
        "carlson_rd" => go!(carlson_rd(a[0], a[1], a[2]), carlson_rd_propagate, 3),
        "carlson_rc" => go!(carlson_rc(a[0], a[1]), carlson_rc_propagate, 2),
        "carlson_rj" => go!(carlson_rj(a[0], a[1], a[2], a[3]), carlson_rj_propagate, 4),
        "carlson_rg" => go!(carlson_rg(a[0], a[1], a[2]), carlson_rg_propagate, 3),
        "nome" => go!(nome(a[0]), nome_propagate, 1),
        "parameter_from_nome" => go!(
            parameter_from_nome(a[0]),
            parameter_from_nome_propagate,
            1
        ),
        other => panic!("unknown function {other}"),
    }
}

#[test]
fn reference_values_bits_and_std_dev() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    let mut names = std::collections::BTreeSet::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        if line.starts_with("jacobi_") {
            continue; // checked by tests/uncertain_jacobi.rs
        }
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 9, "{line}");
        let a: Vec<f64> = c[1..5].iter().map_while(|s| num(s)).collect();
        let g: Vec<f64> = c[5..9].iter().map_while(|s| num(s)).collect();
        assert_eq!(a.len(), g.len(), "{line}");
        let sd: Vec<f64> = [0.002, 0.004, 0.006, 0.008]
            .into_iter()
            .take(a.len())
            .collect();
        let want = a
            .iter()
            .zip(&g)
            .zip(&sd)
            .map(|((_, g), s)| (g * s) * (g * s))
            .sum::<f64>()
            .sqrt();
        let mut padded = a.clone();
        padded.resize(4, 1.0);
        let mut sdp = sd.clone();
        sdp.resize(4, 0.0);
        let (plain, value, got) = run(c[0], &padded, &sdp);
        assert_eq!(plain.to_bits(), value.to_bits(), "value bits: {line}");
        assert!(
            (got - want).abs() <= TOL * want,
            "{line}: std_dev {got} reference {want}"
        );
        names.insert(c[0].to_string());
        rows += 1;
    }
    assert!(rows >= 40);
    assert_eq!(names.len(), 13);
}
