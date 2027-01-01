//! Stateless C interface to `ricemath-elliptic-modular`.
//! Outputs are written as each function documents; returned texts are static.
//! Elliptic parameters use `m = k^2`. Scalar errors leave outputs unchanged.
//! Batch calls fill all rows, with NaN for failed elements.
//! The last argument `detail` of each function that can fail is null or a caller-owned
//! [`RmEllipticErrorDetail`]; the library keeps no error between calls.
//! Complex arithmetic methods and operators are omitted: C callers provide that
//! arithmetic; these exports cover functions of the specs.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_elliptic_modular::curve::{self, Curve, CurveFp, Point};
use ricemath_elliptic_modular::uncertain::{Propagated, Unavailable, UncertainError};
use ricemath_elliptic_modular::{
    Complex, Error, Float, Reduced, complete, eta, jacobi, jacobi_complex, modular, modular_group,
    nome, theta,
};

// The core functions return errors and do not panic. A static library is the last
// Rust artifact of a firmware image, so it must hold the handler. Firmware links
// one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_ELLIPTIC_OK: i32 = 0;
/// Invalid input.
pub const RM_ELLIPTIC_INVALID_INPUT: i32 = 1;
/// Valid input outside the supported domain.
pub const RM_ELLIPTIC_UNSUPPORTED: i32 = 2;
/// No finite value.
pub const RM_ELLIPTIC_NO_VALUE: i32 = 3;
/// Iteration did not converge.
pub const RM_ELLIPTIC_NO_CONVERGENCE: i32 = 4;
/// Null output pointer.
pub const RM_ELLIPTIC_NULL_POINTER: i32 = 5;
/// A panic was caught.
pub const RM_ELLIPTIC_PANIC: i32 = 6;
/// A core error variant unknown to this interface.
pub const RM_ELLIPTIC_UNKNOWN_ERROR: i32 = 7;
/// A `std_dev` is negative, infinite or NaN (uncertain calls).
pub(crate) const RM_ELLIPTIC_BAD_STD_DEV: i32 = 8;
/// The correlation matrix is not valid (uncertain calls).
pub(crate) const RM_ELLIPTIC_BAD_CORRELATION: i32 = 9;
/// No output has an uncertain value (uncertain calls).
pub(crate) const RM_ELLIPTIC_UNAVAILABLE: i32 = 10;

/// Three Jacobi elliptic function values in C field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticSnCnDn<T> {
    /// Jacobi sine.
    pub sn: T,
    /// Jacobi cosine.
    pub cn: T,
    /// Jacobi delta amplitude.
    pub dn: T,
}

impl<T: Float> From<(T, T, T)> for RmEllipticSnCnDn<T> {
    fn from((sn, cn, dn): (T, T, T)) -> Self {
        Self { sn, cn, dn }
    }
}

/// A complex number in C field order, passed by value.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticComplex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

/// Three complex Jacobi values in C field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticSnCnDnComplex<T> {
    /// Jacobi sine.
    pub sn: RmEllipticComplex<T>,
    /// Jacobi cosine.
    pub cn: RmEllipticComplex<T>,
    /// Jacobi delta amplitude.
    pub dn: RmEllipticComplex<T>,
}

/// Four theta values in theta1 through theta4 order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticTheta<T> {
    /// The odd theta value.
    pub theta1: RmEllipticComplex<T>,
    /// The half-integer cosine value.
    pub theta2: RmEllipticComplex<T>,
    /// The integer cosine value.
    pub theta3: RmEllipticComplex<T>,
    /// The alternating integer cosine value.
    pub theta4: RmEllipticComplex<T>,
}
impl<T> From<[Complex<T>; 4]> for RmEllipticTheta<T> {
    fn from([a, b, c, d]: [Complex<T>; 4]) -> Self {
        Self {
            theta1: a.into(),
            theta2: b.into(),
            theta3: c.into(),
            theta4: d.into(),
        }
    }
}

/// A reduced point, its modular matrix and eta root index.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticReduced<T> {
    /// The reduced point.
    pub tau: RmEllipticComplex<T>,
    /// The matrix entry `a`.
    pub a: i64,
    /// The matrix entry `b`.
    pub b: i64,
    /// The matrix entry `c`.
    pub c: i64,
    /// The matrix entry `d`.
    pub d: i64,
    /// Index of the eta root `exp(i pi eta_root / 12)`.
    pub eta_root: u8,
}

impl<T> From<Complex<T>> for RmEllipticComplex<T> {
    fn from(Complex { re, im }: Complex<T>) -> Self {
        Self { re, im }
    }
}
impl<T> From<RmEllipticComplex<T>> for Complex<T> {
    fn from(RmEllipticComplex { re, im }: RmEllipticComplex<T>) -> Self {
        Self { re, im }
    }
}
impl<T> From<(Complex<T>, Complex<T>, Complex<T>)> for RmEllipticSnCnDnComplex<T> {
    fn from((sn, cn, dn): (Complex<T>, Complex<T>, Complex<T>)) -> Self {
        Self {
            sn: sn.into(),
            cn: cn.into(),
            dn: dn.into(),
        }
    }
}
impl<T> From<Reduced<T>> for RmEllipticReduced<T> {
    fn from(
        Reduced {
            tau,
            a,
            b,
            c,
            d,
            eta_root,
        }: Reduced<T>,
    ) -> Self {
        Self {
            tau: tau.into(),
            a,
            b,
            c,
            d,
            eta_root,
        }
    }
}
impl<T> From<RmEllipticReduced<T>> for Reduced<T> {
    fn from(
        RmEllipticReduced {
            tau,
            a,
            b,
            c,
            d,
            eta_root,
        }: RmEllipticReduced<T>,
    ) -> Self {
        Self {
            tau: tau.into(),
            a,
            b,
            c,
            d,
            eta_root,
        }
    }
}

/// Bit of `set`: `expected` is valid.
pub const RM_ELLIPTIC_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` is valid.
pub const RM_ELLIPTIC_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` is valid.
pub const RM_ELLIPTIC_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` is valid.
pub const RM_ELLIPTIC_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` is valid.
pub const RM_ELLIPTIC_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error detail. A number is valid only if its bit in `set` is set; else it is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticErrorDetail {
    /// The full error code, the same as the returned value.
    pub code: i32,
    /// Bits of the valid number fields.
    pub set: u32,
    /// Expected count or size (bit 1).
    pub expected: u64,
    /// Found count or size (bit 2).
    pub found: u64,
    /// Index of an element (bit 4).
    pub index: u64,
    /// Expected value (bit 8).
    pub expected_value: f64,
    /// Found value (bit 16).
    pub found_value: f64,
    /// Name of the core argument, UTF-8, null-terminated, empty if none.
    pub field: [c_char; 32],
    /// Reason of the error, UTF-8, null-terminated.
    pub reason: [c_char; 128],
}

/// A small error record: the code, the core name and the reason.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Build the [`Fault`] of a core error using the names in C parameter order.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } | Error::Unsupported { name, reason } => {
            (*name, *reason)
        }
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

fn copy_text(text: &str, dst: &mut [c_char]) {
    let mut end = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    for (slot, b) in dst.iter_mut().zip(text.as_bytes().iter().take(end)) {
        *slot = c_char::from_ne_bytes([*b]);
    }
}

impl Fault {
    /// Fill a detail struct; texts are cut at a character boundary and end with a 0.
    #[must_use]
    pub fn detail(&self) -> RmEllipticErrorDetail {
        let mut d = RmEllipticErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}

fn finish(result: Result<(), Fault>, detail: *mut RmEllipticErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (
            RM_ELLIPTIC_OK,
            RmEllipticErrorDetail {
                code: RM_ELLIPTIC_OK,
                set: 0,
                expected: 0,
                found: 0,
                index: 0,
                expected_value: 0.0,
                found_value: 0.0,
                field: [0; 32],
                reason: [0; 128],
            },
        ),
        Err(f) => (f.code, f.detail()),
    };
    if !detail.is_null() {
        // SAFETY: The caller guarantees a null or writable aligned detail; null was checked.
        unsafe { detail.write(value) };
    }
    code
}

enum Fail {
    Null(&'static str),
    Core(Error),
    /// A new error kind: the kind, the parameter that gives the position, the core name, the reason.
    Kind(i32, &'static str, &'static str, &'static str),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}

fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params
        .iter()
        .position(|p| *p == name)
        .and_then(|position| i32::try_from(position + 1).ok())
        .and_then(|position| position.checked_mul(256))
        .and_then(|position| position.checked_add(kind))
        .unwrap_or(kind)
}

/// Encode a core error using the names in C parameter order.
/// Unknown names produce the kind alone; known names add `256 * (position + 1)`.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_ELLIPTIC_INVALID_INPUT, name, params),
        Error::Unsupported { name, .. } => at(RM_ELLIPTIC_UNSUPPORTED, name, params),
        Error::NoValue { .. } => RM_ELLIPTIC_NO_VALUE,
        Error::NoConvergence { .. } => RM_ELLIPTIC_NO_CONVERGENCE,
        _ => RM_ELLIPTIC_UNKNOWN_ERROR,
    }
}

fn guard(params: &[&str], f: impl FnOnce() -> Result<(), Fail>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(f());
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(Fail::Null(name))) => Err(Fault {
            code: at(RM_ELLIPTIC_NULL_POINTER, name, params),
            field: name,
            reason: "the pointer is null",
        }),
        Ok(Err(Fail::Core(e))) => Err(fault_of(&e, params)),
        Ok(Err(Fail::Kind(kind, name, field, reason))) => Err(Fault {
            code: at(kind, name, params),
            field,
            reason,
        }),
        Err(_) => Err(Fault {
            code: RM_ELLIPTIC_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
    }
}

fn not_null<T>(p: *const T, name: &'static str) -> Result<(), Fail> {
    if p.is_null() {
        Err(Fail::Null(name))
    } else {
        Ok(())
    }
}

macro_rules! kind {
    (real, $t:ty) => { $t };
    (triple, $t:ty) => { RmEllipticSnCnDn<$t> };
    (complex, $t:ty) => { RmEllipticComplex<$t> };
    (complex_triple, $t:ty) => { RmEllipticSnCnDnComplex<$t> };
    (theta_quad, $t:ty) => { RmEllipticTheta<$t> };
    (reduced, $t:ty) => { RmEllipticReduced<$t> };
}
macro_rules! argument {
    (complex, $x:ident) => {
        Complex::from($x)
    };
    (real, $x:ident) => {
        $x
    };
}
macro_rules! direct {
    ($doc:literal, $name:ident, $f32:ident, $path:path,
     ($($arg:ident: $kind:ident),+) -> $out:ident) => {
        direct!(@one $doc, $name, $path, ($($arg: $kind),+) -> $out, f64);
        direct!(@one $doc, $f32, $path, ($($arg: $kind),+) -> $out, f32);
    };
    (@one $doc:literal, $name:ident, $path:path,
     ($($arg:ident: $kind:ident),+) -> $out:ident, $t:ty) => {
        #[doc = $doc]
        /// Writes the result to `out` only on success (code 0).
        ///
        /// # Safety
        /// A non-null `out` must be aligned and writable for one output value.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. The library does not check overlap. A thread or task
        /// uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t)),+,
                                      out: *mut kind!($out, $t),
                                      detail: *mut RmEllipticErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg),)+ "out"], || {
                not_null(out, "out")?;
                let value = $path($(argument!($kind, $arg)),+)?;
                // SAFETY: The caller guarantees a writable aligned output; null was checked above.
                unsafe { out.write(value.into()); }
                Ok(())
            }), detail)
        }
    };
}

direct! { "The complete elliptic integral of the first kind `K(m)`.", rm_elliptic_ellipk, rm_elliptic_ellipk_f32, complete::ellipk, (m: real) -> real }
direct! { "The complete elliptic integral of the second kind `E(m)`.", rm_elliptic_ellipe, rm_elliptic_ellipe_f32, complete::ellipe, (m: real) -> real }
direct! { "The elliptic nome `q(m) = exp(-pi K(1 - m) / K(m))`.", rm_elliptic_nome, rm_elliptic_nome_f32, nome, (m: real) -> real }
direct! { "The parameter `m(q) = (theta2(0, q) / theta3(0, q))^4` of an elliptic nome.", rm_elliptic_parameter_from_nome, rm_elliptic_parameter_from_nome_f32, nome::parameter_from_nome, (q: real) -> real }
direct! { "The Jacobi elliptic function `sn(u | m)`.", rm_elliptic_jacobi_sn, rm_elliptic_jacobi_sn_f32, jacobi::jacobi_sn, (u: real, m: real) -> real }
direct! { "The Jacobi elliptic function `cn(u | m)`.", rm_elliptic_jacobi_cn, rm_elliptic_jacobi_cn_f32, jacobi::jacobi_cn, (u: real, m: real) -> real }
direct! { "The Jacobi elliptic function `dn(u | m)`.", rm_elliptic_jacobi_dn, rm_elliptic_jacobi_dn_f32, jacobi::jacobi_dn, (u: real, m: real) -> real }
direct! { "The Jacobi amplitude `am(u | m)`, continuous in `u` (`am(u + 2 K(m)) = am(u) + pi`).", rm_elliptic_jacobi_am, rm_elliptic_jacobi_am_f32, jacobi::jacobi_am, (u: real, m: real) -> real }
direct! { "The Jacobi elliptic functions `sn(u | m)`, `cn(u | m)` and `dn(u | m)`.", rm_elliptic_jacobi_sn_cn_dn, rm_elliptic_jacobi_sn_cn_dn_f32, jacobi::jacobi_sn_cn_dn, (u: real, m: real) -> triple }

direct! { "Complex Jacobi `sn(z | m)`, with `m = k^2`.", rm_elliptic_jacobi_sn_complex, rm_elliptic_jacobi_sn_complex_f32, jacobi_complex::jacobi_sn_complex, (z: complex, m: real) -> complex }
direct! { "Complex Jacobi `cn(z | m)`, with `m = k^2`.", rm_elliptic_jacobi_cn_complex, rm_elliptic_jacobi_cn_complex_f32, jacobi_complex::jacobi_cn_complex, (z: complex, m: real) -> complex }
direct! { "Complex Jacobi `dn(z | m)`, with `m = k^2`.", rm_elliptic_jacobi_dn_complex, rm_elliptic_jacobi_dn_complex_f32, jacobi_complex::jacobi_dn_complex, (z: complex, m: real) -> complex }
direct! { "Complex Jacobi `(sn, cn, dn)(z | m)`, with `m = k^2`.", rm_elliptic_jacobi_sn_cn_dn_complex, rm_elliptic_jacobi_sn_cn_dn_complex_f32, jacobi_complex::jacobi_sn_cn_dn_complex, (z: complex, m: real) -> complex_triple }
direct! { "Jacobi theta1 with nome `q = exp(i pi tau)` and principal `q^(1/4)`.", rm_elliptic_theta1, rm_elliptic_theta1_f32, theta::theta1, (z: complex, q: complex) -> complex }
direct! { "Jacobi theta2 with nome `q = exp(i pi tau)` and principal `q^(1/4)`.", rm_elliptic_theta2, rm_elliptic_theta2_f32, theta::theta2, (z: complex, q: complex) -> complex }
direct! { "Jacobi theta3 with nome `q = exp(i pi tau)` and principal `q^(1/4)`.", rm_elliptic_theta3, rm_elliptic_theta3_f32, theta::theta3, (z: complex, q: complex) -> complex }
direct! { "Jacobi theta4 with nome `q = exp(i pi tau)` and principal `q^(1/4)`.", rm_elliptic_theta4, rm_elliptic_theta4_f32, theta::theta4, (z: complex, q: complex) -> complex }
direct! { "Dedekind eta, using `q = exp(2 pi i tau)` in modular q-series.", rm_elliptic_dedekind_eta, rm_elliptic_dedekind_eta_f32, eta::dedekind_eta, (tau: complex) -> complex }
direct! { "Quasi-modular Eisenstein E2, using `q = exp(2 pi i tau)` in its series.", rm_elliptic_eisenstein_e2, rm_elliptic_eisenstein_e2_f32, eta::eisenstein_e2, (tau: complex) -> complex }
direct! { "Eisenstein E4, using `q = exp(2 pi i tau)` in modular q-series.", rm_elliptic_eisenstein_e4, rm_elliptic_eisenstein_e4_f32, modular::eisenstein_e4, (tau: complex) -> complex }
direct! { "Eisenstein E6, using `q = exp(2 pi i tau)` in modular q-series.", rm_elliptic_eisenstein_e6, rm_elliptic_eisenstein_e6_f32, modular::eisenstein_e6, (tau: complex) -> complex }
direct! { "Modular discriminant, using `q = exp(2 pi i tau)` in modular q-series.", rm_elliptic_modular_discriminant, rm_elliptic_modular_discriminant_f32, modular::modular_discriminant, (tau: complex) -> complex }
direct! { "Klein j, using `q = exp(2 pi i tau)` in modular q-series.", rm_elliptic_klein_j, rm_elliptic_klein_j_f32, modular::klein_j, (tau: complex) -> complex }
direct! { "Weierstrass g2 for periods 1 and tau, using `q = exp(2 pi i tau)` in modular q-series.", rm_elliptic_weierstrass_g2, rm_elliptic_weierstrass_g2_f32, modular::weierstrass_g2, (tau: complex) -> complex }
direct! { "Weierstrass g3 for periods 1 and tau, using `q = exp(2 pi i tau)` in modular q-series.", rm_elliptic_weierstrass_g3, rm_elliptic_weierstrass_g3_f32, modular::weierstrass_g3, (tau: complex) -> complex }
direct! { "Weierstrass p for periods 1 and tau; modular q-series use `exp(2 pi i tau)`.", rm_elliptic_weierstrass_p, rm_elliptic_weierstrass_p_f32, modular::weierstrass_p, (z: complex, tau: complex) -> complex }
direct! { "Weierstrass p prime for periods 1 and tau; modular q-series use `exp(2 pi i tau)`.", rm_elliptic_weierstrass_p_prime, rm_elliptic_weierstrass_p_prime_f32, modular::weierstrass_p_prime, (z: complex, tau: complex) -> complex }
direct! { "Reduce the period ratio tau to the modular fundamental domain.", rm_elliptic_reduce_tau, rm_elliptic_reduce_tau_f32, modular_group::reduce_tau, (tau: complex) -> reduced }

// Table calls write successful elements and NaNs even when a scalar element fails.
macro_rules! batch_call {
    ($name:ident, $scalar:path, $param:literal) => {
        /// Evaluate a table of doubles; fill all elements and return the first scalar error.
        /// `first_error` is the failing index, or `SIZE_MAX` on success. Length errors
        /// leave both outputs unchanged. Empty arrays may use null pointers.
        /// # Safety
        /// Nonempty `input` and `out` are aligned and valid for their stated lengths,
        /// and do not overlap. `first_error` is aligned and writable for one usize.
        /// `detail` is null or aligned and writable for one detail struct.
        /// Outputs and detail do not overlap any other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            input: *const f64,
            len: usize,
            out: *mut f64,
            out_len: usize,
            first_error: *mut usize,
            detail: *mut RmEllipticErrorDetail,
        ) -> i32 {
            finish(
                guard(&[$param, "len", "out", "out_len", "first_error"], || {
                    if len != 0 {
                        not_null(input, $param)?;
                    }
                    if out_len != 0 {
                        not_null(out, "out")?;
                    }
                    not_null(first_error, "first_error")?;
                    if len != out_len || len > isize::MAX as usize / core::mem::size_of::<f64>() {
                        return Err(Fail::Kind(
                            RM_ELLIPTIC_INVALID_INPUT,
                            "out_len",
                            "out_len",
                            "input and output lengths must match and fit in isize",
                        ));
                    }
                    let mut first = None;
                    for index in 0..len {
                        // SAFETY: The caller provides len readable doubles and index is below len.
                        let x = unsafe { input.add(index).read() };
                        let y = match $scalar(x) {
                            Ok(value) => value,
                            Err(error) => {
                                first.get_or_insert((index, error));
                                f64::NAN
                            }
                        };
                        // SAFETY: The caller provides len writable doubles and index is below len.
                        unsafe {
                            out.add(index).write(y);
                        }
                    }
                    // SAFETY: The caller provides one writable usize; null was checked above.
                    unsafe {
                        first_error.write(first.map_or(usize::MAX, |(index, _)| index));
                    }
                    first.map_or(Ok(()), |(_, error)| Err(Fail::Core(error)))
                }),
                detail,
            )
        }
    };
}

batch_call! { rm_elliptic_ellipk_batch, complete::ellipk, "m" }
batch_call! { rm_elliptic_ellipe_batch, complete::ellipe, "m" }
batch_call! { rm_elliptic_nome_batch, nome, "m" }
batch_call! { rm_elliptic_parameter_from_nome_batch, nome::parameter_from_nome, "q" }

macro_rules! reduced_call {
    ($doc:literal, $name:ident, $f32:ident, $path:path, (tau: complex) -> complex) => {
        reduced_call!(@one $doc, $name, $path, f64);
        reduced_call!(@one $doc, $f32, $path, f32);
    };
    (@one $doc:literal, $name:ident, $path:path, $t:ty) => {
        #[doc = $doc]
        /// Writes `out` only on success. This method does not validate tau or check overflow.
        /// # Safety
        /// Non-null `r` must be aligned and readable for one reduction; non-null `out`
        /// must be aligned and writable for one complex value. `detail` is null or aligned
        /// and writable for one detail struct. The arguments must not overlap; each
        /// concurrent call uses its own output and detail.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(r: *const RmEllipticReduced<$t>,
            tau: RmEllipticComplex<$t>, out: *mut RmEllipticComplex<$t>,
            detail: *mut RmEllipticErrorDetail) -> i32 {
            finish(guard(&["r", "tau", "out"], || {
                not_null(r, "r")?;
                not_null(out, "out")?;
                // SAFETY: The caller guarantees a readable aligned reduction; null was checked.
                let reduced = Reduced::from(unsafe { r.read() });
                let value = $path(&reduced, tau.into());
                // SAFETY: The caller guarantees a writable aligned output; null was checked.
                unsafe { out.write(value.into()); }
                Ok(())
            }), detail)
        }
    };
}
reduced_call! { "The factor `c tau + d` at the original period ratio tau.", rm_elliptic_automorphy_factor, rm_elliptic_automorphy_factor_f32, Reduced::automorphy_factor, (tau: complex) -> complex }

direct! { "Carlson symmetric first-kind integral `RF(x, y, z)`.", rm_elliptic_carlson_rf, rm_elliptic_carlson_rf_f32, complete::carlson_rf, (x: real, y: real, z: real) -> real }
direct! { "Carlson symmetric second-kind integral `RD(x, y, z)`.", rm_elliptic_carlson_rd, rm_elliptic_carlson_rd_f32, complete::carlson_rd, (x: real, y: real, z: real) -> real }
direct! { "Carlson degenerate integral `RC(x, y)`, with the principal value for negative y.", rm_elliptic_carlson_rc, rm_elliptic_carlson_rc_f32, complete::carlson_rc, (x: real, y: real) -> real }
direct! { "The incomplete elliptic integral of the first kind `F(phi | m)`.", rm_elliptic_ellipf, rm_elliptic_ellipf_f32, complete::ellipf, (phi: real, m: real) -> real }
direct! { "The incomplete elliptic integral of the second kind `E(phi | m)`.", rm_elliptic_ellipe_incomplete, rm_elliptic_ellipe_incomplete_f32, complete::ellipe_incomplete, (phi: real, m: real) -> real }
direct! { "Carlson symmetric third-kind integral `RJ(x, y, z, p)`.", rm_elliptic_carlson_rj, rm_elliptic_carlson_rj_f32, complete::carlson_rj, (x: real, y: real, z: real, p: real) -> real }
direct! { "Carlson symmetric integral `RG(x, y, z)`.", rm_elliptic_carlson_rg, rm_elliptic_carlson_rg_f32, complete::carlson_rg, (x: real, y: real, z: real) -> real }
direct! { "The complete elliptic integral of the third kind `Pi(n | m)`.", rm_elliptic_ellippi, rm_elliptic_ellippi_f32, complete::ellippi, (n: real, m: real) -> real }
direct! { "The incomplete elliptic integral of the third kind `Pi(n; phi | m)`.", rm_elliptic_ellippi_incomplete, rm_elliptic_ellippi_incomplete_f32, complete::ellippi_incomplete, (n: real, phi: real, m: real) -> real }

direct! { "Jacobi sn, cn, dn for every finite parameter m.", rm_elliptic_jacobi_sn_cn_dn_any_m, rm_elliptic_jacobi_sn_cn_dn_any_m_f32, jacobi::jacobi_sn_cn_dn_any_m, (u: real, m: real) -> triple }
direct! { "Jacobi sn for every finite parameter m.", rm_elliptic_jacobi_sn_any_m, rm_elliptic_jacobi_sn_any_m_f32, jacobi::jacobi_sn_any_m, (u: real, m: real) -> real }
direct! { "Jacobi cn for every finite parameter m.", rm_elliptic_jacobi_cn_any_m, rm_elliptic_jacobi_cn_any_m_f32, jacobi::jacobi_cn_any_m, (u: real, m: real) -> real }
direct! { "Jacobi dn for every finite parameter m.", rm_elliptic_jacobi_dn_any_m, rm_elliptic_jacobi_dn_any_m_f32, jacobi::jacobi_dn_any_m, (u: real, m: real) -> real }
direct! { "Principal inverse Jacobi sn, in [-K, K].", rm_elliptic_jacobi_arcsn, rm_elliptic_jacobi_arcsn_f32, jacobi::jacobi_arcsn, (x: real, m: real) -> real }
direct! { "Principal inverse Jacobi cn, in [0, 2K].", rm_elliptic_jacobi_arccn, rm_elliptic_jacobi_arccn_f32, jacobi::jacobi_arccn, (x: real, m: real) -> real }
direct! { "Principal inverse Jacobi dn, in [0, K].", rm_elliptic_jacobi_arcdn, rm_elliptic_jacobi_arcdn_f32, jacobi::jacobi_arcdn, (x: real, m: real) -> real }
direct! { "Jacobi epsilon E(am(u | m) | m).", rm_elliptic_jacobi_epsilon, rm_elliptic_jacobi_epsilon_f32, jacobi::jacobi_epsilon, (u: real, m: real) -> real }
direct! { "Jacobi zeta: epsilon minus u E(m)/K(m).", rm_elliptic_jacobi_zeta, rm_elliptic_jacobi_zeta_f32, jacobi::jacobi_zeta, (u: real, m: real) -> real }

direct! { "The z derivative of theta1, with nome modulus at most 0.6.", rm_elliptic_theta1_prime, rm_elliptic_theta1_prime_f32, theta::theta1_prime, (z: complex, q: complex) -> complex }
direct! { "The z derivative of theta2, with nome modulus at most 0.6.", rm_elliptic_theta2_prime, rm_elliptic_theta2_prime_f32, theta::theta2_prime, (z: complex, q: complex) -> complex }
direct! { "The z derivative of theta3, with nome modulus at most 0.6.", rm_elliptic_theta3_prime, rm_elliptic_theta3_prime_f32, theta::theta3_prime, (z: complex, q: complex) -> complex }
direct! { "The z derivative of theta4, with nome modulus at most 0.6.", rm_elliptic_theta4_prime, rm_elliptic_theta4_prime_f32, theta::theta4_prime, (z: complex, q: complex) -> complex }
direct! { "Four theta values with continuous tau phase and modular transformation.", rm_elliptic_theta_tau, rm_elliptic_theta_tau_f32, theta::theta_tau, (z: complex, tau: complex) -> theta_quad }
direct! { "Weierstrass zeta for periods 1 and tau.", rm_elliptic_weierstrass_zeta, rm_elliptic_weierstrass_zeta_f32, modular::weierstrass_zeta, (z: complex, tau: complex) -> complex }
direct! { "Weierstrass sigma for periods 1 and tau.", rm_elliptic_weierstrass_sigma, rm_elliptic_weierstrass_sigma_f32, modular::weierstrass_sigma, (z: complex, tau: complex) -> complex }

/// A 128-bit signed whole number as two parts: the value is `hi * 2^64 + lo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmEllipticI128 {
    /// The low 64 bits.
    pub lo: u64,
    /// The high 64 bits, signed.
    pub hi: i64,
}

/// An exact ratio `num / den` for the `_ratio` forms. The denominator 0 is an error.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// The numerator.
    pub num: i64,
    /// The denominator.
    pub den: i64,
}

/// A whole `rm_ratio` (denominator 1) above 2^53 is refused, as an `int64_t` is: it is not rounded.
fn whole(r: RmRatio, name: &'static str) -> Result<(), Fail> {
    use ricemath_elliptic_modular::ExactNumber;
    if r.den == 1 && r.num.to_f64().is_none() {
        Err(Fail::Kind(
            RM_ELLIPTIC_INVALID_INPUT,
            name,
            name,
            "the whole number is not exact in a double",
        ))
    } else {
        Ok(())
    }
}

mod forms;
pub use forms::*;

/// A fraction of two 128-bit whole numbers; the denominator is positive.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmEllipticFraction {
    /// The numerator.
    pub num: RmEllipticI128,
    /// The denominator.
    pub den: RmEllipticI128,
}

/// A point of a curve over a prime field. `infinity` is 0 or 1; `x` and `y` are 0 at infinity.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmEllipticPoint {
    /// 1 for the point at infinity, else 0.
    pub infinity: i32,
    /// The x coordinate.
    pub x: u64,
    /// The y coordinate.
    pub y: u64,
}

/// A sum of an L-series and the bound of its rest (infinite when no bound is known).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticLValue {
    /// The value of the sum.
    pub value: f64,
    /// A bound of the rest of the series.
    pub tail_bound: f64,
}

fn i128_of(v: i128) -> RmEllipticI128 {
    RmEllipticI128 {
        lo: u64::try_from(v & i128::from(u64::MAX)).unwrap_or(0),
        hi: i64::try_from(v >> 64).unwrap_or(0),
    }
}
fn point_in(p: RmEllipticPoint) -> Point {
    if p.infinity != 0 {
        Point::Infinity
    } else {
        Point::Affine { x: p.x, y: p.y }
    }
}
fn point_out(p: Point) -> RmEllipticPoint {
    match p {
        Point::Infinity => RmEllipticPoint {
            infinity: 1,
            x: 0,
            y: 0,
        },
        Point::Affine { x, y } => RmEllipticPoint { infinity: 0, x, y },
    }
}
fn put<T>(out: *mut T, value: T) {
    // SAFETY: The caller guarantees a writable aligned output; the callers check null first.
    unsafe { out.write(value) };
}
/// Read `n` values; a null pointer is allowed only when `n` is 0.
fn input<'a, T>(p: *const T, n: usize, name: &'static str) -> Result<&'a [T], Fail> {
    if n == 0 {
        return Ok(&[]);
    }
    not_null(p, name)?;
    // SAFETY: The caller guarantees `n` readable aligned values; null was checked.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}

macro_rules! curve_export {
    ($doc:literal, $name:ident, [$($par:literal),+],
     ($($arg:ident: $ty:ty),*) -> $out:ty, |$($v:ident),*| $body:expr) => {
        #[doc = $doc]
        /// Writes `out` only on success (code 0).
        ///
        /// # Safety
        /// A non-null `out` must be aligned and writable. `detail` is null, or aligned and
        /// writable for one struct, with no overlap of another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* out: *mut $out,
                                      detail: *mut RmEllipticErrorDetail) -> i32 {
            finish(guard(&[$($par,)+ "out"], || {
                not_null(out, "out")?;
                let ($($v,)*) = ($($arg,)*);
                let value: $out = $body?;
                put(out, value);
                Ok(())
            }), detail)
        }
    };
}

curve_export! { "The discriminant `-16 (4 A^3 + 27 B^2)` of `y^2 = x^3 + A x + B`, exact.",
rm_elliptic_curve_discriminant, ["a", "b"], (a: i64, b: i64) -> RmEllipticI128,
|a, b| Curve::new(a, b).map(|c| i128_of(c.discriminant())) }
curve_export! { "The j-invariant of `y^2 = x^3 + A x + B` as a double.",
rm_elliptic_curve_j_invariant, ["a", "b"], (a: i64, b: i64) -> f64,
|a, b| Curve::new(a, b).and_then(|c| c.j_invariant()) }
curve_export! { "The j-invariant of `y^2 = x^3 + A x + B` as a reduced fraction.",
rm_elliptic_curve_j_invariant_fraction, ["a", "b"], (a: i64, b: i64) -> RmEllipticFraction,
|a, b| Curve::new(a, b).and_then(|c| c.j_invariant_fraction())
    .map(|(n, d)| RmEllipticFraction { num: i128_of(n), den: i128_of(d) }) }
curve_export! { "1 when the point is on the curve over `F_p`, else 0.",
rm_elliptic_curve_is_on_curve, ["a", "b", "p", "pt"],
(a: i64, b: i64, p: u64, pt: RmEllipticPoint) -> i32,
|a, b, p, pt| CurveFp::new(a, b, p).map(|c| i32::from(c.is_on_curve(point_in(pt)))) }
curve_export! { "The negative of a point of the curve over `F_p`.",
rm_elliptic_curve_neg, ["a", "b", "p", "pt"],
(a: i64, b: i64, p: u64, pt: RmEllipticPoint) -> RmEllipticPoint,
|a, b, p, pt| CurveFp::new(a, b, p).map(|c| point_out(c.neg(point_in(pt)))) }
curve_export! { "The sum of two points of the curve over `F_p`.",
rm_elliptic_curve_add, ["a", "b", "p", "p1", "p2"],
(a: i64, b: i64, p: u64, p1: RmEllipticPoint, p2: RmEllipticPoint) -> RmEllipticPoint,
|a, b, p, p1, p2| CurveFp::new(a, b, p)
    .map(|c| point_out(c.add(point_in(p1), point_in(p2)))) }
curve_export! { "Twice a point of the curve over `F_p`.",
rm_elliptic_curve_double, ["a", "b", "p", "pt"],
(a: i64, b: i64, p: u64, pt: RmEllipticPoint) -> RmEllipticPoint,
|a, b, p, pt| CurveFp::new(a, b, p).map(|c| point_out(c.double(point_in(pt)))) }
curve_export! { "The point `k P` of the curve over `F_p`.",
rm_elliptic_curve_scalar_mul, ["a", "b", "p", "pt", "k"],
(a: i64, b: i64, p: u64, pt: RmEllipticPoint, k: u64) -> RmEllipticPoint,
|a, b, p, pt, k| CurveFp::new(a, b, p).map(|c| point_out(c.scalar_mul(point_in(pt), k))) }
curve_export! { "The number of points of the curve over `F_p` by the Legendre sum (use for small p).",
rm_elliptic_curve_point_count_legendre, ["a", "b", "p"], (a: i64, b: i64, p: u64) -> u64,
|a, b, p| CurveFp::new(a, b, p).map(|c| c.point_count_legendre()) }
curve_export! { "The Frobenius trace `p + 1 - count`; the Hasse bound is checked.",
rm_elliptic_frobenius_trace, ["p", "count"], (p: u64, count: u64) -> i64,
|p, count| curve::frobenius_trace(p, count) }
curve_export! { "The Sato-Tate angle `acos(a_p / (2 sqrt p))`.",
rm_elliptic_sato_tate_angle, ["a_p", "p"], (a_p: i64, p: u64) -> f64,
|a_p, p| curve::sato_tate_angle(a_p, p) }
curve_export! { "The Euler factor of the L-series at `s`; `good` is 0 or 1.",
rm_elliptic_euler_factor, ["a_p", "p", "good", "s"],
(a_p: i64, p: u64, good: i32, s: f64) -> f64,
|a_p, p, good, s| curve::euler_factor(a_p, p, good != 0, s) }

macro_rules! count_export {
    ($doc:literal, $name:ident, $method:ident) => {
        #[doc = $doc]
        /// Writes `out` only on success. `work` is `work_len` values of memory of the caller;
        /// `rm_elliptic_curve_point_count_work_len(p)` values are enough.
        ///
        /// # Safety
        /// A non-null `work` is aligned and writable for `work_len` values; `out` is aligned
        /// and writable; `detail` is null or a writable struct. No argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            a: i64,
            b: i64,
            p: u64,
            work: *mut u64,
            work_len: usize,
            out: *mut u64,
            detail: *mut RmEllipticErrorDetail,
        ) -> i32 {
            finish(
                guard(&["a", "b", "p", "work", "work_len", "out"], || {
                    not_null(out, "out")?;
                    let c = CurveFp::new(a, b, p)?;
                    let w: &mut [u64] = if work_len == 0 {
                        &mut []
                    } else {
                        not_null(work, "work")?;
                        // SAFETY: The caller guarantees `work_len` writable aligned values; null was checked.
                        unsafe { core::slice::from_raw_parts_mut(work, work_len) }
                    };
                    let n = c.$method(w)?;
                    put(out, n);
                    Ok(())
                }),
                detail,
            )
        }
    };
}
count_export! { "The number of points of the curve over `F_p` (method chosen by the size of p).",
rm_elliptic_curve_point_count, point_count }
count_export! { "The number of points of the curve over `F_p` by baby steps and giant steps.",
rm_elliptic_curve_point_count_bsgs, point_count_bsgs }

/// The number of `u64` values of work memory that the point count needs for the prime `p`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_curve_point_count_work_len(p: u64) -> usize {
    curve::point_count_work_len(p)
}

/// 1 when `n` is prime, else 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_curve_is_prime(n: u64) -> i32 {
    i32::from(curve::is_prime(n))
}

/// Coefficients `a(1) ..= a(n)` of the L-series from the traces `ap` at the indices `1 ..= n`.
/// `bad[i]` is 1 for a bad prime, else 0. `out` has `out_len` values. Writes `out` only on success.
///
/// # Safety
/// `ap` and `bad` are readable for `n` values; `out` is writable for `out_len` values; `detail`
/// is null or a writable struct. A null pointer is allowed only for a length of 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_elliptic_l_coefficients(
    ap: *const i64,
    bad: *const u8,
    n: usize,
    out: *mut i64,
    out_len: usize,
    detail: *mut RmEllipticErrorDetail,
) -> i32 {
    finish(
        guard(&["ap", "bad", "n", "out", "out_len"], || {
            let ap = input(ap, n, "ap")?;
            let bytes = input(bad, n, "bad")?;
            if bytes.iter().any(|b| *b > 1) {
                return Err(Fail::Core(Error::InvalidInput {
                    name: "bad",
                    reason: "each flag is 0 or 1",
                }));
            }
            // SAFETY: Each byte is 0 or 1, so the bytes are valid `bool` values of the same layout.
            let bad: &[bool] = unsafe { core::slice::from_raw_parts(bytes.as_ptr().cast(), n) };
            let dst: &mut [i64] = if out_len == 0 {
                &mut []
            } else {
                not_null(out, "out")?;
                // SAFETY: The caller guarantees `out_len` writable aligned values; null was checked.
                unsafe { core::slice::from_raw_parts_mut(out, out_len) }
            };
            curve::l_coefficients(ap, bad, dst)?;
            Ok(())
        }),
        detail,
    )
}

/// The sum of `a_n n^-s` over the `n` coefficients, with a bound of the rest.
/// Writes `out` only on success.
///
/// # Safety
/// `coeffs` is readable for `n` values; `out` is writable; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_elliptic_l_series(
    coeffs: *const i64,
    n: usize,
    s: f64,
    out: *mut RmEllipticLValue,
    detail: *mut RmEllipticErrorDetail,
) -> i32 {
    finish(
        guard(&["coeffs", "n", "s", "out"], || {
            not_null(out, "out")?;
            let c = input(coeffs, n, "coeffs")?;
            let v = curve::l_series(c, s)?;
            put(
                out,
                RmEllipticLValue {
                    value: v.value,
                    tail_bound: v.tail_bound,
                },
            );
            Ok(())
        }),
        detail,
    )
}

/// The value of the L-series at 1 from the conductor and the root number (+1 or -1).
/// Writes `out` only on success.
///
/// # Safety
/// `coeffs` is readable for `n` values; `out` is writable; `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_elliptic_l_value_at_1(
    coeffs: *const i64,
    n: usize,
    conductor: u64,
    root_number: i32,
    out: *mut RmEllipticLValue,
    detail: *mut RmEllipticErrorDetail,
) -> i32 {
    finish(
        guard(&["coeffs", "n", "conductor", "root_number", "out"], || {
            not_null(out, "out")?;
            let c = input(coeffs, n, "coeffs")?;
            let v = curve::l_value_at_1(c, conductor, root_number)?;
            put(
                out,
                RmEllipticLValue {
                    value: v.value,
                    tail_bound: v.tail_bound,
                },
            );
            Ok(())
        }),
        detail,
    )
}

/// The largest supported modulus of the theta nome `q = exp(i pi tau)`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_theta_q_max() -> f64 {
    theta::THETA_Q_MAX
}

/// The maximum number of steps in reduction of tau.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_reduce_max_steps() -> usize {
    modular_group::REDUCE_MAX_STEPS
}

/// Return a static, null-terminated text for a note of an uncertain result. Never null.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"nothing to report".as_ptr();
    }
    match note & 255 {
        1 => c"near_limit: the result is valid".as_ptr(),
        2 => c"unavailable: value and std_dev are NaN".as_ptr(),
        _ => c"unknown note".as_ptr(),
    }
}

/// Extract the kind from a full error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_error_kind(code: i32) -> i32 {
    code & 255
}

/// Return a static, null-terminated kind name for a full error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_error_kind_name(code: i32) -> *const c_char {
    match rm_elliptic_error_kind(code) {
        RM_ELLIPTIC_OK => c"ok",
        RM_ELLIPTIC_INVALID_INPUT => c"invalid_input",
        RM_ELLIPTIC_UNSUPPORTED => c"unsupported",
        RM_ELLIPTIC_NO_VALUE => c"no_value",
        RM_ELLIPTIC_NO_CONVERGENCE => c"no_convergence",
        RM_ELLIPTIC_NULL_POINTER => c"null_pointer",
        RM_ELLIPTIC_PANIC => c"panic",
        RM_ELLIPTIC_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// Return the static, null-terminated library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_elliptic_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

// ---- Uncertain calls: `_propagate`, `_u` and `_f32_u` ----

/// A real input with a standard deviation (layout of `rm_measured` and `rm_measured_f32`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation; 0 is an exact input.
    pub std_dev: T,
}

/// A real output with a standard deviation and a note (layout of `rm_measured_out`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Three measured outputs in C field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmEllipticSnCnDnMeasured<T> {
    /// Jacobi sine.
    pub sn: RmMeasuredOut<T>,
    /// Jacobi cosine.
    pub cn: RmMeasuredOut<T>,
    /// Jacobi delta amplitude.
    pub dn: RmMeasuredOut<T>,
}

/// One output of an uncertain call before it is written.
#[derive(Clone, Copy)]
struct Slot<T, const N: usize> {
    value: T,
    std_dev: T,
    note: i32,
    grad: [T; N],
}

fn note_of(kind: i32, names: &[&str], name: &str) -> i32 {
    names
        .iter()
        .position(|n| *n == name)
        .and_then(|p| i32::try_from(p + 1).ok())
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

fn unavailable_input<'a>(reason: &str, names: &[&'a str]) -> Option<&'a str> {
    // The reason quotes the input name between backticks.
    reason
        .split('`')
        .skip(1)
        .step_by(2)
        .find_map(|quoted| names.iter().copied().find(|n| *n == quoted))
}

/// Validate and propagate. `std_name` is the parameter that names a bad `std_dev` (the input
/// itself when `None`). Nothing is written here, so an error leaves every output alone.
fn compute<T: Float, const N: usize, const K: usize>(
    names: &[&'static str; N],
    std_name: Option<&'static str>,
    v: [T; N],
    s: [T; N],
    r: Option<&[[T; N]; N]>,
    f: impl FnOnce(
        [T; N],
        [T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<[Result<Propagated<T, N>, Unavailable>; K], UncertainError>,
) -> Result<[Slot<T, N>; K], Fail> {
    for (i, x) in s.iter().enumerate() {
        if !(x.is_finite() && *x >= T::ZERO) {
            let name = std_name.unwrap_or_else(|| names.get(i).copied().unwrap_or(""));
            return Err(Fail::Kind(
                RM_ELLIPTIC_BAD_STD_DEV,
                name,
                "std_dev",
                "std_dev is negative, infinite or NaN",
            ));
        }
    }
    let outputs = f(v, s, r).map_err(|e| match e {
        UncertainError::Plain(e) => Fail::Core(e),
        UncertainError::BadStdDev { .. } => Fail::Kind(
            RM_ELLIPTIC_BAD_STD_DEV,
            std_name.unwrap_or(""),
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => {
            Fail::Kind(RM_ELLIPTIC_BAD_CORRELATION, "corr", "corr", reason)
        }
        UncertainError::Unavailable(u) => Fail::Kind(RM_ELLIPTIC_UNAVAILABLE, "", "", u.reason),
        _ => Fail::Kind(RM_ELLIPTIC_UNKNOWN_ERROR, "", "", "unknown uncertain error"),
    })?;
    let mut first_reason = "";
    let slots = outputs.map(|o| match o {
        Ok(p) => Slot {
            value: p.output.value,
            std_dev: p.output.std_dev,
            note: p
                .output
                .warning
                .map_or(0, |w| note_of(RM_ELLIPTIC_NOTE_NEAR_LIMIT, names, w.input)),
            grad: p.gradient,
        },
        Err(u) => {
            if first_reason.is_empty() {
                first_reason = u.reason;
            }
            let name = unavailable_input(u.reason, names).unwrap_or("");
            Slot {
                value: T::NAN,
                std_dev: T::NAN,
                note: note_of(RM_ELLIPTIC_NOTE_UNAVAILABLE, names, name),
                grad: [T::NAN; N],
            }
        }
    });
    if slots
        .iter()
        .all(|x| x.note & 255 == RM_ELLIPTIC_NOTE_UNAVAILABLE)
    {
        return Err(Fail::Kind(RM_ELLIPTIC_UNAVAILABLE, "", "", first_reason));
    }
    Ok(slots)
}

/// Note kind 1: the result is valid, an input is near its limit.
pub(crate) const RM_ELLIPTIC_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind 2: value and `std_dev` are NaN.
pub(crate) const RM_ELLIPTIC_NOTE_UNAVAILABLE: i32 = 2;

/// Read the arrays of a `_propagate` call, compute, and write all outputs on success.
///
/// # Safety
/// Non-null pointers are valid for `N` (`value`, `std_dev`), `N * N` (`corr`), `K`
/// (`out_*`) or `K * N` (`out_grad`) elements.
unsafe fn propagate_arrays<T: Float, const N: usize, const K: usize>(
    names: &[&'static str; N],
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    outs: (*mut T, *mut T, *mut i32, *mut T),
    f: impl FnOnce(
        [T; N],
        [T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<[Result<Propagated<T, N>, Unavailable>; K], UncertainError>,
) -> Result<(), Fail> {
    let (out_value, out_std_dev, out_note, out_grad) = outs;
    not_null(value, "value")?;
    not_null(std_dev, "std_dev")?;
    not_null(out_value, "out_value")?;
    not_null(out_std_dev, "out_std_dev")?;
    not_null(out_note, "out_note")?;
    // SAFETY (all reads and writes below): The caller guarantees the sizes in the doc; null
    // pointers of required arrays were checked above and `wrapping_add` stays in the array.
    // SAFETY: The caller guarantees the sizes in the doc; null was checked or allowed.
    let v: [T; N] = core::array::from_fn(|i| unsafe { value.wrapping_add(i).read() });
    // SAFETY: The caller guarantees the sizes in the doc; null was checked or allowed.
    let s: [T; N] = core::array::from_fn(|i| unsafe { std_dev.wrapping_add(i).read() });
    let matrix = if corr.is_null() {
        None
    } else {
        Some(core::array::from_fn(|i| {
            // SAFETY: The caller guarantees the sizes in the doc; null was checked or allowed.
            core::array::from_fn(|j| unsafe { corr.wrapping_add(i * N + j).read() })
        }))
    };
    let slots = compute(names, Some("std_dev"), v, s, matrix.as_ref(), f)?;
    for (k, slot) in slots.iter().enumerate() {
        // SAFETY: The caller guarantees the sizes in the doc; null was checked or allowed.
        unsafe { out_value.wrapping_add(k).write(slot.value) };
        // SAFETY: The caller guarantees the sizes in the doc; null was checked or allowed.
        unsafe { out_std_dev.wrapping_add(k).write(slot.std_dev) };
        // SAFETY: The caller guarantees the sizes in the doc; null was checked or allowed.
        unsafe { out_note.wrapping_add(k).write(slot.note) };
        if !out_grad.is_null() {
            for (j, g) in slot.grad.iter().enumerate() {
                // SAFETY: The caller guarantees the sizes in the doc; null was checked or allowed.
                unsafe { out_grad.wrapping_add(k * N + j).write(*g) };
            }
        }
    }
    Ok(())
}

fn as_one<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> Result<[Result<Propagated<T, N>, Unavailable>; 1], UncertainError> {
    r.map(|x| [Ok(x)])
}

fn as_same<X>(r: X) -> X {
    r
}

macro_rules! uncertain {
    ($doc:literal, $prop:ident, $u:ident, $f32u:ident, $path:path,
     ($($arg:ident),+) -> one) => {
        uncertain!(@prop $doc, $prop, $path, ($($arg),+), 1, f64, as_one);
        uncertain!(@one $doc, $u, $path, ($($arg),+), f64);
        uncertain!(@one $doc, $f32u, $path, ($($arg),+), f32);
    };
    ($doc:literal, $prop:ident, $u:ident, $f32u:ident, $path:path,
     ($($arg:ident),+) -> triple) => {
        uncertain!(@prop $doc, $prop, $path, ($($arg),+), 3, f64, as_same);
        uncertain!(@triple $doc, $u, $path, ($($arg),+), f64);
        uncertain!(@triple $doc, $f32u, $path, ($($arg),+), f32);
    };
    (@prop $doc:literal, $name:ident, $path:path, ($($arg:ident),+), $k:literal, $t:ty,
     $adapt:expr) => {
        #[doc = $doc]
        /// Lower-level form: arrays in, arrays out; `corr` is null for independent inputs and
        /// `out_grad` may be null. Nothing is written on an error.
        ///
        /// # Safety
        /// Non-null pointers are aligned and valid for the sizes in the header. `detail` is null
        /// or valid for one struct. Outputs do not overlap inputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(value: *const $t, std_dev: *const $t, corr: *const $t,
                                      out_value: *mut $t, out_std_dev: *mut $t,
                                      out_note: *mut i32, out_grad: *mut $t,
                                      detail: *mut RmEllipticErrorDetail) -> i32 {
            finish(guard(&["value", "std_dev", "corr", "out_value", "out_std_dev",
                           "out_note", "out_grad"], || {
                const NAMES: [&str; [$(stringify!($arg)),+].len()] = [$(stringify!($arg)),+];
                // SAFETY: The caller guarantees the sizes; null pointers are checked inside.
                unsafe {
                    propagate_arrays::<$t, { NAMES.len() }, $k>(&NAMES, value, std_dev, corr,
                        (out_value, out_std_dev, out_note, out_grad),
                        |v, s, r| $adapt($path(v, s, r)))
                }
            }), detail)
        }
    };
    (@one $doc:literal, $name:ident, $path:path, ($($arg:ident),+), $t:ty) => {
        #[doc = $doc]
        /// Writes `out` only on success (code 0). A warning or note is in `out->note`.
        ///
        /// # Safety
        /// A non-null `out` is aligned and writable. `detail` is null or valid for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: RmMeasured<$t>),+,
                                      out: *mut RmMeasuredOut<$t>,
                                      detail: *mut RmEllipticErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg),)+ "out"], || {
                const NAMES: [&str; [$(stringify!($arg)),+].len()] = [$(stringify!($arg)),+];
                not_null(out, "out")?;
                let [slot] = compute::<$t, { NAMES.len() }, 1>(&NAMES, None,
                    [$($arg.value),+], [$($arg.std_dev),+], None,
                    |v, s, r| as_one($path(v, s, r)))?;
                // SAFETY: The caller guarantees a writable aligned output; null was checked.
                unsafe {
                    out.write(RmMeasuredOut {
                        value: slot.value,
                        std_dev: slot.std_dev,
                        note: slot.note,
                    });
                }
                Ok(())
            }), detail)
        }
    };
    (@triple $doc:literal, $name:ident, $path:path, ($($arg:ident),+), $t:ty) => {
        #[doc = $doc]
        /// Writes `out` only on success (code 0). Each field has its own note.
        ///
        /// # Safety
        /// A non-null `out` is aligned and writable. `detail` is null or valid for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: RmMeasured<$t>),+,
                                      out: *mut RmEllipticSnCnDnMeasured<$t>,
                                      detail: *mut RmEllipticErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg),)+ "out"], || {
                const NAMES: [&str; [$(stringify!($arg)),+].len()] = [$(stringify!($arg)),+];
                not_null(out, "out")?;
                let [a, b, c] = compute::<$t, { NAMES.len() }, 3>(&NAMES, None,
                    [$($arg.value),+], [$($arg.std_dev),+], None, $path)?;
                let field = |x: Slot<$t, { NAMES.len() }>| RmMeasuredOut {
                    value: x.value,
                    std_dev: x.std_dev,
                    note: x.note,
                };
                // SAFETY: The caller guarantees a writable aligned output; null was checked.
                unsafe {
                    out.write(RmEllipticSnCnDnMeasured {
                        sn: field(a),
                        cn: field(b),
                        dn: field(c),
                    });
                }
                Ok(())
            }), detail)
        }
    };
}

uncertain!("`K(m)` with a standard deviation.", rm_elliptic_ellipk_propagate, rm_elliptic_ellipk_u, rm_elliptic_ellipk_f32_u, complete::ellipk_propagate, (m) -> one);
uncertain!("`E(m)` with a standard deviation.", rm_elliptic_ellipe_propagate, rm_elliptic_ellipe_u, rm_elliptic_ellipe_f32_u, complete::ellipe_propagate, (m) -> one);
uncertain!("The elliptic nome with a standard deviation.", rm_elliptic_nome_propagate, rm_elliptic_nome_u, rm_elliptic_nome_f32_u, nome::nome_propagate, (m) -> one);
uncertain!("The parameter of a nome with a standard deviation.", rm_elliptic_parameter_from_nome_propagate, rm_elliptic_parameter_from_nome_u, rm_elliptic_parameter_from_nome_f32_u, nome::parameter_from_nome_propagate, (q) -> one);
uncertain!("Jacobi `sn(u | m)` with a standard deviation.", rm_elliptic_jacobi_sn_propagate, rm_elliptic_jacobi_sn_u, rm_elliptic_jacobi_sn_f32_u, jacobi::jacobi_sn_propagate, (u, m) -> one);
uncertain!("Jacobi `cn(u | m)` with a standard deviation.", rm_elliptic_jacobi_cn_propagate, rm_elliptic_jacobi_cn_u, rm_elliptic_jacobi_cn_f32_u, jacobi::jacobi_cn_propagate, (u, m) -> one);
uncertain!("Jacobi `dn(u | m)` with a standard deviation.", rm_elliptic_jacobi_dn_propagate, rm_elliptic_jacobi_dn_u, rm_elliptic_jacobi_dn_f32_u, jacobi::jacobi_dn_propagate, (u, m) -> one);
uncertain!("Jacobi `am(u | m)` with a standard deviation.", rm_elliptic_jacobi_am_propagate, rm_elliptic_jacobi_am_u, rm_elliptic_jacobi_am_f32_u, jacobi::jacobi_am_propagate, (u, m) -> one);
uncertain!("Jacobi `(sn, cn, dn)(u | m)` with standard deviations.", rm_elliptic_jacobi_sn_cn_dn_propagate, rm_elliptic_jacobi_sn_cn_dn_u, rm_elliptic_jacobi_sn_cn_dn_f32_u, jacobi::jacobi_sn_cn_dn_propagate, (u, m) -> triple);
uncertain!("Carlson `RF(x, y, z)` with a standard deviation.", rm_elliptic_carlson_rf_propagate, rm_elliptic_carlson_rf_u, rm_elliptic_carlson_rf_f32_u, complete::carlson_rf_propagate, (x, y, z) -> one);
uncertain!("Carlson `RD(x, y, z)` with a standard deviation.", rm_elliptic_carlson_rd_propagate, rm_elliptic_carlson_rd_u, rm_elliptic_carlson_rd_f32_u, complete::carlson_rd_propagate, (x, y, z) -> one);
uncertain!("Carlson `RC(x, y)` with a standard deviation.", rm_elliptic_carlson_rc_propagate, rm_elliptic_carlson_rc_u, rm_elliptic_carlson_rc_f32_u, complete::carlson_rc_propagate, (x, y) -> one);
uncertain!("`F(phi | m)` with a standard deviation.", rm_elliptic_ellipf_propagate, rm_elliptic_ellipf_u, rm_elliptic_ellipf_f32_u, complete::ellipf_propagate, (phi, m) -> one);
uncertain!("`E(phi | m)` with a standard deviation.", rm_elliptic_ellipe_incomplete_propagate, rm_elliptic_ellipe_incomplete_u, rm_elliptic_ellipe_incomplete_f32_u, complete::ellipe_incomplete_propagate, (phi, m) -> one);
uncertain!("Carlson `RJ(x, y, z, p)` with a standard deviation.", rm_elliptic_carlson_rj_propagate, rm_elliptic_carlson_rj_u, rm_elliptic_carlson_rj_f32_u, complete::carlson_rj_propagate, (x, y, z, p) -> one);
uncertain!("Carlson `RG(x, y, z)` with a standard deviation.", rm_elliptic_carlson_rg_propagate, rm_elliptic_carlson_rg_u, rm_elliptic_carlson_rg_f32_u, complete::carlson_rg_propagate, (x, y, z) -> one);
uncertain!("`Pi(n | m)` with a standard deviation.", rm_elliptic_ellippi_propagate, rm_elliptic_ellippi_u, rm_elliptic_ellippi_f32_u, complete::ellippi_propagate, (n, m) -> one);
uncertain!("`Pi(n; phi | m)` with a standard deviation.", rm_elliptic_ellippi_incomplete_propagate, rm_elliptic_ellippi_incomplete_u, rm_elliptic_ellippi_incomplete_f32_u, complete::ellippi_incomplete_propagate, (n, phi, m) -> one);
uncertain!("Jacobi `(sn, cn, dn)` for every finite m, with standard deviations.", rm_elliptic_jacobi_sn_cn_dn_any_m_propagate, rm_elliptic_jacobi_sn_cn_dn_any_m_u, rm_elliptic_jacobi_sn_cn_dn_any_m_f32_u, jacobi::jacobi_sn_cn_dn_any_m_propagate, (u, m) -> triple);
uncertain!("Jacobi `sn` for every finite m, with a standard deviation.", rm_elliptic_jacobi_sn_any_m_propagate, rm_elliptic_jacobi_sn_any_m_u, rm_elliptic_jacobi_sn_any_m_f32_u, jacobi::jacobi_sn_any_m_propagate, (u, m) -> one);
uncertain!("Jacobi `cn` for every finite m, with a standard deviation.", rm_elliptic_jacobi_cn_any_m_propagate, rm_elliptic_jacobi_cn_any_m_u, rm_elliptic_jacobi_cn_any_m_f32_u, jacobi::jacobi_cn_any_m_propagate, (u, m) -> one);
uncertain!("Jacobi `dn` for every finite m, with a standard deviation.", rm_elliptic_jacobi_dn_any_m_propagate, rm_elliptic_jacobi_dn_any_m_u, rm_elliptic_jacobi_dn_any_m_f32_u, jacobi::jacobi_dn_any_m_propagate, (u, m) -> one);
uncertain!("Inverse Jacobi sn with a standard deviation.", rm_elliptic_jacobi_arcsn_propagate, rm_elliptic_jacobi_arcsn_u, rm_elliptic_jacobi_arcsn_f32_u, jacobi::jacobi_arcsn_propagate, (x, m) -> one);
uncertain!("Inverse Jacobi cn with a standard deviation.", rm_elliptic_jacobi_arccn_propagate, rm_elliptic_jacobi_arccn_u, rm_elliptic_jacobi_arccn_f32_u, jacobi::jacobi_arccn_propagate, (x, m) -> one);
uncertain!("Inverse Jacobi dn with a standard deviation.", rm_elliptic_jacobi_arcdn_propagate, rm_elliptic_jacobi_arcdn_u, rm_elliptic_jacobi_arcdn_f32_u, jacobi::jacobi_arcdn_propagate, (x, m) -> one);
uncertain!("Jacobi epsilon with a standard deviation.", rm_elliptic_jacobi_epsilon_propagate, rm_elliptic_jacobi_epsilon_u, rm_elliptic_jacobi_epsilon_f32_u, jacobi::jacobi_epsilon_propagate, (u, m) -> one);
uncertain!("Jacobi zeta with a standard deviation.", rm_elliptic_jacobi_zeta_propagate, rm_elliptic_jacobi_zeta_u, rm_elliptic_jacobi_zeta_f32_u, jacobi::jacobi_zeta_propagate, (u, m) -> one);

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    use ricemath_elliptic_modular as math;

    macro_rules! call {
        ($e:expr) => {{
            // SAFETY: Tests pass writable aligned locals, explicit nulls, or static C strings.
            unsafe { $e }
        }};
    }
    macro_rules! bits {
        ($c:ident, $r:path, ($($x:expr),+), $t:ty) => {{
            let mut out: $t = -123.0;
            assert_eq!(call!($c($($x,)+ &raw mut out, ptr::null_mut())), 0);
            let expected: $t = $r($($x),+).unwrap();
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
    }
    macro_rules! code {
        ($c:ident, ($($x:expr),+), $want:expr, $t:ty) => {{
            let mut out: $t = -123.0;
            assert_eq!(call!($c($($x,)+ &raw mut out, ptr::null_mut())), $want);
            let marker: $t = -123.0;
            assert_eq!(out.to_bits(), marker.to_bits());
        }};
    }
    macro_rules! suite {
        ($test:ident, $t:ty, $k:ident, $e:ident, $q:ident, $m:ident,
         $sn:ident, $cn:ident, $dn:ident, $am:ident, $triple:ident) => {
            #[test]
            fn $test() {
                let zero: $t = 0.0;
                let one: $t = 1.0;
                for m in [-2.0, 0.0, 0.5] {
                    bits! { $k, math::complete::ellipk, (m), $t }
                    bits! { $e, math::complete::ellipe, (m), $t }
                }
                bits! { $q, math::nome, (0.3), $t }
                bits! { $m, math::parameter_from_nome, (0.1), $t }
                for (u, m) in [(0.3, 0.5), (2.5, 0.9)] {
                    bits! { $sn, math::jacobi_sn, (u, m), $t }
                    bits! { $cn, math::jacobi_cn, (u, m), $t }
                    bits! { $dn, math::jacobi_dn, (u, m), $t }
                    bits! { $am, math::jacobi_am, (u, m), $t }
                    let mut out = RmEllipticSnCnDn {
                        sn: zero,
                        cn: 0.0,
                        dn: 0.0,
                    };
                    assert_eq!(call!($triple(u, m, &raw mut out, ptr::null_mut())), 0);
                    let (sn, cn, dn) = math::jacobi_sn_cn_dn(u, m).unwrap();
                    assert_eq!(
                        (out.sn.to_bits(), out.cn.to_bits(), out.dn.to_bits()),
                        (sn.to_bits(), cn.to_bits(), dn.to_bits())
                    );
                }
                let mut out: $t = -123.0;
                assert_eq!(call!($e(1.0, &raw mut out, ptr::null_mut())), 0);
                assert_eq!(out.to_bits(), one.to_bits());
                for m in [zero, one] {
                    assert_eq!(call!($q(m, &raw mut out, ptr::null_mut())), 0);
                    assert_eq!(out.to_bits(), m.to_bits());
                }
                let mut triple: RmEllipticSnCnDn<$t> = RmEllipticSnCnDn {
                    sn: -123.0,
                    cn: -123.0,
                    dn: -123.0,
                };
                assert_eq!(call!($triple(0.0, 0.3, &raw mut triple, ptr::null_mut())), 0);
                assert_eq!(
                    (
                        triple.sn.to_bits(),
                        triple.cn.to_bits(),
                        triple.dn.to_bits()
                    ),
                    (
                        zero.to_bits(),
                        one.to_bits(),
                        one.to_bits()
                    )
                );
                let marker = triple;
                assert_eq!(call!($triple(<$t>::NAN, 1.5, &raw mut triple, ptr::null_mut())), 513);
                assert_eq!(triple, marker);
                code! { $k, (1.0), 3, $t }
                code! { $k, (2.0), 257, $t }
                code! { $e, (<$t>::NAN), 257, $t }
                code! { $q, (-0.5), 257, $t }
                code! { $m, (1.5), 257, $t }
                code! { $sn, (<$t>::NAN, 1.5), 513, $t }
                code! { $cn, (<$t>::INFINITY, 0.5), 257, $t }
                assert_eq!(call!($k(0.5, ptr::null_mut(), ptr::null_mut())), 517);
                assert_eq!(call!($k(<$t>::NAN, ptr::null_mut(), ptr::null_mut())), 517);
                assert_eq!(call!($sn(0.3, 0.5, ptr::null_mut(), ptr::null_mut())), 773);
                assert_eq!(call!($triple(0.3, 0.5, ptr::null_mut(), ptr::null_mut())), 773);
            }
        };
    }
    suite! { real_f64, f64, rm_elliptic_ellipk, rm_elliptic_ellipe, rm_elliptic_nome, rm_elliptic_parameter_from_nome, rm_elliptic_jacobi_sn, rm_elliptic_jacobi_cn, rm_elliptic_jacobi_dn, rm_elliptic_jacobi_am, rm_elliptic_jacobi_sn_cn_dn }
    suite! { real_f32, f32, rm_elliptic_ellipk_f32, rm_elliptic_ellipe_f32, rm_elliptic_nome_f32, rm_elliptic_parameter_from_nome_f32, rm_elliptic_jacobi_sn_f32, rm_elliptic_jacobi_cn_f32, rm_elliptic_jacobi_dn_f32, rm_elliptic_jacobi_am_f32, rm_elliptic_jacobi_sn_cn_dn_f32 }

    #[test]
    fn codes_and_static_text() {
        let params = &["z", "q", "out"];
        assert_eq!(
            error_code(
                &Error::Unsupported {
                    name: "q",
                    reason: "r"
                },
                params
            ),
            514
        );
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "zz",
                    reason: "r"
                },
                params
            ),
            1
        );
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, params), 4);
        assert_eq!(rm_elliptic_error_kind(514), 2);
        for (code, name) in [
            (0, "ok"),
            (1, "invalid_input"),
            (2, "unsupported"),
            (3, "no_value"),
            (4, "no_convergence"),
            (5, "null_pointer"),
            (6, "panic"),
            (7, "unknown_error"),
            (514, "unsupported"),
            (99, "unknown"),
        ] {
            assert_eq!(
                call!(CStr::from_ptr(rm_elliptic_error_kind_name(code))).to_str(),
                Ok(name)
            );
        }
        assert_eq!(
            call!(CStr::from_ptr(rm_elliptic_version())).to_str(),
            Ok(math::VERSION)
        );
    }

    #[test]
    fn triple_layout() {
        assert_eq!(size_of::<RmEllipticSnCnDn<f64>>(), 24);
        assert_eq!(size_of::<RmEllipticSnCnDn<f32>>(), 12);
        assert_eq!(offset_of!(RmEllipticSnCnDn<f64>, sn), 0);
        assert_eq!(offset_of!(RmEllipticSnCnDn<f64>, cn), 8);
        assert_eq!(offset_of!(RmEllipticSnCnDn<f64>, dn), 16);
        assert_eq!(offset_of!(RmEllipticSnCnDn<f32>, sn), 0);
        assert_eq!(offset_of!(RmEllipticSnCnDn<f32>, cn), 4);
        assert_eq!(offset_of!(RmEllipticSnCnDn<f32>, dn), 8);
    }

    fn blank() -> RmEllipticErrorDetail {
        let mut d = Fault {
            code: 9,
            field: "",
            reason: "",
        }
        .detail();
        d.set = 99;
        d.expected = 7;
        d.field = [66; 32];
        d.reason = [66; 128];
        d
    }
    fn text(b: &[c_char]) -> &str {
        let s = CStr::from_bytes_until_nul(
            // SAFETY: c_char and u8 have the same size and alignment.
            unsafe { core::slice::from_raw_parts(b.as_ptr().cast::<u8>(), b.len()) },
        )
        .unwrap();
        s.to_str().unwrap()
    }
    fn zero_after(b: &[c_char]) {
        let n = text(b).len();
        assert!(b.iter().skip(n).all(|c| *c == 0));
    }
    fn check(d: &RmEllipticErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!((d.expected_value, d.found_value), (0.0, 0.0));
        assert_eq!(text(&d.field), field);
        assert_eq!(text(&d.reason), reason);
        zero_after(&d.field);
        zero_after(&d.reason);
    }

    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmEllipticErrorDetail>(), 208);
        let o = [
            offset_of!(RmEllipticErrorDetail, code),
            offset_of!(RmEllipticErrorDetail, set),
            offset_of!(RmEllipticErrorDetail, expected),
            offset_of!(RmEllipticErrorDetail, found),
            offset_of!(RmEllipticErrorDetail, index),
            offset_of!(RmEllipticErrorDetail, expected_value),
            offset_of!(RmEllipticErrorDetail, found_value),
            offset_of!(RmEllipticErrorDetail, field),
            offset_of!(RmEllipticErrorDetail, reason),
        ];
        assert_eq!(o, [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }

    macro_rules! detail_suite {
        ($test:ident, $t:ty, $k:ident, $cn:ident, $sn:ident, $triple:ident) => {
            #[test]
            fn $test() {
                let mut out: $t = -123.0;
                let mut d = blank();
                assert_eq!(call!($k(2.0, &raw mut out, &raw mut d)), 257);
                check(&d, 257, "m", "outside the domain of the function");
                assert_eq!(call!($k(2.0, &raw mut out, ptr::null_mut())), 257);
                let mut d = blank();
                assert_eq!(
                    call!($cn(<$t>::INFINITY, 0.5, &raw mut out, &raw mut d)),
                    257
                );
                check(&d, 257, "u", "must be finite");
                let mut d = blank();
                assert_eq!(call!($k(1.0, &raw mut out, &raw mut d)), 3);
                check(&d, 3, "", "K(1) is infinite");
                assert_eq!(out.to_bits(), {
                    let marker: $t = -123.0;
                    marker.to_bits()
                });
                let mut d = blank();
                assert_eq!(call!($k(0.5, ptr::null_mut(), &raw mut d)), 517);
                check(&d, 517, "out", "the pointer is null");
                let mut d = blank();
                assert_eq!(call!($sn(0.3, 0.5, ptr::null_mut(), &raw mut d)), 773);
                check(&d, 773, "out", "the pointer is null");
                let mut d = blank();
                assert_eq!(call!($triple(0.3, 0.5, ptr::null_mut(), &raw mut d)), 773);
                check(&d, 773, "out", "the pointer is null");
                let mut d = blank();
                assert_eq!(call!($k(0.5, &raw mut out, &raw mut d)), 0);
                check(&d, 0, "", "");
            }
        };
    }
    detail_suite! { detail_f64, f64, rm_elliptic_ellipk, rm_elliptic_jacobi_cn, rm_elliptic_jacobi_sn, rm_elliptic_jacobi_sn_cn_dn }
    detail_suite! { detail_f32, f32, rm_elliptic_ellipk_f32, rm_elliptic_jacobi_cn_f32, rm_elliptic_jacobi_sn_f32, rm_elliptic_jacobi_sn_cn_dn_f32 }

    #[test]
    fn fault_mapping() {
        let p = &["z", "q", "out"];
        let f = |e: Error| fault_of(&e, p).detail();
        check(
            &f(Error::InvalidInput {
                name: "q",
                reason: "r",
            }),
            513,
            "q",
            "r",
        );
        check(
            &f(Error::Unsupported {
                name: "q",
                reason: "r",
            }),
            514,
            "q",
            "r",
        );
        check(
            &f(Error::InvalidInput {
                name: "zz",
                reason: "r",
            }),
            1,
            "zz",
            "r",
        );
        check(&f(Error::NoValue { reason: "r" }), 3, "", "r");
        check(&f(Error::NoConvergence { reason: "r" }), 4, "", "r");
    }

    #[test]
    fn text_copy_limits() {
        for (n, want) in [(31, 31), (32, 31), (40, 31)] {
            let s = "a".repeat(n);
            let mut b: [c_char; 32] = [0; 32];
            copy_text(&s, &mut b);
            assert_eq!(text(&b).len(), want);
        }
        let s = format!("{}é{}", "a".repeat(30), "b".repeat(5));
        let mut b: [c_char; 32] = [0; 32];
        copy_text(&s, &mut b);
        assert_eq!(text(&b).len(), 30);
        zero_after(&b);
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_fills_detail() {
        let mut d = blank();
        let r = guard(&["x"], || -> Result<(), Fail> { panic!("boom") });
        assert_eq!(finish(r, &raw mut d), 6);
        check(&d, 6, "", "the library had an internal error");
    }

    #[cfg(feature = "std")]
    #[test]
    fn threads_use_own_structs() {
        let handles: Vec<_> = (0..4)
            .map(|i| {
                std::thread::spawn(move || {
                    let mut d = blank();
                    let mut out = 0.0_f64;
                    let code = if i % 2 == 0 {
                        call!(rm_elliptic_ellipk(2.0, &raw mut out, &raw mut d))
                    } else {
                        call!(rm_elliptic_jacobi_cn(
                            f64::INFINITY,
                            0.5,
                            &raw mut out,
                            &raw mut d
                        ))
                    };
                    (code, d)
                })
            })
            .collect();
        for (i, h) in handles.into_iter().enumerate() {
            let (code, d) = h.join().unwrap();
            assert_eq!(code, 257);
            assert_eq!(d.code, 257);
            assert_eq!(text(&d.field), if i % 2 == 0 { "m" } else { "u" });
        }
    }

    macro_rules! parts {
        (complex, $a:expr, $b:expr) => {{
            let (a, b) = ($a, $b);
            assert_eq!(
                (a.re.to_f64().to_bits(), a.im.to_f64().to_bits()),
                (b.re.to_f64().to_bits(), b.im.to_f64().to_bits())
            );
        }};
        (complex_triple, $a:expr, $b:expr) => {{
            let (a, b) = ($a, $b);
            parts! { complex, a.sn, b.sn }
            parts! { complex, a.cn, b.cn }
            parts! { complex, a.dn, b.dn }
        }};
        (reduced, $a:expr, $b:expr) => {{
            let (a, b) = ($a, $b);
            parts! { complex, a.tau, b.tau }
            assert_eq!(
                (a.a, a.b, a.c, a.d, a.eta_root),
                (b.a, b.b, b.c, b.d, b.eta_root)
            );
        }};
    }
    macro_rules! marker {
        (complex, $t:ty) => {
            RmEllipticComplex::<$t> {
                re: -123.0,
                im: 456.0,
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
                a: 777,
                b: 777,
                c: 777,
                d: 777,
                eta_root: 255,
            }
        };
    }
    macro_rules! complex_bits {
        ($c:ident, $core:path, ($($x:expr),+), $kind:ident, $t:ty) => {{
            let expected = <kind!($kind, $t)>::from($core($($x.into()),+).unwrap());
            let mut out = marker!($kind, $t);
            assert_eq!(call!($c($($x,)+ &raw mut out, ptr::null_mut())), 0);
            parts! { $kind, out, expected }
        }};
    }
    macro_rules! complex_code {
        ($c:ident, ($($x:expr),+), $marker:expr, $code:expr, $field:expr, $reason:expr) => {{
            let mut out = $marker;
            let mut detail = blank();
            assert_eq!(call!($c($($x,)+ &raw mut out, &raw mut detail)), $code);
            check(&detail, $code, $field, $reason);
            assert_eq!(out, $marker);
            assert_eq!(call!($c($($x,)+ &raw mut out, ptr::null_mut())), $code);
            assert_eq!(out, $marker);
        }};
        ($c:ident, ($($x:expr),+), $marker:expr, $code:expr) => {{
            let mut out = $marker;
            assert_eq!(call!($c($($x,)+ &raw mut out, ptr::null_mut())), $code);
            assert_eq!(out, $marker);
        }};
    }
    macro_rules! e2_suite {
        ($module:ident, $t:ty, $export:ident) => {
            mod $module {
                use super::*;

                #[test]
                fn core_result_bits() {
                    for (re, im) in [(0.0, 1.0), (0.1, 0.8), (0.3, 0.001)] {
                        let tau = RmEllipticComplex::<$t> { re, im };
                        let expected = eta::eisenstein_e2(tau.into()).unwrap();
                        let mut out = marker!(complex, $t);
                        let mut detail = blank();
                        assert_eq!(call!($export(tau, &raw mut out, &raw mut detail)), 0);
                        assert_eq!(out.re.to_bits(), expected.re.to_bits());
                        assert_eq!(out.im.to_bits(), expected.im.to_bits());
                        check(&detail, 0, "", "");
                    }
                }

                #[test]
                fn invalid_tau_preserves_output() {
                    for (re, im) in [
                        (0.3, 0.0),
                        (0.3, -1.0),
                        (<$t>::NAN, 1.0),
                        (<$t>::INFINITY, 1.0),
                        (0.1, <$t>::INFINITY),
                    ] {
                        let tau = RmEllipticComplex::<$t> { re, im };
                        let mut out = marker!(complex, $t);
                        let mut detail = blank();
                        assert_eq!(call!($export(tau, &raw mut out, &raw mut detail)), 257);
                        assert_eq!(detail.code, 257);
                        assert_eq!(text(&detail.field), "tau");
                        let marker = marker!(complex, $t);
                        assert_eq!(out.re.to_bits(), marker.re.to_bits());
                        assert_eq!(out.im.to_bits(), marker.im.to_bits());
                        assert_eq!(call!($export(tau, &raw mut out, ptr::null_mut())), 257);
                        assert_eq!(out, marker!(complex, $t));
                    }
                }

                #[test]
                fn null_output_has_position_one() {
                    for im in [1.0, 0.0] {
                        let tau = RmEllipticComplex::<$t> { re: 0.0, im };
                        let mut detail = blank();
                        assert_eq!(call!($export(tau, ptr::null_mut(), &raw mut detail)), 517);
                        assert_eq!(detail.code, 517);
                        assert_eq!(text(&detail.field), "out");
                    }
                }
            }
        };
    }
    e2_suite! { e2_f64, f64, rm_elliptic_eisenstein_e2 }
    e2_suite! { e2_f32, f32, rm_elliptic_eisenstein_e2_f32 }

    macro_rules! complex_suite {
        ($module:ident, $t:ty, $sn:ident, $cn:ident, $dn:ident, $triple:ident, $t1:ident, $t2:ident, $t3:ident, $t4:ident, $eta:ident, $e4:ident, $e6:ident, $delta:ident, $j:ident, $g2:ident, $g3:ident, $p:ident, $pp:ident, $reduce:ident, $factor:ident) => {
            mod $module {
                use super::*;
                fn c(re: $t, im: $t) -> RmEllipticComplex<$t> { RmEllipticComplex { re, im } }
                #[test]
                fn core_bits_and_exact_values() {
                    let m: $t = 0.5;
                    complex_bits! { $sn, math::jacobi_sn_complex, (c(0.3, 0.2), m), complex, $t }
                    complex_bits! { $cn, math::jacobi_cn_complex, (c(0.3, 0.2), m), complex, $t }
                    complex_bits! { $dn, math::jacobi_dn_complex, (c(0.3, 0.2), m), complex, $t }
                    complex_bits! { $triple, math::jacobi_sn_cn_dn_complex, (c(0.3, 0.2), m), complex_triple, $t }
                    for q in [c(0.1, 0.0), c(0.3, 0.2)] {
                        complex_bits! { $t1, math::theta1, (c(0.4, 0.1), q), complex, $t }
                        complex_bits! { $t2, math::theta2, (c(0.4, 0.1), q), complex, $t }
                        complex_bits! { $t3, math::theta3, (c(0.4, 0.1), q), complex, $t }
                        complex_bits! { $t4, math::theta4, (c(0.4, 0.1), q), complex, $t }
                    }
                    for tau in [c(0.1, 1.2), c(0.3, 0.05)] {
                        complex_bits! { $eta, math::dedekind_eta, (tau), complex, $t }
                        complex_bits! { $e4, math::eisenstein_e4, (tau), complex, $t }
                        complex_bits! { $e6, math::eisenstein_e6, (tau), complex, $t }
                        complex_bits! { $delta, math::modular_discriminant, (tau), complex, $t }
                        complex_bits! { $j, math::klein_j, (tau), complex, $t }
                        complex_bits! { $g2, math::modular::weierstrass_g2, (tau), complex, $t }
                        complex_bits! { $g3, math::modular::weierstrass_g3, (tau), complex, $t }
                        complex_bits! { $reduce, math::reduce_tau, (tau), reduced, $t }
                    }
                    complex_bits! { $p, math::modular::weierstrass_p, (c(0.1, 0.1), c(0.1, 1.2)), complex, $t }
                    complex_bits! { $pp, math::modular::weierstrass_p_prime, (c(0.1, 0.1), c(0.1, 1.2)), complex, $t }
                    let tau = c(0.3, 0.05);
                    let r = math::reduce_tau(tau.into()).unwrap();
                    let cr = RmEllipticReduced::from(r);
                    assert_eq!(Reduced::from(cr), r);
                    let mut out = c(-123.0, 456.0);
                    let mut detail = blank();
                    assert_eq!(call!($factor(&raw const cr, tau, &raw mut out, &raw mut detail)), 0);
                    check(&detail, 0, "", "");
                    parts! { complex, out, RmEllipticComplex::from(r.automorphy_factor(tau.into())) }
                    let mut r = cr;
                    assert_eq!(call!($reduce(c(0.0, 0.5), &raw mut r, ptr::null_mut())), 0);
                    assert_eq!(r.tau, c(0.0, 2.0));
                    assert_eq!((r.a, r.b, r.c, r.d, r.eta_root), (0, -1, 1, 0, 21));
                    assert_eq!(call!($t1(c(0.4, 0.1), c(0.0, 0.0), &raw mut out, ptr::null_mut())), 0);
                    assert_eq!(out, c(0.0, 0.0));
                    assert_eq!(call!($t3(c(0.4, 0.1), c(0.0, 0.0), &raw mut out, ptr::null_mut())), 0);
                    assert_eq!(out, c(1.0, 0.0));
                }
                #[test]
                fn errors_and_null_pointers() {
                    let marker = c(-123.0, 456.0);
                    let r = RmEllipticReduced::from(math::reduce_tau(Complex::<$t>::new(0.3, 0.05)).unwrap());
                    complex_code! { $t3, (c(0.4, 0.1), c(0.7, 0.0)), marker, 514, "q", "modulus exceeds THETA_Q_MAX" }
                    complex_code! { $t3, (c(0.4, 0.1), c(1.0, 0.0)), marker, 513 }
                    complex_code! { $t3, (c(<$t>::NAN, 0.0), c(0.1, 0.0)), marker, 257 }
                    complex_code! { $sn, (c(<$t>::NAN, 0.0), 1.5), marker, 513 }
                    complex_code! { $sn, (c(0.0, <$t>::INFINITY), 0.5), marker, 257 }
                    complex_code! { $j, (c(0.3, 0.0)), marker, 257 }
                    complex_code! { $reduce, (c(0.3, 0.0)), r, 257, "tau", "Im tau must be greater than 0" }
                    complex_code! { $eta, (c(<$t>::INFINITY, 1.0)), marker, 257 }
                    complex_code! { $p, (c(0.0, 0.0), c(0.0, 1.0)), marker, 3 }
                    complex_code! { $p, (c(<$t>::NAN, 0.0), c(0.0, 1.0)), marker, 257 }
                    complex_code! { $p, (c(<$t>::NAN, 0.0), c(0.3, 0.0)), marker, 513 }
                    complex_code! { $g2, (c(0.3, 0.0)), marker, 257 }
                    complex_code! { $factor, (ptr::null(), c(0.3, 0.05)), marker, 261, "r", "the pointer is null" }
                    assert_eq!(call!($j(c(0.1, 1.2), ptr::null_mut(), ptr::null_mut())), 517);
                    assert_eq!(call!($reduce(c(0.1, 1.2), ptr::null_mut(), ptr::null_mut())), 517);
                    assert_eq!(call!($t3(c(0.4, 0.1), c(0.1, 0.0), ptr::null_mut(), ptr::null_mut())), 773);
                    assert_eq!(call!($p(c(0.1, 0.1), c(0.1, 1.2), ptr::null_mut(), ptr::null_mut())), 773);
                    assert_eq!(call!($sn(c(0.3, 0.2), 0.5, ptr::null_mut(), ptr::null_mut())), 773);
                    assert_eq!(call!($triple(c(0.3, 0.2), 0.5, ptr::null_mut(), ptr::null_mut())), 773);
                    assert_eq!(call!($factor(ptr::null(), c(0.3, 0.05), ptr::null_mut(), ptr::null_mut())), 261);
                    assert_eq!(call!($factor(&raw const r, c(0.3, 0.05), ptr::null_mut(), ptr::null_mut())), 773);
                }
            }
        };
    }
    complex_suite! { complex_f64, f64, rm_elliptic_jacobi_sn_complex, rm_elliptic_jacobi_cn_complex, rm_elliptic_jacobi_dn_complex, rm_elliptic_jacobi_sn_cn_dn_complex, rm_elliptic_theta1, rm_elliptic_theta2, rm_elliptic_theta3, rm_elliptic_theta4, rm_elliptic_dedekind_eta, rm_elliptic_eisenstein_e4, rm_elliptic_eisenstein_e6, rm_elliptic_modular_discriminant, rm_elliptic_klein_j, rm_elliptic_weierstrass_g2, rm_elliptic_weierstrass_g3, rm_elliptic_weierstrass_p, rm_elliptic_weierstrass_p_prime, rm_elliptic_reduce_tau, rm_elliptic_automorphy_factor }
    complex_suite! { complex_f32, f32, rm_elliptic_jacobi_sn_complex_f32, rm_elliptic_jacobi_cn_complex_f32, rm_elliptic_jacobi_dn_complex_f32, rm_elliptic_jacobi_sn_cn_dn_complex_f32, rm_elliptic_theta1_f32, rm_elliptic_theta2_f32, rm_elliptic_theta3_f32, rm_elliptic_theta4_f32, rm_elliptic_dedekind_eta_f32, rm_elliptic_eisenstein_e4_f32, rm_elliptic_eisenstein_e6_f32, rm_elliptic_modular_discriminant_f32, rm_elliptic_klein_j_f32, rm_elliptic_weierstrass_g2_f32, rm_elliptic_weierstrass_g3_f32, rm_elliptic_weierstrass_p_f32, rm_elliptic_weierstrass_p_prime_f32, rm_elliptic_reduce_tau_f32, rm_elliptic_automorphy_factor_f32 }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn complex_layouts_and_constants() {
        macro_rules! layout {
            ($t:ty, $cs:expr, $im:expr, $ts:expr, $cn:expr, $dn:expr, $rs:expr, $a:expr, $b:expr, $c:expr, $d:expr, $eta:expr) => {
                assert_eq!(size_of::<RmEllipticComplex<$t>>(), $cs);
                assert_eq!(offset_of!(RmEllipticComplex<$t>, re), 0);
                assert_eq!(offset_of!(RmEllipticComplex<$t>, im), $im);
                assert_eq!(size_of::<RmEllipticSnCnDnComplex<$t>>(), $ts);
                assert_eq!(
                    [
                        offset_of!(RmEllipticSnCnDnComplex<$t>, sn),
                        offset_of!(RmEllipticSnCnDnComplex<$t>, cn),
                        offset_of!(RmEllipticSnCnDnComplex<$t>, dn)
                    ],
                    [0, $cn, $dn]
                );
                assert_eq!(size_of::<RmEllipticReduced<$t>>(), $rs);
                assert_eq!(
                    [
                        offset_of!(RmEllipticReduced<$t>, tau),
                        offset_of!(RmEllipticReduced<$t>, a),
                        offset_of!(RmEllipticReduced<$t>, b),
                        offset_of!(RmEllipticReduced<$t>, c),
                        offset_of!(RmEllipticReduced<$t>, d),
                        offset_of!(RmEllipticReduced<$t>, eta_root)
                    ],
                    [0, $a, $b, $c, $d, $eta]
                );
            };
        }
        layout! { f64, 16, 8, 48, 16, 32, 56, 16, 24, 32, 40, 48 }
        layout! { f32, 8, 4, 24, 8, 16, 48, 8, 16, 24, 32, 40 }
        assert_eq!(rm_elliptic_theta_q_max().to_bits(), 0.6_f64.to_bits());
        assert_eq!(rm_elliptic_reduce_max_steps(), 1000);
    }
}
