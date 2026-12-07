//! Replay the scoped fixtures through C, comparing bits, independent codes and details.
#![cfg(test)]
use core::ptr;
use ricemath_elliptic_modular::{self as core_api, Complex, Error, Float};
use ricemath_elliptic_modular_capi::*;
fn arg<T: Float>(text: &str) -> T {
    T::from_f64(if text == "-" { "0" } else { text }.parse().unwrap())
}
fn label(error: &Error) -> Option<String> {
    Some(match error {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::Unsupported { name, .. } => format!("Unsupported:{name}"),
        Error::NoValue { .. } => "NoValue".into(),
        Error::NoConvergence { .. } => "NoConvergence".into(),
        _ => return None,
    })
}
fn code(status: &str, positions: &[(&str, Option<i32>)]) -> i32 {
    match status {
        "-" => 0,
        "NoValue" => 3,
        "NoConvergence" => 4,
        _ => {
            let (kind, name) = status.split_once(':').unwrap();
            let Some((_, position)) = positions.iter().find(|(n, _)| *n == name) else {
                return -1;
            };
            let kind = match kind {
                "InvalidInput" => 1,
                "Unsupported" => 2,
                _ => panic!("unknown kind"),
            };
            kind + position.map_or(0, |p| 256 * (p + 1))
        }
    }
}
fn detail(value: i32) -> RmEllipticErrorDetail {
    RmEllipticErrorDetail {
        code: value,
        set: value.unsigned_abs(),
        expected: u64::from(value.unsigned_abs()),
        found: u64::from(value.unsigned_abs()),
        index: u64::from(value.unsigned_abs()),
        expected_value: f64::from(value),
        found_value: f64::from(value),
        field: [core::ffi::c_char::try_from(value).unwrap(); 32],
        reason: [core::ffi::c_char::try_from(value).unwrap(); 128],
    }
}
struct Row<'a> {
    file: &'a str,
    name: &'a str,
    fields: Vec<&'a str>,
    status: &'a str,
}
impl<'a> Row<'a> {
    fn new(file: &'a str, name: &'a str, fields: Vec<&'a str>, status: &'a str) -> Self {
        Self {
            file,
            name,
            fields,
            status,
        }
    }
}
#[derive(Default)]
struct Report {
    failures: Vec<String>,
    skipped: usize,
}
impl Report {
    fn ok(&mut self, row: &Row<'_>, ok: bool, why: &str) {
        if !ok {
            self.failures
                .push(format!("{} {} {:?}: {why}", row.file, row.name, row.fields));
        }
    }
    fn check<O: Copy + Parts>(
        &mut self,
        row: &Row<'_>,
        rule: (&[&str], &[(&str, Option<i32>)]),
        core: Result<Vec<u64>, Error>,
        call: impl Fn(*mut O, *mut RmEllipticErrorDetail) -> i32,
    ) {
        let marker = O::marker();
        let (expected, expected_detail, output) = match core {
            Ok(parts) => {
                self.ok(row, row.status == "-", "core succeeded on error row");
                (0, detail(0), parts)
            }
            Err(error) => {
                let Some(name) = label(&error) else {
                    self.skipped += 1;
                    return;
                };
                self.ok(row, name == row.status, "core error variant/name differs");
                let expected = code(row.status, rule.1);
                self.ok(row, expected >= 0, "changed fixture error name");
                (expected, fault_of(&error, rule.0).detail(), marker.parts())
            }
        };
        let mut out = marker;
        let mut d = detail(99);
        let got = call(&raw mut out, &raw mut d);
        self.ok(row, got == expected, "C return code differs");
        self.ok(row, out.parts() == output, "C output bits/marker differ");
        self.ok(row, d == expected_detail, "C detail differs");
        self.ok(
            row,
            d.expected_value.to_bits() == expected_detail.expected_value.to_bits()
                && d.found_value.to_bits() == expected_detail.found_value.to_bits(),
            "detail float bits differ",
        );
        if expected != 0 {
            out = marker;
            let got = call(&raw mut out, ptr::null_mut());
            self.ok(row, got == expected, "null-detail code differs");
            self.ok(row, out.parts() == output, "null detail marker changed");
        }
    }
    fn finish(&self) {
        let failures: Vec<_> = self.failures.iter().take(20).cloned().collect();
        let message = failures.join("\n");
        assert_eq!(self.failures.len(), 0, "differences:\n{message}");
    }
}
trait Parts: Sized {
    fn parts(self) -> Vec<u64>;
    fn marker() -> Self {
        panic!("no C marker for this type")
    }
}
macro_rules! scalar {
    ($($t:ty),+) => {$(
        impl Parts for $t {
            fn parts(self) -> Vec<u64> { vec![u64::from(self.to_bits())] }
            fn marker() -> Self { 123.0 }
        }
    )+};
}
scalar!(f64, f32);
macro_rules! layouts {
    ($($ty:ty => |$v:ident| $bits:expr; $marker:expr;)+) => {$(
        impl<T: Float + Parts> Parts for $ty {
            fn parts(self) -> Vec<u64> { let $v = self; $bits }
            fn marker() -> Self { $marker }
        }
    )+};
}
layouts! {
    RmEllipticComplex<T> => |v| [v.re.parts(), v.im.parts()].concat(); Self { re: T::marker(), im: T::from_f64(456.0) };
    RmEllipticSnCnDn<T> => |v| [v.sn.parts(), v.cn.parts(), v.dn.parts()].concat(); Self { sn: T::marker(), cn: T::from_f64(456.0), dn: T::from_f64(789.0) };
    RmEllipticSnCnDnComplex<T> => |v| [v.sn.parts(), v.cn.parts(), v.dn.parts()].concat(); Self { sn: Parts::marker(), cn: Parts::marker(), dn: Parts::marker() };
    RmEllipticReduced<T> => |v| [v.tau.parts(), matrix(v.a, v.b, v.c, v.d, v.eta_root)].concat(); Self { tau: Parts::marker(), a: 12, b: 34, c: 56, d: 78, eta_root: 99 };
    Complex<T> => |v| [v.re.parts(), v.im.parts()].concat(); Self::new(T::marker(), T::marker());
    core_api::Reduced<T> => |v| [v.tau.parts(), matrix(v.a, v.b, v.c, v.d, v.eta_root)].concat(); Self { tau: Parts::marker(), a: 12, b: 34, c: 56, d: 78, eta_root: 99 };
}
impl<T: Parts> Parts for (T, T, T) {
    fn parts(self) -> Vec<u64> {
        [self.0.parts(), self.1.parts(), self.2.parts()].concat()
    }
}
fn matrix(a: i64, b: i64, c: i64, d: i64, root: u8) -> Vec<u64> {
    [a, b, c, d]
        .map(|v| u64::from_ne_bytes(v.to_ne_bytes()))
        .into_iter()
        .chain([u64::from(root)])
        .collect()
}
macro_rules! input {
    (a, $r:ident, $t:ty) => {
        arg::<$t>($r.fields[1])
    };
    (b, $r:ident, $t:ty) => {
        arg::<$t>($r.fields[3])
    };
    (z, $r:ident, $t:ty) => {
        Complex::new(arg::<$t>($r.fields[1]), arg::<$t>($r.fields[2]))
    };
    (q, $r:ident, $t:ty) => {
        Complex::new(arg::<$t>($r.fields[3]), arg::<$t>($r.fields[4]))
    };
}
macro_rules! dispatch {
    ($row:ident, $report:ident, $t:ty, $path:path, $c:ident, $kind:ident,
     [$($input:ident),+], [$($param:literal),+], [$($name:literal: $pos:expr),+]) => {{
        let captured = core::cell::Cell::new(None);
        let result = $path($(input!($input, $row, $t)),+).map(Parts::parts);
        $report.check($row, (&[$($param,)+ "out"], &[$(($name, $pos)),+]), result,
            |out, d| {
                // SAFETY: The helper supplies distinct live aligned output/detail, or null detail.
                let code = unsafe { $c($(input!($input, $row, $t).into()),+, out, d) };
                // SAFETY: out points to the initialized marker supplied by the helper.
                if code == 0 { captured.set(Some(unsafe { out.read() })); }
                code
            });
        after!($kind, captured, $row, $report);
    }};
}
macro_rules! suite {
    ($($name:ident: $path:path, $c64:ident, $c32:ident, $kind:ident,
       [$($input:ident),+], [$($param:literal),+], [$($field:literal: $pos:expr),+], $counts:expr;)+) => {
        suite!(@one f64_replay, f64, 0, "values.tsv", "reduce.tsv", "weierstrass.tsv", "e2.tsv", rm_elliptic_automorphy_factor,
            $($name: $path, $c64, $kind, [$($input),+], [$($param),+], [$($field: $pos),+], $counts;)+);
        suite!(@one f32_replay, f32, 2, "values_f32.tsv", "reduce_f32.tsv", "weierstrass_f32.tsv", "e2_f32.tsv", rm_elliptic_automorphy_factor_f32,
            $($name: $path, $c32, $kind, [$($input),+], [$($param),+], [$($field: $pos),+], $counts;)+);
    };
    (@one $test:ident, $t:ty, $offset:expr, $values:literal, $reduce:literal, $weier:literal, $e2:literal, $auto:ident,
     $($name:ident: $path:path, $c:ident, $kind:ident, [$($input:ident),+],
       [$($param:literal),+], [$($field:literal: $pos:expr),+], $counts:expr;)+) => {
        mod $test {
            use super::*;
            fn run(row: &Row<'_>, report: &mut Report) -> bool {
                match row.name {
                    $(stringify!($name) => dispatch!(row, report, $t, $path, $c, $kind,
                        [$($input),+], [$($param),+], [$($field: $pos),+]),)+
                    _ => return false,
                }
                true
            }
            fn automorphy(row: &Row<'_>, report: &mut Report, reduced: RmEllipticReduced<$t>) {
                let tau = input!(z, row, $t);
                let expected = core_api::reduce_tau(tau).unwrap().automorphy_factor(tau);
                let row = Row::new(row.file, "automorphy_factor", row.fields.clone(), "-");
                report.check(&row, (&["r", "tau", "out"], &[]), Ok(expected.parts()),
                    |out, d| {
                        // SAFETY: reduced is live; output/detail are distinct, writable or null detail.
                        unsafe { $auto(&raw const reduced, tau.into(), out, d) }
                    });
            }
            #[test]
            fn replay_all_fixtures() {
                let start = std::time::Instant::now();
                let mut report = Report::default();
                let minima = [$( (stringify!($name), $counts) ),+];
                replay_values(include_str!(concat!("../../tests/fixtures/", $values)), $values,
                    &minima, $offset, run, &mut report);
                replay_weier(include_str!(concat!("../../tests/data/", $weier)), $weier, run, &mut report);
                replay_e2(include_str!(concat!("../../tests/data/", $e2)), $e2, run, &mut report);
                replay_reduce(include_str!(concat!("../../tests/fixtures/", $reduce)), $reduce, run, &mut report);
                println!("{}: {} skipped; {:.3} seconds", stringify!($test), report.skipped, start.elapsed().as_secs_f64());
                report.finish();
            }
        }
    };
}
fn lines(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.split('\t').collect())
}
type Runner = fn(&Row<'_>, &mut Report) -> bool;
fn replay_values(
    text: &str,
    file: &str,
    minima: &[(&str, [usize; 4])],
    offset: usize,
    run: Runner,
    report: &mut Report,
) {
    let mut rows = lines(text);
    let header = rows.next().unwrap();
    let error = header.iter().position(|s| *s == "error").unwrap();
    assert_eq!(&header[..5], ["function", "a", "a_im", "b", "b_im"]);
    let mut counts = std::collections::BTreeMap::<&str, [usize; 2]>::new();
    for fields in rows {
        let row = Row::new(file, fields[0], fields[..5].to_vec(), fields[error]);
        if !known_status(row.status) || !run(&row, report) {
            report.skipped += 1;
            continue;
        }
        let count = counts.entry(row.name).or_default();
        count[0] += 1;
        count[1] += usize::from(row.status != "-");
        let triple = match row.name {
            "jacobi_sn" => Some("jacobi_sn_cn_dn"),
            "jacobi_sn_complex" => Some("jacobi_sn_cn_dn_complex"),
            _ => None,
        };
        if let Some(name) = triple {
            run(&Row { name, ..row }, report);
        }
    }
    let totals = counts.values();
    let sum = totals.fold([0, 0], |a, b| [a[0] + b[0], a[1] + b[1]]);
    println!("{file}: {} rows ({} errors)", sum[0], sum[1]);
    for &(name, minimum) in minima.iter().filter(|(_, minimum)| minimum[0] != 0) {
        let count = counts.get(name).copied().unwrap_or_default();
        assert!(
            count[0] >= minimum[offset] && count[1] >= minimum[offset + 1],
            "{file} {name}: {count:?} below minimum {minimum:?}"
        );
    }
    assert!(sum[0] >= [1605, 1527][offset / 2] && sum[1] >= [113, 143][offset / 2]);
}
fn known_status(status: &str) -> bool {
    matches!(status, "-" | "NoValue" | "NoConvergence")
        || status.starts_with("InvalidInput:")
        || status.starts_with("Unsupported:")
}
fn replay_e2(text: &str, file: &str, run: Runner, report: &mut Report) {
    let mut count = 0;
    let mut errors = 0;
    for fields in lines(text) {
        let Some(status) = fields.last().copied() else {
            continue;
        };
        let name = fields.first().copied().unwrap_or_default();
        let row = Row::new(file, name, fields.iter().take(5).copied().collect(), status);
        if !known_status(status) || !run(&row, report) {
            report.skipped += 1;
            continue;
        }
        count += 1;
        errors += usize::from(status != "-");
    }
    println!("{file}: {count} rows ({errors} errors)");
    assert!(count >= 25 && errors >= 5, "{file}: counts too small");
}
fn replay_weier(text: &str, file: &str, run: Runner, report: &mut Report) {
    let mut counts = [0; 6];
    for fields in lines(text) {
        let pair = match fields[0] {
            "weierstrass_g2" => {
                counts[1] += 1;
                ["weierstrass_g2", "weierstrass_g3"]
            }
            "weierstrass_p" => ["weierstrass_p", "weierstrass_p_prime"],
            _ => {
                report.skipped += 1;
                continue;
            }
        };
        let status = match fields[5] {
            "ok" => "-".into(),
            "NoValue" => "NoValue".into(),
            "tau" | "z" => format!("InvalidInput:{}", fields[5]),
            other if known_status(other) => other.into(),
            _ => {
                report.skipped += 1;
                continue;
            }
        };
        counts[0] += 1;
        counts[2] += usize::from(status != "-");
        for (index, name) in ["tau", "z", "NoValue"].into_iter().enumerate() {
            counts[index + 3] += usize::from(fields[5] == name);
        }
        for name in pair {
            let mut input = fields[..5].to_vec();
            if name == "weierstrass_g2" || name == "weierstrass_g3" {
                input[1] = fields[3];
                input[2] = fields[4];
            }
            run(&Row::new(file, name, input, &status), report);
        }
    }
    println!("{file}: {} rows ({} errors)", counts[0], counts[2]);
    for (got, minimum) in counts.into_iter().zip([34, 8, 10, 6, 2, 2]) {
        assert!(got >= minimum, "{file}: count below {minimum}");
    }
}
fn replay_reduce(text: &str, file: &str, run: Runner, report: &mut Report) {
    let mut rows = lines(text);
    let header = rows.next().unwrap();
    assert_eq!(&header[..2], ["tau", "tau_im"]);
    let error = header.iter().position(|s| *s == "error").unwrap();
    let (mut count, mut errors) = (0, 0);
    for fields in rows {
        let status = fields[error];
        if !known_status(status) {
            report.skipped += 1;
            continue;
        }
        let mut input = vec!["reduce_tau"];
        input.extend_from_slice(&fields[..2]);
        run(&Row::new(file, "reduce_tau", input, status), report);
        count += 1;
        errors += usize::from(status != "-");
    }
    println!("{file}: {count} rows ({errors} errors)");
    assert!(count >= 44 && errors >= 5, "{file}: counts too small");
}
macro_rules! after {
    (reduced, $captured:ident, $row:ident, $report:ident) => {
        if let Some(reduced) = $captured.get() {
            automorphy($row, $report, reduced);
        }
    };
    ($kind:ident, $captured:ident, $row:ident, $report:ident) => {};
}
suite! {
    ellipk: core_api::complete::ellipk, rm_elliptic_ellipk, rm_elliptic_ellipk_f32, real, [a], ["m"], ["m": Some(0)], [30, 6, 25, 6];
    ellipe: core_api::complete::ellipe, rm_elliptic_ellipe, rm_elliptic_ellipe_f32, real, [a], ["m"], ["m": Some(0)], [30, 5, 25, 5];
    nome: core_api::nome, rm_elliptic_nome, rm_elliptic_nome_f32, real, [a], ["m"], ["m": Some(0)], [22, 4, 17, 4];
    parameter_from_nome: core_api::nome::parameter_from_nome, rm_elliptic_parameter_from_nome, rm_elliptic_parameter_from_nome_f32, real, [a], ["q"], ["q": Some(0)], [23, 3, 22, 3];
    jacobi_sn: core_api::jacobi::jacobi_sn, rm_elliptic_jacobi_sn, rm_elliptic_jacobi_sn_f32, real, [a, b], ["u", "m"], ["u": Some(0), "m": Some(1)], [129, 5, 115, 5];
    jacobi_cn: core_api::jacobi::jacobi_cn, rm_elliptic_jacobi_cn, rm_elliptic_jacobi_cn_f32, real, [a, b], ["u", "m"], ["u": Some(0), "m": Some(1)], [128, 5, 113, 5];
    jacobi_dn: core_api::jacobi::jacobi_dn, rm_elliptic_jacobi_dn, rm_elliptic_jacobi_dn_f32, real, [a, b], ["u", "m"], ["u": Some(0), "m": Some(1)], [128, 5, 113, 5];
    jacobi_am: core_api::jacobi::jacobi_am, rm_elliptic_jacobi_am, rm_elliptic_jacobi_am_f32, real, [a, b], ["u", "m"], ["u": Some(0), "m": Some(1)], [129, 5, 115, 5];
    jacobi_sn_cn_dn: core_api::jacobi::jacobi_sn_cn_dn, rm_elliptic_jacobi_sn_cn_dn, rm_elliptic_jacobi_sn_cn_dn_f32, triple, [a, b], ["u", "m"], ["u": Some(0), "m": Some(1)], [0, 0, 0, 0];
    jacobi_sn_complex: core_api::jacobi_complex::jacobi_sn_complex, rm_elliptic_jacobi_sn_complex, rm_elliptic_jacobi_sn_complex_f32, complex, [z, b], ["z", "m"], ["z": Some(0), "m": Some(1)], [131, 4, 131, 4];
    jacobi_cn_complex: core_api::jacobi_complex::jacobi_cn_complex, rm_elliptic_jacobi_cn_complex, rm_elliptic_jacobi_cn_complex_f32, complex, [z, b], ["z", "m"], ["z": Some(0), "m": Some(1)], [131, 4, 131, 4];
    jacobi_dn_complex: core_api::jacobi_complex::jacobi_dn_complex, rm_elliptic_jacobi_dn_complex, rm_elliptic_jacobi_dn_complex_f32, complex, [z, b], ["z", "m"], ["z": Some(0), "m": Some(1)], [131, 4, 131, 4];
    jacobi_sn_cn_dn_complex: core_api::jacobi_complex::jacobi_sn_cn_dn_complex, rm_elliptic_jacobi_sn_cn_dn_complex, rm_elliptic_jacobi_sn_cn_dn_complex_f32, complex_triple, [z, b], ["z", "m"], ["z": Some(0), "m": Some(1)], [0, 0, 0, 0];
    theta1: core_api::theta::theta1, rm_elliptic_theta1, rm_elliptic_theta1_f32, complex, [z, q], ["z", "q"], ["z": Some(0), "q": Some(1)], [119, 9, 119, 16];
    theta2: core_api::theta::theta2, rm_elliptic_theta2, rm_elliptic_theta2_f32, complex, [z, q], ["z", "q"], ["z": Some(0), "q": Some(1)], [119, 9, 119, 16];
    theta3: core_api::theta::theta3, rm_elliptic_theta3, rm_elliptic_theta3_f32, complex, [z, q], ["z", "q"], ["z": Some(0), "q": Some(1)], [119, 9, 119, 16];
    theta4: core_api::theta::theta4, rm_elliptic_theta4, rm_elliptic_theta4_f32, complex, [z, q], ["z", "q"], ["z": Some(0), "q": Some(1)], [119, 9, 119, 16];
    dedekind_eta: core_api::eta::dedekind_eta, rm_elliptic_dedekind_eta, rm_elliptic_dedekind_eta_f32, complex, [z], ["tau"], ["tau": Some(0)], [23, 5, 23, 5];
    eisenstein_e2: core_api::eta::eisenstein_e2, rm_elliptic_eisenstein_e2, rm_elliptic_eisenstein_e2_f32, complex, [z], ["tau"], ["tau": Some(0)], [0, 0, 0, 0];
    eisenstein_e4: core_api::modular::eisenstein_e4, rm_elliptic_eisenstein_e4, rm_elliptic_eisenstein_e4_f32, complex, [z], ["tau"], ["tau": Some(0)], [24, 5, 24, 5];
    eisenstein_e6: core_api::modular::eisenstein_e6, rm_elliptic_eisenstein_e6, rm_elliptic_eisenstein_e6_f32, complex, [z], ["tau"], ["tau": Some(0)], [24, 5, 22, 5];
    modular_discriminant: core_api::modular::modular_discriminant, rm_elliptic_modular_discriminant, rm_elliptic_modular_discriminant_f32, complex, [z], ["tau"], ["tau": Some(0)], [22, 5, 20, 5];
    klein_j: core_api::modular::klein_j, rm_elliptic_klein_j, rm_elliptic_klein_j_f32, complex, [z], ["tau"], ["tau": Some(0)], [24, 7, 24, 9];
    weierstrass_g2: core_api::modular::weierstrass_g2, rm_elliptic_weierstrass_g2, rm_elliptic_weierstrass_g2_f32, complex, [z], ["tau"], ["tau": Some(0)], [0, 0, 0, 0];
    weierstrass_g3: core_api::modular::weierstrass_g3, rm_elliptic_weierstrass_g3, rm_elliptic_weierstrass_g3_f32, complex, [z], ["tau"], ["tau": Some(0)], [0, 0, 0, 0];
    weierstrass_p: core_api::modular::weierstrass_p, rm_elliptic_weierstrass_p, rm_elliptic_weierstrass_p_f32, complex, [z, q], ["z", "tau"], ["z": Some(0), "tau": Some(1), "q": None], [0, 0, 0, 0];
    weierstrass_p_prime: core_api::modular::weierstrass_p_prime, rm_elliptic_weierstrass_p_prime, rm_elliptic_weierstrass_p_prime_f32, complex, [z, q], ["z", "tau"], ["z": Some(0), "tau": Some(1), "q": None], [0, 0, 0, 0];
    reduce_tau: core_api::modular_group::reduce_tau, rm_elliptic_reduce_tau, rm_elliptic_reduce_tau_f32, reduced, [z], ["tau"], ["tau": Some(0)], [0, 0, 0, 0];
}

/// Given fresh inputs not in any fixture, when C and the core compute ellipk, then bits are equal (D5.12).
#[test]
fn shared_fresh_inputs_c_equals_core() {
    for m in [0.123_456_789_f64, -0.777, 0.999_5] {
        let mut out = 0.0f64;
        let mut d = detail(0);
        // SAFETY: `out` and `d` are live, aligned and writable for the whole call.
        let code = unsafe { rm_elliptic_ellipk(m, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            core_api::complete::ellipk(m).unwrap().to_bits()
        );
    }
}
