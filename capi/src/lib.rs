#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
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
            assert_eq!(out.to_bits(), $r($($x),+).unwrap().to_bits());
        }};
    }
    macro_rules! code {
        ($c:ident, ($($x:expr),+), $want:expr, $t:ty) => {{
            let mut out: $t = -123.0;
            assert_eq!(call!($c($($x,)+ &raw mut out)), $want);
            assert_eq!(out.to_bits(), (-123.0 as $t).to_bits());
        }};
    }
    macro_rules! suite {
        ($test:ident, $t:ty, $k:ident, $e:ident, $q:ident, $m:ident,
         $sn:ident, $cn:ident, $dn:ident, $am:ident, $triple:ident) => {
            #[test]
            fn $test() {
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
                    let mut out = RmEllipticSnCnDn { sn: 0.0 as $t, cn: 0.0, dn: 0.0 };
                    assert_eq!(call!($triple(u, m, &raw mut out)), 0);
                    let (sn, cn, dn) = math::jacobi_sn_cn_dn(u, m).unwrap();
                    assert_eq!((out.sn.to_bits(), out.cn.to_bits(), out.dn.to_bits()),
                               (sn.to_bits(), cn.to_bits(), dn.to_bits()));
                }
                let mut out: $t = -123.0;
                assert_eq!(call!($e(1.0, &raw mut out)), 0);
                assert_eq!(out.to_bits(), (1.0 as $t).to_bits());
                for m in [0.0 as $t, 1.0] {
                    assert_eq!(call!($q(m, &raw mut out)), 0);
                    assert_eq!(out.to_bits(), m.to_bits());
                }
                let mut triple = RmEllipticSnCnDn { sn: -123.0 as $t, cn: -123.0, dn: -123.0 };
                assert_eq!(call!($triple(0.0, 0.3, &raw mut triple)), 0);
                assert_eq!((triple.sn.to_bits(), triple.cn.to_bits(), triple.dn.to_bits()),
                           ((0.0 as $t).to_bits(), (1.0 as $t).to_bits(), (1.0 as $t).to_bits()));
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
        assert_eq!(error_code(&Error::Unsupported { name: "q", reason: "r" }, params), 514);
        assert_eq!(error_code(&Error::InvalidInput { name: "zz", reason: "r" }, params), 1);
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, params), 4);
        assert_eq!(rm_elliptic_error_kind(514), 2);
        for (code, name) in [(0, "ok"), (1, "invalid_input"), (2, "unsupported"),
            (3, "no_value"), (4, "no_convergence"), (5, "null_pointer"),
            (6, "panic"), (7, "unknown_error"), (514, "unsupported"), (99, "unknown")] {
            assert_eq!(call!(CStr::from_ptr(rm_elliptic_error_kind_name(code))).to_str(), Ok(name));
        }
        assert_eq!(call!(CStr::from_ptr(rm_elliptic_version())).to_str(), Ok(math::VERSION));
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
