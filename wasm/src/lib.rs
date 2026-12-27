//! WebAssembly module of `ricemath-elliptic-modular` with a plain C ABI.
//! No import, no `wasm-bindgen`. The host writes the argument list with
//! `rm_elliptic_wasm_args`, calls a numbered function, then reads the result list and the
//! error record. Arguments and results are `f64`; the `f32` form rounds each argument to `f32`.
//! Function numbers: the export order of the C library, then the core functions that have
//! no C export. The format is in `docs/wasm.md`.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_elliptic_modular::curve::{self, Curve, CurveFp, Point};
use ricemath_elliptic_modular::{
    Complex, Error, Float, complete, eta, jacobi, jacobi_complex, modular, modular_group, nome,
    theta,
};
use ricemath_elliptic_modular_capi::{
    RM_ELLIPTIC_OK, RmEllipticErrorDetail, fault_of, rm_elliptic_carlson_rc_propagate,
    rm_elliptic_carlson_rd_propagate, rm_elliptic_carlson_rf_propagate,
    rm_elliptic_carlson_rg_propagate, rm_elliptic_carlson_rj_propagate,
    rm_elliptic_ellipe_incomplete_propagate, rm_elliptic_ellipe_propagate,
    rm_elliptic_ellipf_propagate, rm_elliptic_ellipk_propagate,
    rm_elliptic_ellippi_incomplete_propagate, rm_elliptic_ellippi_propagate,
    rm_elliptic_error_kind_name, rm_elliptic_jacobi_am_propagate,
    rm_elliptic_jacobi_arccn_propagate, rm_elliptic_jacobi_arcdn_propagate,
    rm_elliptic_jacobi_arcsn_propagate, rm_elliptic_jacobi_cn_any_m_propagate,
    rm_elliptic_jacobi_cn_propagate, rm_elliptic_jacobi_dn_any_m_propagate,
    rm_elliptic_jacobi_dn_propagate, rm_elliptic_jacobi_epsilon_propagate,
    rm_elliptic_jacobi_sn_any_m_propagate, rm_elliptic_jacobi_sn_cn_dn_any_m_propagate,
    rm_elliptic_jacobi_sn_cn_dn_propagate, rm_elliptic_jacobi_sn_propagate,
    rm_elliptic_jacobi_zeta_propagate, rm_elliptic_nome_propagate, rm_elliptic_note_text,
    rm_elliptic_parameter_from_nome_propagate,
};

/// Status of a call with a wrong count, an unknown function number or a function of a later part.
pub const RM_ELLIPTIC_WASM_BAD_CALL: i32 = 100;
/// The largest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;
/// Number of function numbers that follow the export lines of the C library.
const APPENDED: usize = 27;
/// Number of export lines of the C library.
const C_LINES: usize = 46;

/// Function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; C_LINES + APPENDED] = [
    c"ellipk",
    c"ellipe",
    c"nome",
    c"parameter_from_nome",
    c"jacobi_sn",
    c"jacobi_cn",
    c"jacobi_dn",
    c"jacobi_am",
    c"jacobi_sn_cn_dn",
    c"jacobi_sn_complex",
    c"jacobi_cn_complex",
    c"jacobi_dn_complex",
    c"jacobi_sn_cn_dn_complex",
    c"theta1",
    c"theta2",
    c"theta3",
    c"theta4",
    c"dedekind_eta",
    c"eisenstein_e4",
    c"eisenstein_e6",
    c"modular_discriminant",
    c"klein_j",
    c"weierstrass_g2",
    c"weierstrass_g3",
    c"weierstrass_p",
    c"weierstrass_p_prime",
    c"reduce_tau",
    c"automorphy_factor",
    c"carlson_rf",
    c"carlson_rd",
    c"carlson_rc",
    c"ellipf",
    c"ellipe_incomplete",
    c"carlson_rj",
    c"carlson_rg",
    c"ellippi",
    c"ellippi_incomplete",
    c"jacobi_sn_cn_dn_any_m",
    c"jacobi_sn_any_m",
    c"jacobi_cn_any_m",
    c"jacobi_dn_any_m",
    c"jacobi_arcsn",
    c"jacobi_arccn",
    c"jacobi_arcdn",
    c"jacobi_epsilon",
    c"jacobi_zeta",
    c"eisenstein_e2",
    c"theta1_prime",
    c"theta2_prime",
    c"theta3_prime",
    c"theta4_prime",
    c"theta_tau",
    c"weierstrass_zeta",
    c"weierstrass_sigma",
    c"curve_discriminant",
    c"curve_j_invariant",
    c"curve_j_invariant_fraction",
    c"curve_is_on_curve",
    c"curve_neg",
    c"curve_add",
    c"curve_double",
    c"curve_scalar_mul",
    c"curve_point_count",
    c"curve_point_count_legendre",
    c"curve_point_count_bsgs",
    c"curve_point_count_work_len",
    c"curve_is_prime",
    c"frobenius_trace",
    c"sato_tate_angle",
    c"euler_factor",
    c"l_coefficients",
    c"l_series",
    c"l_value_at_1",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// A wrong count, an unknown number or a function that a later part adds.
    BadCall(&'static str),
    /// An error of the core, with its C code and detail.
    Core(ricemath_elliptic_modular_capi::Fault),
}

fn exec<T: Float, const N: usize, const R: usize>(
    args: &[f64],
    names: &[&str],
    out: &mut Vec<f64>,
    f: impl FnOnce([T; N]) -> Result<[T; R], Error>,
) -> Result<(), Fault> {
    if args.len() != N {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let mut a = [T::from_f64(0.0); N];
    for (slot, v) in a.iter_mut().zip(args) {
        *slot = T::from_f64(*v);
    }
    match f(a) {
        Ok(r) => {
            out.extend(r.iter().map(|v| v.to_f64()));
            Ok(())
        }
        Err(e) => Err(Fault::Core(fault_of(&e, names))),
    }
}

// One call of a function with real arguments and one real result.
macro_rules! scalar {
    ($args:expr, $out:expr, $f:path, [$($n:ident),+]) => {
        {
            // The argument count is the number of names; `_` for a const argument needs Rust 1.89.
            const ARGS: usize = [$(stringify!($n)),+].len();
            exec::<T, ARGS, 1>($args, &[$(stringify!($n)),+], $out, |[$($n),+]| $f($($n),+).map(|v| [v]))
        }
    };
}

fn bad(why: &'static str) -> Result<(), Fault> {
    Err(Fault::BadCall(why))
}

fn call_c_part<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => scalar!(args, out, complete::ellipk, [m]),
        1 => scalar!(args, out, complete::ellipe, [m]),
        2 => scalar!(args, out, nome, [m]),
        3 => scalar!(args, out, nome::parameter_from_nome, [q]),
        4 => scalar!(args, out, jacobi::jacobi_sn, [u, m]),
        5 => scalar!(args, out, jacobi::jacobi_cn, [u, m]),
        6 => scalar!(args, out, jacobi::jacobi_dn, [u, m]),
        7 => scalar!(args, out, jacobi::jacobi_am, [u, m]),
        8 => exec::<T, 2, 3>(args, &["u", "m"], out, |[u, m]| {
            jacobi::jacobi_sn_cn_dn(u, m).map(|(s, c, d)| [s, c, d])
        }),
        _ => call_complex::<T>(function, args, out),
    }
}

// Complex arguments occupy consecutive real and imaginary slots. Error names
// list logical arguments so their positions match the C ABI.
macro_rules! complex_call {
    ($args:expr, $out:expr, $f:path, [$re:ident, $im:ident]) => {
        exec::<T, 2, 2>($args, &[stringify!($re)], $out, |[$re, $im]| {
            $f(Complex::new($re, $im)).map(|v| [v.re, v.im])
        })
    };
}

macro_rules! complex_pair {
    ($args:expr, $out:expr, $f:path, $other:literal) => {
        exec::<T, 4, 2>($args, &["z", $other], $out, |[x, y, u, v]| {
            $f(Complex::new(x, y), Complex::new(u, v)).map(|v| [v.re, v.im])
        })
    };
}

// The core bounds matrix entries by the precision of T. Split integer conversion
// avoids an unchecked integer-to-float cast while retaining every significant bit.
fn matrix_value<T: Float>(n: i64) -> T {
    let hi = i32::try_from(n >> 32).unwrap_or(0);
    let lo = u32::try_from(n & 0xffff_ffff).unwrap_or(0);
    T::from_f64(f64::from(hi) * 4_294_967_296.0 + f64::from(lo))
}

fn call_complex<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        9..=12 => exec::<T, 3, 6>(args, &["z", "m"], out, |[x, y, m]| {
            jacobi_complex::jacobi_sn_cn_dn_complex(Complex::new(x, y), m)
                .map(|(s, c, d)| [s.re, s.im, c.re, c.im, d.re, d.im])
        })
        .map(|()| {
            if function != 12 {
                let start = out.len() - 6;
                let pair = match function {
                    9 => 0,
                    10 => 2,
                    _ => 4,
                };
                out.copy_within(start + pair..start + pair + 2, start);
                out.truncate(start + 2);
            }
        }),
        13 => complex_pair!(args, out, theta::theta1, "q"),
        14 => complex_pair!(args, out, theta::theta2, "q"),
        15 => complex_pair!(args, out, theta::theta3, "q"),
        16 => complex_pair!(args, out, theta::theta4, "q"),
        17 => complex_call!(args, out, eta::dedekind_eta, [tau, im]),
        18 => complex_call!(args, out, modular::eisenstein_e4, [tau, im]),
        19 => complex_call!(args, out, modular::eisenstein_e6, [tau, im]),
        20 => complex_call!(args, out, modular::modular_discriminant, [tau, im]),
        21 => complex_call!(args, out, modular::klein_j, [tau, im]),
        22 => complex_call!(args, out, modular::weierstrass_g2, [tau, im]),
        23 => complex_call!(args, out, modular::weierstrass_g3, [tau, im]),
        24 => complex_pair!(args, out, modular::weierstrass_p, "tau"),
        25 => complex_pair!(args, out, modular::weierstrass_p_prime, "tau"),
        26 => exec::<T, 2, 7>(args, &["tau"], out, |[x, y]| {
            modular_group::reduce_tau(Complex::new(x, y)).map(|r| {
                [
                    r.tau.re,
                    r.tau.im,
                    matrix_value(r.a),
                    matrix_value(r.b),
                    matrix_value(r.c),
                    matrix_value(r.d),
                    T::from_f64(f64::from(r.eta_root)),
                ]
            })
        }),
        46 => complex_call!(args, out, eta::eisenstein_e2, [tau, im]),
        47 => complex_pair!(args, out, theta::theta1_prime, "q"),
        48 => complex_pair!(args, out, theta::theta2_prime, "q"),
        49 => complex_pair!(args, out, theta::theta3_prime, "q"),
        50 => complex_pair!(args, out, theta::theta4_prime, "q"),
        51 => exec::<T, 4, 8>(args, &["z", "tau"], out, |[x, y, u, v]| {
            theta::theta_tau(Complex::new(x, y), Complex::new(u, v))
                .map(|[a, b, c, d]| [a.re, a.im, b.re, b.im, c.re, c.im, d.re, d.im])
        }),
        52 => complex_pair!(args, out, modular::weierstrass_zeta, "tau"),
        53 => complex_pair!(args, out, modular::weierstrass_sigma, "tau"),
        _ => bad("function of a later part"),
    }
}

fn call_complete<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        28 => scalar!(args, out, complete::carlson_rf, [x, y, z]),
        29 => scalar!(args, out, complete::carlson_rd, [x, y, z]),
        30 => scalar!(args, out, complete::carlson_rc, [x, y]),
        31 => scalar!(args, out, complete::ellipf, [phi, m]),
        32 => scalar!(args, out, complete::ellipe_incomplete, [phi, m]),
        33 => scalar!(args, out, complete::carlson_rj, [x, y, z, p]),
        34 => scalar!(args, out, complete::carlson_rg, [x, y, z]),
        35 => scalar!(args, out, complete::ellippi, [n, m]),
        36 => scalar!(args, out, complete::ellippi_incomplete, [n, phi, m]),
        _ => bad("unknown function"),
    }
}

fn call_jacobi<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        37 => exec::<T, 2, 3>(args, &["u", "m"], out, |[u, m]| {
            jacobi::jacobi_sn_cn_dn_any_m(u, m).map(|(s, c, d)| [s, c, d])
        }),
        38 => scalar!(args, out, jacobi::jacobi_sn_any_m, [u, m]),
        39 => scalar!(args, out, jacobi::jacobi_cn_any_m, [u, m]),
        40 => scalar!(args, out, jacobi::jacobi_dn_any_m, [u, m]),
        41 => scalar!(args, out, jacobi::jacobi_arcsn, [x, m]),
        42 => scalar!(args, out, jacobi::jacobi_arccn, [x, m]),
        43 => scalar!(args, out, jacobi::jacobi_arcdn, [x, m]),
        44 => scalar!(args, out, jacobi::jacobi_epsilon, [u, m]),
        45 => scalar!(args, out, jacobi::jacobi_zeta, [u, m]),
        _ => bad("unknown function"),
    }
}

// Curve functions. A 64-bit whole number takes two slots, the high and the low 32 bits of its two's
// complement form, each an exact `f64`. A point takes five slots: infinity (0 or 1), x, y.
// A 128-bit result takes four slots of 32 bits, the high one first.
struct Reader<'a> {
    args: &'a [f64],
    at: usize,
}

impl Reader<'_> {
    fn slot(&mut self) -> Result<f64, Fault> {
        let v = self
            .args
            .get(self.at)
            .copied()
            .ok_or(Fault::BadCall("wrong argument count"))?;
        self.at += 1;
        Ok(v)
    }
    fn word(&mut self) -> Result<u64, Fault> {
        whole32(self.slot()?).map(u64::from)
    }
    fn u64(&mut self) -> Result<u64, Fault> {
        let hi = self.word()?;
        Ok((hi << 32) | self.word()?)
    }
    fn i64(&mut self) -> Result<i64, Fault> {
        self.u64().map(|v| i64::from_ne_bytes(v.to_ne_bytes()))
    }
    fn flag(&mut self) -> Result<bool, Fault> {
        match self.slot()?.to_bits() {
            b if b == 0.0f64.to_bits() => Ok(false),
            b if b == 1.0f64.to_bits() => Ok(true),
            _ => Err(Fault::BadCall("a flag is 0 or 1")),
        }
    }
    fn point(&mut self) -> Result<Point, Fault> {
        let infinity = self.flag()?;
        let (x, y) = (self.u64()?, self.u64()?);
        Ok(if infinity {
            Point::Infinity
        } else {
            Point::Affine { x, y }
        })
    }
    fn done(&self) -> Result<(), Fault> {
        if self.at == self.args.len() {
            Ok(())
        } else {
            Err(Fault::BadCall("wrong argument count"))
        }
    }
}

// A whole number below 2^32 that an `f64` holds, without a cast.
fn whole32(v: f64) -> Result<u32, Fault> {
    let bad = Fault::BadCall("a 32-bit part is a whole number below 4294967296");
    if !v.is_finite() || v < 0.0 || v >= 4_294_967_296.0 {
        return Err(bad);
    }
    let bits = v.to_bits();
    if bits == 0 {
        return Ok(0);
    }
    let exponent = (bits >> 52) & 0x7ff;
    let Some(e) = exponent.checked_sub(1023).filter(|e| *e <= 31) else {
        return Err(bad);
    };
    let mantissa = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    let shift = 52 - e;
    if mantissa & ((1u64 << shift) - 1) != 0 {
        return Err(bad);
    }
    u32::try_from(mantissa >> shift).map_err(|_| bad)
}

fn put_u64(out: &mut Vec<f64>, v: u64) {
    out.push(f64::from(u32::try_from(v >> 32).unwrap_or(0)));
    out.push(f64::from(u32::try_from(v & 0xffff_ffff).unwrap_or(0)));
}

fn put_i64(out: &mut Vec<f64>, v: i64) {
    put_u64(out, u64::from_ne_bytes(v.to_ne_bytes()));
}

fn put_i128(out: &mut Vec<f64>, v: i128) {
    for chunk in v.to_be_bytes().chunks(4) {
        let mut word = [0u8; 4];
        word.copy_from_slice(chunk);
        out.push(f64::from(u32::from_be_bytes(word)));
    }
}

fn put_point(out: &mut Vec<f64>, p: Point) {
    match p {
        Point::Infinity => {
            out.push(1.0);
            out.extend([0.0; 4]);
        }
        Point::Affine { x, y } => {
            out.push(0.0);
            put_u64(out, x);
            put_u64(out, y);
        }
    }
}

fn core<R>(r: Result<R, Error>, names: &[&str]) -> Result<R, Fault> {
    r.map_err(|e| Fault::Core(fault_of(&e, names)))
}

const AB: [&str; 2] = ["a", "b"];
const ABP: [&str; 3] = ["a", "b", "p"];

fn call_curve(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let mut r = Reader { args, at: 0 };
    let mut v = Vec::new();
    match function {
        54..=66 => curve_basic(function, &mut r, &mut v)?,
        67..=69 => curve_trace(function, &mut r, &mut v)?,
        _ => curve_l(function, &mut r, &mut v)?,
    }
    out.extend(v);
    Ok(())
}

fn curve_basic(function: u32, r: &mut Reader<'_>, v: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        54..=56 => {
            let (a, b) = (r.i64()?, r.i64()?);
            r.done()?;
            let c = core(Curve::new(a, b), &AB)?;
            match function {
                54 => put_i128(v, c.discriminant()),
                55 => v.push(core(c.j_invariant(), &AB)?),
                _ => {
                    let (n, d) = core(c.j_invariant_fraction(), &AB)?;
                    put_i128(v, n);
                    put_i128(v, d);
                }
            }
        }
        57..=64 => {
            let (a, b, p) = (r.i64()?, r.i64()?, r.u64()?);
            let first = if (57..=61).contains(&function) {
                Some(r.point()?)
            } else {
                None
            };
            let second = if function == 59 {
                Some(r.point()?)
            } else {
                None
            };
            let k = if function == 61 { Some(r.u64()?) } else { None };
            r.done()?;
            let c = core(CurveFp::new(a, b, p), &ABP)?;
            let one = first.unwrap_or(Point::Infinity);
            match function {
                57 => v.push(f64::from(u8::from(c.is_on_curve(one)))),
                58 => put_point(v, c.neg(one)),
                59 => put_point(v, c.add(one, second.unwrap_or(Point::Infinity))),
                60 => put_point(v, c.double(one)),
                61 => put_point(v, c.scalar_mul(one, k.unwrap_or(0))),
                63 => put_u64(v, c.point_count_legendre()),
                _ => {
                    let mut work = vec![0u64; curve::point_count_work_len(p)];
                    let n = if function == 62 {
                        c.point_count(&mut work)
                    } else {
                        c.point_count_bsgs(&mut work)
                    };
                    put_u64(v, core(n, &ABP)?);
                }
            }
        }
        65 | 66 => {
            let n = r.u64()?;
            r.done()?;
            if function == 65 {
                v.push(f64::from(
                    u32::try_from(curve::point_count_work_len(n)).unwrap_or(u32::MAX),
                ));
            } else {
                v.push(f64::from(u8::from(curve::is_prime(n))));
            }
        }
        _ => {}
    }
    Ok(())
}

fn curve_trace(function: u32, r: &mut Reader<'_>, v: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        67 => {
            let (p, count) = (r.u64()?, r.u64()?);
            r.done()?;
            put_i64(v, core(curve::frobenius_trace(p, count), &["p", "count"])?);
        }
        68 => {
            let (a_p, p) = (r.i64()?, r.u64()?);
            r.done()?;
            v.push(core(curve::sato_tate_angle(a_p, p), &["a_p", "p"])?);
        }
        69 => {
            let (a_p, p, good, s) = (r.i64()?, r.u64()?, r.flag()?, r.slot()?);
            r.done()?;
            v.push(core(
                curve::euler_factor(a_p, p, good, s),
                &["a_p", "p", "good", "s"],
            )?);
        }
        _ => {}
    }
    Ok(())
}

fn curve_l(function: u32, r: &mut Reader<'_>, v: &mut Vec<f64>) -> Result<(), Fault> {
    let args = r.args;
    if function == 70 {
        if args.len() % 3 != 0 {
            return bad("wrong argument count");
        }
        let n = args.len() / 3;
        let mut ap = Vec::with_capacity(n);
        for _ in 0..n {
            ap.push(r.i64()?);
        }
        let mut flags = Vec::with_capacity(n);
        for _ in 0..n {
            flags.push(r.flag()?);
        }
        let mut coeffs = vec![0i64; n];
        core(
            curve::l_coefficients(&ap, &flags, &mut coeffs),
            &["ap", "bad", "n", "out"],
        )?;
        for c in coeffs {
            put_i64(v, c);
        }
    } else {
        let (conductor, root, s) = if function == 72 {
            let n = r.u64()?;
            let w = r.slot()?;
            let magnitude = i32::try_from(whole32(w.abs())?)
                .map_err(|_| Fault::BadCall("the root number is a whole number"))?;
            let w = if w < 0.0 { -magnitude } else { magnitude };
            (n, w, 0.0)
        } else {
            (0, 0, r.slot()?)
        };
        let rest = args.len().saturating_sub(r.at);
        if rest % 2 != 0 {
            return bad("wrong argument count");
        }
        let mut coeffs = Vec::with_capacity(rest / 2);
        for _ in 0..rest / 2 {
            coeffs.push(r.i64()?);
        }
        let lv = if function == 72 {
            core(
                curve::l_value_at_1(&coeffs, conductor, root),
                &["coeffs", "n", "conductor", "root_number"],
            )?
        } else {
            core(curve::l_series(&coeffs, s), &["coeffs", "n", "s"])?
        };
        v.push(lv.value);
        v.push(lv.tail_bound);
    }
    Ok(())
}

/// Call the core function with the number `function`; the result values are appended to `out`.
///
/// `out` is unchanged on an error.
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or a list above 16777216 values;
/// [`Fault::Core`] for an error of the core.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return bad("argument list too long");
    }
    match function {
        0..=27 => call_c_part::<T>(function, args, out),
        28..=36 => call_complete::<T>(function, args, out),
        37..=45 => call_jacobi::<T>(function, args, out),
        46..=53 => call_complex::<T>(function, args, out),
        54..=72 => call_curve(function, args, out),
        _ => bad("unknown function"),
    }
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmEllipticErrorDetail,
}

fn empty_detail(code: i32) -> RmEllipticErrorDetail {
    RmEllipticErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State {
            args: Vec::new(),
            result: Vec::new(),
            detail: RmEllipticErrorDetail {
                code: 0,
                set: 0,
                expected: 0,
                found: 0,
                index: 0,
                expected_value: 0.0,
                found_value: 0.0,
                field: [0; 32],
                reason: [0; 128],
            },
        })
    };
}

/// Run the function on the argument list of the state; `single` rounds to `f32`.
/// Returns the status: 0, the C code of a core error, or 100.
#[must_use]
pub fn run(function: u32, single: bool) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = &mut *guard;
        state.result.clear();
        let outcome = if single && function >= 54 {
            Err(Fault::BadCall("curve functions have a double form only"))
        } else if single {
            call::<f32>(function, &state.args, &mut state.result)
        } else {
            call::<f64>(function, &state.args, &mut state.result)
        };
        match outcome {
            Ok(()) => {
                state.detail = empty_detail(RM_ELLIPTIC_OK);
                RM_ELLIPTIC_OK
            }
            Err(Fault::Core(f)) => {
                state.detail = f.detail();
                state.detail.code
            }
            Err(Fault::BadCall(why)) => {
                let mut d = empty_detail(RM_WASM_BAD);
                for (slot, b) in d.reason.iter_mut().zip(why.bytes().take(127)) {
                    *slot = c_char::from_ne_bytes([b]);
                }
                state.detail = d;
                RM_WASM_BAD
            }
        }
    })
}

const RM_WASM_BAD: i32 = RM_ELLIPTIC_WASM_BAD_CALL;

fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

/// Set the argument list to `count` zeros and return the address of the first value (0 if
/// `count` is above 16777216).
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_args(count: u32) -> u32 {
    let Ok(n) = usize::try_from(count) else {
        return 0;
    };
    if n > MAX_VALUES {
        return 0;
    }
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.args.clear();
        state.args.resize(n, 0.0);
        address(state.args.as_ptr())
    })
}

/// Call a function in `f64`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_call(function: u32) -> i32 {
    run(function, false)
}

/// Call a function after rounding each argument to `f32`; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_call_f32(function: u32) -> i32 {
    run(function, true)
}

/// The `_propagate` function of the C library.
type Propagate = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmEllipticErrorDetail,
) -> i32;

/// Function number, number of inputs, number of outputs, `_propagate` function.
/// Functions with a Complex argument have no entry: they are not in scope.
const PROPAGATE: [(u32, usize, usize, Propagate); 27] = [
    (0, 1, 1, rm_elliptic_ellipk_propagate),
    (1, 1, 1, rm_elliptic_ellipe_propagate),
    (2, 1, 1, rm_elliptic_nome_propagate),
    (3, 1, 1, rm_elliptic_parameter_from_nome_propagate),
    (4, 2, 1, rm_elliptic_jacobi_sn_propagate),
    (5, 2, 1, rm_elliptic_jacobi_cn_propagate),
    (6, 2, 1, rm_elliptic_jacobi_dn_propagate),
    (7, 2, 1, rm_elliptic_jacobi_am_propagate),
    (8, 2, 3, rm_elliptic_jacobi_sn_cn_dn_propagate),
    (28, 3, 1, rm_elliptic_carlson_rf_propagate),
    (29, 3, 1, rm_elliptic_carlson_rd_propagate),
    (30, 2, 1, rm_elliptic_carlson_rc_propagate),
    (31, 2, 1, rm_elliptic_ellipf_propagate),
    (32, 2, 1, rm_elliptic_ellipe_incomplete_propagate),
    (33, 4, 1, rm_elliptic_carlson_rj_propagate),
    (34, 3, 1, rm_elliptic_carlson_rg_propagate),
    (35, 2, 1, rm_elliptic_ellippi_propagate),
    (36, 3, 1, rm_elliptic_ellippi_incomplete_propagate),
    (37, 2, 3, rm_elliptic_jacobi_sn_cn_dn_any_m_propagate),
    (38, 2, 1, rm_elliptic_jacobi_sn_any_m_propagate),
    (39, 2, 1, rm_elliptic_jacobi_cn_any_m_propagate),
    (40, 2, 1, rm_elliptic_jacobi_dn_any_m_propagate),
    (41, 2, 1, rm_elliptic_jacobi_arcsn_propagate),
    (42, 2, 1, rm_elliptic_jacobi_arccn_propagate),
    (43, 2, 1, rm_elliptic_jacobi_arcdn_propagate),
    (44, 2, 1, rm_elliptic_jacobi_epsilon_propagate),
    (45, 2, 1, rm_elliptic_jacobi_zeta_propagate),
];

fn bad_state(state: &mut State, why: &str) -> i32 {
    let mut d = empty_detail(RM_WASM_BAD);
    for (slot, b) in d.reason.iter_mut().zip(why.bytes().take(127)) {
        *slot = c_char::from_ne_bytes([b]);
    }
    state.detail = d;
    RM_WASM_BAD
}

/// Uncertain call. The argument list is the `n` values, then the `n` standard deviations, then
/// (optional) the `n * n` correlation matrix, row by row. The result list has, for each output,
/// the value, the standard deviation, the note and the `n` partial derivatives.
/// Returns the status: 0, the code of an error of the C library, or 100.
#[must_use]
pub fn run_propagate(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = &mut *guard;
        state.result.clear();
        let Some(&(_, n, k, f)) = PROPAGATE.iter().find(|e| e.0 == function) else {
            return bad_state(state, "not in scope");
        };
        let len = state.args.len();
        if len != 2 * n && len != 2 * n + n * n {
            return bad_state(state, "wrong argument count");
        }
        let mut value = [0.0_f64; 3];
        let mut std_dev = [0.0_f64; 3];
        let mut note = [0_i32; 3];
        let mut grad = [0.0_f64; 12];
        let corr = if len > 2 * n {
            state
                .args
                .get(2 * n..)
                .map_or(core::ptr::null(), <[f64]>::as_ptr)
        } else {
            core::ptr::null()
        };
        let mut detail = empty_detail(RM_ELLIPTIC_OK);
        let args = state.args.as_ptr();
        // SAFETY: the argument list has 2n (or 2n + n*n) values and the output arrays hold up
        // to 3 outputs and 4 inputs, as `k` and `n` of the table say.
        let status = unsafe {
            f(
                args,
                args.wrapping_add(n),
                corr,
                value.as_mut_ptr(),
                std_dev.as_mut_ptr(),
                note.as_mut_ptr(),
                grad.as_mut_ptr(),
                &raw mut detail,
            )
        };
        state.detail = detail;
        if status == RM_ELLIPTIC_OK {
            for i in 0..k {
                state.result.push(value.get(i).copied().unwrap_or(f64::NAN));
                state
                    .result
                    .push(std_dev.get(i).copied().unwrap_or(f64::NAN));
                state
                    .result
                    .push(f64::from(note.get(i).copied().unwrap_or(0)));
                for j in 0..n {
                    state
                        .result
                        .push(grad.get(i * n + j).copied().unwrap_or(f64::NAN));
                }
            }
        }
        status
    })
}

/// Uncertain call in `f64`; see [`run_propagate`]. Returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_propagate(function: u32) -> i32 {
    run_propagate(function)
}

/// Address of the null-terminated text of a note of an uncertain result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_note_text(note: i32) -> u32 {
    address(rm_elliptic_note_text(note))
}

/// Address of the first result value.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_result_ptr() -> u32 {
    STATE.with(|cell| address(cell.borrow().result.as_ptr()))
}

/// Number of result values.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}

/// Address of the error record (the detail struct of the C library) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_error_ptr() -> u32 {
    STATE.with(|cell| address(&raw const cell.borrow().detail))
}

/// Number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the null-terminated name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |name| address(name.as_ptr()))
}

/// Address of the null-terminated name of a status: `bad_call` for 100, else the kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_status_name(status: i32) -> u32 {
    if status == RM_ELLIPTIC_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(rm_elliptic_error_kind_name(status))
    }
}

/// Address of the null-terminated version of the crate.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_wasm_version() -> u32 {
    address(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_elliptic_modular as math;

    fn set(args: &[f64]) {
        let p = rm_elliptic_wasm_args(u32::try_from(args.len()).unwrap());
        assert!(p != 0 || cfg!(not(target_arch = "wasm32")));
        STATE.with(|c| c.borrow_mut().args.copy_from_slice(args));
    }
    fn results() -> Vec<u64> {
        STATE.with(|c| c.borrow().result.iter().map(|v| v.to_bits()).collect())
    }
    fn detail() -> RmEllipticErrorDetail {
        STATE.with(|c| c.borrow().detail)
    }

    // One valid call; the result bits equal the bits of the core called directly.
    fn same<T: Float, const R: usize>(function: u32, args: &[f64], direct: Result<[T; R], Error>) {
        set(args);
        let status = run(function, size_of::<T>() == 4);
        assert_eq!(status, 0, "function {function}");
        let want: Vec<u64> = direct
            .unwrap()
            .iter()
            .map(|v| v.to_f64().to_bits())
            .collect();
        assert_eq!(results(), want, "function {function}");
    }

    fn all<T: Float>() {
        let a = T::from_f64;
        let (x, y, z, p, m) = (a(0.3), a(0.5), a(0.7), a(0.2), a(0.4));
        let w = |v: T| Ok([v]);
        let triple = |r: Result<(T, T, T), Error>| r.map(|(s, c, d)| [s, c, d]);
        same::<T, 1>(0, &[0.4], complete::ellipk(m).and_then(w));
        same::<T, 1>(1, &[0.4], complete::ellipe(m).and_then(w));
        same::<T, 1>(4, &[0.3, 0.4], jacobi::jacobi_sn(x, m).and_then(w));
        same::<T, 1>(5, &[0.3, 0.4], jacobi::jacobi_cn(x, m).and_then(w));
        same::<T, 1>(6, &[0.3, 0.4], jacobi::jacobi_dn(x, m).and_then(w));
        same::<T, 1>(7, &[0.3, 0.4], jacobi::jacobi_am(x, m).and_then(w));
        same::<T, 3>(8, &[0.3, 0.4], triple(jacobi::jacobi_sn_cn_dn(x, m)));
        same::<T, 1>(
            28,
            &[0.3, 0.5, 0.7],
            complete::carlson_rf(x, y, z).and_then(w),
        );
        same::<T, 1>(
            29,
            &[0.3, 0.5, 0.7],
            complete::carlson_rd(x, y, z).and_then(w),
        );
        same::<T, 1>(30, &[0.3, 0.5], complete::carlson_rc(x, y).and_then(w));
        same::<T, 1>(31, &[0.3, 0.4], complete::ellipf(x, m).and_then(w));
        same::<T, 1>(
            32,
            &[0.3, 0.4],
            complete::ellipe_incomplete(x, m).and_then(w),
        );
        same::<T, 1>(
            33,
            &[0.3, 0.5, 0.7, 0.2],
            complete::carlson_rj(x, y, z, p).and_then(w),
        );
        same::<T, 1>(
            34,
            &[0.3, 0.5, 0.7],
            complete::carlson_rg(x, y, z).and_then(w),
        );
        same::<T, 1>(35, &[0.2, 0.4], complete::ellippi(p, m).and_then(w));
        same::<T, 1>(
            36,
            &[0.2, 0.3, 0.4],
            complete::ellippi_incomplete(p, x, m).and_then(w),
        );
        same::<T, 3>(37, &[0.3, 0.4], triple(jacobi::jacobi_sn_cn_dn_any_m(x, m)));
        same::<T, 1>(38, &[0.3, 0.4], jacobi::jacobi_sn_any_m(x, m).and_then(w));
        same::<T, 1>(39, &[0.3, 0.4], jacobi::jacobi_cn_any_m(x, m).and_then(w));
        same::<T, 1>(40, &[0.3, 0.4], jacobi::jacobi_dn_any_m(x, m).and_then(w));
        same::<T, 1>(41, &[0.3, 0.4], jacobi::jacobi_arcsn(x, m).and_then(w));
        same::<T, 1>(42, &[0.3, 0.4], jacobi::jacobi_arccn(x, m).and_then(w));
        same::<T, 1>(43, &[0.9, 0.4], jacobi::jacobi_arcdn(a(0.9), m).and_then(w));
        same::<T, 1>(44, &[0.3, 0.4], jacobi::jacobi_epsilon(x, m).and_then(w));
        same::<T, 1>(45, &[0.3, 0.4], jacobi::jacobi_zeta(x, m).and_then(w));
    }

    #[test]
    fn row_functions_give_core_bits_f64() {
        all::<f64>();
    }

    #[test]
    fn row_functions_give_core_bits_f32() {
        all::<f32>();
    }

    fn remaining<T: Float>() {
        use math::{Complex, eta, jacobi_complex as jc, modular, nome, theta};
        let a = T::from_f64;
        let z = Complex::new(a(0.31), a(0.17));
        let q = Complex::new(a(0.2), a(0.03));
        let tau = Complex::new(a(1.3), a(0.4));
        let pair = |v: Complex<T>| [v.re, v.im];
        same(2, &[0.4], nome(a(0.4)).map(|v| [v]));
        same(3, &[0.2], nome::parameter_from_nome(a(0.2)).map(|v| [v]));
        same(
            9,
            &[0.31, 0.17, 0.4],
            jc::jacobi_sn_complex(z, a(0.4)).map(pair),
        );
        same(
            10,
            &[0.31, 0.17, 0.4],
            jc::jacobi_cn_complex(z, a(0.4)).map(pair),
        );
        same(
            11,
            &[0.31, 0.17, 0.4],
            jc::jacobi_dn_complex(z, a(0.4)).map(pair),
        );
        same(
            12,
            &[0.31, 0.17, 0.4],
            jc::jacobi_sn_cn_dn_complex(z, a(0.4))
                .map(|(s, c, d)| [s.re, s.im, c.re, c.im, d.re, d.im]),
        );
        for (number, direct) in [
            (13, theta::theta1(z, q)),
            (14, theta::theta2(z, q)),
            (15, theta::theta3(z, q)),
            (16, theta::theta4(z, q)),
            (47, theta::theta1_prime(z, q)),
            (48, theta::theta2_prime(z, q)),
            (49, theta::theta3_prime(z, q)),
            (50, theta::theta4_prime(z, q)),
        ] {
            same(number, &[0.31, 0.17, 0.2, 0.03], direct.map(pair));
        }
        for (number, direct) in [
            (17, eta::dedekind_eta(tau)),
            (46, eta::eisenstein_e2(tau)),
            (18, modular::eisenstein_e4(tau)),
            (19, modular::eisenstein_e6(tau)),
            (20, modular::modular_discriminant(tau)),
            (21, modular::klein_j(tau)),
            (22, modular::weierstrass_g2(tau)),
            (23, modular::weierstrass_g3(tau)),
        ] {
            same(number, &[1.3, 0.4], direct.map(pair));
        }
        for (number, direct) in [
            (24, modular::weierstrass_p(z, tau)),
            (25, modular::weierstrass_p_prime(z, tau)),
            (52, modular::weierstrass_zeta(z, tau)),
            (53, modular::weierstrass_sigma(z, tau)),
        ] {
            same(number, &[0.31, 0.17, 1.3, 0.4], direct.map(pair));
        }
        same(
            51,
            &[0.31, 0.17, 1.3, 0.4],
            theta::theta_tau(z, tau)
                .map(|[a, b, c, d]| [a.re, a.im, b.re, b.im, c.re, c.im, d.re, d.im]),
        );
        reduction::<T>(tau);
    }

    fn reduction<T: Float>(tau: Complex<T>) {
        let r = modular_group::reduce_tau(tau).unwrap();
        set(&[1.3, 0.4]);
        assert_eq!(run(26, size_of::<T>() == 4), 0);
        // This input requires both a shift and an inversion; its matrix is exact.
        assert_eq!((r.a, r.b, r.c, r.d), (1, -2, 1, -1));
        assert_eq!(
            results(),
            [
                r.tau.re.to_f64(),
                r.tau.im.to_f64(),
                1.0,
                -2.0,
                1.0,
                -1.0,
                f64::from(r.eta_root)
            ]
            .map(f64::to_bits)
        );
    }

    #[test]
    fn remaining_functions_give_core_bits_f64() {
        remaining::<f64>();
    }

    #[test]
    fn remaining_functions_give_core_bits_f32() {
        remaining::<f32>();
    }

    #[test]
    fn remaining_core_errors_give_c_code_and_field() {
        use math::{Complex, eta, jacobi_complex as jc, modular, nome, theta};
        fn errors<T: Float>() {
            let a = T::from_f64;
            let z = Complex::new(a(0.3), a(0.2));
            let bad = Complex::new(a(0.0), a(-1.0));
            for (number, args, names, error, field) in [
                (
                    9,
                    vec![0.3, 0.2, 2.0],
                    vec!["z", "m"],
                    jc::jacobi_sn_complex(z, a(2.0)).unwrap_err(),
                    c"m",
                ),
                (
                    26,
                    vec![0.0, -1.0],
                    vec!["tau"],
                    modular_group::reduce_tau(bad).unwrap_err(),
                    c"tau",
                ),
                (
                    17,
                    vec![0.0, -1.0],
                    vec!["tau"],
                    eta::dedekind_eta(bad).unwrap_err(),
                    c"tau",
                ),
                (2, vec![2.0], vec!["m"], nome(a(2.0)).unwrap_err(), c"m"),
                (
                    13,
                    vec![0.3, 0.2, 0.0, -1.0],
                    vec!["z", "q"],
                    theta::theta1(z, bad).unwrap_err(),
                    c"q",
                ),
                (
                    24,
                    vec![0.3, 0.2, 0.0, -1.0],
                    vec!["z", "tau"],
                    modular::weierstrass_p(z, bad).unwrap_err(),
                    c"tau",
                ),
            ] {
                set(&args);
                assert_eq!(run(number, size_of::<T>() == 4), math_code(&error, &names));
                let d = detail();
                assert_eq!(d.code, math_code(&error, &names));
                assert_eq!(
                    d.field
                        .iter()
                        .take(field.to_bytes().len() + 1)
                        .copied()
                        .collect::<Vec<_>>(),
                    field
                        .to_bytes_with_nul()
                        .iter()
                        .map(|b| c_char::from_ne_bytes([*b]))
                        .collect::<Vec<_>>()
                );
                assert_eq!(results(), Vec::<u64>::new());
            }
        }
        fn math_code(e: &Error, names: &[&str]) -> i32 {
            ricemath_elliptic_modular_capi::error_code(e, names)
        }
        errors::<f64>();
        errors::<f32>();
    }

    #[test]
    fn remaining_wrong_counts_clear_results() {
        for (number, count) in [
            (2, 1),
            (3, 1),
            (9, 3),
            (10, 3),
            (11, 3),
            (12, 3),
            (13, 4),
            (14, 4),
            (15, 4),
            (16, 4),
            (17, 2),
            (18, 2),
            (19, 2),
            (20, 2),
            (21, 2),
            (22, 2),
            (23, 2),
            (24, 4),
            (25, 4),
            (26, 2),
            (46, 2),
            (47, 4),
            (48, 4),
            (49, 4),
            (50, 4),
            (51, 4),
            (52, 4),
            (53, 4),
        ] {
            for single in [false, true] {
                for wrong in [count - 1, count + 1] {
                    set(&[0.4]);
                    assert_eq!(run(0, single), 0);
                    set(&vec![0.1; wrong]);
                    assert_eq!(run(number, single), 100);
                    assert_eq!(results(), Vec::<u64>::new());
                    assert_eq!(detail().code, 100);
                }
            }
        }
    }

    #[test]
    fn core_error_gives_c_code_and_field() {
        for (function, args, names) in [
            (0_u32, vec![2.0], vec!["m"]),
            (4, vec![0.3, 2.0], vec!["u", "m"]),
        ] {
            set(&args);
            let status = run(function, false);
            let e = match function {
                0 => complete::ellipk(2.0_f64).unwrap_err(),
                _ => jacobi::jacobi_sn(0.3_f64, 2.0).unwrap_err(),
            };
            assert_eq!(
                status,
                ricemath_elliptic_modular_capi::error_code(&e, &names)
            );
            assert_ne!(status, 0);
            assert_eq!(results(), Vec::<u64>::new());
            let d = detail();
            assert_eq!(d.code, status);
            assert_eq!(d.field.first().copied(), Some(c_char::from_ne_bytes(*b"m")));
        }
    }

    #[test]
    fn wrong_count_or_number_gives_100_and_empty_result() {
        set(&[0.4]);
        assert_eq!(run(0, false), 0);
        assert_eq!(results().len(), 1);
        for (function, args) in [
            (0_u32, vec![0.4, 0.5]),
            (4, vec![0.1]),
            (999, vec![0.4]),
            (2, vec![0.4, 0.5]),
        ] {
            set(&args);
            assert_eq!(run(function, false), RM_ELLIPTIC_WASM_BAD_CALL);
            assert_eq!(results(), Vec::<u64>::new());
            assert_eq!(run(function, true), RM_ELLIPTIC_WASM_BAD_CALL);
            assert_eq!(detail().code, 100);
        }
    }

    #[test]
    fn long_list_is_bad_call() {
        let mut out = Vec::new();
        let args = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(
            call::<f64>(0, &args, &mut out),
            Err(Fault::BadCall(_))
        ));
        assert_eq!(out, Vec::<f64>::new());
        assert_eq!(rm_elliptic_wasm_args(u32::MAX), 0);
    }

    #[test]
    fn function_names_count_matches_c_export_lines() {
        let source = include_str!("../../capi/src/lib.rs");
        let lines = source
            .lines()
            .filter(|l| l.starts_with("direct! {") || l.starts_with("reduced_call! {"))
            .count();
        assert_eq!(lines, C_LINES + 8);
        assert_eq!(lines - 8 + APPENDED, FUNCTION_NAMES.len());
        assert_eq!(
            rm_elliptic_wasm_function_count() as usize,
            FUNCTION_NAMES.len()
        );
        assert_eq!(
            FUNCTION_NAMES.get(28).map(|n| n.to_bytes()),
            Some(&b"carlson_rf"[..])
        );
        let _ = math::VERSION;
    }
}
