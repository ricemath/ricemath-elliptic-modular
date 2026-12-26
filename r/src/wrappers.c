/* .Call wrappers over the C library (ricemath_elliptic.h). Arguments are checked in R. */
#include <R.h>
#include <R_ext/Rdynload.h>
#include <Rinternals.h>
#include "ricemath_elliptic.h"
#include "ricemath_elliptic_uncertain.h"
#include <string.h>

static double as_d(SEXP s)
{
    return asReal(s);
}

static float as_f(SEXP s)
{
    return (float)asReal(s);
}

static SEXP box_double(double v)
{
    return ScalarReal(v);
}

static SEXP box_float(float v)
{
    return ScalarReal(v);
}

/* A failed call returns this object; the R code raises it as a condition. */
static SEXP failure(int32_t code, const rm_elliptic_error_detail *d)
{
    const char *names[] = {"code", "kind", "field", "reason", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, ScalarInteger(code));
    SET_VECTOR_ELT(out, 1, mkString(rm_elliptic_error_kind_name(code)));
    SET_VECTOR_ELT(out, 2, mkString(d->field));
    SET_VECTOR_ELT(out, 3, mkString(d->reason));
    setAttrib(out, R_ClassSymbol, mkString("rm_elliptic_failure"));
    UNPROTECT(1);
    return out;
}

static rm_elliptic_complex as_c(SEXP s)
{
    Rcomplex v = COMPLEX(s)[0];
    rm_elliptic_complex z = {(double)v.r, (double)v.i};
    return z;
}

static rm_elliptic_reduced as_r(SEXP s)
{
    rm_elliptic_reduced r;
    r.tau = as_c(VECTOR_ELT(s, 0));
    r.a = (int64_t)asReal(VECTOR_ELT(s, 1));
    r.b = (int64_t)asReal(VECTOR_ELT(s, 2));
    r.c = (int64_t)asReal(VECTOR_ELT(s, 3));
    r.d = (int64_t)asReal(VECTOR_ELT(s, 4));
    r.eta_root = (uint8_t)asInteger(VECTOR_ELT(s, 5));
    return r;
}

static SEXP box_complex(rm_elliptic_complex z)
{
    Rcomplex v;
    v.r = z.re;
    v.i = z.im;
    return ScalarComplex(v);
}

static SEXP box_sn_cn_dn(rm_elliptic_sn_cn_dn v)
{
    const char *names[] = {"sn", "cn", "dn", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, ScalarReal(v.sn));
    SET_VECTOR_ELT(out, 1, ScalarReal(v.cn));
    SET_VECTOR_ELT(out, 2, ScalarReal(v.dn));
    UNPROTECT(1);
    return out;
}

static SEXP box_sn_cn_dn_complex(rm_elliptic_sn_cn_dn_complex v)
{
    const char *names[] = {"sn", "cn", "dn", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, box_complex(v.sn));
    SET_VECTOR_ELT(out, 1, box_complex(v.cn));
    SET_VECTOR_ELT(out, 2, box_complex(v.dn));
    UNPROTECT(1);
    return out;
}

static SEXP box_theta(rm_elliptic_theta v)
{
    const char *names[] = {"theta1", "theta2", "theta3", "theta4", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, box_complex(v.theta1));
    SET_VECTOR_ELT(out, 1, box_complex(v.theta2));
    SET_VECTOR_ELT(out, 2, box_complex(v.theta3));
    SET_VECTOR_ELT(out, 3, box_complex(v.theta4));
    UNPROTECT(1);
    return out;
}

static SEXP box_reduced(rm_elliptic_reduced v)
{
    const char *names[] = {"tau", "a", "b", "c", "d", "eta_root", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, box_complex(v.tau));
    SET_VECTOR_ELT(out, 1, ScalarReal((double)v.a));
    SET_VECTOR_ELT(out, 2, ScalarReal((double)v.b));
    SET_VECTOR_ELT(out, 3, ScalarReal((double)v.c));
    SET_VECTOR_ELT(out, 4, ScalarReal((double)v.d));
    SET_VECTOR_ELT(out, 5, ScalarInteger(v.eta_root));
    UNPROTECT(1);
    return out;
}

static rm_elliptic_complex_f32 as_cf(SEXP s)
{
    Rcomplex v = COMPLEX(s)[0];
    rm_elliptic_complex_f32 z = {(float)v.r, (float)v.i};
    return z;
}

static rm_elliptic_reduced_f32 as_rf(SEXP s)
{
    rm_elliptic_reduced_f32 r;
    r.tau = as_cf(VECTOR_ELT(s, 0));
    r.a = (int64_t)asReal(VECTOR_ELT(s, 1));
    r.b = (int64_t)asReal(VECTOR_ELT(s, 2));
    r.c = (int64_t)asReal(VECTOR_ELT(s, 3));
    r.d = (int64_t)asReal(VECTOR_ELT(s, 4));
    r.eta_root = (uint8_t)asInteger(VECTOR_ELT(s, 5));
    return r;
}

static SEXP box_complex_f32(rm_elliptic_complex_f32 z)
{
    Rcomplex v;
    v.r = z.re;
    v.i = z.im;
    return ScalarComplex(v);
}

static SEXP box_sn_cn_dn_f32(rm_elliptic_sn_cn_dn_f32 v)
{
    const char *names[] = {"sn", "cn", "dn", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, ScalarReal(v.sn));
    SET_VECTOR_ELT(out, 1, ScalarReal(v.cn));
    SET_VECTOR_ELT(out, 2, ScalarReal(v.dn));
    UNPROTECT(1);
    return out;
}

static SEXP box_sn_cn_dn_complex_f32(rm_elliptic_sn_cn_dn_complex_f32 v)
{
    const char *names[] = {"sn", "cn", "dn", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, box_complex_f32(v.sn));
    SET_VECTOR_ELT(out, 1, box_complex_f32(v.cn));
    SET_VECTOR_ELT(out, 2, box_complex_f32(v.dn));
    UNPROTECT(1);
    return out;
}

static SEXP box_theta_f32(rm_elliptic_theta_f32 v)
{
    const char *names[] = {"theta1", "theta2", "theta3", "theta4", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, box_complex_f32(v.theta1));
    SET_VECTOR_ELT(out, 1, box_complex_f32(v.theta2));
    SET_VECTOR_ELT(out, 2, box_complex_f32(v.theta3));
    SET_VECTOR_ELT(out, 3, box_complex_f32(v.theta4));
    UNPROTECT(1);
    return out;
}

static SEXP box_reduced_f32(rm_elliptic_reduced_f32 v)
{
    const char *names[] = {"tau", "a", "b", "c", "d", "eta_root", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, box_complex_f32(v.tau));
    SET_VECTOR_ELT(out, 1, ScalarReal((double)v.a));
    SET_VECTOR_ELT(out, 2, ScalarReal((double)v.b));
    SET_VECTOR_ELT(out, 3, ScalarReal((double)v.c));
    SET_VECTOR_ELT(out, 4, ScalarReal((double)v.d));
    SET_VECTOR_ELT(out, 5, ScalarInteger(v.eta_root));
    UNPROTECT(1);
    return out;
}

static SEXP w_ellipk(SEXP s0)
{
    double a0 = as_d(s0);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipk(a0, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_ellipk_f32(SEXP s0)
{
    float a0 = as_f(s0);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipk_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_ellipe(SEXP s0)
{
    double a0 = as_d(s0);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipe(a0, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_ellipe_f32(SEXP s0)
{
    float a0 = as_f(s0);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipe_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_nome(SEXP s0)
{
    double a0 = as_d(s0);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_nome(a0, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_nome_f32(SEXP s0)
{
    float a0 = as_f(s0);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_nome_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_parameter_from_nome(SEXP s0)
{
    double a0 = as_d(s0);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_parameter_from_nome(a0, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_parameter_from_nome_f32(SEXP s0)
{
    float a0 = as_f(s0);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_parameter_from_nome_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_sn(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_sn_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_cn(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_cn(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_cn_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_cn_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_dn(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_dn(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_dn_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_dn_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_am(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_am(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_am_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_am_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_sn_cn_dn(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    rm_elliptic_sn_cn_dn out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_cn_dn(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_sn_cn_dn(out);
}

static SEXP w_jacobi_sn_cn_dn_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    rm_elliptic_sn_cn_dn_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_cn_dn_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_sn_cn_dn_f32(out);
}

static SEXP w_jacobi_sn_complex(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    double a1 = as_d(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_complex(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_jacobi_sn_complex_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    float a1 = as_f(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_complex_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_jacobi_cn_complex(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    double a1 = as_d(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_cn_complex(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_jacobi_cn_complex_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    float a1 = as_f(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_cn_complex_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_jacobi_dn_complex(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    double a1 = as_d(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_dn_complex(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_jacobi_dn_complex_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    float a1 = as_f(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_dn_complex_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_jacobi_sn_cn_dn_complex(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    double a1 = as_d(s1);
    rm_elliptic_sn_cn_dn_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_cn_dn_complex(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_sn_cn_dn_complex(out);
}

static SEXP w_jacobi_sn_cn_dn_complex_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    float a1 = as_f(s1);
    rm_elliptic_sn_cn_dn_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_cn_dn_complex_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_sn_cn_dn_complex_f32(out);
}

static SEXP w_theta1(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta1(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta1_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta1_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta2(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta2(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta2_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta2_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta3(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta3(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta3_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta3_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta4(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta4(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta4_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta4_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_dedekind_eta(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_dedekind_eta(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_dedekind_eta_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_dedekind_eta_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_eisenstein_e2(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_eisenstein_e2(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_eisenstein_e2_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_eisenstein_e2_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_eisenstein_e4(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_eisenstein_e4(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_eisenstein_e4_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_eisenstein_e4_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_eisenstein_e6(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_eisenstein_e6(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_eisenstein_e6_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_eisenstein_e6_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_modular_discriminant(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_modular_discriminant(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_modular_discriminant_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_modular_discriminant_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_klein_j(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_klein_j(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_klein_j_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_klein_j_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_weierstrass_g2(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_g2(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_weierstrass_g2_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_g2_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_weierstrass_g3(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_g3(a0, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_weierstrass_g3_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_g3_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_weierstrass_p(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_p(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_weierstrass_p_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_p_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_weierstrass_p_prime(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_p_prime(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_weierstrass_p_prime_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_p_prime_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_reduce_tau(SEXP s0)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_reduced out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_reduce_tau(a0, &out, &d);
    return code ? failure(code, &d) : box_reduced(out);
}

static SEXP w_reduce_tau_f32(SEXP s0)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_reduced_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_reduce_tau_f32(a0, &out, &d);
    return code ? failure(code, &d) : box_reduced_f32(out);
}

static SEXP w_automorphy_factor(SEXP s0, SEXP s1)
{
    rm_elliptic_reduced a0 = as_r(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_automorphy_factor(&a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_automorphy_factor_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_reduced_f32 a0 = as_rf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_automorphy_factor_f32(&a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_carlson_rf(SEXP s0, SEXP s1, SEXP s2)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double a2 = as_d(s2);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rf(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_carlson_rf_f32(SEXP s0, SEXP s1, SEXP s2)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float a2 = as_f(s2);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rf_f32(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_carlson_rd(SEXP s0, SEXP s1, SEXP s2)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double a2 = as_d(s2);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rd(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_carlson_rd_f32(SEXP s0, SEXP s1, SEXP s2)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float a2 = as_f(s2);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rd_f32(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_carlson_rc(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rc(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_carlson_rc_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rc_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_ellipf(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipf(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_ellipf_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipf_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_ellipe_incomplete(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipe_incomplete(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_ellipe_incomplete_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellipe_incomplete_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_carlson_rj(SEXP s0, SEXP s1, SEXP s2, SEXP s3)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double a2 = as_d(s2);
    double a3 = as_d(s3);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rj(a0, a1, a2, a3, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_carlson_rj_f32(SEXP s0, SEXP s1, SEXP s2, SEXP s3)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float a2 = as_f(s2);
    float a3 = as_f(s3);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rj_f32(a0, a1, a2, a3, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_carlson_rg(SEXP s0, SEXP s1, SEXP s2)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double a2 = as_d(s2);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rg(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_carlson_rg_f32(SEXP s0, SEXP s1, SEXP s2)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float a2 = as_f(s2);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_carlson_rg_f32(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_ellippi(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellippi(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_ellippi_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellippi_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_ellippi_incomplete(SEXP s0, SEXP s1, SEXP s2)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double a2 = as_d(s2);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellippi_incomplete(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_ellippi_incomplete_f32(SEXP s0, SEXP s1, SEXP s2)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float a2 = as_f(s2);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_ellippi_incomplete_f32(a0, a1, a2, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_sn_cn_dn_any_m(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    rm_elliptic_sn_cn_dn out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_cn_dn_any_m(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_sn_cn_dn(out);
}

static SEXP w_jacobi_sn_cn_dn_any_m_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    rm_elliptic_sn_cn_dn_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_cn_dn_any_m_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_sn_cn_dn_f32(out);
}

static SEXP w_jacobi_sn_any_m(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_any_m(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_sn_any_m_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_sn_any_m_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_cn_any_m(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_cn_any_m(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_cn_any_m_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_cn_any_m_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_dn_any_m(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_dn_any_m(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_dn_any_m_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_dn_any_m_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_arcsn(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_arcsn(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_arcsn_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_arcsn_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_arccn(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_arccn(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_arccn_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_arccn_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_arcdn(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_arcdn(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_arcdn_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_arcdn_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_epsilon(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_epsilon(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_epsilon_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_epsilon_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_jacobi_zeta(SEXP s0, SEXP s1)
{
    double a0 = as_d(s0);
    double a1 = as_d(s1);
    double out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_zeta(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_double(out);
}

static SEXP w_jacobi_zeta_f32(SEXP s0, SEXP s1)
{
    float a0 = as_f(s0);
    float a1 = as_f(s1);
    float out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_jacobi_zeta_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_float(out);
}

static SEXP w_theta1_prime(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta1_prime(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta1_prime_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta1_prime_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta2_prime(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta2_prime(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta2_prime_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta2_prime_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta3_prime(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta3_prime(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta3_prime_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta3_prime_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta4_prime(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta4_prime(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_theta4_prime_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta4_prime_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta_tau(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_theta out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta_tau(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_theta(out);
}

static SEXP w_theta_tau_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_theta_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_theta_tau_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_theta_f32(out);
}

static SEXP w_weierstrass_zeta(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_zeta(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_weierstrass_zeta_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_zeta_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_weierstrass_sigma(SEXP s0, SEXP s1)
{
    rm_elliptic_complex a0 = as_c(s0);
    rm_elliptic_complex a1 = as_c(s1);
    rm_elliptic_complex out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_sigma(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex(out);
}

static SEXP w_weierstrass_sigma_f32(SEXP s0, SEXP s1)
{
    rm_elliptic_complex_f32 a0 = as_cf(s0);
    rm_elliptic_complex_f32 a1 = as_cf(s1);
    rm_elliptic_complex_f32 out;
    rm_elliptic_error_detail d;
    int32_t code = rm_elliptic_weierstrass_sigma_f32(a0, a1, &out, &d);
    return code ? failure(code, &d) : box_complex_f32(out);
}

static SEXP w_theta_q_max(void)
{
    return ScalarReal(rm_elliptic_theta_q_max());
}

static SEXP w_reduce_max_steps(void)
{
    return ScalarReal((double)rm_elliptic_reduce_max_steps());
}

static SEXP w_version(void)
{
    return mkString(rm_elliptic_version());
}

/* Uncertain calls: one entry point for every _propagate function (all have the same signature). */
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *,
                                int32_t *, double *, rm_elliptic_error_detail *);

static const struct {
    const char *name;
    propagate_fn fn;
    int outputs;
} propagate_table[] = {
    {"ellipk", rm_elliptic_ellipk_propagate, 1},
    {"ellipe", rm_elliptic_ellipe_propagate, 1},
    {"nome", rm_elliptic_nome_propagate, 1},
    {"parameter_from_nome", rm_elliptic_parameter_from_nome_propagate, 1},
    {"jacobi_sn", rm_elliptic_jacobi_sn_propagate, 1},
    {"jacobi_cn", rm_elliptic_jacobi_cn_propagate, 1},
    {"jacobi_dn", rm_elliptic_jacobi_dn_propagate, 1},
    {"jacobi_am", rm_elliptic_jacobi_am_propagate, 1},
    {"jacobi_sn_cn_dn", rm_elliptic_jacobi_sn_cn_dn_propagate, 3},
    {"carlson_rf", rm_elliptic_carlson_rf_propagate, 1},
    {"carlson_rd", rm_elliptic_carlson_rd_propagate, 1},
    {"carlson_rc", rm_elliptic_carlson_rc_propagate, 1},
    {"ellipf", rm_elliptic_ellipf_propagate, 1},
    {"ellipe_incomplete", rm_elliptic_ellipe_incomplete_propagate, 1},
    {"carlson_rj", rm_elliptic_carlson_rj_propagate, 1},
    {"carlson_rg", rm_elliptic_carlson_rg_propagate, 1},
    {"ellippi", rm_elliptic_ellippi_propagate, 1},
    {"ellippi_incomplete", rm_elliptic_ellippi_incomplete_propagate, 1},
    {"jacobi_sn_cn_dn_any_m", rm_elliptic_jacobi_sn_cn_dn_any_m_propagate, 3},
    {"jacobi_sn_any_m", rm_elliptic_jacobi_sn_any_m_propagate, 1},
    {"jacobi_cn_any_m", rm_elliptic_jacobi_cn_any_m_propagate, 1},
    {"jacobi_dn_any_m", rm_elliptic_jacobi_dn_any_m_propagate, 1},
    {"jacobi_arcsn", rm_elliptic_jacobi_arcsn_propagate, 1},
    {"jacobi_arccn", rm_elliptic_jacobi_arccn_propagate, 1},
    {"jacobi_arcdn", rm_elliptic_jacobi_arcdn_propagate, 1},
    {"jacobi_epsilon", rm_elliptic_jacobi_epsilon_propagate, 1},
    {"jacobi_zeta", rm_elliptic_jacobi_zeta_propagate, 1},
    {NULL, NULL, 0}};

/* w_propagate(name, values, std_devs, corr or NULL): list(std_dev, note, grad) or a failure.
 * std_dev and note have one element for each output; grad is outputs x inputs, row-major. */
static SEXP w_propagate(SEXP name, SEXP values, SEXP sds, SEXP corr)
{
    const char *want = CHAR(STRING_ELT(name, 0));
    for (int i = 0; propagate_table[i].name != NULL; i++) {
        if (strcmp(propagate_table[i].name, want) != 0) {
            continue;
        }
        const int k = propagate_table[i].outputs;
        const int n = LENGTH(values);
        double out_v[3] = {0.0, 0.0, 0.0};
        double out_s[3] = {0.0, 0.0, 0.0};
        int32_t out_n[3] = {0, 0, 0};
        double out_g[12] = {0.0};
        rm_elliptic_error_detail d;
        memset(&d, 0, sizeof d);
        const double *c = isNull(corr) ? NULL : REAL(corr);
        int32_t code = propagate_table[i].fn(REAL(values), REAL(sds), c, out_v, out_s, out_n, out_g, &d);
        if (code) {
            return failure(code, &d);
        }
        SEXP res = PROTECT(allocVector(VECSXP, 3));
        SEXP rs = PROTECT(allocVector(REALSXP, k));
        SEXP rn = PROTECT(allocVector(INTSXP, k));
        SEXP rg = PROTECT(allocVector(REALSXP, (R_xlen_t)k * n));
        for (int j = 0; j < k; j++) {
            REAL(rs)[j] = out_s[j];
            INTEGER(rn)[j] = out_n[j];
        }
        for (int j = 0; j < k * n; j++) {
            REAL(rg)[j] = out_g[j];
        }
        SET_VECTOR_ELT(res, 0, rs);
        SET_VECTOR_ELT(res, 1, rn);
        SET_VECTOR_ELT(res, 2, rg);
        UNPROTECT(4);
        return res;
    }
    error("no uncertain form of %s", want);
    return R_NilValue;
}

static const R_CallMethodDef calls[] = {
    {"w_ellipk", (DL_FUNC)&w_ellipk, 1},
    {"w_ellipk_f32", (DL_FUNC)&w_ellipk_f32, 1},
    {"w_ellipe", (DL_FUNC)&w_ellipe, 1},
    {"w_ellipe_f32", (DL_FUNC)&w_ellipe_f32, 1},
    {"w_nome", (DL_FUNC)&w_nome, 1},
    {"w_nome_f32", (DL_FUNC)&w_nome_f32, 1},
    {"w_parameter_from_nome", (DL_FUNC)&w_parameter_from_nome, 1},
    {"w_parameter_from_nome_f32", (DL_FUNC)&w_parameter_from_nome_f32, 1},
    {"w_jacobi_sn", (DL_FUNC)&w_jacobi_sn, 2},
    {"w_jacobi_sn_f32", (DL_FUNC)&w_jacobi_sn_f32, 2},
    {"w_jacobi_cn", (DL_FUNC)&w_jacobi_cn, 2},
    {"w_jacobi_cn_f32", (DL_FUNC)&w_jacobi_cn_f32, 2},
    {"w_jacobi_dn", (DL_FUNC)&w_jacobi_dn, 2},
    {"w_jacobi_dn_f32", (DL_FUNC)&w_jacobi_dn_f32, 2},
    {"w_jacobi_am", (DL_FUNC)&w_jacobi_am, 2},
    {"w_jacobi_am_f32", (DL_FUNC)&w_jacobi_am_f32, 2},
    {"w_jacobi_sn_cn_dn", (DL_FUNC)&w_jacobi_sn_cn_dn, 2},
    {"w_jacobi_sn_cn_dn_f32", (DL_FUNC)&w_jacobi_sn_cn_dn_f32, 2},
    {"w_jacobi_sn_complex", (DL_FUNC)&w_jacobi_sn_complex, 2},
    {"w_jacobi_sn_complex_f32", (DL_FUNC)&w_jacobi_sn_complex_f32, 2},
    {"w_jacobi_cn_complex", (DL_FUNC)&w_jacobi_cn_complex, 2},
    {"w_jacobi_cn_complex_f32", (DL_FUNC)&w_jacobi_cn_complex_f32, 2},
    {"w_jacobi_dn_complex", (DL_FUNC)&w_jacobi_dn_complex, 2},
    {"w_jacobi_dn_complex_f32", (DL_FUNC)&w_jacobi_dn_complex_f32, 2},
    {"w_jacobi_sn_cn_dn_complex", (DL_FUNC)&w_jacobi_sn_cn_dn_complex, 2},
    {"w_jacobi_sn_cn_dn_complex_f32", (DL_FUNC)&w_jacobi_sn_cn_dn_complex_f32, 2},
    {"w_theta1", (DL_FUNC)&w_theta1, 2},
    {"w_theta1_f32", (DL_FUNC)&w_theta1_f32, 2},
    {"w_theta2", (DL_FUNC)&w_theta2, 2},
    {"w_theta2_f32", (DL_FUNC)&w_theta2_f32, 2},
    {"w_theta3", (DL_FUNC)&w_theta3, 2},
    {"w_theta3_f32", (DL_FUNC)&w_theta3_f32, 2},
    {"w_theta4", (DL_FUNC)&w_theta4, 2},
    {"w_theta4_f32", (DL_FUNC)&w_theta4_f32, 2},
    {"w_dedekind_eta", (DL_FUNC)&w_dedekind_eta, 1},
    {"w_dedekind_eta_f32", (DL_FUNC)&w_dedekind_eta_f32, 1},
    {"w_eisenstein_e2", (DL_FUNC)&w_eisenstein_e2, 1},
    {"w_eisenstein_e2_f32", (DL_FUNC)&w_eisenstein_e2_f32, 1},
    {"w_eisenstein_e4", (DL_FUNC)&w_eisenstein_e4, 1},
    {"w_eisenstein_e4_f32", (DL_FUNC)&w_eisenstein_e4_f32, 1},
    {"w_eisenstein_e6", (DL_FUNC)&w_eisenstein_e6, 1},
    {"w_eisenstein_e6_f32", (DL_FUNC)&w_eisenstein_e6_f32, 1},
    {"w_modular_discriminant", (DL_FUNC)&w_modular_discriminant, 1},
    {"w_modular_discriminant_f32", (DL_FUNC)&w_modular_discriminant_f32, 1},
    {"w_klein_j", (DL_FUNC)&w_klein_j, 1},
    {"w_klein_j_f32", (DL_FUNC)&w_klein_j_f32, 1},
    {"w_weierstrass_g2", (DL_FUNC)&w_weierstrass_g2, 1},
    {"w_weierstrass_g2_f32", (DL_FUNC)&w_weierstrass_g2_f32, 1},
    {"w_weierstrass_g3", (DL_FUNC)&w_weierstrass_g3, 1},
    {"w_weierstrass_g3_f32", (DL_FUNC)&w_weierstrass_g3_f32, 1},
    {"w_weierstrass_p", (DL_FUNC)&w_weierstrass_p, 2},
    {"w_weierstrass_p_f32", (DL_FUNC)&w_weierstrass_p_f32, 2},
    {"w_weierstrass_p_prime", (DL_FUNC)&w_weierstrass_p_prime, 2},
    {"w_weierstrass_p_prime_f32", (DL_FUNC)&w_weierstrass_p_prime_f32, 2},
    {"w_reduce_tau", (DL_FUNC)&w_reduce_tau, 1},
    {"w_reduce_tau_f32", (DL_FUNC)&w_reduce_tau_f32, 1},
    {"w_automorphy_factor", (DL_FUNC)&w_automorphy_factor, 2},
    {"w_automorphy_factor_f32", (DL_FUNC)&w_automorphy_factor_f32, 2},
    {"w_carlson_rf", (DL_FUNC)&w_carlson_rf, 3},
    {"w_carlson_rf_f32", (DL_FUNC)&w_carlson_rf_f32, 3},
    {"w_carlson_rd", (DL_FUNC)&w_carlson_rd, 3},
    {"w_carlson_rd_f32", (DL_FUNC)&w_carlson_rd_f32, 3},
    {"w_carlson_rc", (DL_FUNC)&w_carlson_rc, 2},
    {"w_carlson_rc_f32", (DL_FUNC)&w_carlson_rc_f32, 2},
    {"w_ellipf", (DL_FUNC)&w_ellipf, 2},
    {"w_ellipf_f32", (DL_FUNC)&w_ellipf_f32, 2},
    {"w_ellipe_incomplete", (DL_FUNC)&w_ellipe_incomplete, 2},
    {"w_ellipe_incomplete_f32", (DL_FUNC)&w_ellipe_incomplete_f32, 2},
    {"w_carlson_rj", (DL_FUNC)&w_carlson_rj, 4},
    {"w_carlson_rj_f32", (DL_FUNC)&w_carlson_rj_f32, 4},
    {"w_carlson_rg", (DL_FUNC)&w_carlson_rg, 3},
    {"w_carlson_rg_f32", (DL_FUNC)&w_carlson_rg_f32, 3},
    {"w_ellippi", (DL_FUNC)&w_ellippi, 2},
    {"w_ellippi_f32", (DL_FUNC)&w_ellippi_f32, 2},
    {"w_ellippi_incomplete", (DL_FUNC)&w_ellippi_incomplete, 3},
    {"w_ellippi_incomplete_f32", (DL_FUNC)&w_ellippi_incomplete_f32, 3},
    {"w_jacobi_sn_cn_dn_any_m", (DL_FUNC)&w_jacobi_sn_cn_dn_any_m, 2},
    {"w_jacobi_sn_cn_dn_any_m_f32", (DL_FUNC)&w_jacobi_sn_cn_dn_any_m_f32, 2},
    {"w_jacobi_sn_any_m", (DL_FUNC)&w_jacobi_sn_any_m, 2},
    {"w_jacobi_sn_any_m_f32", (DL_FUNC)&w_jacobi_sn_any_m_f32, 2},
    {"w_jacobi_cn_any_m", (DL_FUNC)&w_jacobi_cn_any_m, 2},
    {"w_jacobi_cn_any_m_f32", (DL_FUNC)&w_jacobi_cn_any_m_f32, 2},
    {"w_jacobi_dn_any_m", (DL_FUNC)&w_jacobi_dn_any_m, 2},
    {"w_jacobi_dn_any_m_f32", (DL_FUNC)&w_jacobi_dn_any_m_f32, 2},
    {"w_jacobi_arcsn", (DL_FUNC)&w_jacobi_arcsn, 2},
    {"w_jacobi_arcsn_f32", (DL_FUNC)&w_jacobi_arcsn_f32, 2},
    {"w_jacobi_arccn", (DL_FUNC)&w_jacobi_arccn, 2},
    {"w_jacobi_arccn_f32", (DL_FUNC)&w_jacobi_arccn_f32, 2},
    {"w_jacobi_arcdn", (DL_FUNC)&w_jacobi_arcdn, 2},
    {"w_jacobi_arcdn_f32", (DL_FUNC)&w_jacobi_arcdn_f32, 2},
    {"w_jacobi_epsilon", (DL_FUNC)&w_jacobi_epsilon, 2},
    {"w_jacobi_epsilon_f32", (DL_FUNC)&w_jacobi_epsilon_f32, 2},
    {"w_jacobi_zeta", (DL_FUNC)&w_jacobi_zeta, 2},
    {"w_jacobi_zeta_f32", (DL_FUNC)&w_jacobi_zeta_f32, 2},
    {"w_theta1_prime", (DL_FUNC)&w_theta1_prime, 2},
    {"w_theta1_prime_f32", (DL_FUNC)&w_theta1_prime_f32, 2},
    {"w_theta2_prime", (DL_FUNC)&w_theta2_prime, 2},
    {"w_theta2_prime_f32", (DL_FUNC)&w_theta2_prime_f32, 2},
    {"w_theta3_prime", (DL_FUNC)&w_theta3_prime, 2},
    {"w_theta3_prime_f32", (DL_FUNC)&w_theta3_prime_f32, 2},
    {"w_theta4_prime", (DL_FUNC)&w_theta4_prime, 2},
    {"w_theta4_prime_f32", (DL_FUNC)&w_theta4_prime_f32, 2},
    {"w_theta_tau", (DL_FUNC)&w_theta_tau, 2},
    {"w_theta_tau_f32", (DL_FUNC)&w_theta_tau_f32, 2},
    {"w_weierstrass_zeta", (DL_FUNC)&w_weierstrass_zeta, 2},
    {"w_weierstrass_zeta_f32", (DL_FUNC)&w_weierstrass_zeta_f32, 2},
    {"w_weierstrass_sigma", (DL_FUNC)&w_weierstrass_sigma, 2},
    {"w_weierstrass_sigma_f32", (DL_FUNC)&w_weierstrass_sigma_f32, 2},
    {"w_propagate", (DL_FUNC)&w_propagate, 4},
    {"w_theta_q_max", (DL_FUNC)&w_theta_q_max, 0},
    {"w_reduce_max_steps", (DL_FUNC)&w_reduce_max_steps, 0},
    {"w_version", (DL_FUNC)&w_version, 0},
    {NULL, NULL, 0}};

void R_init_ricemathelliptic(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
