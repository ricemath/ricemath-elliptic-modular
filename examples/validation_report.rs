//! Writes the validation report (fixture replay results) as JSON to the path in the first argument.

#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_elliptic_modular::*;
use std::fmt::Write as _;

fn line(out: &mut String, name: &str, ty: &str, r: &common::Report) {
    if !out.is_empty() {
        out.push_str(",\n");
    }
    let _ = write!(
        out,
        "  {{\"name\": \"{name}\", \"type\": \"{ty}\", \"rows\": {}, \"error_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.worst
    );
}

macro_rules! real {
    ($out:expr, $name:literal, $f:expr) => {{
        line(
            $out,
            $name,
            "f64",
            &common::replay_real::<f64, _>($name, $f),
        );
        line(
            $out,
            $name,
            "f32",
            &common::replay_real::<f32, _>($name, $f),
        );
    }};
}

macro_rules! cplx {
    ($out:expr, $name:literal, $f:expr) => {{
        line(
            $out,
            $name,
            "f64",
            &common::replay_complex::<f64, _>($name, $f),
        );
        line(
            $out,
            $name,
            "f32",
            &common::replay_complex::<f32, _>($name, $f),
        );
    }};
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: validation_report <output path>");
    let mut o = String::new();
    let o = &mut o;
    real!(o, "ellipk", |m, _| ellipk(m));
    real!(o, "ellipe", |m, _| ellipe(m));
    real!(o, "nome", |m, _| nome::nome(m));
    real!(o, "parameter_from_nome", |q, _| nome::parameter_from_nome(
        q
    ));
    real!(o, "jacobi_sn", jacobi::jacobi_sn);
    real!(o, "jacobi_cn", jacobi::jacobi_cn);
    real!(o, "jacobi_dn", jacobi::jacobi_dn);
    real!(o, "jacobi_am", jacobi::jacobi_am);
    cplx!(o, "jacobi_sn_complex", |z, m| {
        jacobi_complex::jacobi_sn_complex(z, m.re)
    });
    cplx!(o, "jacobi_cn_complex", |z, m| {
        jacobi_complex::jacobi_cn_complex(z, m.re)
    });
    cplx!(o, "jacobi_dn_complex", |z, m| {
        jacobi_complex::jacobi_dn_complex(z, m.re)
    });
    cplx!(o, "theta1", theta::theta1);
    cplx!(o, "theta2", theta::theta2);
    cplx!(o, "theta3", theta::theta3);
    cplx!(o, "theta4", theta::theta4);
    cplx!(o, "eisenstein_e4", |t, _| modular::eisenstein_e4(t));
    cplx!(o, "eisenstein_e6", |t, _| modular::eisenstein_e6(t));
    cplx!(o, "modular_discriminant", |t, _| {
        modular::modular_discriminant(t)
    });
    cplx!(o, "klein_j", |t, _| modular::klein_j(t));
    cplx!(o, "dedekind_eta", |t, _| eta::dedekind_eta(t));
    line(
        o,
        "reduce_tau",
        "f64",
        &common::replay_reduce::<f64, _>(reduce_tau),
    );
    line(
        o,
        "reduce_tau",
        "f32",
        &common::replay_reduce::<f32, _>(reduce_tau),
    );
    let json = format!("[\n{o}\n]\n");
    std::fs::write(&path, json).expect("cannot write the report");
}
