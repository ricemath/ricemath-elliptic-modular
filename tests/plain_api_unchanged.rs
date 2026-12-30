//! Pins the plain (no uncertainty) API: each public Rust signature of `src/`, each function of
//! `capi/include/ricemath_elliptic.h`, and the result bits (f64 and f32) of each public real scalar
//! function at 3 or more normal points. The data is `tests/data/plain_api.txt`.
//!
//! The test never writes the data. To write it again after a change that the owner accepted, run:
//!
//! ```text
//! cargo test --offline --test plain_api_unchanged print_pinned_data -- --ignored --nocapture \
//!   | grep '^PIN ' | sed 's/^PIN //' > tests/data/plain_api.txt
//! ```
//!
//! A new function or a new point is allowed. A changed or missing signature or result fails.
use core::fmt::Write as _;
use std::collections::BTreeSet;
use std::path::Path;

use ricemath_elliptic_modular::Float;
use ricemath_elliptic_modular::complete::{
    carlson_rc, carlson_rd, carlson_rf, carlson_rg, carlson_rj, ellipe, ellipe_incomplete, ellipf,
    ellipk, ellippi, ellippi_incomplete,
};
use ricemath_elliptic_modular::jacobi::{
    jacobi_am, jacobi_arccn, jacobi_arcdn, jacobi_arcsn, jacobi_cn, jacobi_cn_any_m, jacobi_dn,
    jacobi_dn_any_m, jacobi_epsilon, jacobi_sn, jacobi_sn_any_m, jacobi_sn_cn_dn,
    jacobi_sn_cn_dn_any_m, jacobi_zeta,
};
use ricemath_elliptic_modular::nome::{nome, parameter_from_nome};

const DATA: &str = "tests/data/plain_api.txt";

/// Bits of a float as lower-case hex.
trait Bits: Float {
    fn hex(self) -> String;
}
impl Bits for f64 {
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

/// Points (arguments as f64 literals; the f32 run casts them) of each pinned function.
const POINTS: &[(&str, &[&[f64]])] = &[
    ("ellipk", &[&[0.1], &[0.5], &[0.9]]),
    ("ellipe", &[&[0.1], &[0.5], &[0.9]]),
    ("nome", &[&[0.1], &[0.5], &[0.9]]),
    ("parameter_from_nome", &[&[0.05], &[0.2], &[0.5]]),
    ("jacobi_sn", &[&[0.3, 0.2], &[1.1, 0.7], &[2.5, 0.95]]),
    ("jacobi_cn", &[&[0.3, 0.2], &[1.1, 0.7], &[2.5, 0.95]]),
    ("jacobi_dn", &[&[0.3, 0.2], &[1.1, 0.7], &[2.5, 0.95]]),
    ("jacobi_am", &[&[0.3, 0.2], &[1.1, 0.7], &[2.5, 0.95]]),
    ("jacobi_sn_cn_dn", &[&[0.3, 0.2], &[1.1, 0.7], &[2.5, 0.95]]),
    ("jacobi_epsilon", &[&[0.3, 0.2], &[1.1, 0.7], &[2.5, 0.95]]),
    ("jacobi_zeta", &[&[0.3, 0.2], &[1.1, 0.7], &[2.5, 0.95]]),
    ("jacobi_sn_any_m", &[&[0.3, 0.2], &[1.1, -0.7], &[0.8, 1.6]]),
    ("jacobi_cn_any_m", &[&[0.3, 0.2], &[1.1, -0.7], &[0.8, 1.6]]),
    ("jacobi_dn_any_m", &[&[0.3, 0.2], &[1.1, -0.7], &[0.8, 1.6]]),
    (
        "jacobi_sn_cn_dn_any_m",
        &[&[0.3, 0.2], &[1.1, -0.7], &[0.8, 1.6]],
    ),
    ("jacobi_arcsn", &[&[0.3, 0.2], &[0.6, 0.5], &[0.9, 0.7]]),
    ("jacobi_arccn", &[&[0.3, 0.2], &[0.6, 0.5], &[0.9, 0.7]]),
    ("jacobi_arcdn", &[&[0.9, 0.3], &[0.95, 0.5], &[0.98, 0.7]]),
    (
        "carlson_rf",
        &[&[1.0, 2.0, 3.0], &[0.5, 1.5, 4.0], &[2.0, 2.5, 0.3]],
    ),
    (
        "carlson_rd",
        &[&[1.0, 2.0, 3.0], &[0.5, 1.5, 4.0], &[2.0, 2.5, 0.3]],
    ),
    (
        "carlson_rg",
        &[&[1.0, 2.0, 3.0], &[0.5, 1.5, 4.0], &[2.0, 2.5, 0.3]],
    ),
    (
        "carlson_rj",
        &[
            &[1.0, 2.0, 3.0, 4.0],
            &[0.5, 1.5, 4.0, 2.0],
            &[2.0, 2.5, 0.3, 1.0],
        ],
    ),
    ("carlson_rc", &[&[1.0, 2.0], &[0.5, 3.0], &[4.0, 0.7]]),
    ("ellipf", &[&[0.3, 0.2], &[1.0, 0.5], &[1.4, 0.9]]),
    (
        "ellipe_incomplete",
        &[&[0.3, 0.2], &[1.0, 0.5], &[1.4, 0.9]],
    ),
    ("ellippi", &[&[0.3, 0.2], &[0.5, 0.6], &[-0.4, 0.8]]),
    (
        "ellippi_incomplete",
        &[&[0.3, 0.5, 0.2], &[0.5, 1.0, 0.6], &[-0.4, 1.3, 0.8]],
    ),
];

type Res<T> = Result<T, ricemath_elliptic_modular::Error>;

fn one<T>(r: Res<T>) -> Option<Vec<T>> {
    r.ok().map(|v| vec![v])
}

fn three<T>(r: Res<(T, T, T)>) -> Option<Vec<T>> {
    r.ok().map(|(s, c, d)| vec![s, c, d])
}

/// Functions of one argument.
fn call1<T: Float>(name: &str, x: T) -> Option<Vec<T>> {
    match name {
        "ellipk" => one(ellipk(x)),
        "ellipe" => one(ellipe(x)),
        "nome" => one(nome(x)),
        "parameter_from_nome" => one(parameter_from_nome(x)),
        _ => None,
    }
}

/// Functions of two arguments.
fn call2<T: Float>(name: &str, x: T, y: T) -> Option<Vec<T>> {
    match name {
        "jacobi_sn" => one(jacobi_sn(x, y)),
        "jacobi_cn" => one(jacobi_cn(x, y)),
        "jacobi_dn" => one(jacobi_dn(x, y)),
        "jacobi_am" => one(jacobi_am(x, y)),
        "jacobi_sn_cn_dn" => three(jacobi_sn_cn_dn(x, y)),
        "jacobi_epsilon" => one(jacobi_epsilon(x, y)),
        "jacobi_zeta" => one(jacobi_zeta(x, y)),
        "jacobi_sn_any_m" => one(jacobi_sn_any_m(x, y)),
        "jacobi_cn_any_m" => one(jacobi_cn_any_m(x, y)),
        "jacobi_dn_any_m" => one(jacobi_dn_any_m(x, y)),
        "jacobi_sn_cn_dn_any_m" => three(jacobi_sn_cn_dn_any_m(x, y)),
        "jacobi_arcsn" => one(jacobi_arcsn(x, y)),
        "jacobi_arccn" => one(jacobi_arccn(x, y)),
        "jacobi_arcdn" => one(jacobi_arcdn(x, y)),
        "carlson_rc" => one(carlson_rc(x, y)),
        "ellipf" => one(ellipf(x, y)),
        "ellipe_incomplete" => one(ellipe_incomplete(x, y)),
        "ellippi" => one(ellippi(x, y)),
        _ => None,
    }
}

/// Functions of three or four arguments.
fn call3<T: Float>(name: &str, a: &[T]) -> Option<Vec<T>> {
    let (x, y, z) = (*a.first()?, *a.get(1)?, *a.get(2)?);
    match name {
        "carlson_rf" => one(carlson_rf(x, y, z)),
        "carlson_rd" => one(carlson_rd(x, y, z)),
        "carlson_rg" => one(carlson_rg(x, y, z)),
        "carlson_rj" => one(carlson_rj(x, y, z, *a.get(3)?)),
        "ellippi_incomplete" => one(ellippi_incomplete(x, y, z)),
        _ => None,
    }
}

/// Calls the function `name`; `None` when the name is unknown or the call returns an error.
fn call<T: Float>(name: &str, a: &[T]) -> Option<Vec<T>> {
    match a {
        [x] => call1(name, *x),
        [x, y] => call2(name, *x, *y),
        _ => call3(name, a),
    }
}

fn join<T: Bits>(v: &[T]) -> String {
    v.iter().map(|x| x.hex()).collect::<Vec<_>>().join(",")
}

/// One result line: `res <type> <name> <argbits> <resultbits or err>`.
fn result_line<T: Bits>(ty: &str, name: &str, args: &[f64]) -> (String, String) {
    let a: Vec<T> = args.iter().map(|&x| T::from_f64(x)).collect();
    let key = format!("res {ty} {name} {}", join(&a));
    let val = call(name, &a).map_or_else(|| "err".to_string(), |r| join(&r));
    (key, val)
}

/// Every `pub fn` signature at column 0 of `src/*.rs`, as `sig <file> <text>`.
fn signatures() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut files: Vec<_> = std::fs::read_dir("src")
        .expect("src must exist")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).expect("read source");
        let name = f.file_name().expect("name").to_string_lossy().into_owned();
        let mut lines = text.lines();
        while let Some(l) = lines.next() {
            if !l.starts_with("pub fn ") {
                continue;
            }
            let mut sig = l.to_string();
            while !sig.contains('{') && !sig.contains(';') {
                sig.push(' ');
                sig.push_str(lines.next().expect("signature ends"));
            }
            let end = sig.find(['{', ';']).expect("end");
            let norm = sig[..end].split_whitespace().collect::<Vec<_>>().join(" ");
            out.insert(format!("sig {name} {norm}"));
        }
    }
    out
}

/// Every function line of the C header, as `c <text>`.
fn c_functions() -> BTreeSet<String> {
    let text = std::fs::read_to_string("capi/include/ricemath_elliptic.h").expect("read header");
    text.lines()
        .filter(|l| {
            l.starts_with("int32_t rm_elliptic_") || l.contains(" rm_elliptic_") && l.contains('(')
        })
        .filter(|l| !l.starts_with("typedef") && !l.starts_with('#') && !l.starts_with("/*"))
        .map(|l| format!("c {}", l.split_whitespace().collect::<Vec<_>>().join(" ")))
        .collect()
}

/// The current value of every pinned line: key to value (signatures and C lines have value `-`).
fn current() -> std::collections::BTreeMap<String, String> {
    let mut m = std::collections::BTreeMap::new();
    for s in signatures().into_iter().chain(c_functions()) {
        m.insert(s, "-".to_string());
    }
    for (name, pts) in POINTS {
        for p in *pts {
            for (k, v) in [
                result_line::<f64>("f64", name, p),
                result_line::<f32>("f32", name, p),
            ] {
                m.insert(k, v);
            }
        }
    }
    m
}

/// Problems of `pinned` (text of the data file) against `now`.
fn compare(pinned: &str, now: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    for line in pinned
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        // A result line ends with ` = <value>`; a signature or C line has no value.
        let (key, val) = line.rsplit_once(" = ").unwrap_or((line, "-"));
        match now.get(key) {
            None => problems.push(format!("missing or changed: {key}")),
            Some(v) if v != val => problems.push(format!("result changed: {key}: {val} -> {v}")),
            Some(_) => {}
        }
    }
    problems
}

fn render(now: &std::collections::BTreeMap<String, String>) -> String {
    let mut s = String::from(
        "# Pinned plain API. Written by the command in tests/plain_api_unchanged.rs.\n",
    );
    for (k, v) in now {
        if v == "-" {
            writeln!(s, "{k}").expect("string write");
        } else {
            writeln!(s, "{k} = {v}").expect("string write");
        }
    }
    s
}

#[test]
fn plain_api_is_unchanged() {
    let pinned = std::fs::read_to_string(Path::new(DATA)).expect("tests/data/plain_api.txt");
    let problems = compare(&pinned, &current());
    assert!(
        problems.is_empty(),
        "plain API changed:\n{}",
        problems.join("\n")
    );
}

#[test]
fn data_pins_enough() {
    let pinned = std::fs::read_to_string(Path::new(DATA)).expect("tests/data/plain_api.txt");
    let count = |p: &str| pinned.lines().filter(|l| l.starts_with(p)).count();
    assert!(count("sig ") >= 40, "signatures pinned");
    assert!(
        count("c rm_elliptic_") + count("c int32_t") >= 50,
        "C functions pinned"
    );
    assert!(count("res f64 ") >= 3 * POINTS.len());
    assert!(count("res f32 ") >= 3 * POINTS.len());
}

#[test]
fn a_changed_result_signature_or_missing_function_fails() {
    let now = current();
    let text = render(&now);
    assert_eq!(compare(&text, &now).len(), 0);
    // Flip one result bit.
    let line = text
        .lines()
        .find(|l| l.starts_with("res f64 ellipk"))
        .expect("ellipk line");
    let (head, val) = line.rsplit_once(" = ").expect("value");
    let last = val.pop_last_digit();
    let bad = text.replace(line, &format!("{head} = {last}"));
    assert_eq!(compare(&bad, &now).len(), 1);
    // Change a signature.
    let sig = text
        .lines()
        .find(|l| l.starts_with("sig complete.rs pub fn ellipk"))
        .expect("sig");
    let bad = text.replace(sig, &sig.replace("m: T", "m: f64"));
    assert_eq!(compare(&bad, &now).len(), 1);
    // Pin a function that does not exist.
    let bad = format!("{text}c int32_t rm_elliptic_gone(double m);\n");
    assert_eq!(compare(&bad, &now).len(), 1);
    // A new function is allowed.
    let mut more = now.clone();
    more.insert("sig new.rs pub fn extra()".into(), "-".into());
    assert_eq!(compare(&text, &more).len(), 0);
}

trait PopLast {
    fn pop_last_digit(&self) -> String;
}
impl PopLast for &str {
    fn pop_last_digit(&self) -> String {
        let mut s = (*self).to_string();
        let c = s.pop().expect("nonempty");
        s.push(if c == '0' { '1' } else { '0' });
        s
    }
}

/// Prints the data (see the command in the header of this file).
#[test]
#[ignore = "prints the data for the command in the header; writes nothing"]
fn print_pinned_data() {
    for l in render(&current()).lines() {
        println!("PIN {l}");
    }
}

// Names of public functions that this file does not pin by result bits. The reason is the place that checks them.
// not here: abs: a method of Complex; checked by the unit tests in src/complex.rs
// not here: add: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: arg: a method of Complex; checked by the unit tests in src/complex.rs
// not here: automorphy_factor: a method of the result of reduce_tau; checked by tests/modular_group.rs
// not here: check_correlation: a helper of the uncertainty code; checked in tests/uncertain_core.rs
// not here: coefficients: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: conj: a method of Complex; checked by the unit tests in src/complex.rs
// not here: curve_add: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_discriminant: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_double: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_is_on_curve: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_is_prime: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_j_invariant: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_j_invariant_fraction: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_neg: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_point_count: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_point_count_bsgs: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_point_count_legendre: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_point_count_work_len: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: curve_scalar_mul: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: dedekind_eta: complex result: checked against oracle fixtures in tests/eta.rs
// not here: discriminant: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: eisenstein_e2: complex result: checked against oracle fixtures in tests/eta.rs
// not here: eisenstein_e4: complex result: checked against oracle fixtures in tests/modular.rs
// not here: eisenstein_e6: complex result: checked against oracle fixtures in tests/modular.rs
// not here: error_kind: gives a text or a constant, no result bits to pin
// not here: error_kind_name: gives a text or a constant, no result bits to pin
// not here: euler_factor: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: exp: a method of Complex; checked by the unit tests in src/complex.rs
// not here: frobenius_trace: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: from_real: a method of Complex; checked by the unit tests in src/complex.rs
// not here: i: a method of Complex; checked by the unit tests in src/complex.rs
// not here: is_finite: a method of Complex; checked by the unit tests in src/complex.rs
// not here: is_on_curve: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: j_invariant: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: j_invariant_fraction: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: jacobi_cn_complex: complex result: checked against oracle fixtures in tests/jacobi_complex.rs
// not here: jacobi_dn_complex: complex result: checked against oracle fixtures in tests/jacobi_complex.rs
// not here: jacobi_sn_cn_dn_complex: complex result: checked against oracle fixtures in tests/jacobi_complex.rs
// not here: jacobi_sn_complex: complex result: checked against oracle fixtures in tests/jacobi_complex.rs
// not here: klein_j: complex result: checked against oracle fixtures in tests/modular.rs
// not here: l_coefficients: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: l_series: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: l_value_at_1: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: ln: a method of Complex; checked by the unit tests in src/complex.rs
// not here: modular_discriminant: complex result: checked against oracle fixtures in tests/modular.rs
// not here: modulus: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: near_limit: a helper of the uncertainty code; checked in tests/uncertain_core.rs
// not here: neg: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: norm_sqr: a method of Complex; checked by the unit tests in src/complex.rs
// not here: note_text: gives a text or a constant, no result bits to pin
// not here: point_count: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: point_count_bsgs: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: point_count_legendre: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: point_count_work_len: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: propagate_std_dev: a helper of the uncertainty code; checked in tests/uncertain_core.rs
// not here: reduce_max_steps: gives a text or a constant, no result bits to pin
// not here: reduce_tau: complex result: checked against oracle fixtures in tests/modular.rs
// not here: require_slope: a helper of the uncertainty code; checked in tests/uncertain_core.rs
// not here: round_once: a helper of the uncertainty code; checked in tests/uncertain_core.rs
// not here: sato_tate_angle: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: scalar_mul: integer function: exact whole numbers, compared bit for bit in tests/curve.rs
// not here: scale: a method of Complex; checked by the unit tests in src/complex.rs
// not here: seam: a helper of the uncertainty code; checked in tests/uncertain_core.rs
// not here: sqrt: a method of Complex; checked by the unit tests in src/complex.rs
// not here: theta1: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta1_prime: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta1_tau: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta2: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta2_prime: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta2_tau: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta3: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta3_prime: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta3_tau: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta4: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta4_prime: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta4_tau: complex result: checked against oracle fixtures in tests/theta.rs
// not here: theta_q_max: gives a text or a constant, no result bits to pin
// not here: theta_tau: complex result: checked against oracle fixtures in tests/theta.rs
// not here: version: gives a text or a constant, no result bits to pin
// not here: weierstrass_g2: complex result: checked against oracle fixtures in tests/modular.rs
// not here: weierstrass_g3: complex result: checked against oracle fixtures in tests/modular.rs
// not here: weierstrass_p: complex result: checked against oracle fixtures in tests/modular.rs
// not here: weierstrass_p_prime: complex result: checked against oracle fixtures in tests/modular.rs
// not here: weierstrass_sigma: complex result: checked against oracle fixtures in tests/modular.rs
// not here: weierstrass_zeta: complex result: checked against oracle fixtures in tests/eta.rs
// not here: zero: a method of Complex; checked by the unit tests in src/complex.rs

#[test]
fn libm_version_is_exact() {
    let text =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .unwrap();
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be pinned to =0.2.16: {line}"
    );
}
