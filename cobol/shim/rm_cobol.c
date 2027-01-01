/* Small C helpers for COBOL callers. Written from capi/include/ricemath_elliptic.h only.
 *
 * COBOL cannot pass a C struct by value. The C functions that take a complex number by value
 * therefore get one wrapper each here. A wrapper takes the complex number as a pointer to
 * two doubles (re, im) and calls the C function of the same name with the struct by value.
 * The point helpers likewise take point records by pointer instead of by value.
 * Nothing else is computed here.
 */
#include <math.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_elliptic.h"
#include "rm_cobol.h"
#include "ricemath_elliptic_uncertain.h"

/* Complex input from a pointer to (re, im). */
static rm_elliptic_complex cplx(const double *p) {
  rm_elliptic_complex c;
  c.re = p[0];
  c.im = p[1];
  return c;
}

#define RMC_TAU(NAME)                                                                   \
  int32_t rmc_##NAME(const double *tau, rm_elliptic_complex *out,                       \
                     rm_elliptic_error_detail *detail) {                                \
    return rm_elliptic_##NAME(cplx(tau), out, detail);                                  \
  }

#define RMC_ZQ(NAME)                                                                    \
  int32_t rmc_##NAME(const double *z, const double *q, rm_elliptic_complex *out,        \
                     rm_elliptic_error_detail *detail) {                                \
    return rm_elliptic_##NAME(cplx(z), cplx(q), out, detail);                           \
  }

#define RMC_ZM(NAME)                                                                    \
  int32_t rmc_##NAME(const double *z, const double *m, rm_elliptic_complex *out,        \
                     rm_elliptic_error_detail *detail) {                                \
    return rm_elliptic_##NAME(cplx(z), *m, out, detail);                                \
  }

RMC_TAU(dedekind_eta)
RMC_TAU(eisenstein_e2)
RMC_TAU(eisenstein_e4)
RMC_TAU(eisenstein_e6)
RMC_TAU(modular_discriminant)
RMC_TAU(klein_j)
RMC_TAU(weierstrass_g2)
RMC_TAU(weierstrass_g3)

RMC_ZQ(theta1)
RMC_ZQ(theta2)
RMC_ZQ(theta3)
RMC_ZQ(theta4)
RMC_ZQ(theta1_prime)
RMC_ZQ(theta2_prime)
RMC_ZQ(theta3_prime)
RMC_ZQ(theta4_prime)
RMC_ZQ(weierstrass_p)
RMC_ZQ(weierstrass_p_prime)
RMC_ZQ(weierstrass_zeta)
RMC_ZQ(weierstrass_sigma)

RMC_ZM(jacobi_sn_complex)
RMC_ZM(jacobi_cn_complex)
RMC_ZM(jacobi_dn_complex)

int32_t rmc_jacobi_sn_cn_dn_complex(const double *z, const double *m,
                                    rm_elliptic_sn_cn_dn_complex *out,
                                    rm_elliptic_error_detail *detail) {
  return rm_elliptic_jacobi_sn_cn_dn_complex(cplx(z), *m, out, detail);
}

int32_t rmc_theta_tau(const double *z, const double *tau, rm_elliptic_theta *out,
                      rm_elliptic_error_detail *detail) {
  return rm_elliptic_theta_tau(cplx(z), cplx(tau), out, detail);
}

int32_t rmc_reduce_tau(const double *tau, rm_elliptic_reduced *out,
                       rm_elliptic_error_detail *detail) {
  return rm_elliptic_reduce_tau(cplx(tau), out, detail);
}

int32_t rmc_automorphy_factor(const rm_elliptic_reduced *r, const double *tau,
                              rm_elliptic_complex *out, rm_elliptic_error_detail *detail) {
  return rm_elliptic_automorphy_factor(r, cplx(tau), out, detail);
}

/* Read a number from a null-terminated text with the C rules (nan, inf and exponents work).
 * Returns 0 when the whole text is a number, 1 otherwise. */
int32_t rmc_parse_double(const char *text, double *out) {
  char *end = NULL;
  *out = strtod(text, &end);
  return (end == text || *end != '\0') ? 1 : 0;
}

/* Compare in binary64 (COBOL decimal arithmetic does not): 1 when |got - want| <= k * eps * scale,
 * with |.| the modulus of a complex number; 0 otherwise. */
int32_t rmc_within(const double *got, const double *want, const double *k, const double *eps,
                   const double *scale) {
  double diff = hypot(got[0] - want[0], got[1] - want[1]);
  return diff <= (*k) * (*eps) * (*scale) ? 1 : 0;
}

/* Copy the null-terminated name of an error kind into a COBOL field of size bytes (space padded). */
void rmc_kind_name(int32_t code, char *field, int32_t size) {
  const char *name = rm_elliptic_error_kind_name(code);
  size_t n = name == NULL ? 0 : strlen(name);
  size_t limit = size > 0 ? (size_t)size : 0;
  if (n > limit) {
    n = limit;
  }
  if (n > 0) {
    memcpy(field, name, n);
  }
  if (limit > n) {
    memset(field + n, ' ', limit - n);
  }
}

/* Copy the text of a note into a COBOL field of size bytes (space padded). */
void rmc_note_text(int32_t note, char *field, int32_t size) {
  const char *text = rm_elliptic_note_text(note);
  size_t n = text == NULL ? 0 : strlen(text);
  size_t limit = size > 0 ? (size_t)size : 0;
  if (n > limit) {
    n = limit;
  }
  if (n > 0) {
    memcpy(field, text, n);
  }
  if (limit > n) {
    memset(field + n, ' ', limit - n);
  }
}

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *,
                           int32_t *, double *, rm_elliptic_error_detail *);

static const struct {
  const char *name;
  prop_fn fn;
} PROP_TABLE[] = {
  {"ellipk", rm_elliptic_ellipk_propagate},
  {"ellipe", rm_elliptic_ellipe_propagate},
  {"ellipf", rm_elliptic_ellipf_propagate},
  {"ellipe_incomplete", rm_elliptic_ellipe_incomplete_propagate},
  {"ellippi", rm_elliptic_ellippi_propagate},
  {"ellippi_incomplete", rm_elliptic_ellippi_incomplete_propagate},
  {"carlson_rf", rm_elliptic_carlson_rf_propagate},
  {"carlson_rd", rm_elliptic_carlson_rd_propagate},
  {"carlson_rc", rm_elliptic_carlson_rc_propagate},
  {"carlson_rj", rm_elliptic_carlson_rj_propagate},
  {"carlson_rg", rm_elliptic_carlson_rg_propagate},
  {"nome", rm_elliptic_nome_propagate},
  {"parameter_from_nome", rm_elliptic_parameter_from_nome_propagate},
  {"jacobi_sn", rm_elliptic_jacobi_sn_propagate},
  {"jacobi_cn", rm_elliptic_jacobi_cn_propagate},
  {"jacobi_dn", rm_elliptic_jacobi_dn_propagate},
  {"jacobi_am", rm_elliptic_jacobi_am_propagate},
  {"jacobi_epsilon", rm_elliptic_jacobi_epsilon_propagate},
  {"jacobi_zeta", rm_elliptic_jacobi_zeta_propagate},
  {"jacobi_sn_any_m", rm_elliptic_jacobi_sn_any_m_propagate},
  {"jacobi_cn_any_m", rm_elliptic_jacobi_cn_any_m_propagate},
  {"jacobi_dn_any_m", rm_elliptic_jacobi_dn_any_m_propagate},
  {"jacobi_arcsn", rm_elliptic_jacobi_arcsn_propagate},
  {"jacobi_arccn", rm_elliptic_jacobi_arccn_propagate},
  {"jacobi_arcdn", rm_elliptic_jacobi_arcdn_propagate},
};

int32_t rmc_propagate(const char *name, const double *value, const double *std_dev,
                      double *out_value, double *out_std_dev, int32_t *out_note, double *grad) {
  size_t len = 0;
  size_t i;
  while (len < 32 && name[len] != ' ' && name[len] != '\0') {
    len++;
  }
  for (i = 0; i < sizeof PROP_TABLE / sizeof PROP_TABLE[0]; i++) {
    if (strlen(PROP_TABLE[i].name) == len && strncmp(PROP_TABLE[i].name, name, len) == 0) {
      return PROP_TABLE[i].fn(value, std_dev, NULL, out_value, out_std_dev, out_note, grad, NULL);
    }
  }
  return -1;
}

int32_t rmc_std_dev_agrees(const double *got, const double *grad, const double *std_dev,
                           const int32_t *n) {
  double sum = 0.0;
  double want;
  int32_t i;
  for (i = 0; i < *n; i++) {
    sum += (grad[i] * std_dev[i]) * (grad[i] * std_dev[i]);
  }
  want = sqrt(sum);
  return fabs(*got - want) <= 1e-9 * want ? 1 : 0;
}

/* Point input records use the same pointer adaptation as complex inputs. */
int32_t rmc_curve_is_on_curve(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt,
    int32_t *out, rm_elliptic_error_detail *detail) {
  return rm_elliptic_curve_is_on_curve(a, b, p, *pt, out, detail);
}

int32_t rmc_curve_neg(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail) {
  return rm_elliptic_curve_neg(a, b, p, *pt, out, detail);
}

int32_t rmc_curve_double(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail) {
  return rm_elliptic_curve_double(a, b, p, *pt, out, detail);
}

int32_t rmc_curve_add(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt, const rm_elliptic_point *other,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail) {
  return rm_elliptic_curve_add(a, b, p, *pt, *other, out, detail);
}

int32_t rmc_curve_scalar_mul(int64_t a, int64_t b, uint64_t p, const rm_elliptic_point *pt, uint64_t k,
    rm_elliptic_point *out, rm_elliptic_error_detail *detail) {
  return rm_elliptic_curve_scalar_mul(a, b, p, *pt, k, out, detail);
}
