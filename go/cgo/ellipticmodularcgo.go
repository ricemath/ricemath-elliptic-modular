//go:build cgo

package ellipticmodularcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm
#include "ricemath_elliptic.h"
typedef struct { rm_elliptic_complex v[3]; int64_t a,b,c,d; uint8_t eta_root; } result;
// Inputs and results use double storage; float arguments and results are converted exactly.
static inline int32_t dispatch(int fn, rm_elliptic_complex a, rm_elliptic_complex b, double c, double d, result *out, rm_elliptic_error_detail *detail) {
 switch (fn) {
 case 0: { double v={0}; int32_t code=rm_elliptic_ellipk(a.re, &v, detail); out->v[0].re=v; return code; }
 case 1: { float v={0}; int32_t code=rm_elliptic_ellipk_f32((float)a.re, &v, detail); out->v[0].re=v; return code; }
 case 2: { double v={0}; int32_t code=rm_elliptic_ellipe(a.re, &v, detail); out->v[0].re=v; return code; }
 case 3: { float v={0}; int32_t code=rm_elliptic_ellipe_f32((float)a.re, &v, detail); out->v[0].re=v; return code; }
 case 4: { double v={0}; int32_t code=rm_elliptic_nome(a.re, &v, detail); out->v[0].re=v; return code; }
 case 5: { float v={0}; int32_t code=rm_elliptic_nome_f32((float)a.re, &v, detail); out->v[0].re=v; return code; }
 case 6: { double v={0}; int32_t code=rm_elliptic_parameter_from_nome(a.re, &v, detail); out->v[0].re=v; return code; }
 case 7: { float v={0}; int32_t code=rm_elliptic_parameter_from_nome_f32((float)a.re, &v, detail); out->v[0].re=v; return code; }
 case 8: { double v={0}; int32_t code=rm_elliptic_jacobi_sn(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 9: { float v={0}; int32_t code=rm_elliptic_jacobi_sn_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 10: { double v={0}; int32_t code=rm_elliptic_jacobi_cn(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 11: { float v={0}; int32_t code=rm_elliptic_jacobi_cn_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 12: { double v={0}; int32_t code=rm_elliptic_jacobi_dn(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 13: { float v={0}; int32_t code=rm_elliptic_jacobi_dn_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 14: { double v={0}; int32_t code=rm_elliptic_jacobi_am(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 15: { float v={0}; int32_t code=rm_elliptic_jacobi_am_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 16: { rm_elliptic_sn_cn_dn v={0}; int32_t code=rm_elliptic_jacobi_sn_cn_dn(a.re, b.re, &v, detail); out->v[0].re=v.sn;out->v[1].re=v.cn;out->v[2].re=v.dn; return code; }
 case 17: { rm_elliptic_sn_cn_dn_f32 v={0}; int32_t code=rm_elliptic_jacobi_sn_cn_dn_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v.sn;out->v[1].re=v.cn;out->v[2].re=v.dn; return code; }
 case 18: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_jacobi_sn_complex(a, b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 19: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_jacobi_sn_complex_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (float)b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 20: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_jacobi_cn_complex(a, b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 21: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_jacobi_cn_complex_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (float)b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 22: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_jacobi_dn_complex(a, b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 23: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_jacobi_dn_complex_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (float)b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 24: { rm_elliptic_sn_cn_dn_complex v={0}; int32_t code=rm_elliptic_jacobi_sn_cn_dn_complex(a, b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.sn.re,v.sn.im};out->v[1]=(rm_elliptic_complex){v.cn.re,v.cn.im};out->v[2]=(rm_elliptic_complex){v.dn.re,v.dn.im}; return code; }
 case 25: { rm_elliptic_sn_cn_dn_complex_f32 v={0}; int32_t code=rm_elliptic_jacobi_sn_cn_dn_complex_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (float)b.re, &v, detail); out->v[0]=(rm_elliptic_complex){v.sn.re,v.sn.im};out->v[1]=(rm_elliptic_complex){v.cn.re,v.cn.im};out->v[2]=(rm_elliptic_complex){v.dn.re,v.dn.im}; return code; }
 case 26: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_theta1(a, b, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 27: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_theta1_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (rm_elliptic_complex_f32){(float)b.re,(float)b.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 28: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_theta2(a, b, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 29: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_theta2_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (rm_elliptic_complex_f32){(float)b.re,(float)b.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 30: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_theta3(a, b, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 31: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_theta3_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (rm_elliptic_complex_f32){(float)b.re,(float)b.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 32: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_theta4(a, b, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 33: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_theta4_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (rm_elliptic_complex_f32){(float)b.re,(float)b.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 34: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_dedekind_eta(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 35: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_dedekind_eta_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 36: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_eisenstein_e4(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 37: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_eisenstein_e4_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 38: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_eisenstein_e6(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 39: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_eisenstein_e6_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 40: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_modular_discriminant(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 41: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_modular_discriminant_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 42: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_klein_j(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 43: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_klein_j_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 44: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_weierstrass_g2(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 45: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_weierstrass_g2_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 46: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_weierstrass_g3(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 47: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_weierstrass_g3_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 48: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_weierstrass_p(a, b, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 49: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_weierstrass_p_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (rm_elliptic_complex_f32){(float)b.re,(float)b.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 50: { rm_elliptic_complex v={0}; int32_t code=rm_elliptic_weierstrass_p_prime(a, b, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 51: { rm_elliptic_complex_f32 v={0}; int32_t code=rm_elliptic_weierstrass_p_prime_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, (rm_elliptic_complex_f32){(float)b.re,(float)b.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.re,v.im}; return code; }
 case 52: { rm_elliptic_reduced v={0}; int32_t code=rm_elliptic_reduce_tau(a, &v, detail); out->v[0]=(rm_elliptic_complex){v.tau.re,v.tau.im};out->a=v.a;out->b=v.b;out->c=v.c;out->d=v.d;out->eta_root=v.eta_root; return code; }
 case 53: { rm_elliptic_reduced_f32 v={0}; int32_t code=rm_elliptic_reduce_tau_f32((rm_elliptic_complex_f32){(float)a.re,(float)a.im}, &v, detail); out->v[0]=(rm_elliptic_complex){v.tau.re,v.tau.im};out->a=v.a;out->b=v.b;out->c=v.c;out->d=v.d;out->eta_root=v.eta_root; return code; }
 case 56: { double v={0}; int32_t code=rm_elliptic_carlson_rf(a.re, b.re, c, &v, detail); out->v[0].re=v; return code; }
 case 57: { float v={0}; int32_t code=rm_elliptic_carlson_rf_f32((float)a.re, (float)b.re, (float)c, &v, detail); out->v[0].re=v; return code; }
 case 58: { double v={0}; int32_t code=rm_elliptic_carlson_rd(a.re, b.re, c, &v, detail); out->v[0].re=v; return code; }
 case 59: { float v={0}; int32_t code=rm_elliptic_carlson_rd_f32((float)a.re, (float)b.re, (float)c, &v, detail); out->v[0].re=v; return code; }
 case 60: { double v={0}; int32_t code=rm_elliptic_carlson_rc(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 61: { float v={0}; int32_t code=rm_elliptic_carlson_rc_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 62: { double v={0}; int32_t code=rm_elliptic_ellipf(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 63: { float v={0}; int32_t code=rm_elliptic_ellipf_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 64: { double v={0}; int32_t code=rm_elliptic_ellipe_incomplete(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 65: { float v={0}; int32_t code=rm_elliptic_ellipe_incomplete_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 66: { double v={0}; int32_t code=rm_elliptic_carlson_rj(a.re, b.re, c, d, &v, detail); out->v[0].re=v; return code; }
 case 67: { float v={0}; int32_t code=rm_elliptic_carlson_rj_f32((float)a.re, (float)b.re, (float)c, (float)d, &v, detail); out->v[0].re=v; return code; }
 case 68: { double v={0}; int32_t code=rm_elliptic_carlson_rg(a.re, b.re, c, &v, detail); out->v[0].re=v; return code; }
 case 69: { float v={0}; int32_t code=rm_elliptic_carlson_rg_f32((float)a.re, (float)b.re, (float)c, &v, detail); out->v[0].re=v; return code; }
 case 70: { double v={0}; int32_t code=rm_elliptic_ellippi(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 71: { float v={0}; int32_t code=rm_elliptic_ellippi_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 72: { double v={0}; int32_t code=rm_elliptic_ellippi_incomplete(a.re, b.re, c, &v, detail); out->v[0].re=v; return code; }
 case 73: { float v={0}; int32_t code=rm_elliptic_ellippi_incomplete_f32((float)a.re, (float)b.re, (float)c, &v, detail); out->v[0].re=v; return code; }
 case 74: { rm_elliptic_sn_cn_dn v={0}; int32_t code=rm_elliptic_jacobi_sn_cn_dn_any_m(a.re, b.re, &v, detail); out->v[0].re=v.sn;out->v[1].re=v.cn;out->v[2].re=v.dn; return code; }
 case 75: { rm_elliptic_sn_cn_dn_f32 v={0}; int32_t code=rm_elliptic_jacobi_sn_cn_dn_any_m_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v.sn;out->v[1].re=v.cn;out->v[2].re=v.dn; return code; }
 case 76: { double v={0}; int32_t code=rm_elliptic_jacobi_sn_any_m(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 77: { float v={0}; int32_t code=rm_elliptic_jacobi_sn_any_m_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 78: { double v={0}; int32_t code=rm_elliptic_jacobi_cn_any_m(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 79: { float v={0}; int32_t code=rm_elliptic_jacobi_cn_any_m_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 80: { double v={0}; int32_t code=rm_elliptic_jacobi_dn_any_m(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 81: { float v={0}; int32_t code=rm_elliptic_jacobi_dn_any_m_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 82: { double v={0}; int32_t code=rm_elliptic_jacobi_arcsn(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 83: { float v={0}; int32_t code=rm_elliptic_jacobi_arcsn_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 84: { double v={0}; int32_t code=rm_elliptic_jacobi_arccn(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 85: { float v={0}; int32_t code=rm_elliptic_jacobi_arccn_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 86: { double v={0}; int32_t code=rm_elliptic_jacobi_arcdn(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 87: { float v={0}; int32_t code=rm_elliptic_jacobi_arcdn_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 88: { double v={0}; int32_t code=rm_elliptic_jacobi_epsilon(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 89: { float v={0}; int32_t code=rm_elliptic_jacobi_epsilon_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 case 90: { double v={0}; int32_t code=rm_elliptic_jacobi_zeta(a.re, b.re, &v, detail); out->v[0].re=v; return code; }
 case 91: { float v={0}; int32_t code=rm_elliptic_jacobi_zeta_f32((float)a.re, (float)b.re, &v, detail); out->v[0].re=v; return code; }
 default: return RM_ELLIPTIC_UNKNOWN_ERROR;
 }
}
static inline int32_t factor(rm_elliptic_reduced r, rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail) { return rm_elliptic_automorphy_factor(&r,tau,out,detail); }
static inline int32_t factor32(rm_elliptic_reduced_f32 r, rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail) { return rm_elliptic_automorphy_factor_f32(&r,tau,out,detail); }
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

func toC[T em.Float](z em.Complex[T]) C.rm_elliptic_complex {
	return C.rm_elliptic_complex{re: C.double(z.Re), im: C.double(z.Im)}
}

func fromC[T em.Float](z C.rm_elliptic_complex) em.Complex[T] { return em.NewComplex(T(z.re), T(z.im)) }

func run[T em.Float](fn int, names string, a, b em.Complex[T], c, d T) (C.result, error) {
	var out C.result
	var detail C.rm_elliptic_error_detail
	code := C.dispatch(C.int(fn), toC(a), toC(b), C.double(c), C.double(d), &out, &detail)
	return out, callError(code, &detail, names)
}

func realCall[T em.Float](fn int, names string, args ...T) (T, error) {
	var v [4]T
	copy(v[:], args)
	out, err := run(fn, names, em.ComplexFromReal(v[0]), em.ComplexFromReal(v[1]), v[2], v[3])
	return T(out.v[0].re), err
}

func complexCall[T em.Float](fn int, names string, a, b em.Complex[T]) (em.Complex[T], error) {
	out, err := run(fn, names, a, b, 0, 0)
	return fromC[T](out.v[0]), err
}

func tripleCall[T em.Float](fn int, names string, a, b em.Complex[T]) (em.Complex[T], em.Complex[T], em.Complex[T], error) {
	out, err := run(fn, names, a, b, 0, 0)
	return fromC[T](out.v[0]), fromC[T](out.v[1]), fromC[T](out.v[2]), err
}

func realTripleCall[T em.Float](fn int, u, m T) (T, T, T, error) {
	a, b, c, err := tripleCall(fn, "u,m", em.ComplexFromReal(u), em.ComplexFromReal(m))
	return a.Re, b.Re, c.Re, err
}

func reduceCall[T em.Float](fn int, tau em.Complex[T]) (em.Reduced[T], error) {
	out, err := run(fn, "tau", tau, em.Complex[T]{}, 0, 0)
	return em.Reduced[T]{Tau: fromC[T](out.v[0]), A: int64(out.a), B: int64(out.b), C: int64(out.c), D: int64(out.d), EtaRoot: uint8(out.eta_root)}, err
}

// Ellipk calls Rust ellipk with float64 inputs.
func Ellipk(m float64) (float64, error) { return realCall(0, "m", m) }

// EllipkF32 calls Rust ellipk with float32 inputs.
func EllipkF32(m float32) (float32, error) { return realCall(1, "m", m) }

// Ellipe calls Rust ellipe with float64 inputs.
func Ellipe(m float64) (float64, error) { return realCall(2, "m", m) }

// EllipeF32 calls Rust ellipe with float32 inputs.
func EllipeF32(m float32) (float32, error) { return realCall(3, "m", m) }

// Nome calls Rust nome with float64 inputs.
func Nome(m float64) (float64, error) { return realCall(4, "m", m) }

// NomeF32 calls Rust nome with float32 inputs.
func NomeF32(m float32) (float32, error) { return realCall(5, "m", m) }

// ParameterFromNome calls Rust parameter_from_nome with float64 inputs.
func ParameterFromNome(q float64) (float64, error) { return realCall(6, "q", q) }

// ParameterFromNomeF32 calls Rust parameter_from_nome with float32 inputs.
func ParameterFromNomeF32(q float32) (float32, error) { return realCall(7, "q", q) }

// JacobiSn calls Rust jacobi_sn with float64 inputs.
func JacobiSn(u float64, m float64) (float64, error) { return realCall(8, "u,m", u, m) }

// JacobiSnF32 calls Rust jacobi_sn with float32 inputs.
func JacobiSnF32(u float32, m float32) (float32, error) { return realCall(9, "u,m", u, m) }

// JacobiCn calls Rust jacobi_cn with float64 inputs.
func JacobiCn(u float64, m float64) (float64, error) { return realCall(10, "u,m", u, m) }

// JacobiCnF32 calls Rust jacobi_cn with float32 inputs.
func JacobiCnF32(u float32, m float32) (float32, error) { return realCall(11, "u,m", u, m) }

// JacobiDn calls Rust jacobi_dn with float64 inputs.
func JacobiDn(u float64, m float64) (float64, error) { return realCall(12, "u,m", u, m) }

// JacobiDnF32 calls Rust jacobi_dn with float32 inputs.
func JacobiDnF32(u float32, m float32) (float32, error) { return realCall(13, "u,m", u, m) }

// JacobiAm calls Rust jacobi_am with float64 inputs.
func JacobiAm(u float64, m float64) (float64, error) { return realCall(14, "u,m", u, m) }

// JacobiAmF32 calls Rust jacobi_am with float32 inputs.
func JacobiAmF32(u float32, m float32) (float32, error) { return realCall(15, "u,m", u, m) }

// JacobiSnCnDn calls Rust jacobi_sn_cn_dn with float64 inputs.
func JacobiSnCnDn(u float64, m float64) (float64, float64, float64, error) {
	return realTripleCall(16, u, m)
}

// JacobiSnCnDnF32 calls Rust jacobi_sn_cn_dn with float32 inputs.
func JacobiSnCnDnF32(u float32, m float32) (float32, float32, float32, error) {
	return realTripleCall(17, u, m)
}

// JacobiSnComplex calls Rust jacobi_sn_complex with float64 inputs.
func JacobiSnComplex(z em.Complex[float64], m float64) (em.Complex[float64], error) {
	return complexCall(18, "z,m", z, em.ComplexFromReal(m))
}

// JacobiSnComplexF32 calls Rust jacobi_sn_complex with float32 inputs.
func JacobiSnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], error) {
	return complexCall(19, "z,m", z, em.ComplexFromReal(m))
}

// JacobiCnComplex calls Rust jacobi_cn_complex with float64 inputs.
func JacobiCnComplex(z em.Complex[float64], m float64) (em.Complex[float64], error) {
	return complexCall(20, "z,m", z, em.ComplexFromReal(m))
}

// JacobiCnComplexF32 calls Rust jacobi_cn_complex with float32 inputs.
func JacobiCnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], error) {
	return complexCall(21, "z,m", z, em.ComplexFromReal(m))
}

// JacobiDnComplex calls Rust jacobi_dn_complex with float64 inputs.
func JacobiDnComplex(z em.Complex[float64], m float64) (em.Complex[float64], error) {
	return complexCall(22, "z,m", z, em.ComplexFromReal(m))
}

// JacobiDnComplexF32 calls Rust jacobi_dn_complex with float32 inputs.
func JacobiDnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], error) {
	return complexCall(23, "z,m", z, em.ComplexFromReal(m))
}

// JacobiSnCnDnComplex calls Rust jacobi_sn_cn_dn_complex with float64 inputs.
func JacobiSnCnDnComplex(z em.Complex[float64], m float64) (em.Complex[float64], em.Complex[float64], em.Complex[float64], error) {
	return tripleCall(24, "z,m", z, em.ComplexFromReal(m))
}

// JacobiSnCnDnComplexF32 calls Rust jacobi_sn_cn_dn_complex with float32 inputs.
func JacobiSnCnDnComplexF32(z em.Complex[float32], m float32) (em.Complex[float32], em.Complex[float32], em.Complex[float32], error) {
	return tripleCall(25, "z,m", z, em.ComplexFromReal(m))
}

// Theta1 calls Rust theta1 with float64 inputs.
func Theta1(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(26, "z,q", z, q)
}

// Theta1F32 calls Rust theta1 with float32 inputs.
func Theta1F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(27, "z,q", z, q)
}

// Theta2 calls Rust theta2 with float64 inputs.
func Theta2(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(28, "z,q", z, q)
}

// Theta2F32 calls Rust theta2 with float32 inputs.
func Theta2F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(29, "z,q", z, q)
}

// Theta3 calls Rust theta3 with float64 inputs.
func Theta3(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(30, "z,q", z, q)
}

// Theta3F32 calls Rust theta3 with float32 inputs.
func Theta3F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(31, "z,q", z, q)
}

// Theta4 calls Rust theta4 with float64 inputs.
func Theta4(z em.Complex[float64], q em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(32, "z,q", z, q)
}

// Theta4F32 calls Rust theta4 with float32 inputs.
func Theta4F32(z em.Complex[float32], q em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(33, "z,q", z, q)
}

// DedekindEta calls Rust dedekind_eta with float64 inputs.
func DedekindEta(tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(34, "tau", tau, em.Complex[float64]{})
}

// DedekindEtaF32 calls Rust dedekind_eta with float32 inputs.
func DedekindEtaF32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(35, "tau", tau, em.Complex[float32]{})
}

// EisensteinE4 calls Rust eisenstein_e4 with float64 inputs.
func EisensteinE4(tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(36, "tau", tau, em.Complex[float64]{})
}

// EisensteinE4F32 calls Rust eisenstein_e4 with float32 inputs.
func EisensteinE4F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(37, "tau", tau, em.Complex[float32]{})
}

// EisensteinE6 calls Rust eisenstein_e6 with float64 inputs.
func EisensteinE6(tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(38, "tau", tau, em.Complex[float64]{})
}

// EisensteinE6F32 calls Rust eisenstein_e6 with float32 inputs.
func EisensteinE6F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(39, "tau", tau, em.Complex[float32]{})
}

// ModularDiscriminant calls Rust modular_discriminant with float64 inputs.
func ModularDiscriminant(tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(40, "tau", tau, em.Complex[float64]{})
}

// ModularDiscriminantF32 calls Rust modular_discriminant with float32 inputs.
func ModularDiscriminantF32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(41, "tau", tau, em.Complex[float32]{})
}

// KleinJ calls Rust klein_j with float64 inputs.
func KleinJ(tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(42, "tau", tau, em.Complex[float64]{})
}

// KleinJF32 calls Rust klein_j with float32 inputs.
func KleinJF32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(43, "tau", tau, em.Complex[float32]{})
}

// WeierstrassG2 calls Rust weierstrass_g2 with float64 inputs.
func WeierstrassG2(tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(44, "tau", tau, em.Complex[float64]{})
}

// WeierstrassG2F32 calls Rust weierstrass_g2 with float32 inputs.
func WeierstrassG2F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(45, "tau", tau, em.Complex[float32]{})
}

// WeierstrassG3 calls Rust weierstrass_g3 with float64 inputs.
func WeierstrassG3(tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(46, "tau", tau, em.Complex[float64]{})
}

// WeierstrassG3F32 calls Rust weierstrass_g3 with float32 inputs.
func WeierstrassG3F32(tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(47, "tau", tau, em.Complex[float32]{})
}

// WeierstrassP calls Rust weierstrass_p with float64 inputs.
func WeierstrassP(z em.Complex[float64], tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(48, "z,tau", z, tau)
}

// WeierstrassPF32 calls Rust weierstrass_p with float32 inputs.
func WeierstrassPF32(z em.Complex[float32], tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(49, "z,tau", z, tau)
}

// WeierstrassPPrime calls Rust weierstrass_p_prime with float64 inputs.
func WeierstrassPPrime(z em.Complex[float64], tau em.Complex[float64]) (em.Complex[float64], error) {
	return complexCall(50, "z,tau", z, tau)
}

// WeierstrassPPrimeF32 calls Rust weierstrass_p_prime with float32 inputs.
func WeierstrassPPrimeF32(z em.Complex[float32], tau em.Complex[float32]) (em.Complex[float32], error) {
	return complexCall(51, "z,tau", z, tau)
}

// ReduceTau calls Rust reduce_tau with float64 inputs.
func ReduceTau(tau em.Complex[float64]) (em.Reduced[float64], error) { return reduceCall(52, tau) }

// ReduceTauF32 calls Rust reduce_tau with float32 inputs.
func ReduceTauF32(tau em.Complex[float32]) (em.Reduced[float32], error) { return reduceCall(53, tau) }

// AutomorphyFactor calls Rust automorphy_factor with float64 inputs.
func AutomorphyFactor(r em.Reduced[float64], tau em.Complex[float64]) (em.Complex[float64], error) {
	var out C.rm_elliptic_complex
	var detail C.rm_elliptic_error_detail
	cr := C.rm_elliptic_reduced{tau: C.rm_elliptic_complex{re: C.double(r.Tau.Re), im: C.double(r.Tau.Im)}, a: C.int64_t(r.A), b: C.int64_t(r.B), c: C.int64_t(r.C), d: C.int64_t(r.D), eta_root: C.uint8_t(r.EtaRoot)}
	code := C.factor(cr, C.rm_elliptic_complex{re: C.double(tau.Re), im: C.double(tau.Im)}, &out, &detail)
	return em.NewComplex(float64(out.re), float64(out.im)), callError(code, &detail, "r,tau")
}

// AutomorphyFactorF32 calls Rust automorphy_factor with float32 inputs.
func AutomorphyFactorF32(r em.Reduced[float32], tau em.Complex[float32]) (em.Complex[float32], error) {
	var out C.rm_elliptic_complex_f32
	var detail C.rm_elliptic_error_detail
	cr := C.rm_elliptic_reduced_f32{tau: C.rm_elliptic_complex_f32{re: C.float(r.Tau.Re), im: C.float(r.Tau.Im)}, a: C.int64_t(r.A), b: C.int64_t(r.B), c: C.int64_t(r.C), d: C.int64_t(r.D), eta_root: C.uint8_t(r.EtaRoot)}
	code := C.factor32(cr, C.rm_elliptic_complex_f32{re: C.float(tau.Re), im: C.float(tau.Im)}, &out, &detail)
	return em.NewComplex(float32(out.re), float32(out.im)), callError(code, &detail, "r,tau")
}

// CarlsonRf calls Rust carlson_rf with float64 inputs.
func CarlsonRf(x float64, y float64, z float64) (float64, error) {
	return realCall(56, "x,y,z", x, y, z)
}

// CarlsonRfF32 calls Rust carlson_rf with float32 inputs.
func CarlsonRfF32(x float32, y float32, z float32) (float32, error) {
	return realCall(57, "x,y,z", x, y, z)
}

// CarlsonRd calls Rust carlson_rd with float64 inputs.
func CarlsonRd(x float64, y float64, z float64) (float64, error) {
	return realCall(58, "x,y,z", x, y, z)
}

// CarlsonRdF32 calls Rust carlson_rd with float32 inputs.
func CarlsonRdF32(x float32, y float32, z float32) (float32, error) {
	return realCall(59, "x,y,z", x, y, z)
}

// CarlsonRc calls Rust carlson_rc with float64 inputs.
func CarlsonRc(x float64, y float64) (float64, error) { return realCall(60, "x,y", x, y) }

// CarlsonRcF32 calls Rust carlson_rc with float32 inputs.
func CarlsonRcF32(x float32, y float32) (float32, error) { return realCall(61, "x,y", x, y) }

// Ellipf calls Rust ellipf with float64 inputs.
func Ellipf(phi float64, m float64) (float64, error) { return realCall(62, "phi,m", phi, m) }

// EllipfF32 calls Rust ellipf with float32 inputs.
func EllipfF32(phi float32, m float32) (float32, error) { return realCall(63, "phi,m", phi, m) }

// EllipeIncomplete calls Rust ellipe_incomplete with float64 inputs.
func EllipeIncomplete(phi float64, m float64) (float64, error) { return realCall(64, "phi,m", phi, m) }

// EllipeIncompleteF32 calls Rust ellipe_incomplete with float32 inputs.
func EllipeIncompleteF32(phi float32, m float32) (float32, error) {
	return realCall(65, "phi,m", phi, m)
}

// CarlsonRj calls Rust carlson_rj with float64 inputs.
func CarlsonRj(x float64, y float64, z float64, p float64) (float64, error) {
	return realCall(66, "x,y,z,p", x, y, z, p)
}

// CarlsonRjF32 calls Rust carlson_rj with float32 inputs.
func CarlsonRjF32(x float32, y float32, z float32, p float32) (float32, error) {
	return realCall(67, "x,y,z,p", x, y, z, p)
}

// CarlsonRg calls Rust carlson_rg with float64 inputs.
func CarlsonRg(x float64, y float64, z float64) (float64, error) {
	return realCall(68, "x,y,z", x, y, z)
}

// CarlsonRgF32 calls Rust carlson_rg with float32 inputs.
func CarlsonRgF32(x float32, y float32, z float32) (float32, error) {
	return realCall(69, "x,y,z", x, y, z)
}

// Ellippi calls Rust ellippi with float64 inputs.
func Ellippi(n float64, m float64) (float64, error) { return realCall(70, "n,m", n, m) }

// EllippiF32 calls Rust ellippi with float32 inputs.
func EllippiF32(n float32, m float32) (float32, error) { return realCall(71, "n,m", n, m) }

// EllippiIncomplete calls Rust ellippi_incomplete with float64 inputs.
func EllippiIncomplete(n float64, phi float64, m float64) (float64, error) {
	return realCall(72, "n,phi,m", n, phi, m)
}

// EllippiIncompleteF32 calls Rust ellippi_incomplete with float32 inputs.
func EllippiIncompleteF32(n float32, phi float32, m float32) (float32, error) {
	return realCall(73, "n,phi,m", n, phi, m)
}

// JacobiSnCnDnAnyM calls Rust jacobi_sn_cn_dn_any_m with float64 inputs.
func JacobiSnCnDnAnyM(u float64, m float64) (float64, float64, float64, error) {
	return realTripleCall(74, u, m)
}

// JacobiSnCnDnAnyMF32 calls Rust jacobi_sn_cn_dn_any_m with float32 inputs.
func JacobiSnCnDnAnyMF32(u float32, m float32) (float32, float32, float32, error) {
	return realTripleCall(75, u, m)
}

// JacobiSnAnyM calls Rust jacobi_sn_any_m with float64 inputs.
func JacobiSnAnyM(u float64, m float64) (float64, error) { return realCall(76, "u,m", u, m) }

// JacobiSnAnyMF32 calls Rust jacobi_sn_any_m with float32 inputs.
func JacobiSnAnyMF32(u float32, m float32) (float32, error) { return realCall(77, "u,m", u, m) }

// JacobiCnAnyM calls Rust jacobi_cn_any_m with float64 inputs.
func JacobiCnAnyM(u float64, m float64) (float64, error) { return realCall(78, "u,m", u, m) }

// JacobiCnAnyMF32 calls Rust jacobi_cn_any_m with float32 inputs.
func JacobiCnAnyMF32(u float32, m float32) (float32, error) { return realCall(79, "u,m", u, m) }

// JacobiDnAnyM calls Rust jacobi_dn_any_m with float64 inputs.
func JacobiDnAnyM(u float64, m float64) (float64, error) { return realCall(80, "u,m", u, m) }

// JacobiDnAnyMF32 calls Rust jacobi_dn_any_m with float32 inputs.
func JacobiDnAnyMF32(u float32, m float32) (float32, error) { return realCall(81, "u,m", u, m) }

// JacobiArcsn calls Rust jacobi_arcsn with float64 inputs.
func JacobiArcsn(x float64, m float64) (float64, error) { return realCall(82, "x,m", x, m) }

// JacobiArcsnF32 calls Rust jacobi_arcsn with float32 inputs.
func JacobiArcsnF32(x float32, m float32) (float32, error) { return realCall(83, "x,m", x, m) }

// JacobiArccn calls Rust jacobi_arccn with float64 inputs.
func JacobiArccn(x float64, m float64) (float64, error) { return realCall(84, "x,m", x, m) }

// JacobiArccnF32 calls Rust jacobi_arccn with float32 inputs.
func JacobiArccnF32(x float32, m float32) (float32, error) { return realCall(85, "x,m", x, m) }

// JacobiArcdn calls Rust jacobi_arcdn with float64 inputs.
func JacobiArcdn(x float64, m float64) (float64, error) { return realCall(86, "x,m", x, m) }

// JacobiArcdnF32 calls Rust jacobi_arcdn with float32 inputs.
func JacobiArcdnF32(x float32, m float32) (float32, error) { return realCall(87, "x,m", x, m) }

// JacobiEpsilon calls Rust jacobi_epsilon with float64 inputs.
func JacobiEpsilon(u float64, m float64) (float64, error) { return realCall(88, "u,m", u, m) }

// JacobiEpsilonF32 calls Rust jacobi_epsilon with float32 inputs.
func JacobiEpsilonF32(u float32, m float32) (float32, error) { return realCall(89, "u,m", u, m) }

// JacobiZeta calls Rust jacobi_zeta with float64 inputs.
func JacobiZeta(u float64, m float64) (float64, error) { return realCall(90, "u,m", u, m) }

// JacobiZetaF32 calls Rust jacobi_zeta with float32 inputs.
func JacobiZetaF32(u float32, m float32) (float32, error) { return realCall(91, "u,m", u, m) }
