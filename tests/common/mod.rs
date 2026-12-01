//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! - [`replay_real`]: a function of one or two real inputs against `tests/fixtures/values.tsv`.
//! - [`replay_complex`]: a function of complex inputs (a real second input is given as a
//!   complex number with imaginary part 0) against `values.tsv`.
//! - [`replay_reduce`]: the reduction to the fundamental domain against `reduce.tsv`.
//!
//! Each file has an `_f32` twin; a helper reads the file of the type `T`. The rules of the
//! routes O and X are in the header of each fixture file and in the doc of each helper. A
//! helper collects every failed check and panics at the end with the text `failed rows` and
//! the list. `tests/replay_guard.rs` proves that the helpers reject wrong results.
//!
//! Items here are used by some test files and not by others. A test file that leaves
//! items unused marks `mod common` with `expect(dead_code)`.

use std::fs;
use std::path::PathBuf;

use ricemath_elliptic_modular::modular_group::Reduced;
use ricemath_elliptic_modular::{Complex, Error, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/<base>.tsv` (f64) or `<base>_f32.tsv` (f32).
    pub(crate) fn read<T: Float>(base: &str) -> Self {
        if T::MANTISSA_DIGITS == 53 {
            Self::read_file(&format!("{base}.tsv"))
        } else {
            Self::read_file(&format!("{base}_f32.tsv"))
        }
    }

    /// Reads `tests/fixtures/<name>`.
    pub(crate) fn read_file(name: &str) -> Self {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helpers.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The input names of the crate, so that an error field gives a `&'static str`.
pub(crate) fn input_name(name: &str) -> &'static str {
    match name {
        "m" => "m",
        "u" => "u",
        "z" => "z",
        "q" => "q",
        "tau" => "tau",
        other => panic!("unknown input name {other}"),
    }
}

/// The error of an `error` field: `NoValue`, `InvalidInput:<name>` or `Unsupported:<name>`.
pub(crate) fn error_of(field: &str) -> Error {
    match field.split_once(':') {
        None if field == "NoValue" => Error::NoValue { reason: "fixture" },
        Some(("InvalidInput", name)) => Error::InvalidInput {
            name: input_name(name),
            reason: "fixture",
        },
        Some(("Unsupported", name)) => Error::Unsupported {
            name: input_name(name),
            reason: "fixture",
        },
        _ => panic!("unknown error field {field:?}"),
    }
}

/// True when `got` is the error `want` (the variant and the input name; the reason is free).
pub(crate) fn same_error(got: &Error, want: &Error) -> bool {
    match (got, want) {
        (Error::NoValue { .. }, Error::NoValue { .. }) => true,
        (
            Error::InvalidInput { name: a, .. },
            Error::InvalidInput { name: b, .. },
        )
        | (Error::Unsupported { name: a, .. }, Error::Unsupported { name: b, .. }) => a == b,
        _ => false,
    }
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// The columns of `values.tsv`.
struct Columns {
    function: usize,
    a: usize,
    a_im: usize,
    b: usize,
    b_im: usize,
    o: usize,
    o_im: usize,
    scale: usize,
    k: usize,
    x: usize,
    error: usize,
}

impl Columns {
    fn of(t: &Table) -> Self {
        Self {
            function: t.col("function"),
            a: t.col("a"),
            a_im: t.col("a_im"),
            b: t.col("b"),
            b_im: t.col("b_im"),
            o: t.col("o"),
            o_im: t.col("o_im"),
            scale: t.col("scale"),
            k: t.col("k"),
            x: t.col("x"),
            error: t.col("error"),
        }
    }
}

/// The value of a field rounded to `T` (a missing field `-` is 0).
fn arg<T: Float>(field: &str) -> T {
    T::from_f64(opt(field).unwrap_or(0.0))
}

/// The checks of one row: the error rows, route O and route X. `y` is the result as
/// `(re, im)` in `f64` (`im = 0` for a real function).
fn check_row(
    at: &str,
    r: &[String],
    c: &Columns,
    eps: f64,
    got: Result<(f64, f64), Error>,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    report.rows += 1;
    if r[c.error] != "-" {
        report.error_rows += 1;
        let want = error_of(&r[c.error]);
        match &got {
            Err(e) if same_error(e, &want) => {}
            _ => failures.push(format!("{at}: expected {}, got {got:?}", r[c.error])),
        }
        return;
    }
    let (o, o_im) = (num(&r[c.o]), opt(&r[c.o_im]).unwrap_or(0.0));
    let (y, y_im) = match got {
        Ok(v) => v,
        Err(err) => {
            failures.push(format!(
                "{at}: expected ({o:e}, {o_im:e}), got the error {err:?}"
            ));
            return;
        }
    };
    let unit = eps * num(&r[c.scale]);
    let bound = num(&r[c.k]) * unit;
    let err = (y - o).hypot(y_im - o_im);
    if unit > 0.0 {
        report.worst = report.worst.max(err / unit);
    }
    if !within(err, bound) {
        failures.push(format!(
            "{at}: route O: got ({y:e}, {y_im:e}), oracle ({o:e}, {o_im:e}), error {err:e}, bound {bound:e}"
        ));
    }
    if let Some(x) = opt(&r[c.x]) {
        report.x_rows += 1;
        if !within((y - x).abs(), bound + (x - o).abs()) {
            failures.push(format!("{at}: route X: got {y:e}, scipy {x:e}"));
        }
    }
}

/// Replays every row of `function` (one or two real inputs, a real value) through `f(a, b)`
/// (`b` is 0 for a function of one input).
///
/// - Error rows: `f` must return the error of the `error` column (variant and input name).
/// - Route O: `|y - o| <= k * eps * scale`.
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
pub(crate) fn replay_real<T: Float, F: Fn(T, T) -> Result<T, Error>>(function: &str, f: F) -> Report {
    let t = Table::read::<T>("values");
    let c = Columns::of(&t);
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[c.function] == function) {
        assert!(
            r[c.a_im] == "-" && r[c.b_im] == "-",
            "{function} is not a function of real inputs"
        );
        let (a, b) = (arg::<T>(&r[c.a]), arg::<T>(&r[c.b]));
        let at = format!("{} {function} a={} b={}", t.name, r[c.a], r[c.b]);
        let got = f(a, b).map(|v| (v.to_f64(), 0.0));
        check_row(&at, r, &c, eps::<T>(), got, &mut report, &mut failures);
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// Replays every row of `function` (a complex value) through `f(a, b)`. A real input is
/// given as a complex number with imaginary part 0; `b` is 0 for a function of one input.
/// Checks as [`replay_real`], with `|.|` the modulus of a complex number.
pub(crate) fn replay_complex<T: Float, F: Fn(Complex<T>, Complex<T>) -> Result<Complex<T>, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>("values");
    let c = Columns::of(&t);
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[c.function] == function) {
        let a = Complex::new(arg::<T>(&r[c.a]), arg::<T>(&r[c.a_im]));
        let b = Complex::new(arg::<T>(&r[c.b]), arg::<T>(&r[c.b_im]));
        let at = format!(
            "{} {function} a=({}, {}) b=({}, {})",
            t.name, r[c.a], r[c.a_im], r[c.b], r[c.b_im]
        );
        let got = f(a, b).map(|v| (v.re.to_f64(), v.im.to_f64()));
        check_row(&at, r, &c, eps::<T>(), got, &mut report, &mut failures);
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// `(a tau + b) / (c tau + d)` in `f64` and `|tau| / |c tau + d|^2`.
#[expect(
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]
fn mobius_f64(tau: (f64, f64), m: [i64; 4]) -> ((f64, f64), f64) {
    let [a, b, c, d] = m.map(|v| v as f64);
    let (nr, ni) = (a.mul_add(tau.0, b), a * tau.1);
    let (dr, di) = (c.mul_add(tau.0, d), c * tau.1);
    let den = dr * dr + di * di;
    (
        ((nr * dr + ni * di) / den, (ni * dr - nr * di) / den),
        tau.0.hypot(tau.1) / den,
    )
}

/// Replays `reduce.tsv` through `f(tau)`.
///
/// - Error rows: `f` must return the error of the `error` column.
/// - Every other row: `a d - b c = 1`; `c > 0`, or `c = 0` and `d = 1`; `|Re t| <= 1/2 + 4 eps`
///   and `|t|^2 >= 1 - 16 eps`; `t` is `(a tau + b) / (c tau + d)` of the returned matrix
///   (computed in f64) within `k * eps * scale`.
/// - Rows with `exact` 1: the matrix and `eta_root` equal the columns, and route O:
///   `|t - (t, t_im)| <= k * eps * scale`.
pub(crate) fn replay_reduce<T: Float, F: Fn(Complex<T>) -> Result<Reduced<T>, Error>>(f: F) -> Report {
    let t = Table::read::<T>("reduce");
    let col = |n: &str| t.col(n);
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in &t.rows {
        report.rows += 1;
        let tau = Complex::new(arg::<T>(&r[col("tau")]), arg::<T>(&r[col("tau_im")]));
        let at = format!("{} tau=({}, {})", t.name, r[col("tau")], r[col("tau_im")]);
        let got = f(tau);
        if r[col("error")] != "-" {
            report.error_rows += 1;
            let want = error_of(&r[col("error")]);
            match &got {
                Err(err) if same_error(err, &want) => {}
                _ => failures.push(format!("{at}: expected {}, got {got:?}", r[col("error")])),
            }
            continue;
        }
        let g = match got {
            Ok(g) => g,
            Err(err) => {
                failures.push(format!("{at}: got the error {err:?}"));
                continue;
            }
        };
        let k = num(&r[col("k")]);
        let (y, y_im) = (g.tau.re.to_f64(), g.tau.im.to_f64());
        let m = [g.a, g.b, g.c, g.d];
        let ((mr, mi), sc) = mobius_f64((tau.re.to_f64(), tau.im.to_f64()), m);
        let p = g.a * g.d - g.b * g.c == 1
            && (g.c > 0 || (g.c == 0 && g.d == 1))
            && y.abs() <= 0.5 + 4.0 * e
            && y * y + y_im * y_im >= 1.0 - 16.0 * e
            && within((y - mr).hypot(y_im - mi), k * e * (mr.hypot(mi) + sc));
        if !p {
            failures.push(format!("{at}: the result is not a reduction of tau: {g:?}"));
        }
        if r[col("exact")] == "1" {
            let want: Vec<i64> = ["a", "b", "c", "d", "r"]
                .iter()
                .map(|n| r[col(n)].parse().unwrap())
                .collect();
            if want != [g.a, g.b, g.c, g.d, i64::from(g.eta_root)] {
                failures.push(format!("{at}: matrix and root {want:?}, got {g:?}"));
            }
            let (o, o_im) = (num(&r[col("t")]), num(&r[col("t_im")]));
            let unit = e * num(&r[col("scale")]);
            let err = (y - o).hypot(y_im - o_im);
            report.worst = report.worst.max(err / unit);
            if !within(err, k * unit) {
                failures.push(format!(
                    "{at}: route O: got ({y:e}, {y_im:e}), oracle ({o:e}, {o_im:e})"
                ));
            }
        }
    }
    finish(&t.name, &failures);
    eprintln!("{} reduce_tau: {report:?}", t.name);
    report
}
