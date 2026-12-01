//! Writes the validation report (fixture replay results) as JSON to the path in the first argument.

// Fixture replay intentionally panics on failed rows and reports each replay to stderr.
#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::print_stderr,
    reason = "shared test helpers validate fixture rows and panic on failures"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use ricemath_elliptic_modular::{
    dedekind_eta, eisenstein_e4, eisenstein_e6, ellipe, ellipk, jacobi_am, jacobi_cn,
    jacobi_cn_complex, jacobi_dn, jacobi_dn_complex, jacobi_sn, jacobi_sn_complex, klein_j,
    modular_discriminant, nome, parameter_from_nome, reduce_tau, theta1, theta2, theta3, theta4,
};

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

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let mut o = String::new();
    let o = &mut o;
    real!(o, "ellipk", |m, _| ellipk(m));
    real!(o, "ellipe", |m, _| ellipe(m));
    real!(o, "nome", |m, _| nome(m));
    real!(o, "parameter_from_nome", |q, _| parameter_from_nome(q));
    real!(o, "jacobi_sn", jacobi_sn);
    real!(o, "jacobi_cn", jacobi_cn);
    real!(o, "jacobi_dn", jacobi_dn);
    real!(o, "jacobi_am", jacobi_am);
    cplx!(o, "jacobi_sn_complex", |z, m| {
        jacobi_sn_complex(z, m.re)
    });
    cplx!(o, "jacobi_cn_complex", |z, m| {
        jacobi_cn_complex(z, m.re)
    });
    cplx!(o, "jacobi_dn_complex", |z, m| {
        jacobi_dn_complex(z, m.re)
    });
    cplx!(o, "theta1", theta1);
    cplx!(o, "theta2", theta2);
    cplx!(o, "theta3", theta3);
    cplx!(o, "theta4", theta4);
    cplx!(o, "eisenstein_e4", |t, _| eisenstein_e4(t));
    cplx!(o, "eisenstein_e6", |t, _| eisenstein_e6(t));
    cplx!(o, "modular_discriminant", |t, _| {
        modular_discriminant(t)
    });
    cplx!(o, "klein_j", |t, _| klein_j(t));
    cplx!(o, "dedekind_eta", |t, _| dedekind_eta(t));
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
    std::fs::write(&path, json)?;
    Ok(())
}
