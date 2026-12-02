//! Replay the scoped fixtures through C, comparing bits, independent codes and details.
#![cfg(test)]

use core::ptr;
use ricemath_elliptic_modular::{self as core_api, Complex, Error, Float};
use ricemath_elliptic_modular_capi::*;

fn arg<T: Float>(text: &str) -> T {
    T::from_f64(if text == "-" {
        0.0
    } else {
        text.parse().unwrap()
    })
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
            let position = positions
                .iter()
                .find(|(n, _)| *n == name)
                .unwrap_or_else(|| panic!("changed error name: {status}"))
                .1;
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

#[derive(Default)]
struct Report {
    failures: Vec<String>,
    skipped: usize,
}

impl Report {
    fn demand(&mut self, row: &Row<'_>, ok: bool, why: &str) {
        if !ok {
            self.failures
                .push(format!("{} {} {:?}: {why}", row.file, row.name, row.fields));
        }
    }

    fn check<O: Copy>(
        &mut self,
        row: &Row<'_>,
        rule: (&[&str], &[(&str, Option<i32>)]),
        core: Result<Vec<u64>, Error>,
        marker: O,
        bits: impl Fn(O) -> Vec<u64>,
        call: impl Fn(*mut O, *mut RmEllipticErrorDetail) -> i32,
    ) {
        let (expected, expected_detail, output) = match core {
            Ok(parts) => {
                self.demand(row, row.status == "-", "core succeeded on error row");
                (0, detail(0), parts)
            }
            Err(error) => {
                let Some(name) = label(&error) else {
                    self.skipped += 1;
                    return;
                };
                self.demand(row, name == row.status, "core error variant/name differs");
                let expected = code(row.status, rule.1);
                self.demand(
                    row,
                    code(&name, rule.1) == expected,
                    "core error code differs",
                );
                (expected, fault_of(&error, rule.0).detail(), bits(marker))
            }
        };
        let mut out = marker;
        let mut d = detail(99);
        let got = call(&raw mut out, &raw mut d);
        self.demand(row, got == expected, "C return code differs");
        self.demand(row, bits(out) == output, "C output bits/marker differ");
        self.demand(row, d == expected_detail, "C detail differs");
        self.demand(
            row,
            d.expected_value.to_bits() == expected_detail.expected_value.to_bits()
                && d.found_value.to_bits() == expected_detail.found_value.to_bits(),
            "detail float bits differ",
        );
        if expected != 0 {
            out = marker;
            let got = call(&raw mut out, ptr::null_mut());
            self.demand(row, got == expected, "null-detail code differs");
            self.demand(
                row,
                bits(out) == output,
                "null-detail output marker changed",
            );
        }
    }

    fn finish(&self) {
        assert!(
            self.failures.is_empty(),
            "{} differences:\n{}",
            self.failures.len(),
            self.failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

macro_rules! parts {
    (real, $v:expr) => {
        vec![u64::from($v.to_bits())]
    };
    (complex, $v:expr) => {
        vec![u64::from($v.re.to_bits()), u64::from($v.im.to_bits())]
    };
    (triple, $v:expr) => {
        vec![
            u64::from($v.sn.to_bits()),
            u64::from($v.cn.to_bits()),
            u64::from($v.dn.to_bits()),
        ]
    };
    (complex_triple, $v:expr) => {
        [
            parts!(complex, $v.sn),
            parts!(complex, $v.cn),
            parts!(complex, $v.dn),
        ]
        .concat()
    };
    (reduced, $v:expr) => {
        [
            parts!(complex, $v.tau),
            vec![
                u64::from_ne_bytes($v.a.to_ne_bytes()),
                u64::from_ne_bytes($v.b.to_ne_bytes()),
                u64::from_ne_bytes($v.c.to_ne_bytes()),
                u64::from_ne_bytes($v.d.to_ne_bytes()),
                u64::from($v.eta_root),
            ],
        ]
        .concat()
    };
}

macro_rules! marker {
    (real, $t:ty) => {
        <$t>::from_f64(123.0)
    };
    (complex, $t:ty) => {
        RmEllipticComplex {
            re: marker!(real, $t),
            im: <$t>::from_f64(456.0),
        }
    };
    (triple, $t:ty) => {
        RmEllipticSnCnDn {
            sn: marker!(real, $t),
            cn: <$t>::from_f64(456.0),
            dn: <$t>::from_f64(789.0),
        }
    };
    (complex_triple, $t:ty) => {
        RmEllipticSnCnDnComplex {
            sn: marker!(complex, $t),
            cn: marker!(complex, $t),
            dn: marker!(complex, $t),
        }
    };
    (reduced, $t:ty) => {
        RmEllipticReduced {
            tau: marker!(complex, $t),
            a: 12,
            b: 34,
            c: 56,
            d: 78,
            eta_root: 99,
        }
    };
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

macro_rules! core_parts {
    (triple, $v:ident) => {
        parts!(
            triple,
            RmEllipticSnCnDn {
                sn: $v.0,
                cn: $v.1,
                dn: $v.2
            }
        )
    };
    (complex_triple, $v:ident) => {
        [
            parts!(complex, $v.0),
            parts!(complex, $v.1),
            parts!(complex, $v.2),
        ]
        .concat()
    };
    ($kind:ident, $v:ident) => {
        parts!($kind, $v)
    };
}

macro_rules! dispatch {
    ($row:ident, $report:ident, $t:ty, $path:path, $c:ident, $kind:ident,
     [$($input:ident),+], [$($param:literal),+], [$($name:literal: $pos:expr),+]) => {{
        let captured = core::cell::Cell::new(None);
        let result = $path($(input!($input, $row, $t)),+).map(|v| core_parts!($kind, v));
        $report.check($row, (&[$($param,)+ "out"], &[$(($name, $pos)),+]), result,
            marker!($kind, $t), |v| parts!($kind, v), |out, d| {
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
        suite!(@one f64_replay, f64, 0, "values.tsv", "reduce.tsv", "weierstrass.tsv", rm_elliptic_automorphy_factor,
            $($name: $path, $c64, $kind, [$($input),+], [$($param),+], [$($field: $pos),+], $counts;)+);
        suite!(@one f32_replay, f32, 2, "values_f32.tsv", "reduce_f32.tsv", "weierstrass_f32.tsv", rm_elliptic_automorphy_factor_f32,
            $($name: $path, $c32, $kind, [$($input),+], [$($param),+], [$($field: $pos),+], $counts;)+);
    };
    (@one $test:ident, $t:ty, $offset:expr, $values:literal, $reduce:literal, $weier:literal, $auto:ident,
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
                let row = Row { name: "automorphy_factor", status: "-", fields: row.fields.clone(), file: row.file };
                report.check(&row, (&["r", "tau", "out"], &[]), Ok(parts!(complex, expected)),
                    marker!(complex, $t), |v| parts!(complex, v), |out, d| {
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
        let row = Row {
            file,
            name: fields[0],
            status: fields[error],
            fields,
        };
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
    let sum = counts
        .values()
        .fold([0, 0], |a, b| [a[0] + b[0], a[1] + b[1]]);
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
            let mut input = fields.clone();
            if name == "weierstrass_g2" || name == "weierstrass_g3" {
                input[1] = fields[3];
                input[2] = fields[4];
            }
            run(
                &Row {
                    file,
                    name,
                    fields: input,
                    status: &status,
                },
                report,
            );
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
        run(
            &Row {
                file,
                name: "reduce_tau",
                fields: input,
                status,
            },
            report,
        );
        count += 1;
        errors += usize::from(status != "-");
    }
    println!("{file}: {count} rows ({errors} errors)");
    assert!(
        count >= 44 && errors >= 5,
        "{file}: reduction counts too small"
    );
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
