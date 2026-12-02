//! Replay the scoped fixtures through C, comparing bits, independent codes and details.
#![cfg(test)]

use core::ptr;
use ricemath_elliptic_modular::{self as core_api, Complex, Error, Float};
use ricemath_elliptic_modular_capi::*;

fn arg<T: Float>(text: &str) -> T {
    T::from_f64(if text == "-" { 0.0 } else { text.parse().unwrap() })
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
            let position = positions.iter().find(|(n, _)| *n == name)
                .unwrap_or_else(|| panic!("changed error name: {status}" )).1;
            let kind = match kind { "InvalidInput" => 1, "Unsupported" => 2, _ => panic!("unknown kind") };
            kind + position.map_or(0, |p| 256 * (p + 1))
        }
    }
}

fn detail(value: i32) -> RmEllipticErrorDetail {
    RmEllipticErrorDetail {
        code: value, set: value.unsigned_abs(), expected: u64::from(value.unsigned_abs()),
        found: u64::from(value.unsigned_abs()), index: u64::from(value.unsigned_abs()),
        expected_value: f64::from(value), found_value: f64::from(value),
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
struct Report { failures: Vec<String>, skipped: usize }

impl Report {
    fn demand(&mut self, row: &Row<'_>, ok: bool, why: &str) {
        if !ok {
            self.failures.push(format!("{} {} {:?}: {why}", row.file, row.name, row.fields));
        }
    }

    fn check<O: Copy>(
        &mut self, row: &Row<'_>, rule: (&[&str], &[(&str, Option<i32>)]),
        core: Result<Vec<u64>, Error>, marker: O, bits: impl Fn(O) -> Vec<u64>,
        call: impl Fn(*mut O, *mut RmEllipticErrorDetail) -> i32,
    ) {
        let (expected, expected_detail, output) = match core {
            Ok(parts) => {
                self.demand(row, row.status == "-", "core succeeded on error row");
                (0, detail(0), parts)
            }
            Err(error) => {
                let Some(name) = label(&error) else { self.skipped += 1; return; };
                self.demand(row, name == row.status, "core error variant/name differs");
                let expected = code(row.status, rule.1);
                self.demand(row, code(&name, rule.1) == expected, "core error code differs");
                (expected, fault_of(&error, rule.0).detail(), bits(marker))
            }
        };
        let mut out = marker;
        let mut d = detail(99);
        let got = call(&raw mut out, &raw mut d);
        self.demand(row, got == expected, "C return code differs");
        self.demand(row, bits(out) == output, "C output bits/marker differ");
        self.demand(row, d == expected_detail, "C detail differs");
        self.demand(row, d.expected_value.to_bits() == expected_detail.expected_value.to_bits()
            && d.found_value.to_bits() == expected_detail.found_value.to_bits(), "detail float bits differ");
        if expected != 0 {
            out = marker;
            let got = call(&raw mut out, ptr::null_mut());
            self.demand(row, got == expected, "null-detail code differs");
            self.demand(row, bits(out) == output, "null-detail output marker changed");
        }
    }

    fn finish(&self) {
        assert!(self.failures.is_empty(), "{} differences:\n{}", self.failures.len(),
            self.failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
    }
}

macro_rules! parts {
    (real, $v:expr) => { vec![u64::from($v.to_bits())] };
    (complex, $v:expr) => { vec![u64::from($v.re.to_bits()), u64::from($v.im.to_bits())] };
    (triple, $v:expr) => { vec![u64::from($v.sn.to_bits()), u64::from($v.cn.to_bits()), u64::from($v.dn.to_bits())] };
    (complex_triple, $v:expr) => { [parts!(complex, $v.sn), parts!(complex, $v.cn), parts!(complex, $v.dn)].concat() };
    (reduced, $v:expr) => { [parts!(complex, $v.tau), vec![
        u64::from_ne_bytes($v.a.to_ne_bytes()), u64::from_ne_bytes($v.b.to_ne_bytes()),
        u64::from_ne_bytes($v.c.to_ne_bytes()), u64::from_ne_bytes($v.d.to_ne_bytes()), u64::from($v.eta_root)]].concat() };
}

macro_rules! marker {
    (real, $t:ty) => { <$t>::from_f64(123.0) };
    (complex, $t:ty) => { RmEllipticComplex { re: marker!(real, $t), im: <$t>::from_f64(456.0) } };
    (triple, $t:ty) => { RmEllipticSnCnDn { sn: marker!(real, $t), cn: <$t>::from_f64(456.0), dn: <$t>::from_f64(789.0) } };
    (complex_triple, $t:ty) => { RmEllipticSnCnDnComplex { sn: marker!(complex, $t), cn: marker!(complex, $t), dn: marker!(complex, $t) } };
    (reduced, $t:ty) => { RmEllipticReduced { tau: marker!(complex, $t), a: 12, b: 34, c: 56, d: 78, eta_root: 99 } };
}

macro_rules! input {
    (a, $r:ident, $t:ty) => { arg::<$t>($r.fields[1]) };
    (b, $r:ident, $t:ty) => { arg::<$t>($r.fields[3]) };
    (z, $r:ident, $t:ty) => { Complex::new(arg::<$t>($r.fields[1]), arg::<$t>($r.fields[2])) };
    (q, $r:ident, $t:ty) => { Complex::new(arg::<$t>($r.fields[3]), arg::<$t>($r.fields[4])) };
}

macro_rules! core_parts {
    (triple, $v:ident) => { parts!(triple, RmEllipticSnCnDn { sn: $v.0, cn: $v.1, dn: $v.2 }) };
    (complex_triple, $v:ident) => { [parts!(complex, $v.0), parts!(complex, $v.1), parts!(complex, $v.2)].concat() };
    ($kind:ident, $v:ident) => { parts!($kind, $v) };
}

macro_rules! dispatch {
    ($row:ident, $report:ident, $t:ty, $path:path, $c:ident, $kind:ident,
     [$($input:ident),+], [$($param:literal),+], [$($name:literal: $pos:expr),+]) => {{
        let result = $path($(input!($input, $row, $t)),+).map(|v| core_parts!($kind, v));
        $report.check($row, (&[$($param,)+ "out"], &[$(($name, $pos)),+]), result,
            marker!($kind, $t), |v| parts!($kind, v), |out, d| {
                // SAFETY: The helper supplies distinct live aligned output/detail, or null detail.
                unsafe { $c($(input!($input, $row, $t).into()),+, out, d) }
            });
    }};
}

macro_rules! suite {
    ($($name:ident: $path:path, $c64:ident, $c32:ident, $kind:ident,
       [$($input:ident),+], [$($param:literal),+], [$($field:literal: $pos:expr),+], $counts:expr;)+) => {
        suite!(@one f64_replay, f64, 0, "values.tsv", "reduce.tsv", "weierstrass.tsv",
            $($name: $path, $c64, $kind, [$($input),+], [$($param),+], [$($field: $pos),+], $counts;)+);
        suite!(@one f32_replay, f32, 2, "values_f32.tsv", "reduce_f32.tsv", "weierstrass_f32.tsv",
            $($name: $path, $c32, $kind, [$($input),+], [$($param),+], [$($field: $pos),+], $counts;)+);
    };
    (@one $test:ident, $t:ty, $offset:expr, $values:literal, $reduce:literal, $weier:literal,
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
