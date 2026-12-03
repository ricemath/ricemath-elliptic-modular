//go:build cgo

package ellipticmodularcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm
#include "ricemath_elliptic.h"
typedef int32_t (*fn_s0)(double a0, double *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s0(fn_s0 f, double a0, double *out, rm_elliptic_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn_s0_f32)(float a0, float *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s0_f32(fn_s0_f32 f, float a0, float *out, rm_elliptic_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn_s1)(double a0, double a1, double *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s1(fn_s1 f, double a0, double a1, double *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s1_f32)(float a0, float a1, float *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s1_f32(fn_s1_f32 f, float a0, float a1, float *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s2)(double a0, double a1, rm_elliptic_sn_cn_dn *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s2(fn_s2 f, double a0, double a1, rm_elliptic_sn_cn_dn *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s2_f32)(float a0, float a1, rm_elliptic_sn_cn_dn_f32 *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s2_f32(fn_s2_f32 f, float a0, float a1, rm_elliptic_sn_cn_dn_f32 *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s3)(rm_elliptic_complex a0, double a1, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s3(fn_s3 f, rm_elliptic_complex a0, double a1, rm_elliptic_complex *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s3_f32)(rm_elliptic_complex_f32 a0, float a1, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s3_f32(fn_s3_f32 f, rm_elliptic_complex_f32 a0, float a1, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s4)(rm_elliptic_complex a0, double a1, rm_elliptic_sn_cn_dn_complex *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s4(fn_s4 f, rm_elliptic_complex a0, double a1, rm_elliptic_sn_cn_dn_complex *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s4_f32)(rm_elliptic_complex_f32 a0, float a1, rm_elliptic_sn_cn_dn_complex_f32 *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s4_f32(fn_s4_f32 f, rm_elliptic_complex_f32 a0, float a1, rm_elliptic_sn_cn_dn_complex_f32 *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s5)(rm_elliptic_complex a0, rm_elliptic_complex a1, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s5(fn_s5 f, rm_elliptic_complex a0, rm_elliptic_complex a1, rm_elliptic_complex *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s5_f32)(rm_elliptic_complex_f32 a0, rm_elliptic_complex_f32 a1, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s5_f32(fn_s5_f32 f, rm_elliptic_complex_f32 a0, rm_elliptic_complex_f32 a1, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s6)(rm_elliptic_complex a0, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s6(fn_s6 f, rm_elliptic_complex a0, rm_elliptic_complex *out, rm_elliptic_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn_s6_f32)(rm_elliptic_complex_f32 a0, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s6_f32(fn_s6_f32 f, rm_elliptic_complex_f32 a0, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn_s7)(rm_elliptic_complex a0, rm_elliptic_reduced *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s7(fn_s7 f, rm_elliptic_complex a0, rm_elliptic_reduced *out, rm_elliptic_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn_s7_f32)(rm_elliptic_complex_f32 a0, rm_elliptic_reduced_f32 *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s7_f32(fn_s7_f32 f, rm_elliptic_complex_f32 a0, rm_elliptic_reduced_f32 *out, rm_elliptic_error_detail *detail) { return f(a0, out, detail); }
typedef int32_t (*fn_s8)(const rm_elliptic_reduced *a0, rm_elliptic_complex a1, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s8(fn_s8 f, const rm_elliptic_reduced *a0, rm_elliptic_complex a1, rm_elliptic_complex *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s8_f32)(const rm_elliptic_reduced_f32 *a0, rm_elliptic_complex_f32 a1, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s8_f32(fn_s8_f32 f, const rm_elliptic_reduced_f32 *a0, rm_elliptic_complex_f32 a1, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail) { return f(a0, a1, out, detail); }
typedef int32_t (*fn_s9)(double a0, double a1, double a2, double *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s9(fn_s9 f, double a0, double a1, double a2, double *out, rm_elliptic_error_detail *detail) { return f(a0, a1, a2, out, detail); }
typedef int32_t (*fn_s9_f32)(float a0, float a1, float a2, float *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s9_f32(fn_s9_f32 f, float a0, float a1, float a2, float *out, rm_elliptic_error_detail *detail) { return f(a0, a1, a2, out, detail); }
typedef int32_t (*fn_s10)(double a0, double a1, double a2, double a3, double *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s10(fn_s10 f, double a0, double a1, double a2, double a3, double *out, rm_elliptic_error_detail *detail) { return f(a0, a1, a2, a3, out, detail); }
typedef int32_t (*fn_s10_f32)(float a0, float a1, float a2, float a3, float *out, rm_elliptic_error_detail *detail);
static inline int32_t call_s10_f32(fn_s10_f32 f, float a0, float a1, float a2, float a3, float *out, rm_elliptic_error_detail *detail) { return f(a0, a1, a2, a3, out, detail); }
static fn_s0 const f0 = rm_elliptic_ellipk, f1 = rm_elliptic_ellipe, f2 = rm_elliptic_nome, f3 = rm_elliptic_parameter_from_nome;
static fn_s1 const f4 = rm_elliptic_jacobi_sn, f5 = rm_elliptic_jacobi_cn, f6 = rm_elliptic_jacobi_dn, f7 = rm_elliptic_jacobi_am, f8 = rm_elliptic_carlson_rc, f9 = rm_elliptic_ellipf, f10 = rm_elliptic_ellipe_incomplete, f11 = rm_elliptic_ellippi, f12 = rm_elliptic_jacobi_sn_any_m, f13 = rm_elliptic_jacobi_cn_any_m, f14 = rm_elliptic_jacobi_dn_any_m, f15 = rm_elliptic_jacobi_arcsn, f16 = rm_elliptic_jacobi_arccn, f17 = rm_elliptic_jacobi_arcdn, f18 = rm_elliptic_jacobi_epsilon, f19 = rm_elliptic_jacobi_zeta;
static fn_s2 const f20 = rm_elliptic_jacobi_sn_cn_dn, f21 = rm_elliptic_jacobi_sn_cn_dn_any_m;
static fn_s3 const f22 = rm_elliptic_jacobi_sn_complex, f23 = rm_elliptic_jacobi_cn_complex, f24 = rm_elliptic_jacobi_dn_complex;
static fn_s4 const f25 = rm_elliptic_jacobi_sn_cn_dn_complex;
static fn_s5 const f26 = rm_elliptic_theta1, f27 = rm_elliptic_theta2, f28 = rm_elliptic_theta3, f29 = rm_elliptic_theta4, f30 = rm_elliptic_weierstrass_p, f31 = rm_elliptic_weierstrass_p_prime;
static fn_s6 const f32 = rm_elliptic_dedekind_eta, f33 = rm_elliptic_eisenstein_e4, f34 = rm_elliptic_eisenstein_e6, f35 = rm_elliptic_modular_discriminant, f36 = rm_elliptic_klein_j, f37 = rm_elliptic_weierstrass_g2, f38 = rm_elliptic_weierstrass_g3;
static fn_s7 const f39 = rm_elliptic_reduce_tau;
static fn_s8 const f40 = rm_elliptic_automorphy_factor;
static fn_s9 const f41 = rm_elliptic_carlson_rf, f42 = rm_elliptic_carlson_rd, f43 = rm_elliptic_carlson_rg, f44 = rm_elliptic_ellippi_incomplete;
static fn_s10 const f45 = rm_elliptic_carlson_rj;
static fn_s0_f32 const f46 = rm_elliptic_ellipk_f32, f47 = rm_elliptic_ellipe_f32, f48 = rm_elliptic_nome_f32, f49 = rm_elliptic_parameter_from_nome_f32;
static fn_s1_f32 const f50 = rm_elliptic_jacobi_sn_f32, f51 = rm_elliptic_jacobi_cn_f32, f52 = rm_elliptic_jacobi_dn_f32, f53 = rm_elliptic_jacobi_am_f32, f54 = rm_elliptic_carlson_rc_f32, f55 = rm_elliptic_ellipf_f32, f56 = rm_elliptic_ellipe_incomplete_f32, f57 = rm_elliptic_ellippi_f32, f58 = rm_elliptic_jacobi_sn_any_m_f32, f59 = rm_elliptic_jacobi_cn_any_m_f32, f60 = rm_elliptic_jacobi_dn_any_m_f32, f61 = rm_elliptic_jacobi_arcsn_f32, f62 = rm_elliptic_jacobi_arccn_f32, f63 = rm_elliptic_jacobi_arcdn_f32, f64 = rm_elliptic_jacobi_epsilon_f32, f65 = rm_elliptic_jacobi_zeta_f32;
static fn_s2_f32 const f66 = rm_elliptic_jacobi_sn_cn_dn_f32, f67 = rm_elliptic_jacobi_sn_cn_dn_any_m_f32;
static fn_s3_f32 const f68 = rm_elliptic_jacobi_sn_complex_f32, f69 = rm_elliptic_jacobi_cn_complex_f32, f70 = rm_elliptic_jacobi_dn_complex_f32;
static fn_s4_f32 const f71 = rm_elliptic_jacobi_sn_cn_dn_complex_f32;
static fn_s5_f32 const f72 = rm_elliptic_theta1_f32, f73 = rm_elliptic_theta2_f32, f74 = rm_elliptic_theta3_f32, f75 = rm_elliptic_theta4_f32, f76 = rm_elliptic_weierstrass_p_f32, f77 = rm_elliptic_weierstrass_p_prime_f32;
static fn_s6_f32 const f78 = rm_elliptic_dedekind_eta_f32, f79 = rm_elliptic_eisenstein_e4_f32, f80 = rm_elliptic_eisenstein_e6_f32, f81 = rm_elliptic_modular_discriminant_f32, f82 = rm_elliptic_klein_j_f32, f83 = rm_elliptic_weierstrass_g2_f32, f84 = rm_elliptic_weierstrass_g3_f32;
static fn_s7_f32 const f85 = rm_elliptic_reduce_tau_f32;
static fn_s8_f32 const f86 = rm_elliptic_automorphy_factor_f32;
static fn_s9_f32 const f87 = rm_elliptic_carlson_rf_f32, f88 = rm_elliptic_carlson_rd_f32, f89 = rm_elliptic_carlson_rg_f32, f90 = rm_elliptic_ellippi_incomplete_f32;
static fn_s10_f32 const f91 = rm_elliptic_carlson_rj_f32;
*/
import "C"

import (
	"fmt"
	"strings"

	em "github.com/ricemath/ricemath-elliptic-modular-rust/go"
)

func callError(code C.int32_t, d *C.rm_elliptic_error_detail, names string) error {
	if code == C.RM_ELLIPTIC_OK {
		return nil
	}
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	pos := int(code)/256 - 1
	inputs := strings.Split(names, ",")
	if pos >= 0 && pos < len(inputs) {
		name = inputs[pos]
	}
	switch code % 256 {
	case C.RM_ELLIPTIC_INVALID_INPUT:
		return &em.InvalidInputError{Name: name, Reason: reason}
	case C.RM_ELLIPTIC_UNSUPPORTED:
		return &em.UnsupportedError{Name: name, Reason: reason}
	case C.RM_ELLIPTIC_NO_VALUE:
		return &em.NoValueError{Reason: reason}
	case C.RM_ELLIPTIC_NO_CONVERGENCE:
		return &em.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("ellipticmodularcgo: %s (status %d): %s", C.GoString(C.rm_elliptic_error_kind_name(code)), int32(code), reason)
	}
}

func toC(z em.Complex[float64]) C.rm_elliptic_complex {
	return C.rm_elliptic_complex{re: C.double(z.Re), im: C.double(z.Im)}
}

func fromC(z C.rm_elliptic_complex) em.Complex[float64] {
	return em.NewComplex(float64(z.re), float64(z.im))
}

func calls0(fn C.fn_s0, a0 float64, names string) (float64, error) {
	var out C.double
	var d C.rm_elliptic_error_detail
	code := C.call_s0(fn, C.double(a0), &out, &d)
	return float64(out), callError(code, &d, names)
}

func calls1(fn C.fn_s1, a0 float64, a1 float64, names string) (float64, error) {
	var out C.double
	var d C.rm_elliptic_error_detail
	code := C.call_s1(fn, C.double(a0), C.double(a1), &out, &d)
	return float64(out), callError(code, &d, names)
}

func calls2(fn C.fn_s2, a0 float64, a1 float64, names string) (float64, float64, float64, error) {
	var out C.rm_elliptic_sn_cn_dn
	var d C.rm_elliptic_error_detail
	code := C.call_s2(fn, C.double(a0), C.double(a1), &out, &d)
	return float64(out.sn), float64(out.cn), float64(out.dn), callError(code, &d, names)
}

func calls3(fn C.fn_s3, a0 em.Complex[float64], a1 float64, names string) (em.Complex[float64], error) {
	var out C.rm_elliptic_complex
	var d C.rm_elliptic_error_detail
	code := C.call_s3(fn, toC(a0), C.double(a1), &out, &d)
	return fromC(out), callError(code, &d, names)
}

func calls4(fn C.fn_s4, a0 em.Complex[float64], a1 float64, names string) (em.Complex[float64], em.Complex[float64], em.Complex[float64], error) {
	var out C.rm_elliptic_sn_cn_dn_complex
	var d C.rm_elliptic_error_detail
	code := C.call_s4(fn, toC(a0), C.double(a1), &out, &d)
	return fromC(out.sn), fromC(out.cn), fromC(out.dn), callError(code, &d, names)
}

func calls5(fn C.fn_s5, a0 em.Complex[float64], a1 em.Complex[float64], names string) (em.Complex[float64], error) {
	var out C.rm_elliptic_complex
	var d C.rm_elliptic_error_detail
	code := C.call_s5(fn, toC(a0), toC(a1), &out, &d)
	return fromC(out), callError(code, &d, names)
}

func calls6(fn C.fn_s6, a0 em.Complex[float64], names string) (em.Complex[float64], error) {
	var out C.rm_elliptic_complex
	var d C.rm_elliptic_error_detail
	code := C.call_s6(fn, toC(a0), &out, &d)
	return fromC(out), callError(code, &d, names)
}

func calls7(fn C.fn_s7, a0 em.Complex[float64], names string) (em.Reduced[float64], error) {
	var out C.rm_elliptic_reduced
	var d C.rm_elliptic_error_detail
	code := C.call_s7(fn, toC(a0), &out, &d)
	return em.Reduced[float64]{Tau: fromC(out.tau), A: int64(out.a), B: int64(out.b), C: int64(out.c), D: int64(out.d), EtaRoot: uint8(out.eta_root)}, callError(code, &d, names)
}

func calls8(fn C.fn_s8, a0 em.Reduced[float64], a1 em.Complex[float64], names string) (em.Complex[float64], error) {
	var out C.rm_elliptic_complex
	var d C.rm_elliptic_error_detail
	r := C.rm_elliptic_reduced{tau: toC(a0.Tau), a: C.int64_t(a0.A), b: C.int64_t(a0.B), c: C.int64_t(a0.C), d: C.int64_t(a0.D), eta_root: C.uint8_t(a0.EtaRoot)}
	code := C.call_s8(fn, &r, toC(a1), &out, &d)
	return fromC(out), callError(code, &d, names)
}

func calls9(fn C.fn_s9, a0 float64, a1 float64, a2 float64, names string) (float64, error) {
	var out C.double
	var d C.rm_elliptic_error_detail
	code := C.call_s9(fn, C.double(a0), C.double(a1), C.double(a2), &out, &d)
	return float64(out), callError(code, &d, names)
}

func calls10(fn C.fn_s10, a0 float64, a1 float64, a2 float64, a3 float64, names string) (float64, error) {
	var out C.double
	var d C.rm_elliptic_error_detail
	code := C.call_s10(fn, C.double(a0), C.double(a1), C.double(a2), C.double(a3), &out, &d)
	return float64(out), callError(code, &d, names)
}

// Ellipk calls the Rust ellipk function for float64 inputs.
func Ellipk(m float64) (float64, error) { return calls0(C.f0, m, "m") }

// Ellipe calls the Rust ellipe function for float64 inputs.
func Ellipe(m float64) (float64, error) { return calls0(C.f1, m, "m") }

// Nome calls the Rust nome function for float64 inputs.
func Nome(m float64) (float64, error) { return calls0(C.f2, m, "m") }

// ParameterFromNome calls the Rust parameter_from_nome function for float64 inputs.
func ParameterFromNome(q float64) (float64, error) { return calls0(C.f3, q, "q") }

// JacobiSn calls the Rust jacobi_sn function for float64 inputs.
func JacobiSn(u float64, m float64) (float64, error) { return calls1(C.f4, u, m, "u,m") }

// JacobiCn calls the Rust jacobi_cn function for float64 inputs.
func JacobiCn(u float64, m float64) (float64, error) { return calls1(C.f5, u, m, "u,m") }

// JacobiDn calls the Rust jacobi_dn function for float64 inputs.
func JacobiDn(u float64, m float64) (float64, error) { return calls1(C.f6, u, m, "u,m") }

// JacobiAm calls the Rust jacobi_am function for float64 inputs.
func JacobiAm(u float64, m float64) (float64, error) { return calls1(C.f7, u, m, "u,m") }

// JacobiSnCnDn calls the Rust jacobi_sn_cn_dn function for float64 inputs.
func JacobiSnCnDn(u float64, m float64) (float64, float64, float64, error) {
	return calls2(C.f20, u, m, "u,m")
}

// JacobiSnComplex calls the Rust jacobi_sn_complex function for float64 inputs.
func JacobiSnComplex(z em.Complex[float64], m float64) (em.Complex[float64], error) {
	return calls3(C.f22, z, m, "z,m")
}

// JacobiCnComplex calls the Rust jacobi_cn_complex function for float64 inputs.
func JacobiCnComplex(z em.Complex[float64], m float64) (em.Complex[float64], error) {
	return calls3(C.f23, z, m, "z,m")
}

// JacobiDnComplex calls the Rust jacobi_dn_complex function for float64 inputs.
func JacobiDnComplex(z em.Complex[float64], m float64) (em.Complex[float64], error) {
	return calls3(C.f24, z, m, "z,m")
}

// JacobiSnCnDnComplex calls the Rust jacobi_sn_cn_dn_complex function for float64 inputs.
func JacobiSnCnDnComplex(z em.Complex[float64], m float64) (em.Complex[float64], em.Complex[float64], em.Complex[float64], error) {
	return calls4(C.f25, z, m, "z,m")
}

// Theta1 calls the Rust theta1 function for float64 inputs.
func Theta1(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return calls5(C.f26, z, q, "z,q")
}

// Theta2 calls the Rust theta2 function for float64 inputs.
func Theta2(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return calls5(C.f27, z, q, "z,q")
}

// Theta3 calls the Rust theta3 function for float64 inputs.
func Theta3(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return calls5(C.f28, z, q, "z,q")
}

// Theta4 calls the Rust theta4 function for float64 inputs.
func Theta4(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return calls5(C.f29, z, q, "z,q")
}

// DedekindEta calls the Rust dedekind_eta function for float64 inputs.
func DedekindEta(tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls6(C.f32, tau, "tau")
}

// EisensteinE4 calls the Rust eisenstein_e4 function for float64 inputs.
func EisensteinE4(tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls6(C.f33, tau, "tau")
}

// EisensteinE6 calls the Rust eisenstein_e6 function for float64 inputs.
func EisensteinE6(tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls6(C.f34, tau, "tau")
}

// ModularDiscriminant calls the Rust modular_discriminant function for float64 inputs.
func ModularDiscriminant(tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls6(C.f35, tau, "tau")
}

// KleinJ calls the Rust klein_j function for float64 inputs.
func KleinJ(tau em.Complex[float64]) (em.Complex[float64], error) { return calls6(C.f36, tau, "tau") }

// WeierstrassG2 calls the Rust weierstrass_g2 function for float64 inputs.
func WeierstrassG2(tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls6(C.f37, tau, "tau")
}

// WeierstrassG3 calls the Rust weierstrass_g3 function for float64 inputs.
func WeierstrassG3(tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls6(C.f38, tau, "tau")
}

// WeierstrassP calls the Rust weierstrass_p function for float64 inputs.
func WeierstrassP(z em.Complex[float64], tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls5(C.f30, z, tau, "z,tau")
}

// WeierstrassPPrime calls the Rust weierstrass_p_prime function for float64 inputs.
func WeierstrassPPrime(z em.Complex[float64], tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls5(C.f31, z, tau, "z,tau")
}

// ReduceTau calls the Rust reduce_tau function for float64 inputs.
func ReduceTau(tau em.Complex[float64]) (em.Reduced[float64], error) {
	return calls7(C.f39, tau, "tau")
}

// AutomorphyFactor calls the Rust automorphy_factor function for float64 inputs.
func AutomorphyFactor(r em.Reduced[float64], tau em.Complex[float64]) (em.Complex[float64], error) {
	return calls8(C.f40, r, tau, "r,tau")
}

// CarlsonRf calls the Rust carlson_rf function for float64 inputs.
func CarlsonRf(x float64, y float64, z float64) (float64, error) {
	return calls9(C.f41, x, y, z, "x,y,z")
}

// CarlsonRd calls the Rust carlson_rd function for float64 inputs.
func CarlsonRd(x float64, y float64, z float64) (float64, error) {
	return calls9(C.f42, x, y, z, "x,y,z")
}

// CarlsonRc calls the Rust carlson_rc function for float64 inputs.
func CarlsonRc(x float64, y float64) (float64, error) { return calls1(C.f8, x, y, "x,y") }

// Ellipf calls the Rust ellipf function for float64 inputs.
func Ellipf(phi float64, m float64) (float64, error) { return calls1(C.f9, phi, m, "phi,m") }

// EllipeIncomplete calls the Rust ellipe_incomplete function for float64 inputs.
func EllipeIncomplete(phi float64, m float64) (float64, error) { return calls1(C.f10, phi, m, "phi,m") }

// CarlsonRj calls the Rust carlson_rj function for float64 inputs.
func CarlsonRj(x float64, y float64, z float64, p float64) (float64, error) {
	return calls10(C.f45, x, y, z, p, "x,y,z,p")
}

// CarlsonRg calls the Rust carlson_rg function for float64 inputs.
func CarlsonRg(x float64, y float64, z float64) (float64, error) {
	return calls9(C.f43, x, y, z, "x,y,z")
}

// Ellippi calls the Rust ellippi function for float64 inputs.
func Ellippi(n float64, m float64) (float64, error) { return calls1(C.f11, n, m, "n,m") }

// EllippiIncomplete calls the Rust ellippi_incomplete function for float64 inputs.
func EllippiIncomplete(n float64, phi float64, m float64) (float64, error) {
	return calls9(C.f44, n, phi, m, "n,phi,m")
}

// JacobiSnCnDnAnyM calls the Rust jacobi_sn_cn_dn_any_m function for float64 inputs.
func JacobiSnCnDnAnyM(u float64, m float64) (float64, float64, float64, error) {
	return calls2(C.f21, u, m, "u,m")
}

// JacobiSnAnyM calls the Rust jacobi_sn_any_m function for float64 inputs.
func JacobiSnAnyM(u float64, m float64) (float64, error) { return calls1(C.f12, u, m, "u,m") }

// JacobiCnAnyM calls the Rust jacobi_cn_any_m function for float64 inputs.
func JacobiCnAnyM(u float64, m float64) (float64, error) { return calls1(C.f13, u, m, "u,m") }

// JacobiDnAnyM calls the Rust jacobi_dn_any_m function for float64 inputs.
func JacobiDnAnyM(u float64, m float64) (float64, error) { return calls1(C.f14, u, m, "u,m") }

// JacobiArcsn calls the Rust jacobi_arcsn function for float64 inputs.
func JacobiArcsn(x float64, m float64) (float64, error) { return calls1(C.f15, x, m, "x,m") }

// JacobiArccn calls the Rust jacobi_arccn function for float64 inputs.
func JacobiArccn(x float64, m float64) (float64, error) { return calls1(C.f16, x, m, "x,m") }

// JacobiArcdn calls the Rust jacobi_arcdn function for float64 inputs.
func JacobiArcdn(x float64, m float64) (float64, error) { return calls1(C.f17, x, m, "x,m") }

// JacobiEpsilon calls the Rust jacobi_epsilon function for float64 inputs.
func JacobiEpsilon(u float64, m float64) (float64, error) { return calls1(C.f18, u, m, "u,m") }

// JacobiZeta calls the Rust jacobi_zeta function for float64 inputs.
func JacobiZeta(u float64, m float64) (float64, error) { return calls1(C.f19, u, m, "u,m") }

func toC_f32(z em.Complex[float32]) C.rm_elliptic_complex_f32 {
	return C.rm_elliptic_complex_f32{re: C.float(z.Re), im: C.float(z.Im)}
}

func fromC_f32(z C.rm_elliptic_complex_f32) em.Complex[float32] {
	return em.NewComplex(float32(z.re), float32(z.im))
}

func calls0_f32(fn C.fn_s0_f32, a0 float32, names string) (float32, error) {
	var out C.float
	var d C.rm_elliptic_error_detail
	code := C.call_s0_f32(fn, C.float(a0), &out, &d)
	return float32(out), callError(code, &d, names)
}

func calls1_f32(fn C.fn_s1_f32, a0 float32, a1 float32, names string) (float32, error) {
	var out C.float
	var d C.rm_elliptic_error_detail
	code := C.call_s1_f32(fn, C.float(a0), C.float(a1), &out, &d)
	return float32(out), callError(code, &d, names)
}

func calls2_f32(fn C.fn_s2_f32, a0 float32, a1 float32, names string) (float32, float32, float32, error) {
	var out C.rm_elliptic_sn_cn_dn_f32
	var d C.rm_elliptic_error_detail
	code := C.call_s2_f32(fn, C.float(a0), C.float(a1), &out, &d)
	return float32(out.sn), float32(out.cn), float32(out.dn), callError(code, &d, names)
}

func calls3_f32(fn C.fn_s3_f32, a0 em.Complex[float32], a1 float32, names string) (em.Complex[float32], error) {
	var out C.rm_elliptic_complex_f32
	var d C.rm_elliptic_error_detail
	code := C.call_s3_f32(fn, toC_f32(a0), C.float(a1), &out, &d)
	return fromC_f32(out), callError(code, &d, names)
}

func calls4_f32(fn C.fn_s4_f32, a0 em.Complex[float32], a1 float32, names string) (em.Complex[float32], em.Complex[float32], em.Complex[float32], error) {
	var out C.rm_elliptic_sn_cn_dn_complex_f32
	var d C.rm_elliptic_error_detail
	code := C.call_s4_f32(fn, toC_f32(a0), C.float(a1), &out, &d)
	return fromC_f32(out.sn), fromC_f32(out.cn), fromC_f32(out.dn), callError(code, &d, names)
}

func calls5_f32(fn C.fn_s5_f32, a0 em.Complex[float32], a1 em.Complex[float32], names string) (em.Complex[float32], error) {
	var out C.rm_elliptic_complex_f32
	var d C.rm_elliptic_error_detail
	code := C.call_s5_f32(fn, toC_f32(a0), toC_f32(a1), &out, &d)
	return fromC_f32(out), callError(code, &d, names)
}

func calls6_f32(fn C.fn_s6_f32, a0 em.Complex[float32], names string) (em.Complex[float32], error) {
	var out C.rm_elliptic_complex_f32
	var d C.rm_elliptic_error_detail
	code := C.call_s6_f32(fn, toC_f32(a0), &out, &d)
	return fromC_f32(out), callError(code, &d, names)
}

func calls7_f32(fn C.fn_s7_f32, a0 em.Complex[float32], names string) (em.Reduced[float32], error) {
	var out C.rm_elliptic_reduced_f32
	var d C.rm_elliptic_error_detail
	code := C.call_s7_f32(fn, toC_f32(a0), &out, &d)
	return em.Reduced[float32]{Tau: fromC_f32(out.tau), A: int64(out.a), B: int64(out.b), C: int64(out.c), D: int64(out.d), EtaRoot: uint8(out.eta_root)}, callError(code, &d, names)
}

func calls8_f32(fn C.fn_s8_f32, a0 em.Reduced[float32], a1 em.Complex[float32], names string) (em.Complex[float32], error) {
	var out C.rm_elliptic_complex_f32
	var d C.rm_elliptic_error_detail
	r := C.rm_elliptic_reduced_f32{tau: toC_f32(a0.Tau), a: C.int64_t(a0.A), b: C.int64_t(a0.B), c: C.int64_t(a0.C), d: C.int64_t(a0.D), eta_root: C.uint8_t(a0.EtaRoot)}
	code := C.call_s8_f32(fn, &r, toC_f32(a1), &out, &d)
	return fromC_f32(out), callError(code, &d, names)
}

func calls9_f32(fn C.fn_s9_f32, a0 float32, a1 float32, a2 float32, names string) (float32, error) {
	var out C.float
	var d C.rm_elliptic_error_detail
	code := C.call_s9_f32(fn, C.float(a0), C.float(a1), C.float(a2), &out, &d)
	return float32(out), callError(code, &d, names)
}

func calls10_f32(fn C.fn_s10_f32, a0 float32, a1 float32, a2 float32, a3 float32, names string) (float32, error) {
	var out C.float
	var d C.rm_elliptic_error_detail
	code := C.call_s10_f32(fn, C.float(a0), C.float(a1), C.float(a2), C.float(a3), &out, &d)
	return float32(out), callError(code, &d, names)
}

// EllipkF32 calls the Rust ellipk function for float32 inputs.
func EllipkF32(m float32) (float32, error) { return calls0_f32(C.f46, m, "m") }

// EllipeF32 calls the Rust ellipe function for float32 inputs.
func EllipeF32(m float32) (float32, error) { return calls0_f32(C.f47, m, "m") }

// NomeF32 calls the Rust nome function for float32 inputs.
func NomeF32(m float32) (float32, error) { return calls0_f32(C.f48, m, "m") }

// ParameterFromNomeF32 calls the Rust parameter_from_nome function for float32 inputs.
func ParameterFromNomeF32(q float32) (float32, error) { return calls0_f32(C.f49, q, "q") }

// JacobiSnF32 calls the Rust jacobi_sn function for float32 inputs.
func JacobiSnF32(u float32, m float32) (float32, error) { return calls1_f32(C.f50, u, m, "u,m") }

// JacobiCnF32 calls the Rust jacobi_cn function for float32 inputs.
func JacobiCnF32(u float32, m float32) (float32, error) { return calls1_f32(C.f51, u, m, "u,m") }

// JacobiDnF32 calls the Rust jacobi_dn function for float32 inputs.
func JacobiDnF32(u float32, m float32) (float32, error) { return calls1_f32(C.f52, u, m, "u,m") }

// JacobiAmF32 calls the Rust jacobi_am function for float32 inputs.
func JacobiAmF32(u float32, m float32) (float32, error) { return calls1_f32(C.f53, u, m, "u,m") }

// JacobiSnCnDnF32 calls the Rust jacobi_sn_cn_dn function for float32 inputs.
func JacobiSnCnDnF32(u float32, m float32) (float32, float32, float32, error) {
	return calls2_f32(C.f66, u, m, "u,m")
}

// JacobiSnComplexF32 calls the Rust jacobi_sn_complex function for float32 inputs.
func JacobiSnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], error) {
	return calls3_f32(C.f68, z, m, "z,m")
}

// JacobiCnComplexF32 calls the Rust jacobi_cn_complex function for float32 inputs.
func JacobiCnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], error) {
	return calls3_f32(C.f69, z, m, "z,m")
}

// JacobiDnComplexF32 calls the Rust jacobi_dn_complex function for float32 inputs.
func JacobiDnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], error) {
	return calls3_f32(C.f70, z, m, "z,m")
}

// JacobiSnCnDnComplexF32 calls the Rust jacobi_sn_cn_dn_complex function for float32 inputs.
func JacobiSnCnDnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], em.Complex[float32], em.Complex[float32], error) {
	return calls4_f32(C.f71, z, m, "z,m")
}

// Theta1F32 calls the Rust theta1 function for float32 inputs.
func Theta1F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return calls5_f32(C.f72, z, q, "z,q")
}

// Theta2F32 calls the Rust theta2 function for float32 inputs.
func Theta2F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return calls5_f32(C.f73, z, q, "z,q")
}

// Theta3F32 calls the Rust theta3 function for float32 inputs.
func Theta3F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return calls5_f32(C.f74, z, q, "z,q")
}

// Theta4F32 calls the Rust theta4 function for float32 inputs.
func Theta4F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return calls5_f32(C.f75, z, q, "z,q")
}

// DedekindEtaF32 calls the Rust dedekind_eta function for float32 inputs.
func DedekindEtaF32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls6_f32(C.f78, tau, "tau")
}

// EisensteinE4F32 calls the Rust eisenstein_e4 function for float32 inputs.
func EisensteinE4F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls6_f32(C.f79, tau, "tau")
}

// EisensteinE6F32 calls the Rust eisenstein_e6 function for float32 inputs.
func EisensteinE6F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls6_f32(C.f80, tau, "tau")
}

// ModularDiscriminantF32 calls the Rust modular_discriminant function for float32 inputs.
func ModularDiscriminantF32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls6_f32(C.f81, tau, "tau")
}

// KleinJF32 calls the Rust klein_j function for float32 inputs.
func KleinJF32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls6_f32(C.f82, tau, "tau")
}

// WeierstrassG2F32 calls the Rust weierstrass_g2 function for float32 inputs.
func WeierstrassG2F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls6_f32(C.f83, tau, "tau")
}

// WeierstrassG3F32 calls the Rust weierstrass_g3 function for float32 inputs.
func WeierstrassG3F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls6_f32(C.f84, tau, "tau")
}

// WeierstrassPF32 calls the Rust weierstrass_p function for float32 inputs.
func WeierstrassPF32(z em.Complex[float32], tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls5_f32(C.f76, z, tau, "z,tau")
}

// WeierstrassPPrimeF32 calls the Rust weierstrass_p_prime function for float32 inputs.
func WeierstrassPPrimeF32(z em.Complex[float32], tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls5_f32(C.f77, z, tau, "z,tau")
}

// ReduceTauF32 calls the Rust reduce_tau function for float32 inputs.
func ReduceTauF32(tau em.Complex[float32]) (em.Reduced[float32], error) {
	return calls7_f32(C.f85, tau, "tau")
}

// AutomorphyFactorF32 calls the Rust automorphy_factor function for float32 inputs.
func AutomorphyFactorF32(r em.Reduced[float32], tau em.Complex[float32]) (em.Complex[float32], error) {
	return calls8_f32(C.f86, r, tau, "r,tau")
}

// CarlsonRfF32 calls the Rust carlson_rf function for float32 inputs.
func CarlsonRfF32(x float32, y float32, z float32) (float32, error) {
	return calls9_f32(C.f87, x, y, z, "x,y,z")
}

// CarlsonRdF32 calls the Rust carlson_rd function for float32 inputs.
func CarlsonRdF32(x float32, y float32, z float32) (float32, error) {
	return calls9_f32(C.f88, x, y, z, "x,y,z")
}

// CarlsonRcF32 calls the Rust carlson_rc function for float32 inputs.
func CarlsonRcF32(x float32, y float32) (float32, error) { return calls1_f32(C.f54, x, y, "x,y") }

// EllipfF32 calls the Rust ellipf function for float32 inputs.
func EllipfF32(phi float32, m float32) (float32, error) { return calls1_f32(C.f55, phi, m, "phi,m") }

// EllipeIncompleteF32 calls the Rust ellipe_incomplete function for float32 inputs.
func EllipeIncompleteF32(phi float32, m float32) (float32, error) {
	return calls1_f32(C.f56, phi, m, "phi,m")
}

// CarlsonRjF32 calls the Rust carlson_rj function for float32 inputs.
func CarlsonRjF32(x float32, y float32, z float32, p float32) (float32, error) {
	return calls10_f32(C.f91, x, y, z, p, "x,y,z,p")
}

// CarlsonRgF32 calls the Rust carlson_rg function for float32 inputs.
func CarlsonRgF32(x float32, y float32, z float32) (float32, error) {
	return calls9_f32(C.f89, x, y, z, "x,y,z")
}

// EllippiF32 calls the Rust ellippi function for float32 inputs.
func EllippiF32(n float32, m float32) (float32, error) { return calls1_f32(C.f57, n, m, "n,m") }

// EllippiIncompleteF32 calls the Rust ellippi_incomplete function for float32 inputs.
func EllippiIncompleteF32(n float32, phi float32, m float32) (float32, error) {
	return calls9_f32(C.f90, n, phi, m, "n,phi,m")
}

// JacobiSnCnDnAnyMF32 calls the Rust jacobi_sn_cn_dn_any_m function for float32 inputs.
func JacobiSnCnDnAnyMF32(u float32, m float32) (float32, float32, float32, error) {
	return calls2_f32(C.f67, u, m, "u,m")
}

// JacobiSnAnyMF32 calls the Rust jacobi_sn_any_m function for float32 inputs.
func JacobiSnAnyMF32(u float32, m float32) (float32, error) { return calls1_f32(C.f58, u, m, "u,m") }

// JacobiCnAnyMF32 calls the Rust jacobi_cn_any_m function for float32 inputs.
func JacobiCnAnyMF32(u float32, m float32) (float32, error) { return calls1_f32(C.f59, u, m, "u,m") }

// JacobiDnAnyMF32 calls the Rust jacobi_dn_any_m function for float32 inputs.
func JacobiDnAnyMF32(u float32, m float32) (float32, error) { return calls1_f32(C.f60, u, m, "u,m") }

// JacobiArcsnF32 calls the Rust jacobi_arcsn function for float32 inputs.
func JacobiArcsnF32(x float32, m float32) (float32, error) { return calls1_f32(C.f61, x, m, "x,m") }

// JacobiArccnF32 calls the Rust jacobi_arccn function for float32 inputs.
func JacobiArccnF32(x float32, m float32) (float32, error) { return calls1_f32(C.f62, x, m, "x,m") }

// JacobiArcdnF32 calls the Rust jacobi_arcdn function for float32 inputs.
func JacobiArcdnF32(x float32, m float32) (float32, error) { return calls1_f32(C.f63, x, m, "x,m") }

// JacobiEpsilonF32 calls the Rust jacobi_epsilon function for float32 inputs.
func JacobiEpsilonF32(u float32, m float32) (float32, error) { return calls1_f32(C.f64, u, m, "u,m") }

// JacobiZetaF32 calls the Rust jacobi_zeta function for float32 inputs.
func JacobiZetaF32(u float32, m float32) (float32, error) { return calls1_f32(C.f65, u, m, "u,m") }
