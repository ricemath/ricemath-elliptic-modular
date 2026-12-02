#include "ricemath_elliptic.h"
#include <stdio.h>
#include <inttypes.h>

static void print_error(const char *name, int32_t code)
{
    printf("%s: code=%" PRId32 " kind=%" PRId32 " name=%s", name, code,
           rm_elliptic_error_kind(code), rm_elliptic_error_kind_name(code));
    if (code / 256 != 0) {
        printf(" position=%" PRId32, code / 256 - 1);
    }
}

int main(void)
{
    double value = 0;
    float value_f32 = 0;
    rm_elliptic_complex z = {0.1, 0.1};
    rm_elliptic_complex q = {0.1, 0};
    rm_elliptic_complex unit = {0, 1};
    rm_elliptic_complex tau = {0.3, 0.05};
    rm_elliptic_complex result = {0, 0};
    rm_elliptic_sn_cn_dn jacobi = {0, 0, 0};
    rm_elliptic_reduced reduced = {{0, 0}, 0, 0, 0, 0, 0};
    rm_elliptic_error_detail detail;
    int32_t code;

    if (rm_elliptic_ellipk(0.5, &value, NULL) != 0) { return 1; }
    printf("ellipk: %.17g\n", value);
    if (rm_elliptic_ellipe(0.5, &value, NULL) != 0) { return 1; }
    printf("ellipe: %.17g\n", value);
    if (rm_elliptic_nome(0.5, &value, NULL) != 0) { return 1; }
    printf("nome: %.17g\n", value);
    if (rm_elliptic_jacobi_sn_cn_dn(0.3, 0.5, &jacobi, NULL) != 0) { return 1; }
    printf("jacobi_sn_cn_dn: %.17g %.17g %.17g\n", jacobi.sn, jacobi.cn, jacobi.dn);
    if (rm_elliptic_theta3(z, q, &result, NULL) != 0) { return 1; }
    printf("theta3: %.17g %.17g\n", result.re, result.im);
    if (rm_elliptic_klein_j(unit, &result, NULL) != 0) { return 1; }
    printf("klein_j: %.17g %.17g\n", result.re, result.im);
    if (rm_elliptic_reduce_tau(tau, &reduced, NULL) != 0) { return 1; }
    printf("reduce_tau: %.17g %.17g %lld %lld %lld %lld %u\n",
           reduced.tau.re, reduced.tau.im, (long long)reduced.a,
           (long long)reduced.b, (long long)reduced.c, (long long)reduced.d,
           (unsigned int)reduced.eta_root);
    if (rm_elliptic_ellipk_f32(0.5f, &value_f32, NULL) != 0) { return 1; }
    printf("ellipk_f32: %.9g\n", (double)value_f32);
    q.re = 0.7;
    code = rm_elliptic_theta3(z, q, &result, &detail);
    print_error("theta3 error", code);
    printf(" field=%s reason=%s\n", detail.field, detail.reason);
    code = rm_elliptic_ellipk(1, &value, NULL);
    print_error("ellipk error", code);
    printf("\n");
    return 0;
}
