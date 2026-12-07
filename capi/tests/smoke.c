/* Portable C99 ABI checks for every exported function. */
#include "ricemath_elliptic.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static int checks = 0;
static int failed = 0;

static void check(int passed, const char *name)
{
    ++checks;
    if (!passed) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}

#define CHECK(expr) check((expr), #expr)
#define OFFSET(type, field, value) CHECK(offsetof(type, field) == (value))
#define FINITE(value) CHECK(isfinite((double)(value)))
static void complex_finite(double re, double im, const char *name)
{
    check(isfinite(re), name);
    check(isfinite(im), name);
}

#define COMPLEX_FINITE(value) complex_finite((double)(value).re, (double)(value).im, #value)
#define FN(name) rm_elliptic_##name
#define CAT(name, suffix) name##suffix

#define SUITE(S, T, C, R, J, CJ, tol, jtol) \
typedef T CAT(real, S); \
typedef C CAT(complex, S); \
typedef R CAT(reduced, S); \
static void CAT(layout, S)(void) \
{ \
    CHECK(sizeof(C) == 2 * sizeof(T)); \
    OFFSET(C, re, 0); OFFSET(C, im, sizeof(T)); \
    CHECK(sizeof(J) == 3 * sizeof(T)); \
    OFFSET(J, sn, 0); OFFSET(J, cn, sizeof(T)); OFFSET(J, dn, 2 * sizeof(T)); \
    CHECK(sizeof(CJ) == 6 * sizeof(T)); \
    OFFSET(CJ, sn, 0); OFFSET(CJ, cn, 2 * sizeof(T)); OFFSET(CJ, dn, 4 * sizeof(T)); \
    if (sizeof(void *) == 8) { \
        CHECK(sizeof(R) == 2 * sizeof(T) + 40); \
        OFFSET(R, tau, 0); OFFSET(R, a, 2 * sizeof(T)); \
        OFFSET(R, b, 2 * sizeof(T) + 8); OFFSET(R, c, 2 * sizeof(T) + 16); \
        OFFSET(R, d, 2 * sizeof(T) + 24); OFFSET(R, eta_root, 2 * sizeof(T) + 32); \
    } \
} \
static void CAT(values, S)(void) \
{ \
    T out = (T)123; \
    C z = {(T)0.1, (T)0.1}; \
    C q = {(T)0.1, (T)0}; \
    C tau = {(T)0.1, (T)1.2}; \
    C zero = {(T)0, (T)0}; \
    C half = {(T)0, (T)0.5}; \
    C unit = {(T)0, (T)1}; \
    C v = {(T)123, (T)456}; \
    J j = {(T)123, (T)123, (T)123}; \
    CJ cj; \
    CAT(rm_elliptic_theta, S) th; \
    R r; \
    CHECK(FN(theta1_prime##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(theta2_prime##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(theta3_prime##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(theta4_prime##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(theta_tau##S)(z, tau, &th, NULL) == 0); \
    COMPLEX_FINITE(th.theta1); COMPLEX_FINITE(th.theta2); \
    COMPLEX_FINITE(th.theta3); COMPLEX_FINITE(th.theta4); \
    CHECK(FN(ellipe##S)((T)1, &out, NULL) == 0); CHECK(out == (T)1); \
    CHECK(FN(ellipk##S)((T)0, &out, NULL) == 0); \
    CHECK(fabs((double)out - 1.5707963267948966) <= (tol)); \
    CHECK(FN(jacobi_sn_cn_dn##S)((T)0, (T)0.3, &j, NULL) == 0); \
    CHECK(j.sn == (T)0 && j.cn == (T)1 && j.dn == (T)1); \
    CHECK(FN(jacobi_sn##S)((T)0, (T)0.5, &out, NULL) == 0); CHECK(out == (T)0); \
    CHECK(FN(jacobi_dn##S)((T)1.25, (T)0, &out, NULL) == 0); CHECK(out == (T)1); \
    CHECK(FN(klein_j##S)(unit, &v, NULL) == 0); \
    CHECK(hypot((double)v.re - 1728.0, (double)v.im) <= (jtol)); \
    CHECK(FN(reduce_tau##S)(half, &r, NULL) == 0); \
    CHECK(r.tau.re == (T)0 && r.tau.im == (T)2); \
    CHECK(r.a == 0 && r.b == -1 && r.c == 1 && r.d == 0 && r.eta_root == 21); \
    CHECK(FN(automorphy_factor##S)(&r, tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(nome##S)((T)0.5, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(parameter_from_nome##S)((T)0.1, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(jacobi_cn##S)((T)0.3, (T)0.5, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(jacobi_am##S)((T)0.3, (T)0.5, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(jacobi_sn_complex##S)(z, (T)0.5, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(jacobi_cn_complex##S)(z, (T)0.5, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(jacobi_dn_complex##S)(z, (T)0.5, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(jacobi_sn_cn_dn_complex##S)(z, (T)0.5, &cj, NULL) == 0); \
    COMPLEX_FINITE(cj.sn); COMPLEX_FINITE(cj.cn); COMPLEX_FINITE(cj.dn); \
    CHECK(FN(theta1##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(theta2##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(theta3##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(theta4##S)(z, q, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(eisenstein_e2##S)(tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(dedekind_eta##S)(tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    { C cusp = {(T)0, (T)1000}; \
      CHECK(FN(eisenstein_e2##S)(cusp, &v, NULL) == 0); \
      CHECK(v.re == (T)1 && v.im == (T)0); } \
    CHECK(FN(eisenstein_e4##S)(tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(eisenstein_e6##S)(tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(modular_discriminant##S)(tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(weierstrass_g2##S)(tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(weierstrass_g3##S)(tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(weierstrass_p##S)(z, tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(weierstrass_p_prime##S)(z, tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(weierstrass_zeta##S)(z, tau, &v, NULL) == 0); COMPLEX_FINITE(v); \
    CHECK(FN(weierstrass_sigma##S)(zero, tau, &v, NULL) == 0); CHECK(v.re == (T)0 && v.im == (T)0); \
    CHECK(FN(carlson_rf##S)((T)1, (T)1, (T)1, &out, NULL) == 0); CHECK(out == (T)1); \
    CHECK(FN(carlson_rd##S)((T)1, (T)1, (T)1, &out, NULL) == 0); CHECK(out == (T)1); \
    CHECK(FN(carlson_rc##S)((T)1, (T)1, &out, NULL) == 0); CHECK(out == (T)1); \
    CHECK(FN(ellipf##S)((T)0.5, (T)0, &out, NULL) == 0); CHECK(out == (T)0.5); \
    CHECK(FN(ellipe_incomplete##S)((T)0.5, (T)0, &out, NULL) == 0); CHECK(out == (T)0.5); \
    CHECK(FN(carlson_rj##S)((T)1, (T)1, (T)1, (T)1, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(carlson_rg##S)((T)1, (T)1, (T)1, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(ellippi##S)((T)0.5, (T)0.5, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(ellippi_incomplete##S)((T)0.5, (T)0.2, (T)0.5, &out, NULL) == 0); FINITE(out); \
    CHECK(FN(jacobi_sn_cn_dn_any_m##S)((T)0, (T)-2, &j, NULL) == 0); CHECK(j.sn == (T)0 && j.cn == (T)1 && j.dn == (T)1); \
    CHECK(FN(jacobi_sn_any_m##S)((T)0, (T)-2, &out, NULL) == 0); CHECK(out == (T)0); \
    CHECK(FN(jacobi_cn_any_m##S)((T)0, (T)-2, &out, NULL) == 0); CHECK(out == (T)1); \
    CHECK(FN(jacobi_dn_any_m##S)((T)0, (T)-2, &out, NULL) == 0); CHECK(out == (T)1); \
    CHECK(FN(jacobi_arcsn##S)((T)0, (T)0.5, &out, NULL) == 0); CHECK(out == (T)0); \
    CHECK(FN(jacobi_arccn##S)((T)1, (T)0.5, &out, NULL) == 0); CHECK(out == (T)0); \
    CHECK(FN(jacobi_arcdn##S)((T)1, (T)0.5, &out, NULL) == 0); CHECK(out == (T)0); \
    CHECK(FN(jacobi_epsilon##S)((T)0, (T)0.5, &out, NULL) == 0); CHECK(out == (T)0); \
    CHECK(FN(jacobi_zeta##S)((T)0, (T)0.5, &out, NULL) == 0); CHECK(out == (T)0); \
    CAT(errors, S)(&out, &v, &r, z, zero, unit); \
} \
static void CAT(errors, S)(CAT(real, S) *out, CAT(complex, S) *v, CAT(reduced, S) *r, C z, C zero, C unit) \
{ \
    C badq = {(T)0.7, (T)0}; \
    C badtau = {(T)0.3, (T)0}; \
    R saved; \
    saved = *r; \
    *out = (T)123; v->re = (T)123; v->im = (T)456; \
    CHECK(FN(ellipk##S)((T)1, out, NULL) == 3); CHECK(*out == (T)123); \
    CHECK(FN(ellipk##S)((T)2, out, NULL) == 257); CHECK(*out == (T)123); \
    CHECK(FN(jacobi_sn##S)((T)0.3, (T)1.5, out, NULL) == 513); CHECK(*out == (T)123); \
    CHECK(FN(weierstrass_p##S)(zero, unit, v, NULL) == 3); \
    CHECK(v->re == (T)123 && v->im == (T)456); \
    CHECK(FN(theta3##S)(z, badq, v, NULL) == 514); \
    CHECK(v->re == (T)123 && v->im == (T)456); \
    CHECK(FN(eisenstein_e2##S)(badtau, v, NULL) == 257); \
    CHECK(v->re == (T)123 && v->im == (T)456); \
    CHECK(FN(reduce_tau##S)(badtau, r, NULL) == 257); \
    CHECK(r->tau.re == saved.tau.re); CHECK(r->tau.im == saved.tau.im); \
    CHECK(r->a == saved.a); CHECK(r->b == saved.b); CHECK(r->c == saved.c); \
    CHECK(r->d == saved.d); CHECK(r->eta_root == saved.eta_root); \
    CHECK(FN(ellipk##S)((T)0, NULL, NULL) == 517); \
    CHECK(FN(theta3##S)(z, badq, NULL, NULL) == 773); \
    CHECK(FN(automorphy_factor##S)(NULL, unit, v, NULL) == 261); \
    CHECK(v->re == (T)123 && v->im == (T)456); \
}

/* Forward declarations let the same suite exercise both public precisions. */
static void errors(double *out, rm_elliptic_complex *v, rm_elliptic_reduced *r,
                   rm_elliptic_complex z, rm_elliptic_complex zero, rm_elliptic_complex unit);
static void errors_f32(float *out, rm_elliptic_complex_f32 *v, rm_elliptic_reduced_f32 *r,
                       rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 zero, rm_elliptic_complex_f32 unit);
SUITE(, double, rm_elliptic_complex, rm_elliptic_reduced, rm_elliptic_sn_cn_dn,
      rm_elliptic_sn_cn_dn_complex, 1e-15, 1e-10)
SUITE(_f32, float, rm_elliptic_complex_f32, rm_elliptic_reduced_f32, rm_elliptic_sn_cn_dn_f32,
      rm_elliptic_sn_cn_dn_complex_f32, 1e-6, 1e-2)

static void details(void)
{
    rm_elliptic_error_detail d;
    double out = 123;
    rm_elliptic_complex z = {0.1, 0.1};
    rm_elliptic_complex q = {0.1, 0};
    const unsigned char zero[208] = {0};
    unsigned char bytes[sizeof(d)];
    CHECK(sizeof(d) == 208);
    OFFSET(rm_elliptic_error_detail, code, 0); OFFSET(rm_elliptic_error_detail, set, 4);
    OFFSET(rm_elliptic_error_detail, expected, 8); OFFSET(rm_elliptic_error_detail, found, 16);
    OFFSET(rm_elliptic_error_detail, index, 24); OFFSET(rm_elliptic_error_detail, expected_value, 32);
    OFFSET(rm_elliptic_error_detail, found_value, 40); OFFSET(rm_elliptic_error_detail, field, 48);
    OFFSET(rm_elliptic_error_detail, reason, 80);
    memset(&d, 0x5a, sizeof(d));
    CHECK(rm_elliptic_ellipk(2.0, &out, &d) == 257);
    CHECK(d.code == 257 && strcmp(d.field, "m") == 0);
    CHECK(strcmp(d.reason, "outside the domain of the function") == 0 && d.set == 0);
    CHECK(rm_elliptic_theta3(z, q, NULL, &d) == 773);
    CHECK(d.code == 773 && strcmp(d.field, "out") == 0);
    CHECK(rm_elliptic_ellipk(0.0, &out, &d) == 0);
    memcpy(bytes, &d, sizeof(d));
    CHECK(memcmp(bytes, zero, sizeof(bytes)) == 0);
}

/* Each error kind of the bindings, plus the low byte rule of the full code. */
static void kinds(void)
{
    rm_elliptic_error_detail d;
    double out = 123;
    rm_elliptic_complex z = {0.1, 0.1};
    rm_elliptic_complex q = {0.7, 0};
    for (int32_t k = 0; k < 8; ++k) {
        CHECK(rm_elliptic_error_kind(k) == k);
        CHECK(rm_elliptic_error_kind(256 * 3 + k) == k);
        CHECK(strcmp(rm_elliptic_error_kind_name(256 * 3 + k), rm_elliptic_error_kind_name(k)) == 0);
    }
    CHECK(rm_elliptic_ellipk(2.0, &out, &d) == 257);
    CHECK(rm_elliptic_error_kind(d.code) == RM_ELLIPTIC_INVALID_INPUT);
    CHECK(rm_elliptic_ellipk(1.0, &out, &d) == 3);
    CHECK(rm_elliptic_error_kind(d.code) == RM_ELLIPTIC_NO_VALUE);
    CHECK(rm_elliptic_theta3(z, q, NULL, &d) != 0);
    CHECK(rm_elliptic_error_kind(d.code) == RM_ELLIPTIC_NULL_POINTER);
    q.re = 0.7;
    {
        rm_elliptic_complex v = {0, 0};
        CHECK(rm_elliptic_theta3(z, q, &v, &d) == 514);
        CHECK(rm_elliptic_error_kind(d.code) == RM_ELLIPTIC_UNSUPPORTED);
    }
}

int main(void)
{
    static const char *const names[] = {"ok", "invalid_input", "unsupported", "no_value",
        "no_convergence", "null_pointer", "panic", "unknown_error"};
    layout(); layout_f32();
    /* Stop before passing an undersized struct if its generated layout is wrong. */
    if (failed == 0) {
        values(); values_f32(); details(); kinds();
        CHECK(rm_elliptic_theta_q_max() == 0.6);
        CHECK(rm_elliptic_reduce_max_steps() == 1000);
        CHECK(rm_elliptic_error_kind(514) == 2);
        for (int32_t k = 0; k < 8; ++k) {
            CHECK(strcmp(rm_elliptic_error_kind_name(k), names[k]) == 0);
        }
        CHECK(strcmp(rm_elliptic_error_kind_name(514), "unsupported") == 0);
        CHECK(strcmp(rm_elliptic_error_kind_name(99), "unknown") == 0);
        CHECK(rm_elliptic_version()[0] != '\0');
    }
    printf("%d checks\n", checks);
    return failed;
}
