//! Stateless C interface to `ricemath-elliptic-modular`.
//! Outputs are written as each function documents; returned texts are static.
//! Elliptic parameters use `m = k^2`. Errors leave outputs unchanged.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_elliptic_modular::{Error, Float, complete, jacobi, nome};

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

enum Fail {
    Null(&'static str),
    Core(Error),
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

fn guard(params: &[&str], f: impl FnOnce() -> Result<(), Fail>) -> i32 {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(f());
    match result {
        Ok(Ok(())) => RM_ELLIPTIC_OK,
        Ok(Err(Fail::Null(name))) => at(RM_ELLIPTIC_NULL_POINTER, name, params),
        Ok(Err(Fail::Core(e))) => error_code(&e, params),
        Err(_) => RM_ELLIPTIC_PANIC,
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
}
macro_rules! argument {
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t)),+,
                                      out: *mut kind!($out, $t)) -> i32 {
            guard(&[$(stringify!($arg),)+ "out"], || {
                not_null(out, "out")?;
                let value = $path($(argument!($kind, $arg)),+)?;
                // SAFETY: The caller guarantees a writable aligned output; null was checked above.
                unsafe { out.write(value.into()); }
                Ok(())
            })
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
            assert_eq!(call!($c($($x,)+ &raw mut out)), 0);
            let expected: $t = $r($($x),+).unwrap();
            assert_eq!(out.to_bits(), expected.to_bits());
        }};
    }
    macro_rules! code {
        ($c:ident, ($($x:expr),+), $want:expr, $t:ty) => {{
            let mut out: $t = -123.0;
            assert_eq!(call!($c($($x,)+ &raw mut out)), $want);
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
                    assert_eq!(call!($triple(u, m, &raw mut out)), 0);
                    let (sn, cn, dn) = math::jacobi_sn_cn_dn(u, m).unwrap();
                    assert_eq!(
                        (out.sn.to_bits(), out.cn.to_bits(), out.dn.to_bits()),
                        (sn.to_bits(), cn.to_bits(), dn.to_bits())
                    );
                }
                let mut out: $t = -123.0;
                assert_eq!(call!($e(1.0, &raw mut out)), 0);
                assert_eq!(out.to_bits(), one.to_bits());
                for m in [zero, one] {
                    assert_eq!(call!($q(m, &raw mut out)), 0);
                    assert_eq!(out.to_bits(), m.to_bits());
                }
                let mut triple: RmEllipticSnCnDn<$t> = RmEllipticSnCnDn {
                    sn: -123.0,
                    cn: -123.0,
                    dn: -123.0,
                };
                assert_eq!(call!($triple(0.0, 0.3, &raw mut triple)), 0);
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
                assert_eq!(call!($triple(<$t>::NAN, 1.5, &raw mut triple)), 513);
                assert_eq!(triple, marker);
                code! { $k, (1.0), 3, $t }
                code! { $k, (2.0), 257, $t }
                code! { $e, (<$t>::NAN), 257, $t }
                code! { $q, (-0.5), 257, $t }
                code! { $m, (1.5), 257, $t }
                code! { $sn, (<$t>::NAN, 1.5), 513, $t }
                code! { $cn, (<$t>::INFINITY, 0.5), 257, $t }
                assert_eq!(call!($k(0.5, ptr::null_mut())), 517);
                assert_eq!(call!($k(<$t>::NAN, ptr::null_mut())), 517);
                assert_eq!(call!($sn(0.3, 0.5, ptr::null_mut())), 773);
                assert_eq!(call!($triple(0.3, 0.5, ptr::null_mut())), 773);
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
}
