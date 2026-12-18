/* Small C helpers for COBOL callers. Written from capi/include/ricemath_elliptic.h only.
 *
 * COBOL cannot pass a C struct by value. The C functions that take a complex number by value
 * therefore get one wrapper each here. A wrapper takes the complex number as a pointer to
 * two doubles (re, im) and calls the C function of the same name with the struct by value.
 * Nothing else is computed here.
 */
#include <math.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_elliptic.h"
#include "rm_cobol.h"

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
