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

/* Point structs are passed by reference from COBOL. */
int32_t rmc_curve_is_on_curve(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt,
    int32_t *out, rm_elliptic_error_detail *detail);
int32_t rmc_curve_neg(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail);
int32_t rmc_curve_double(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail);
int32_t rmc_curve_add(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt, const rm_elliptic_point *other,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail);
int32_t rmc_curve_scalar_mul(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt, uint64_t k,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail);

/* Numbers with an uncertainty (copybook RMELLIPT-U). */
void rmc_note_text(int32_t note, char *field, int32_t size);
/* Call rm_elliptic_<name>_propagate (name space padded, size 32); the identity matrix is used.
 * Returns the status, or -1 for an unknown name. */
int32_t rmc_propagate(const char *name, const double *value, const double *std_dev,
                      double *out_value, double *out_std_dev, int32_t *out_note, double *grad);
/* 1 when got agrees (relative 1e-9) with sqrt(sum (grad[i] * std_dev[i])^2) over n inputs. */
int32_t rmc_std_dev_agrees(const double *got, const double *grad, const double *std_dev,
                           const int32_t *n);

#ifdef __cplusplus
}
#endif

#endif
