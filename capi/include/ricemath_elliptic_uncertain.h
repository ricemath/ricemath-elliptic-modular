/* Optional header: numbers with an uncertainty. The plain header does not change. */
#ifndef RICEMATH_ELLIPTIC_UNCERTAIN_H
#define RICEMATH_ELLIPTIC_UNCERTAIN_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_elliptic.h"
/*
 * The layout of the four types below is frozen. Each type is guarded, because
 * every ricemath library defines the same types: one value can go to two
 * libraries, and two headers in one program do not clash.
 * rm_measured is an input. rm_measured_out is an output. After each call, read note.
 * note: 0 nothing to report; otherwise kind + 256 * (input position + 1)
 * (zero-based input position plus one). Kind 1 near_limit: the result is
 * valid. Kind 2 unavailable: value and std_dev are NaN.
 */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#ifndef RM_ELLIPTIC_SN_CN_DN_MEASURED_DEFINED
#define RM_ELLIPTIC_SN_CN_DN_MEASURED_DEFINED
typedef struct { rm_measured_out sn, cn, dn; } rm_elliptic_sn_cn_dn_measured;
typedef struct { rm_measured_out_f32 sn, cn, dn; } rm_elliptic_sn_cn_dn_measured_f32;
#endif
#define RM_ELLIPTIC_NOTE_NEAR_LIMIT 1
#define RM_ELLIPTIC_NOTE_UNAVAILABLE 2
#define RM_ELLIPTIC_BAD_STD_DEV 8
#define RM_ELLIPTIC_BAD_CORRELATION 9
#define RM_ELLIPTIC_UNAVAILABLE 10
#ifdef __cplusplus
extern "C" {
#endif
const char *rm_elliptic_note_text(int32_t note);
/*
 * Uncertain calls. New error kinds: bad_std_dev (8), bad_correlation (9),
 * unavailable (10: no output has an uncertain value). A std_dev that is negative,
 * infinite or NaN gives bad_std_dev with field "std_dev". An error writes no output.
 * Warnings and unavailable outputs are in note; the status stays 0.
 */
/* K(m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_ellipk_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipk_u(rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipk_f32_u(rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* E(m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_ellipe_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipe_u(rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipe_f32_u(rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* The elliptic nome with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_nome_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_nome_u(rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_nome_f32_u(rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* The parameter of a nome with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_parameter_from_nome_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_parameter_from_nome_u(rm_measured q, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_parameter_from_nome_f32_u(rm_measured_f32 q, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi sn(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_sn_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi cn(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_cn_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_cn_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_cn_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi dn(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_dn_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_dn_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_dn_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi am(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_am_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_am_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_am_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi (sn, cn, dn)(u | m) with standard deviations. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_sn_cn_dn_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_cn_dn_u(rm_measured u, rm_measured m, rm_elliptic_sn_cn_dn_measured *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_cn_dn_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_elliptic_sn_cn_dn_measured_f32 *out, rm_elliptic_error_detail *detail);
/* Carlson RF(x, y, z) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_carlson_rf_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rf_u(rm_measured x, rm_measured y, rm_measured z, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rf_f32_u(rm_measured_f32 x, rm_measured_f32 y, rm_measured_f32 z, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Carlson RD(x, y, z) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_carlson_rd_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rd_u(rm_measured x, rm_measured y, rm_measured z, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rd_f32_u(rm_measured_f32 x, rm_measured_f32 y, rm_measured_f32 z, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Carlson RC(x, y) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_carlson_rc_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rc_u(rm_measured x, rm_measured y, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rc_f32_u(rm_measured_f32 x, rm_measured_f32 y, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* F(phi | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_ellipf_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipf_u(rm_measured phi, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipf_f32_u(rm_measured_f32 phi, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* E(phi | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_ellipe_incomplete_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipe_incomplete_u(rm_measured phi, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellipe_incomplete_f32_u(rm_measured_f32 phi, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Carlson RJ(x, y, z, p) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_carlson_rj_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rj_u(rm_measured x, rm_measured y, rm_measured z, rm_measured p, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rj_f32_u(rm_measured_f32 x, rm_measured_f32 y, rm_measured_f32 z, rm_measured_f32 p, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Carlson RG(x, y, z) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_carlson_rg_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rg_u(rm_measured x, rm_measured y, rm_measured z, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_carlson_rg_f32_u(rm_measured_f32 x, rm_measured_f32 y, rm_measured_f32 z, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Pi(n | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_ellippi_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellippi_u(rm_measured n, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellippi_f32_u(rm_measured_f32 n, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Pi(n; phi | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_ellippi_incomplete_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellippi_incomplete_u(rm_measured n, rm_measured phi, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_ellippi_incomplete_f32_u(rm_measured_f32 n, rm_measured_f32 phi, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi (sn, cn, dn) for every finite m, with standard deviations. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_sn_cn_dn_any_m_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_cn_dn_any_m_u(rm_measured u, rm_measured m, rm_elliptic_sn_cn_dn_measured *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_cn_dn_any_m_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_elliptic_sn_cn_dn_measured_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi sn for every finite m, with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_sn_any_m_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_any_m_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_sn_any_m_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi cn for every finite m, with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_cn_any_m_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_cn_any_m_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_cn_any_m_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi dn for every finite m, with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_dn_any_m_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_dn_any_m_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_dn_any_m_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Inverse Jacobi sn with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_arcsn_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_arcsn_u(rm_measured x, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_arcsn_f32_u(rm_measured_f32 x, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Inverse Jacobi cn with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_arccn_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_arccn_u(rm_measured x, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_arccn_f32_u(rm_measured_f32 x, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Inverse Jacobi dn with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_arcdn_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_arcdn_u(rm_measured x, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_arcdn_f32_u(rm_measured_f32 x, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi epsilon with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_epsilon_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_epsilon_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_epsilon_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
/* Jacobi zeta with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL. */
int32_t rm_elliptic_jacobi_zeta_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_zeta_u(rm_measured u, rm_measured m, rm_measured_out *out, rm_elliptic_error_detail *detail);
int32_t rm_elliptic_jacobi_zeta_f32_u(rm_measured_f32 u, rm_measured_f32 m, rm_measured_out_f32 *out, rm_elliptic_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
