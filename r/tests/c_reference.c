/* Prints one result of each function of the C library; the R tests compare with it. */
#include <math.h>
#include <stdio.h>
#include "ricemath_elliptic.h"

typedef double F;
typedef float F_f32;

static void show_double(double v) { printf(" %.17g", v); }
static void show_float(float v) { show_double((double)v); }
static void show_complex(rm_elliptic_complex v) { show_double(v.re); show_double(v.im); }
static void show_sn_cn_dn(rm_elliptic_sn_cn_dn v) { show_double(v.sn); show_double(v.cn); show_double(v.dn); }
static void show_sn_cn_dn_complex(rm_elliptic_sn_cn_dn_complex v) { show_complex(v.sn); show_complex(v.cn); show_complex(v.dn); }
static void show_theta(rm_elliptic_theta v) { show_complex(v.theta1); show_complex(v.theta2); show_complex(v.theta3); show_complex(v.theta4); }
static void show_reduced(rm_elliptic_reduced v) { show_complex(v.tau); show_double((double)v.a); show_double((double)v.b); show_double((double)v.c); show_double((double)v.d); show_double((double)v.eta_root); }
static void show_complex_f32(rm_elliptic_complex_f32 v) { show_double(v.re); show_double(v.im); }
static void show_sn_cn_dn_f32(rm_elliptic_sn_cn_dn_f32 v) { show_double(v.sn); show_double(v.cn); show_double(v.dn); }
static void show_sn_cn_dn_complex_f32(rm_elliptic_sn_cn_dn_complex_f32 v) { show_complex_f32(v.sn); show_complex_f32(v.cn); show_complex_f32(v.dn); }
static void show_theta_f32(rm_elliptic_theta_f32 v) { show_complex_f32(v.theta1); show_complex_f32(v.theta2); show_complex_f32(v.theta3); show_complex_f32(v.theta4); }
static void show_reduced_f32(rm_elliptic_reduced_f32 v) { show_complex_f32(v.tau); show_double((double)v.a); show_double((double)v.b); show_double((double)v.c); show_double((double)v.d); show_double((double)v.eta_root); }

static double i128_to_double(rm_elliptic_i128 v)
{
    uint64_t lo = v.lo;
    uint64_t hi = (uint64_t)v.hi;
    int negative = v.hi < 0;
    double mag;
    if (negative) {
        lo = ~lo + 1;
        hi = ~hi + (lo == 0);
    }
    mag = (double)hi * 18446744073709551616.0 + (double)lo;
    return negative ? -mag : mag;
}
static void show_point(rm_elliptic_point v) { show_double((double)v.infinity); show_double((double)v.x); show_double((double)v.y); }

int main(void)
{
    {
        double out;
        int32_t code = rm_elliptic_ellipk((double)0.5, &out, NULL);
        printf("ellipk %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellipk((double)NAN, &out, NULL);
        printf("ellipk:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipk_f32((float)0.5, &out, NULL);
        printf("ellipk_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipk_f32((float)NAN, &out, NULL);
        printf("ellipk_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellipe((double)0.5, &out, NULL);
        printf("ellipe %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellipe((double)NAN, &out, NULL);
        printf("ellipe:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipe_f32((float)0.5, &out, NULL);
        printf("ellipe_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipe_f32((float)NAN, &out, NULL);
        printf("ellipe_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_nome((double)0.5, &out, NULL);
        printf("nome %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_nome((double)NAN, &out, NULL);
        printf("nome:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_nome_f32((float)0.5, &out, NULL);
        printf("nome_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_nome_f32((float)NAN, &out, NULL);
        printf("nome_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_parameter_from_nome((double)0.1, &out, NULL);
        printf("parameter_from_nome %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_parameter_from_nome((double)NAN, &out, NULL);
        printf("parameter_from_nome:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_parameter_from_nome_f32((float)0.1, &out, NULL);
        printf("parameter_from_nome_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_parameter_from_nome_f32((float)NAN, &out, NULL);
        printf("parameter_from_nome_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_sn((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_sn %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_sn((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_sn:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_sn_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_sn_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_sn_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_sn_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_cn((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_cn %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_cn((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_cn:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_cn_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_cn_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_cn_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_cn_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_dn((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_dn %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_dn((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_dn:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_dn_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_dn_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_dn_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_dn_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_am((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_am %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_am((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_am:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_am_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_am_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_am_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_am_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn:bad %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_f32 %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_f32:bad %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_jacobi_sn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_sn_complex %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_jacobi_sn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_sn_complex:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_sn_complex_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_sn_complex_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_jacobi_cn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_cn_complex %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_jacobi_cn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_cn_complex:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_cn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_cn_complex_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_cn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_cn_complex_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_jacobi_dn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_dn_complex %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_jacobi_dn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_dn_complex:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_dn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_dn_complex_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_dn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_dn_complex_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_sn_cn_dn_complex out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_complex %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_sn_cn_dn_complex out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_complex(z_, (double)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_complex:bad %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_sn_cn_dn_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_complex_f32 %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_sn_cn_dn_complex_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_complex_f32(z_, (float)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_complex_f32:bad %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta1(z_, q_, &out, NULL);
        printf("theta1 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta1(z_, q_, &out, NULL);
        printf("theta1:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta1_f32(z_, q_, &out, NULL);
        printf("theta1_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta1_f32(z_, q_, &out, NULL);
        printf("theta1_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta2(z_, q_, &out, NULL);
        printf("theta2 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta2(z_, q_, &out, NULL);
        printf("theta2:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta2_f32(z_, q_, &out, NULL);
        printf("theta2_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta2_f32(z_, q_, &out, NULL);
        printf("theta2_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta3(z_, q_, &out, NULL);
        printf("theta3 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta3(z_, q_, &out, NULL);
        printf("theta3:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta3_f32(z_, q_, &out, NULL);
        printf("theta3_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta3_f32(z_, q_, &out, NULL);
        printf("theta3_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta4(z_, q_, &out, NULL);
        printf("theta4 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta4(z_, q_, &out, NULL);
        printf("theta4:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta4_f32(z_, q_, &out, NULL);
        printf("theta4_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta4_f32(z_, q_, &out, NULL);
        printf("theta4_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_dedekind_eta(tau_, &out, NULL);
        printf("dedekind_eta %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_dedekind_eta(tau_, &out, NULL);
        printf("dedekind_eta:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_dedekind_eta_f32(tau_, &out, NULL);
        printf("dedekind_eta_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_dedekind_eta_f32(tau_, &out, NULL);
        printf("dedekind_eta_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_eisenstein_e2(tau_, &out, NULL);
        printf("eisenstein_e2 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_eisenstein_e2(tau_, &out, NULL);
        printf("eisenstein_e2:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_eisenstein_e2_f32(tau_, &out, NULL);
        printf("eisenstein_e2_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_eisenstein_e2_f32(tau_, &out, NULL);
        printf("eisenstein_e2_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_eisenstein_e4(tau_, &out, NULL);
        printf("eisenstein_e4 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_eisenstein_e4(tau_, &out, NULL);
        printf("eisenstein_e4:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_eisenstein_e4_f32(tau_, &out, NULL);
        printf("eisenstein_e4_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_eisenstein_e4_f32(tau_, &out, NULL);
        printf("eisenstein_e4_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_eisenstein_e6(tau_, &out, NULL);
        printf("eisenstein_e6 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_eisenstein_e6(tau_, &out, NULL);
        printf("eisenstein_e6:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_eisenstein_e6_f32(tau_, &out, NULL);
        printf("eisenstein_e6_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_eisenstein_e6_f32(tau_, &out, NULL);
        printf("eisenstein_e6_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_modular_discriminant(tau_, &out, NULL);
        printf("modular_discriminant %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_modular_discriminant(tau_, &out, NULL);
        printf("modular_discriminant:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_modular_discriminant_f32(tau_, &out, NULL);
        printf("modular_discriminant_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_modular_discriminant_f32(tau_, &out, NULL);
        printf("modular_discriminant_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_klein_j(tau_, &out, NULL);
        printf("klein_j %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_klein_j(tau_, &out, NULL);
        printf("klein_j:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_klein_j_f32(tau_, &out, NULL);
        printf("klein_j_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_klein_j_f32(tau_, &out, NULL);
        printf("klein_j_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_g2(tau_, &out, NULL);
        printf("weierstrass_g2 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_g2(tau_, &out, NULL);
        printf("weierstrass_g2:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_g2_f32(tau_, &out, NULL);
        printf("weierstrass_g2_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_g2_f32(tau_, &out, NULL);
        printf("weierstrass_g2_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_g3(tau_, &out, NULL);
        printf("weierstrass_g3 %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_g3(tau_, &out, NULL);
        printf("weierstrass_g3:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_g3_f32(tau_, &out, NULL);
        printf("weierstrass_g3_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_g3_f32(tau_, &out, NULL);
        printf("weierstrass_g3_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_p(z_, tau_, &out, NULL);
        printf("weierstrass_p %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_p(z_, tau_, &out, NULL);
        printf("weierstrass_p:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_p_f32(z_, tau_, &out, NULL);
        printf("weierstrass_p_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_p_f32(z_, tau_, &out, NULL);
        printf("weierstrass_p_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_p_prime(z_, tau_, &out, NULL);
        printf("weierstrass_p_prime %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_p_prime(z_, tau_, &out, NULL);
        printf("weierstrass_p_prime:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_p_prime_f32(z_, tau_, &out, NULL);
        printf("weierstrass_p_prime_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_p_prime_f32(z_, tau_, &out, NULL);
        printf("weierstrass_p_prime_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_reduced out;
        int32_t code = rm_elliptic_reduce_tau(tau_, &out, NULL);
        printf("reduce_tau %d", (int)code);
        if (code == 0) {
            show_reduced(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_reduced out;
        int32_t code = rm_elliptic_reduce_tau(tau_, &out, NULL);
        printf("reduce_tau:bad %d", (int)code);
        if (code == 0) {
            show_reduced(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_reduced_f32 out;
        int32_t code = rm_elliptic_reduce_tau_f32(tau_, &out, NULL);
        printf("reduce_tau_f32 %d", (int)code);
        if (code == 0) {
            show_reduced_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_reduced_f32 out;
        int32_t code = rm_elliptic_reduce_tau_f32(tau_, &out, NULL);
        printf("reduce_tau_f32:bad %d", (int)code);
        if (code == 0) {
            show_reduced_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_reduced red;
        rm_elliptic_complex t0 = {(F)0.2, (F)1.1};
        rm_elliptic_reduce_tau(t0, &red, NULL);
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_automorphy_factor(&red, tau_, &out, NULL);
        printf("automorphy_factor %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_reduced red;
        rm_elliptic_complex t0 = {(F)0.2, (F)1.1};
        rm_elliptic_reduce_tau(t0, &red, NULL);
        rm_elliptic_complex tau_ = {(F)NAN, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_automorphy_factor(&red, tau_, &out, NULL);
        printf("automorphy_factor:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_reduced_f32 red;
        rm_elliptic_complex_f32 t0 = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_reduce_tau_f32(t0, &red, NULL);
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_automorphy_factor_f32(&red, tau_, &out, NULL);
        printf("automorphy_factor_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_reduced_f32 red;
        rm_elliptic_complex_f32 t0 = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_reduce_tau_f32(t0, &red, NULL);
        rm_elliptic_complex_f32 tau_ = {(F_f32)NAN, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_automorphy_factor_f32(&red, tau_, &out, NULL);
        printf("automorphy_factor_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rf((double)0.8, (double)1.5, (double)2.0, &out, NULL);
        printf("carlson_rf %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rf((double)NAN, (double)1.5, (double)2.0, &out, NULL);
        printf("carlson_rf:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rf_f32((float)0.8, (float)1.5, (float)2.0, &out, NULL);
        printf("carlson_rf_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rf_f32((float)NAN, (float)1.5, (float)2.0, &out, NULL);
        printf("carlson_rf_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rd((double)0.8, (double)1.5, (double)2.0, &out, NULL);
        printf("carlson_rd %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rd((double)NAN, (double)1.5, (double)2.0, &out, NULL);
        printf("carlson_rd:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rd_f32((float)0.8, (float)1.5, (float)2.0, &out, NULL);
        printf("carlson_rd_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rd_f32((float)NAN, (float)1.5, (float)2.0, &out, NULL);
        printf("carlson_rd_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rc((double)0.8, (double)1.5, &out, NULL);
        printf("carlson_rc %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rc((double)NAN, (double)1.5, &out, NULL);
        printf("carlson_rc:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rc_f32((float)0.8, (float)1.5, &out, NULL);
        printf("carlson_rc_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rc_f32((float)NAN, (float)1.5, &out, NULL);
        printf("carlson_rc_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellipf((double)0.6, (double)0.5, &out, NULL);
        printf("ellipf %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellipf((double)NAN, (double)0.5, &out, NULL);
        printf("ellipf:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipf_f32((float)0.6, (float)0.5, &out, NULL);
        printf("ellipf_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipf_f32((float)NAN, (float)0.5, &out, NULL);
        printf("ellipf_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellipe_incomplete((double)0.6, (double)0.5, &out, NULL);
        printf("ellipe_incomplete %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellipe_incomplete((double)NAN, (double)0.5, &out, NULL);
        printf("ellipe_incomplete:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipe_incomplete_f32((float)0.6, (float)0.5, &out, NULL);
        printf("ellipe_incomplete_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellipe_incomplete_f32((float)NAN, (float)0.5, &out, NULL);
        printf("ellipe_incomplete_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rj((double)0.8, (double)1.5, (double)2.0, (double)2.5, &out, NULL);
        printf("carlson_rj %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rj((double)NAN, (double)1.5, (double)2.0, (double)2.5, &out, NULL);
        printf("carlson_rj:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rj_f32((float)0.8, (float)1.5, (float)2.0, (float)2.5, &out, NULL);
        printf("carlson_rj_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rj_f32((float)NAN, (float)1.5, (float)2.0, (float)2.5, &out, NULL);
        printf("carlson_rj_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rg((double)0.8, (double)1.5, (double)2.0, &out, NULL);
        printf("carlson_rg %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_carlson_rg((double)NAN, (double)1.5, (double)2.0, &out, NULL);
        printf("carlson_rg:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rg_f32((float)0.8, (float)1.5, (float)2.0, &out, NULL);
        printf("carlson_rg_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_carlson_rg_f32((float)NAN, (float)1.5, (float)2.0, &out, NULL);
        printf("carlson_rg_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellippi((double)0.3, (double)0.5, &out, NULL);
        printf("ellippi %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellippi((double)NAN, (double)0.5, &out, NULL);
        printf("ellippi:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellippi_f32((float)0.3, (float)0.5, &out, NULL);
        printf("ellippi_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellippi_f32((float)NAN, (float)0.5, &out, NULL);
        printf("ellippi_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellippi_incomplete((double)0.3, (double)0.6, (double)0.5, &out, NULL);
        printf("ellippi_incomplete %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_ellippi_incomplete((double)NAN, (double)0.6, (double)0.5, &out, NULL);
        printf("ellippi_incomplete:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellippi_incomplete_f32((float)0.3, (float)0.6, (float)0.5, &out, NULL);
        printf("ellippi_incomplete_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_ellippi_incomplete_f32((float)NAN, (float)0.6, (float)0.5, &out, NULL);
        printf("ellippi_incomplete_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_any_m((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_any_m %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_any_m((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_any_m:bad %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_any_m_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_any_m_f32 %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_sn_cn_dn_f32 out;
        int32_t code = rm_elliptic_jacobi_sn_cn_dn_any_m_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_sn_cn_dn_any_m_f32:bad %d", (int)code);
        if (code == 0) {
            show_sn_cn_dn_f32(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_sn_any_m((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_sn_any_m %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_sn_any_m((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_sn_any_m:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_sn_any_m_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_sn_any_m_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_sn_any_m_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_sn_any_m_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_cn_any_m((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_cn_any_m %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_cn_any_m((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_cn_any_m:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_cn_any_m_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_cn_any_m_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_cn_any_m_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_cn_any_m_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_dn_any_m((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_dn_any_m %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_dn_any_m((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_dn_any_m:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_dn_any_m_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_dn_any_m_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_dn_any_m_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_dn_any_m_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_arcsn((double)0.8, (double)0.5, &out, NULL);
        printf("jacobi_arcsn %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_arcsn((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_arcsn:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_arcsn_f32((float)0.8, (float)0.5, &out, NULL);
        printf("jacobi_arcsn_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_arcsn_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_arcsn_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_arccn((double)0.8, (double)0.5, &out, NULL);
        printf("jacobi_arccn %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_arccn((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_arccn:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_arccn_f32((float)0.8, (float)0.5, &out, NULL);
        printf("jacobi_arccn_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_arccn_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_arccn_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_arcdn((double)0.8, (double)0.5, &out, NULL);
        printf("jacobi_arcdn %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_arcdn((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_arcdn:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_arcdn_f32((float)0.8, (float)0.5, &out, NULL);
        printf("jacobi_arcdn_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_arcdn_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_arcdn_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_epsilon((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_epsilon %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_epsilon((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_epsilon:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_epsilon_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_epsilon_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_epsilon_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_epsilon_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_zeta((double)0.7, (double)0.5, &out, NULL);
        printf("jacobi_zeta %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_jacobi_zeta((double)NAN, (double)0.5, &out, NULL);
        printf("jacobi_zeta:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_zeta_f32((float)0.7, (float)0.5, &out, NULL);
        printf("jacobi_zeta_f32 %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        float out;
        int32_t code = rm_elliptic_jacobi_zeta_f32((float)NAN, (float)0.5, &out, NULL);
        printf("jacobi_zeta_f32:bad %d", (int)code);
        if (code == 0) {
            show_float(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta1_prime(z_, q_, &out, NULL);
        printf("theta1_prime %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta1_prime(z_, q_, &out, NULL);
        printf("theta1_prime:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta1_prime_f32(z_, q_, &out, NULL);
        printf("theta1_prime_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta1_prime_f32(z_, q_, &out, NULL);
        printf("theta1_prime_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta2_prime(z_, q_, &out, NULL);
        printf("theta2_prime %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta2_prime(z_, q_, &out, NULL);
        printf("theta2_prime:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta2_prime_f32(z_, q_, &out, NULL);
        printf("theta2_prime_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta2_prime_f32(z_, q_, &out, NULL);
        printf("theta2_prime_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta3_prime(z_, q_, &out, NULL);
        printf("theta3_prime %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta3_prime(z_, q_, &out, NULL);
        printf("theta3_prime:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta3_prime_f32(z_, q_, &out, NULL);
        printf("theta3_prime_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta3_prime_f32(z_, q_, &out, NULL);
        printf("theta3_prime_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta4_prime(z_, q_, &out, NULL);
        printf("theta4_prime %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex q_ = {(F)0.1, (F)0.05};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_theta4_prime(z_, q_, &out, NULL);
        printf("theta4_prime:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta4_prime_f32(z_, q_, &out, NULL);
        printf("theta4_prime_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 q_ = {(F_f32)0.1, (F_f32)0.05};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_theta4_prime_f32(z_, q_, &out, NULL);
        printf("theta4_prime_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_theta out;
        int32_t code = rm_elliptic_theta_tau(z_, tau_, &out, NULL);
        printf("theta_tau %d", (int)code);
        if (code == 0) {
            show_theta(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_theta out;
        int32_t code = rm_elliptic_theta_tau(z_, tau_, &out, NULL);
        printf("theta_tau:bad %d", (int)code);
        if (code == 0) {
            show_theta(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_theta_f32 out;
        int32_t code = rm_elliptic_theta_tau_f32(z_, tau_, &out, NULL);
        printf("theta_tau_f32 %d", (int)code);
        if (code == 0) {
            show_theta_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_theta_f32 out;
        int32_t code = rm_elliptic_theta_tau_f32(z_, tau_, &out, NULL);
        printf("theta_tau_f32:bad %d", (int)code);
        if (code == 0) {
            show_theta_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_zeta(z_, tau_, &out, NULL);
        printf("weierstrass_zeta %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_zeta(z_, tau_, &out, NULL);
        printf("weierstrass_zeta:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_zeta_f32(z_, tau_, &out, NULL);
        printf("weierstrass_zeta_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_zeta_f32(z_, tau_, &out, NULL);
        printf("weierstrass_zeta_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)0.3, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_sigma(z_, tau_, &out, NULL);
        printf("weierstrass_sigma %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex z_ = {(F)NAN, (F)0.2};
        rm_elliptic_complex tau_ = {(F)0.2, (F)1.1};
        rm_elliptic_complex out;
        int32_t code = rm_elliptic_weierstrass_sigma(z_, tau_, &out, NULL);
        printf("weierstrass_sigma:bad %d", (int)code);
        if (code == 0) {
            show_complex(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)0.3, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_sigma_f32(z_, tau_, &out, NULL);
        printf("weierstrass_sigma_f32 %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_complex_f32 z_ = {(F_f32)NAN, (F_f32)0.2};
        rm_elliptic_complex_f32 tau_ = {(F_f32)0.2, (F_f32)1.1};
        rm_elliptic_complex_f32 out;
        int32_t code = rm_elliptic_weierstrass_sigma_f32(z_, tau_, &out, NULL);
        printf("weierstrass_sigma_f32:bad %d", (int)code);
        if (code == 0) {
            show_complex_f32(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_i128 out;
        int32_t code = rm_elliptic_curve_discriminant((int64_t)1, (int64_t)1, &out, NULL);
        printf("curve_discriminant %d", (int)code);
        if (code == 0) {
            show_double(i128_to_double(out));
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_curve_j_invariant((int64_t)1, (int64_t)1, &out, NULL);
        printf("curve_j_invariant %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_curve_j_invariant((int64_t)-3, (int64_t)2, &out, NULL);
        printf("curve_j_invariant:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_fraction out;
        int32_t code = rm_elliptic_curve_j_invariant_fraction((int64_t)1, (int64_t)1, &out, NULL);
        printf("curve_j_invariant_fraction %d", (int)code);
        if (code == 0) {
            show_double(i128_to_double(out.num)); show_double(i128_to_double(out.den));
        }
        printf("\n");
    }
    {
        rm_elliptic_fraction out;
        int32_t code = rm_elliptic_curve_j_invariant_fraction((int64_t)-3, (int64_t)2, &out, NULL);
        printf("curve_j_invariant_fraction:bad %d", (int)code);
        if (code == 0) {
            show_double(i128_to_double(out.num)); show_double(i128_to_double(out.den));
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        int32_t out;
        int32_t code = rm_elliptic_curve_is_on_curve((int64_t)1, (int64_t)1, (uint64_t)23, pt_, &out, NULL);
        printf("curve_is_on_curve %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        int32_t out;
        int32_t code = rm_elliptic_curve_is_on_curve((int64_t)1, (int64_t)1, (uint64_t)15, pt_, &out, NULL);
        printf("curve_is_on_curve:bad %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_neg((int64_t)1, (int64_t)1, (uint64_t)23, pt_, &out, NULL);
        printf("curve_neg %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_neg((int64_t)1, (int64_t)1, (uint64_t)15, pt_, &out, NULL);
        printf("curve_neg:bad %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point p1_ = {0, 3, 10};
        rm_elliptic_point p2_ = {0, 9, 7};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_add((int64_t)1, (int64_t)1, (uint64_t)23, p1_, p2_, &out, NULL);
        printf("curve_add %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point p1_ = {0, 3, 10};
        rm_elliptic_point p2_ = {0, 9, 7};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_add((int64_t)1, (int64_t)1, (uint64_t)15, p1_, p2_, &out, NULL);
        printf("curve_add:bad %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_double((int64_t)1, (int64_t)1, (uint64_t)23, pt_, &out, NULL);
        printf("curve_double %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_double((int64_t)1, (int64_t)1, (uint64_t)15, pt_, &out, NULL);
        printf("curve_double:bad %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_scalar_mul((int64_t)1, (int64_t)1, (uint64_t)23, pt_, (uint64_t)5, &out, NULL);
        printf("curve_scalar_mul %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        rm_elliptic_point pt_ = {0, 3, 10};
        rm_elliptic_point out;
        int32_t code = rm_elliptic_curve_scalar_mul((int64_t)1, (int64_t)1, (uint64_t)15, pt_, (uint64_t)5, &out, NULL);
        printf("curve_scalar_mul:bad %d", (int)code);
        if (code == 0) {
            show_point(out);
        }
        printf("\n");
    }
    {
        uint64_t work[4096];
        uint64_t out;
        int32_t code = rm_elliptic_curve_point_count((int64_t)1, (int64_t)1, (uint64_t)23, work, rm_elliptic_curve_point_count_work_len((uint64_t)23), &out, NULL);
        printf("curve_point_count %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        uint64_t work[4096];
        uint64_t out;
        int32_t code = rm_elliptic_curve_point_count((int64_t)1, (int64_t)1, (uint64_t)15, work, rm_elliptic_curve_point_count_work_len((uint64_t)15), &out, NULL);
        printf("curve_point_count:bad %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        uint64_t out;
        int32_t code = rm_elliptic_curve_point_count_legendre((int64_t)1, (int64_t)1, (uint64_t)23, &out, NULL);
        printf("curve_point_count_legendre %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        uint64_t out;
        int32_t code = rm_elliptic_curve_point_count_legendre((int64_t)1, (int64_t)1, (uint64_t)15, &out, NULL);
        printf("curve_point_count_legendre:bad %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        uint64_t work[4096];
        uint64_t out;
        int32_t code = rm_elliptic_curve_point_count_bsgs((int64_t)1, (int64_t)1, (uint64_t)23, work, rm_elliptic_curve_point_count_work_len((uint64_t)23), &out, NULL);
        printf("curve_point_count_bsgs %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        uint64_t work[4096];
        uint64_t out;
        int32_t code = rm_elliptic_curve_point_count_bsgs((int64_t)1, (int64_t)1, (uint64_t)15, work, rm_elliptic_curve_point_count_work_len((uint64_t)15), &out, NULL);
        printf("curve_point_count_bsgs:bad %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        int64_t out;
        int32_t code = rm_elliptic_frobenius_trace((uint64_t)23, (uint64_t)28, &out, NULL);
        printf("frobenius_trace %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        int64_t out;
        int32_t code = rm_elliptic_frobenius_trace((uint64_t)23, (uint64_t)100, &out, NULL);
        printf("frobenius_trace:bad %d", (int)code);
        if (code == 0) {
            show_double((double)out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_sato_tate_angle((int64_t)3, (uint64_t)23, &out, NULL);
        printf("sato_tate_angle %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_sato_tate_angle((int64_t)100, (uint64_t)23, &out, NULL);
        printf("sato_tate_angle:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_euler_factor((int64_t)3, (uint64_t)23, (int32_t)1, (double)2, &out, NULL);
        printf("euler_factor %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        double out;
        int32_t code = rm_elliptic_euler_factor((int64_t)3, (uint64_t)23, (int32_t)1, (double)NAN, &out, NULL);
        printf("euler_factor:bad %d", (int)code);
        if (code == 0) {
            show_double(out);
        }
        printf("\n");
    }
    {
        printf("curve_point_count_work_len 0");
        show_double((double)rm_elliptic_curve_point_count_work_len((uint64_t)23));
        printf("\n");
    }
    {
        printf("curve_is_prime 0");
        show_double((double)rm_elliptic_curve_is_prime((uint64_t)97));
        printf("\n");
    }
    {
        int64_t ap_[6] = {1, -2, 0, 2, -1, 3};
        uint8_t bad_[6] = {0, 0, 1, 0, 0, 0};
        int64_t out[6];
        size_t i;
        int32_t code = rm_elliptic_l_coefficients(ap_, bad_, 6, out, 6, NULL);
        printf("l_coefficients %d", (int)code);
        if (code == 0) {
            for (i = 0; i < 6; i++) {
                show_double((double)out[i]);
            }
        }
        printf("\n");
    }
    {
        int64_t ap_[6] = {1, -2, 0, 2, -1, 3};
        uint8_t bad_[6] = {0, 0, 2, 0, 0, 0};
        int64_t out[6];
        size_t i;
        int32_t code = rm_elliptic_l_coefficients(ap_, bad_, 6, out, 6, NULL);
        printf("l_coefficients:bad %d", (int)code);
        if (code == 0) {
            for (i = 0; i < 6; i++) {
                show_double((double)out[i]);
            }
        }
        printf("\n");
    }
    {
        int64_t c_[6] = {1, -2, 0, 2, -1, 3};
        rm_elliptic_l_value out;
        int32_t code = rm_elliptic_l_series(c_, 6, (double)3, &out, NULL);
        printf("l_series %d", (int)code);
        if (code == 0) {
            show_double(out.value); show_double(out.tail_bound);
        }
        printf("\n");
    }
    {
        int64_t c_[6] = {1, -2, 0, 2, -1, 3};
        rm_elliptic_l_value out;
        int32_t code = rm_elliptic_l_series(c_, 6, (double)NAN, &out, NULL);
        printf("l_series:bad %d", (int)code);
        if (code == 0) {
            show_double(out.value); show_double(out.tail_bound);
        }
        printf("\n");
    }
    {
        int64_t c_[10] = {1, -2, 0, 2, -1, 3, 1, 0, 1, 2};
        rm_elliptic_l_value out;
        int32_t code = rm_elliptic_l_value_at_1(c_, 10, (uint64_t)11, (int32_t)1, &out, NULL);
        printf("l_value_at_1 %d", (int)code);
        if (code == 0) {
            show_double(out.value); show_double(out.tail_bound);
        }
        printf("\n");
    }
    {
        int64_t c_[10] = {1, -2, 0, 2, -1, 3, 1, 0, 1, 2};
        rm_elliptic_l_value out;
        int32_t code = rm_elliptic_l_value_at_1(c_, 10, (uint64_t)11, (int32_t)2, &out, NULL);
        printf("l_value_at_1:bad %d", (int)code);
        if (code == 0) {
            show_double(out.value); show_double(out.tail_bound);
        }
        printf("\n");
    }
    return 0;
}
