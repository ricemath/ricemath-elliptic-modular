/* Prototypes of the C helpers for COBOL callers (see rm_cobol.c). */
#ifndef RM_COBOL_H
#define RM_COBOL_H

#include "ricemath_elliptic.h"

#ifdef __cplusplus
extern "C" {
#endif

int32_t rmc_dedekind_eta(const double *tau, rm_elliptic_complex *out,
                      rm_elliptic_error_detail *detail);
int32_t rmc_eisenstein_e2(const double *tau, rm_elliptic_complex *out,
                       rm_elliptic_error_detail *detail);
int32_t rmc_eisenstein_e4(const double *tau, rm_elliptic_complex *out,
                       rm_elliptic_error_detail *detail);
int32_t rmc_eisenstein_e6(const double *tau, rm_elliptic_complex *out,
                       rm_elliptic_error_detail *detail);
int32_t rmc_modular_discriminant(const double *tau, rm_elliptic_complex *out,
                              rm_elliptic_error_detail *detail);
int32_t rmc_klein_j(const double *tau, rm_elliptic_complex *out,
                 rm_elliptic_error_detail *detail);
int32_t rmc_weierstrass_g2(const double *tau, rm_elliptic_complex *out,
                        rm_elliptic_error_detail *detail);
int32_t rmc_weierstrass_g3(const double *tau, rm_elliptic_complex *out,
                        rm_elliptic_error_detail *detail);
int32_t rmc_theta1(const double *z, const double *q, rm_elliptic_complex *out,
                rm_elliptic_error_detail *detail);
int32_t rmc_theta2(const double *z, const double *q, rm_elliptic_complex *out,
                rm_elliptic_error_detail *detail);
int32_t rmc_theta3(const double *z, const double *q, rm_elliptic_complex *out,
                rm_elliptic_error_detail *detail);
int32_t rmc_theta4(const double *z, const double *q, rm_elliptic_complex *out,
                rm_elliptic_error_detail *detail);
int32_t rmc_theta1_prime(const double *z, const double *q, rm_elliptic_complex *out,
                      rm_elliptic_error_detail *detail);
int32_t rmc_theta2_prime(const double *z, const double *q, rm_elliptic_complex *out,
                      rm_elliptic_error_detail *detail);
int32_t rmc_theta3_prime(const double *z, const double *q, rm_elliptic_complex *out,
                      rm_elliptic_error_detail *detail);
int32_t rmc_theta4_prime(const double *z, const double *q, rm_elliptic_complex *out,
                      rm_elliptic_error_detail *detail);
int32_t rmc_weierstrass_p(const double *z, const double *q, rm_elliptic_complex *out,
                       rm_elliptic_error_detail *detail);
int32_t rmc_weierstrass_p_prime(const double *z, const double *q, rm_elliptic_complex *out,
                             rm_elliptic_error_detail *detail);
int32_t rmc_weierstrass_zeta(const double *z, const double *q, rm_elliptic_complex *out,
                          rm_elliptic_error_detail *detail);
int32_t rmc_weierstrass_sigma(const double *z, const double *q, rm_elliptic_complex *out,
                           rm_elliptic_error_detail *detail);
int32_t rmc_jacobi_sn_complex(const double *z, const double *m, rm_elliptic_complex *out,
                           rm_elliptic_error_detail *detail);
int32_t rmc_jacobi_cn_complex(const double *z, const double *m, rm_elliptic_complex *out,
                           rm_elliptic_error_detail *detail);
int32_t rmc_jacobi_dn_complex(const double *z, const double *m, rm_elliptic_complex *out,
                           rm_elliptic_error_detail *detail);
int32_t rmc_jacobi_sn_cn_dn_complex(const double *z, const double *m,
                                    rm_elliptic_sn_cn_dn_complex *out,
                                    rm_elliptic_error_detail *detail);
int32_t rmc_theta_tau(const double *z, const double *tau, rm_elliptic_theta *out,
                      rm_elliptic_error_detail *detail);
int32_t rmc_reduce_tau(const double *tau, rm_elliptic_reduced *out,
                       rm_elliptic_error_detail *detail);
int32_t rmc_automorphy_factor(const rm_elliptic_reduced *r, const double *tau,
                              rm_elliptic_complex *out, rm_elliptic_error_detail *detail);
int32_t rmc_parse_double(const char *text, double *out);
int32_t rmc_within(const double *got, const double *want, const double *k, const double *eps,
                   const double *scale);
void rmc_kind_name(int32_t code, char *field, int32_t size);

#ifdef __cplusplus
}
#endif

#endif
