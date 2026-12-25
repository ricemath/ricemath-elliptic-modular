/* C99 test of the uncertain calls: reference replay (_u and _propagate), NULL pointers,
 * near_limit, corner, jump, errors and 4 threads. Run from the repository root:
 * calls <path of tests/data/uncertain_reference.tsv> */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_elliptic_uncertain.h"

static int failures = 0;
static void check_at(int ok, const char *what, int line) {
  if (!ok) {
    printf("FAIL %s:%d %s\n", __FILE__, line, what);
    failures++;
  }
}
#define CHECK(cond, what) check_at((cond) ? 1 : 0, (what), __LINE__)

typedef void (*any_fn)(void);
typedef any_fn plain_fn;
typedef any_fn u_fn;
typedef int32_t (*p1_fn)(double, double *, rm_elliptic_error_detail *);
typedef int32_t (*p2_fn)(double, double, double *, rm_elliptic_error_detail *);
typedef int32_t (*p3_fn)(double, double, double, double *, rm_elliptic_error_detail *);
typedef int32_t (*p4_fn)(double, double, double, double, double *, rm_elliptic_error_detail *);
typedef int32_t (*u1_fn)(rm_measured, rm_measured_out *, rm_elliptic_error_detail *);
typedef int32_t (*u2_fn)(rm_measured, rm_measured, rm_measured_out *, rm_elliptic_error_detail *);
typedef int32_t (*u3_fn)(rm_measured, rm_measured, rm_measured, rm_measured_out *,
                         rm_elliptic_error_detail *);
typedef int32_t (*u4_fn)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *,
                         rm_elliptic_error_detail *);
typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *,
                           int32_t *, double *, rm_elliptic_error_detail *);

typedef struct { const char *name; int n; plain_fn plain; u_fn u; prop_fn prop; } entry;

#define E(name, n) { #name, n, (plain_fn)rm_elliptic_##name, (u_fn)rm_elliptic_##name##_u, \
                     rm_elliptic_##name##_propagate }
static const entry table[] = {
  E(ellipk, 1), E(ellipe, 1), E(ellipf, 2), E(ellipe_incomplete, 2), E(ellippi, 2),
  E(ellippi_incomplete, 3), E(carlson_rf, 3), E(carlson_rd, 3), E(carlson_rc, 2),
  E(carlson_rj, 4), E(carlson_rg, 3), E(nome, 1), E(parameter_from_nome, 1)
};
#define TABLE_N (sizeof table / sizeof table[0])

static const double SD[4] = { 0.002, 0.004, 0.006, 0.008 };

/* Calls the _u form with n inputs; the C variadic-free way is one switch on n. */
static int32_t call_u(const entry *e, const double *v, const double *s, rm_measured_out *o) {
  rm_measured a[4] = { { 0.0, 0.0 }, { 0.0, 0.0 }, { 0.0, 0.0 }, { 0.0, 0.0 } };
  int i;
  for (i = 0; i < e->n; i++) {
    a[i].value = v[i];
    a[i].std_dev = s[i];
  }
  switch (e->n) {
    case 1: return ((u1_fn)e->u)(a[0], o, NULL);
    case 2: return ((u2_fn)e->u)(a[0], a[1], o, NULL);
    case 3: return ((u3_fn)e->u)(a[0], a[1], a[2], o, NULL);
    default: return ((u4_fn)e->u)(a[0], a[1], a[2], a[3], o, NULL);
  }
}

static int32_t call_plain(const entry *e, const double *v, double *out) {
  switch (e->n) {
    case 1: return ((p1_fn)e->plain)(v[0], out, NULL);
    case 2: return ((p2_fn)e->plain)(v[0], v[1], out, NULL);
    case 3: return ((p3_fn)e->plain)(v[0], v[1], v[2], out, NULL);
    default: return ((p4_fn)e->plain)(v[0], v[1], v[2], v[3], out, NULL);
  }
}

static int same_bits(double a, double b) {
  uint64_t x = 0;
  uint64_t y = 0;
  memcpy(&x, &a, sizeof x);
  memcpy(&y, &b, sizeof y);
  return x == y;
}

static int parse(const char *s, double *x) {
  char *end = NULL;
  if (strcmp(s, "-") == 0) {
    return 0;
  }
  *x = strtod(s, &end);
  return *end == 0;
}

static const entry *find_entry(const char *name) {
  size_t t;
  for (t = 0; t < TABLE_N; t++) {
    if (strcmp(table[t].name, name) == 0) {
      return &table[t];
    }
  }
  return NULL;
}

/* Splits a tab separated row into at most 9 fields; returns the field count. */
static int split_row(char *line, char **c) {
  int k = 0;
  char *nl = strchr(line, '\n');
  char *tok;
  if (nl != NULL) {
    *nl = 0;
  }
  tok = strtok(line, "\t");
  while (tok != NULL && k < 9) {
    c[k] = tok;
    k++;
    tok = strtok(NULL, "\t");
  }
  return k;
}

static void replay_row(char **c) {
  const entry *e = find_entry(c[0]);
  int i;
  int n = 0;
  double v[4] = { 0.0, 0.0, 0.0, 0.0 };
  double g[4] = { 0.0, 0.0, 0.0, 0.0 };
  double want = 0.0;
  double pv = 0.0;
  double pu = 0.0;
  double ps = 0.0;
  double grad[4] = { 0.0, 0.0, 0.0, 0.0 };
  int32_t note = 0;
  rm_measured_out o = { 0.0, 0.0, 0 };
  if (e == NULL) {
    printf("FAIL unknown %s\n", c[0]);
    failures++;
    return;
  }
  while (n < 4 && parse(c[1 + n], &v[n])) {
    n++;
  }
  for (i = 0; i < n; i++) {
    CHECK(parse(c[5 + i], &g[i]), "gradient");
    want += g[i] * SD[i] * g[i] * SD[i];
  }
  want = sqrt(want);
  CHECK(n == e->n, "input count");
  CHECK(call_plain(e, v, &pv) == 0, "plain status");
  CHECK(call_u(e, v, SD, &o) == 0, "_u status");
  CHECK(e->prop(v, SD, NULL, &pu, &ps, &note, grad, NULL) == 0, "_propagate status");
  CHECK(same_bits(o.value, pv), "_u value is the plain value");
  CHECK(same_bits(pu, pv), "_propagate value is the plain value");
  CHECK(same_bits(o.std_dev, ps), "_u and _propagate agree on std_dev");
  CHECK(o.note == note, "_u and _propagate agree on note");
  CHECK(fabs(o.std_dev - want) <= 1e-9 * want, "std_dev agrees with the reference");
}

static void replay(const char *path) {
  FILE *f = fopen(path, "r");
  char line[1024];
  int rows = 0;
  if (f == NULL) {
    printf("FAIL cannot open %s\n", path);
    failures++;
    return;
  }
  while (fgets(line, (int)sizeof line, f) != NULL) {
    char *c[9] = { NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL };
    if (line[0] == '#' || line[0] == '\n') {
      continue;
    }
    if (split_row(line, c) != 9) {
      CHECK(0, "row has 9 fields");
      continue;
    }
    if (strncmp(c[0], "jacobi_", 7) == 0) {
      continue;
    }
    replay_row(c);
    rows++;
  }
  (void)fclose(f);
  CHECK(rows >= 40, "at least 40 reference rows");
}

static void null_pointers(void) {
  rm_measured_out o = { 0.0, 0.0, 0 };
  const double v[1] = { 0.5 };
  const double s[1] = { 0.0 };
  double ov = 0.0;
  double os = 0.0;
  int32_t note = 0;
  /* each pointer argument of _u and of _propagate */
  CHECK(rm_elliptic_ellipk_u(((rm_measured){ 0.5, 0.0 }), NULL, NULL) != 0, "_u NULL out is an error");
  CHECK(rm_elliptic_ellipk_propagate(NULL, s, NULL, &ov, &os, &note, NULL, NULL) != 0, "NULL value");
  CHECK(rm_elliptic_ellipk_propagate(v, NULL, NULL, &ov, &os, &note, NULL, NULL) != 0, "NULL std_dev");
  CHECK(rm_elliptic_ellipk_propagate(v, s, NULL, NULL, &os, &note, NULL, NULL) != 0, "NULL out_value");
  CHECK(rm_elliptic_ellipk_propagate(v, s, NULL, &ov, NULL, &note, NULL, NULL) != 0, "NULL out_std_dev");
  CHECK(rm_elliptic_ellipk_propagate(v, s, NULL, &ov, &os, NULL, NULL, NULL) != 0, "NULL out_note");
  /* corr, out_grad and detail may be NULL */
  CHECK(rm_elliptic_ellipk_propagate(v, s, NULL, &ov, &os, &note, NULL, NULL) == 0,
        "NULL corr, out_grad and detail are allowed");
  CHECK(rm_elliptic_ellipk_u(((rm_measured){ 0.5, 0.0 }), &o, NULL) == 0, "_u accepts NULL detail");
}

static void near_limit_case(void) {
  rm_measured_out o = { 0.0, 0.0, -1 };
  int32_t code;
  /* near_limit: m + 2 std_dev above 1 */
  code = rm_elliptic_ellipk_u(((rm_measured){ 0.99, 0.01 }), &o, NULL);
  CHECK(code == 0, "near_limit status is 0");
  CHECK(o.note == RM_ELLIPTIC_NOTE_NEAR_LIMIT + 256, "near_limit note names input 0");
  CHECK(isfinite(o.value) && o.std_dev > 0.0, "near_limit value is valid");
  CHECK(strlen(rm_elliptic_note_text(o.note)) > 0, "note text");
  code = rm_elliptic_ellipk_u(((rm_measured){ 0.2, 0.01 }), &o, NULL);
  CHECK(code == 0 && o.note == 0, "no warning inside the range");
}

static void corner_case(void) {
  rm_measured_out o = { 0.0, 0.0, 0 };
  const double v[2] = { 0.7, 0.0 };
  const double s[2] = { 0.01, 0.01 };
  double val = 0.0;
  double sd = 0.0;
  double g[2] = { 0.0, 0.0 };
  int32_t note = 0;
  int32_t code;
  /* corner: jacobi_sn_any_m at m = 0 */
  code = rm_elliptic_jacobi_sn_any_m_u(((rm_measured){ 0.7, 0.01 }), ((rm_measured){ 0.0, 0.01 }), &o, NULL);
  CHECK(code == 0 && o.note == RM_ELLIPTIC_NOTE_NEAR_LIMIT + 256 * 2, "corner is near_limit on m");
  CHECK(isfinite(o.value) && isfinite(o.std_dev), "corner values are valid");
  code = rm_elliptic_jacobi_sn_any_m_propagate(v, s, NULL, &val, &sd, &note, g, NULL);
  CHECK(code == 0 && note == o.note, "corner _propagate note");
  CHECK(same_bits(sd, o.std_dev), "corner std_dev equal in both forms");
  CHECK(fabs(sd - sqrt(g[0] * g[0] * 1e-4 + g[1] * g[1] * 1e-4)) <= 1e-9 * sd, "corner gradient scale");
}

static void jump_case(void) {
  rm_measured_out o = { -123.0, -123.0, -123 };
  rm_elliptic_sn_cn_dn_measured t;
  int32_t code;
  /* jump: zeta at m = 1 has an infinite slope in m, so no output has an uncertain value */
  code = rm_elliptic_jacobi_zeta_u(((rm_measured){ 0.5, 0.0 }), ((rm_measured){ 1.0, 0.01 }), &o, NULL);
  CHECK((code & 255) == RM_ELLIPTIC_UNAVAILABLE, "jump gives unavailable");
  CHECK(o.value == -123.0 && o.std_dev == -123.0 && o.note == -123, "jump writes no output");
  /* other outputs at the same point stay available */
  code = rm_elliptic_jacobi_sn_cn_dn_u(((rm_measured){ 0.5, 0.01 }), ((rm_measured){ 1.0, 0.01 }), &t, NULL);
  CHECK(code == 0, "sn_cn_dn status 0");
  CHECK(isfinite(t.sn.value) && isfinite(t.cn.value) && isfinite(t.dn.value), "sn_cn_dn values");
}

static void bad_std_dev_case(double bad) {
  rm_measured_out o = { -123.0, -123.0, -123 };
  double ov = 7.0;
  double os = 7.0;
  const double v[1] = { 0.5 };
  double s[1] = { 0.0 };
  int32_t note = 7;
  int32_t code;
  s[0] = bad;
  code = rm_elliptic_ellipk_u(((rm_measured){ 0.5, bad }), &o, NULL);
  CHECK((code & 255) == RM_ELLIPTIC_BAD_STD_DEV, "bad_std_dev from _u");
  CHECK(o.value == -123.0 && o.std_dev == -123.0 && o.note == -123, "error writes no output (_u)");
  code = rm_elliptic_ellipk_propagate(v, s, NULL, &ov, &os, &note, NULL, NULL);
  CHECK((code & 255) == RM_ELLIPTIC_BAD_STD_DEV, "bad_std_dev from _propagate");
  CHECK(ov == 7.0 && os == 7.0 && note == 7, "error writes no output (_propagate)");
}

static void errors(void) {
  static const double bad[3] = { -0.1, INFINITY, NAN };
  rm_measured_out o = { -123.0, -123.0, -123 };
  double plain = 0.0;
  int32_t want;
  int32_t code;
  int i;
  for (i = 0; i < 3; i++) {
    bad_std_dev_case(bad[i]);
  }
  /* nominal outside the range: the plain error, nothing written */
  want = rm_elliptic_jacobi_sn(0.3, 1.5, &plain, NULL);
  code = rm_elliptic_jacobi_sn_u(((rm_measured){ 0.3, 0.0 }), ((rm_measured){ 1.5, 0.1 }), &o, NULL);
  CHECK(want != 0 && code == want, "plain error from _u");
  CHECK(o.value == -123.0 && o.note == -123, "plain error writes no output");
}

#define THREADS 4
#define ROUNDS 200
typedef struct { double value[ROUNDS], std_dev[ROUNDS]; int32_t note[ROUNDS], code[ROUNDS]; } results;

static void *worker(void *arg) {
  results *r = arg;
  int k;
  for (k = 0; k < ROUNDS; k++) {
    rm_measured_out o = { 0.0, 0.0, 0 };
    double x = 0.01 + 0.98 * k / ROUNDS;
    r->code[k] = rm_elliptic_ellipf_u(((rm_measured){ 0.3 + x, 0.002 }), ((rm_measured){ x, 0.003 }), &o, NULL);
    r->value[k] = o.value;
    r->std_dev[k] = o.std_dev;
    r->note[k] = o.note;
  }
  return NULL;
}

static int same_result(const results *a, const results *b, int k) {
  return a->code[k] == b->code[k] && a->note[k] == b->note[k] &&
         same_bits(a->value[k], b->value[k]) && same_bits(a->std_dev[k], b->std_dev[k]);
}

static void threads(void) {
  static results one;
  static results many[THREADS];
  pthread_t id[THREADS];
  int i;
  int k;
  worker(&one);
  for (i = 0; i < THREADS; i++) {
    CHECK(pthread_create(&id[i], NULL, worker, &many[i]) == 0, "thread start");
  }
  for (i = 0; i < THREADS; i++) {
    (void)pthread_join(id[i], NULL);
  }
  for (i = 0; i < THREADS; i++) {
    for (k = 0; k < ROUNDS; k++) {
      CHECK(same_result(&many[i], &one, k), "thread result equals the single-thread result");
    }
  }
}

int main(int argc, char **argv) {
  replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
  null_pointers();
  near_limit_case();
  corner_case();
  jump_case();
  errors();
  threads();
  if (failures != 0) {
    printf("%d failures\n", failures);
    return 1;
  }
  printf("uncertain C calls ok\n");
  return 0;
}
