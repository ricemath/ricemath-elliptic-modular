//! Writes the validation report (fixture replay results) as JSON to the path in the first argument.

#[path = "../tests/common/mod.rs"]
pub mod common;

use core::fmt::Write as _;
use ricemath_elliptic_modular::complete::{
    carlson_rc, carlson_rd, carlson_rf, carlson_rg, carlson_rj, ellipe_incomplete, ellipf, ellippi,
    ellippi_incomplete,
};
use ricemath_elliptic_modular::eta::eisenstein_e2;
use ricemath_elliptic_modular::jacobi::{
    jacobi_arccn, jacobi_arcdn, jacobi_arcsn, jacobi_cn_any_m, jacobi_dn_any_m, jacobi_epsilon,
    jacobi_sn_any_m, jacobi_sn_cn_dn_any_m, jacobi_zeta,
};
use ricemath_elliptic_modular::modular::{
    weierstrass_g2, weierstrass_g3, weierstrass_p, weierstrass_p_prime, weierstrass_sigma,
    weierstrass_zeta,
};
use ricemath_elliptic_modular::theta::{
    theta_tau, theta1_prime, theta2_prime, theta3_prime, theta4_prime,
};
use ricemath_elliptic_modular::{
    Complex, Error, Float, dedekind_eta, eisenstein_e4, eisenstein_e6, ellipe, ellipk, jacobi_am,
    jacobi_cn, jacobi_cn_complex, jacobi_dn, jacobi_dn_complex, jacobi_sn, jacobi_sn_cn_dn,
    jacobi_sn_cn_dn_complex, jacobi_sn_complex, klein_j, modular_discriminant, nome,
    parameter_from_nome, reduce_tau, theta1, theta2, theta3, theta4,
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

/// One result group of a data row: the columns of the value (and its imaginary part), the scale
/// and the factor `k` (the bound of the row is `k * eps * scale`).
#[derive(Clone, Copy)]
struct Group {
    value: usize,
    imag: Option<usize>,
    scale: usize,
    k: usize,
}

/// A real value with the columns `value`, `value + 1` (scale) and `value + 2` (k).
const fn real_group(value: usize) -> Group {
    Group {
        value,
        imag: None,
        scale: value + 1,
        k: value + 2,
    }
}

/// A complex value with the columns `value`, `value + 1` (imaginary part), `value + 2`, `value + 3`.
const fn complex_group(value: usize) -> Group {
    Group {
        value,
        imag: Some(value + 1),
        scale: value + 2,
        k: value + 3,
    }
}

/// The layout of a data file in `tests/data/`.
struct Layout {
    /// The first field of the rows of the function.
    key: &'static str,
    /// The columns of the inputs.
    inputs: &'static [usize],
    /// The column of the status, and the text of a row with a value.
    status: usize,
    ok: &'static str,
    /// One group for each result of the closure.
    groups: Vec<Group>,
}

/// Replays the rows of `layout.key` in `text` through `f` (one result for each group). A row
/// with a value must give values within `k * eps * scale`; any other row must give an error
/// for every result. A wrong row stops the report with the row text.
fn replay_data<T: Float, F: Fn(&[T]) -> Vec<Result<(f64, f64), Error>>>(
    text: &str,
    layout: &Layout,
    f: F,
) -> common::Report {
    let eps = T::EPSILON.to_f64();
    let mut report = common::Report::default();
    for row in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let c: Vec<&str> = row.split('\t').collect();
        if c[0] != layout.key {
            continue;
        }
        let inputs: Vec<T> = layout
            .inputs
            .iter()
            .map(|&i| T::from_f64(common::num(c[i])))
            .collect();
        let results = f(&inputs);
        report.rows += 1;
        if c[layout.status] != layout.ok {
            report.error_rows += 1;
            assert!(results.iter().all(Result::is_err), "{row}: {results:?}");
            continue;
        }
        for (g, result) in layout.groups.iter().zip(results) {
            let (re, im) = result.unwrap_or_else(|e| panic!("{row}: {e:?}"));
            let o = common::num(c[g.value]);
            let o_im = g.imag.map_or(0.0, |i| common::num(c[i]));
            let unit = eps * common::num(c[g.scale]);
            let err = (re - o).hypot(im - o_im);
            if unit > 0.0 {
                report.worst = report.worst.max(err / unit);
            }
            assert!(
                err <= common::num(c[g.k]) * unit,
                "{row}: got ({re:e}, {im:e}), error {err:e}"
            );
        }
    }
    assert!(report.rows > 0, "no rows of {}", layout.key);
    report
}

/// Two entries (`f64` and `f32`) from a data file `tests/data/<base>.tsv` and its `_f32` twin.
macro_rules! data {
    ($out:expr, $name:literal, $base:literal, $layout:expr, $f:expr) => {{
        line(
            $out,
            $name,
            "f64",
            &replay_data::<f64, _>(
                include_str!(concat!("../tests/data/", $base, ".tsv")),
                &$layout,
                $f,
            ),
        );
        line(
            $out,
            $name,
            "f32",
            &replay_data::<f32, _>(
                include_str!(concat!("../tests/data/", $base, "_f32.tsv")),
                &$layout,
                $f,
            ),
        );
    }};
}

/// The real result of a function as `(value, 0)`.
fn re<T: Float>(r: Result<T, Error>) -> Result<(f64, f64), Error> {
    r.map(|v| (v.to_f64(), 0.0))
}

/// The complex result of a function as `(re, im)`.
fn cx<T: Float>(r: Result<Complex<T>, Error>) -> Result<(f64, f64), Error> {
    r.map(|v| (v.re.to_f64(), v.im.to_f64()))
}

/// The largest error of two reports of the same rows (a function of three results).
fn merge(a: common::Report, b: common::Report, c: common::Report) -> common::Report {
    common::Report {
        worst: a.worst.max(b.worst).max(c.worst),
        ..a
    }
}

/// `jacobi_sn_cn_dn` against the rows of `jacobi_sn`, `jacobi_cn` and `jacobi_dn`.
fn triple_real<T: Float>() -> common::Report {
    let part = |name: &str, i: usize| {
        common::replay_real::<T, _>(name, move |u, m| {
            jacobi_sn_cn_dn(u, m).map(|t| [t.0, t.1, t.2][i])
        })
    };
    merge(
        part("jacobi_sn", 0),
        part("jacobi_cn", 1),
        part("jacobi_dn", 2),
    )
}

/// `jacobi_sn_cn_dn_complex` against the rows of `jacobi_sn_complex`, `jacobi_cn_complex` and
/// `jacobi_dn_complex`.
fn triple_complex<T: Float>() -> common::Report {
    let part = |name: &str, i: usize| {
        common::replay_complex::<T, _>(name, move |z, m| {
            jacobi_sn_cn_dn_complex(z, m.re).map(|t| [t.0, t.1, t.2][i])
        })
    };
    merge(
        part("jacobi_sn_complex", 0),
        part("jacobi_cn_complex", 1),
        part("jacobi_dn_complex", 2),
    )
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
    line(o, "jacobi_sn_cn_dn", "f64", &triple_real::<f64>());
    line(o, "jacobi_sn_cn_dn", "f32", &triple_real::<f32>());
    line(
        o,
        "jacobi_sn_cn_dn_complex",
        "f64",
        &triple_complex::<f64>(),
    );
    line(
        o,
        "jacobi_sn_cn_dn_complex",
        "f32",
        &triple_complex::<f32>(),
    );
    entries_from_data_files(o);
    let json = format!("[\n{o}\n]\n");
    std::fs::write(&path, json)?;
    Ok(())
}

/// The entries of the functions that have their own data file in `tests/data/`.
fn entries_from_data_files(o: &mut String) {
    let inc = |key| Layout {
        key,
        inputs: &[1, 2, 3],
        status: 4,
        ok: "ok",
        groups: vec![real_group(5)],
    };
    data!(o, "carlson_rf", "incomplete", inc("carlson_rf"), |x| vec![
        re(carlson_rf(x[0], x[1], x[2]))
    ]);
    data!(o, "carlson_rd", "incomplete", inc("carlson_rd"), |x| vec![
        re(carlson_rd(x[0], x[1], x[2]))
    ]);
    data!(o, "carlson_rc", "incomplete", inc("carlson_rc"), |x| vec![
        re(carlson_rc(x[0], x[1]))
    ]);
    data!(o, "ellipf", "incomplete", inc("ellipf"), |x| vec![re(
        ellipf(x[0], x[1])
    )]);
    data!(
        o,
        "ellipe_incomplete",
        "incomplete",
        inc("ellipe_incomplete"),
        |x| vec![re(ellipe_incomplete(x[0], x[1]))]
    );
    let third = |key| Layout {
        key,
        inputs: &[1, 2, 3, 4],
        status: 5,
        ok: "ok",
        groups: vec![real_group(6)],
    };
    data!(
        o,
        "carlson_rj",
        "third_kind",
        third("carlson_rj"),
        |x| vec![re(carlson_rj(x[0], x[1], x[2], x[3]))]
    );
    data!(
        o,
        "carlson_rg",
        "third_kind",
        third("carlson_rg"),
        |x| vec![re(carlson_rg(x[0], x[1], x[2]))]
    );
    data!(o, "ellippi", "third_kind", third("ellippi"), |x| vec![re(
        ellippi(x[0], x[1])
    )]);
    data!(
        o,
        "ellippi_incomplete",
        "third_kind",
        third("ellippi_incomplete"),
        |x| vec![re(ellippi_incomplete(x[0], x[1], x[2]))]
    );
    let inv = |key| Layout {
        key,
        inputs: &[1, 2],
        status: 3,
        ok: "ok",
        groups: vec![real_group(4)],
    };
    data!(
        o,
        "jacobi_arcsn",
        "jacobi_inverse",
        inv("jacobi_arcsn"),
        |x| vec![re(jacobi_arcsn(x[0], x[1]))]
    );
    data!(
        o,
        "jacobi_arccn",
        "jacobi_inverse",
        inv("jacobi_arccn"),
        |x| vec![re(jacobi_arccn(x[0], x[1]))]
    );
    data!(
        o,
        "jacobi_arcdn",
        "jacobi_inverse",
        inv("jacobi_arcdn"),
        |x| vec![re(jacobi_arcdn(x[0], x[1]))]
    );
    data!(
        o,
        "jacobi_epsilon",
        "jacobi_inverse",
        inv("jacobi_epsilon"),
        |x| vec![re(jacobi_epsilon(x[0], x[1]))]
    );
    data!(
        o,
        "jacobi_zeta",
        "jacobi_inverse",
        inv("jacobi_zeta"),
        |x| vec![re(jacobi_zeta(x[0], x[1]))]
    );
    let any = |groups| Layout {
        key: "jacobi_sn_any_m",
        inputs: &[1, 2],
        status: 12,
        ok: "-",
        groups,
    };
    data!(
        o,
        "jacobi_sn_any_m",
        "jacobi_any_m",
        any(vec![real_group(3)]),
        |x| vec![re(jacobi_sn_any_m(x[0], x[1]))]
    );
    data!(
        o,
        "jacobi_cn_any_m",
        "jacobi_any_m",
        any(vec![real_group(6)]),
        |x| vec![re(jacobi_cn_any_m(x[0], x[1]))]
    );
    data!(
        o,
        "jacobi_dn_any_m",
        "jacobi_any_m",
        any(vec![real_group(9)]),
        |x| vec![re(jacobi_dn_any_m(x[0], x[1]))]
    );
    data!(
        o,
        "jacobi_sn_cn_dn_any_m",
        "jacobi_any_m",
        any(vec![real_group(3), real_group(6), real_group(9)]),
        |x| match jacobi_sn_cn_dn_any_m(x[0], x[1]) {
            Ok(t) => vec![
                Ok((t.0.to_f64(), 0.0)),
                Ok((t.1.to_f64(), 0.0)),
                Ok((t.2.to_f64(), 0.0))
            ],
            Err(e) => vec![Err(e); 3],
        }
    );
    let e2 = Layout {
        key: "eisenstein_e2",
        inputs: &[1, 2],
        status: 10,
        ok: "-",
        groups: vec![complex_group(5)],
    };
    data!(o, "eisenstein_e2", "e2", e2, |x| vec![cx(eisenstein_e2(
        Complex::new(x[0], x[1])
    ))]);
    let wp = |key, groups| Layout {
        key,
        inputs: &[1, 2, 3, 4],
        status: 5,
        ok: "ok",
        groups,
    };
    data!(
        o,
        "weierstrass_g2",
        "weierstrass",
        wp("weierstrass_g2", vec![complex_group(6)]),
        |x| vec![cx(weierstrass_g2(Complex::new(x[2], x[3])))]
    );
    data!(
        o,
        "weierstrass_g3",
        "weierstrass",
        wp("weierstrass_g2", vec![complex_group(10)]),
        |x| vec![cx(weierstrass_g3(Complex::new(x[2], x[3])))]
    );
    data!(
        o,
        "weierstrass_p",
        "weierstrass",
        wp("weierstrass_p", vec![complex_group(6)]),
        |x| vec![cx(weierstrass_p(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    data!(
        o,
        "weierstrass_p_prime",
        "weierstrass",
        wp("weierstrass_p", vec![complex_group(10)]),
        |x| vec![cx(weierstrass_p_prime(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    let wz = |groups| Layout {
        key: "weierstrass_zeta",
        inputs: &[1, 2, 3, 4],
        status: 5,
        ok: "ok",
        groups,
    };
    data!(
        o,
        "weierstrass_zeta",
        "weierstrass_zeta",
        wz(vec![complex_group(6)]),
        |x| vec![cx(weierstrass_zeta(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    data!(
        o,
        "weierstrass_sigma",
        "weierstrass_zeta",
        wz(vec![complex_group(12)]),
        |x| vec![cx(weierstrass_sigma(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    let tp = |groups| Layout {
        key: "theta1_prime",
        inputs: &[1, 2, 3, 4],
        status: 5,
        ok: "ok",
        groups,
    };
    data!(
        o,
        "theta1_prime",
        "theta_prime",
        tp(vec![complex_group(6)]),
        |x| vec![cx(theta1_prime(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    data!(
        o,
        "theta2_prime",
        "theta_prime",
        tp(vec![complex_group(10)]),
        |x| vec![cx(theta2_prime(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    data!(
        o,
        "theta3_prime",
        "theta_prime",
        tp(vec![complex_group(14)]),
        |x| vec![cx(theta3_prime(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    data!(
        o,
        "theta4_prime",
        "theta_prime",
        tp(vec![complex_group(18)]),
        |x| vec![cx(theta4_prime(
            Complex::new(x[0], x[1]),
            Complex::new(x[2], x[3])
        ))]
    );
    let tt_groups = [
        complex_group(6),
        complex_group(10),
        complex_group(14),
        complex_group(18),
    ];
    let tt = Layout {
        key: "theta1_tau",
        inputs: &[1, 2, 3, 4],
        status: 5,
        ok: "ok",
        groups: tt_groups.to_vec(),
    };
    data!(o, "theta_tau", "theta_tau", tt, |x| match theta_tau(
        Complex::new(x[0], x[1]),
        Complex::new(x[2], x[3])
    ) {
        Ok(a) => a.map(|v| Ok((v.re.to_f64(), v.im.to_f64()))).to_vec(),
        Err(e) => vec![Err(e); 4],
    });
}
