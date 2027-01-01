/* Given native fixture results, replay each registered f64 call through its export. */
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_elliptic.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdlib.h>
#include <errno.h>
int xll_replay(HMODULE module, const char *path);
const char *xll_replay_types(size_t index);
int xll_check_result(HMODULE module, const char *name, const char *types,
                     const double *args, const double *expected, size_t count);
static const char *const fixture_names[] = {
    "ellipk", "ellipe", "nome", "parameter_from_nome",
    "jacobi_sn", "jacobi_cn", "jacobi_dn", "jacobi_am",
    "jacobi_sn_cn_dn", "jacobi_sn_complex", "jacobi_cn_complex", "jacobi_dn_complex",
    "jacobi_sn_cn_dn_complex", "theta1", "theta2", "theta3",
    "theta4", "dedekind_eta", "eisenstein_e4", "eisenstein_e6",
    "modular_discriminant", "klein_j", "weierstrass_g2", "weierstrass_g3",
    "weierstrass_p", "weierstrass_p_prime", "reduce_tau", "automorphy_factor",
    "carlson_rf", "carlson_rd", "carlson_rc", "ellipf",
    "ellipe_incomplete", "carlson_rj", "carlson_rg", "ellippi",
    "ellippi_incomplete", "jacobi_sn_cn_dn_any_m", "jacobi_sn_any_m", "jacobi_cn_any_m",
    "jacobi_dn_any_m", "jacobi_arcsn", "jacobi_arccn", "jacobi_arcdn",
    "jacobi_epsilon", "jacobi_zeta", "eisenstein_e2", "theta1_prime",
    "theta2_prime", "theta3_prime", "theta4_prime", "theta_tau",
    "weierstrass_zeta", "weierstrass_sigma",
};

/* Shape metadata mirrors the ABI, not the registration coverage list. */
#define TYPES_LIMIT "Q$"
#define TYPES_STEPS "Q$"
#define TYPES_VERSION "Q$"
#define TYPES_ONE "QB$"
#define TYPES_TWO "QBB$"
#define TYPES_THREE "QBBB$"
#define TYPES_FOUR "QBBBB$"
#define TYPES_JREAL TYPES_TWO
#define TYPES_CREAL "QQB$"
#define TYPES_JCOMP TYPES_CREAL
#define TYPES_CUNARY "QQ$"
#define TYPES_REDUCE TYPES_CUNARY
#define TYPES_CPAIR "QQQ$"
#define TYPES_THETA TYPES_CPAIR
struct replay_entry { const char *name, *types; unsigned valid; };
static struct replay_entry replay_entries[] = {
#define UDF(name, id, shape, help, units) {#name, TYPES_##shape, 0},
#include "udf_list.h"
#undef UDF
};
const char *xll_replay_types(size_t index) { return replay_entries[index].types; }
static int same_bits(double actual, double expected) {
    uint64_t a = 0; uint64_t b = 0;
    memcpy(&a, &actual, sizeof(a)); memcpy(&b, &expected, sizeof(b)); return a == b;
}
static XLOPER12 *invoke(HMODULE module, const char *name, const char *types, const double *a) {
    FARPROC address = GetProcAddress(module, name);
    static XLOPER12 cells[4]; static XLOPER12 operands[2];
    XLOPER12 *(*one)(double) = NULL; XLOPER12 *(*two)(double, double) = NULL;
    XLOPER12 *(*three)(double, double, double) = NULL;
    XLOPER12 *(*four)(double, double, double, double) = NULL;
    XLOPER12 *(*cu)(const XLOPER12 *) = NULL;
    XLOPER12 *(*cr)(const XLOPER12 *, double) = NULL;
    XLOPER12 *(*cp)(const XLOPER12 *, const XLOPER12 *) = NULL;
    if (address == NULL) { return NULL; }
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = a[i]; }
    for (size_t i = 0; i < 2; ++i) {
        operands[i].xltype = xltypeMulti; operands[i].val.array.lparray = &cells[i * 2];
        operands[i].val.array.rows = 1; operands[i].val.array.columns = 2;
    }
#define CALL(pointer, arguments) memcpy((void *)&(pointer), (const void *)&address, sizeof(pointer)); return pointer arguments
    if (strcmp(types, TYPES_ONE) == 0) { CALL(one, (a[0])); }
    if (strcmp(types, TYPES_TWO) == 0) { CALL(two, (a[0], a[1])); }
    if (strcmp(types, TYPES_THREE) == 0) { CALL(three, (a[0], a[1], a[2])); }
    if (strcmp(types, TYPES_FOUR) == 0) { CALL(four, (a[0], a[1], a[2], a[3])); }
    if (strcmp(types, TYPES_CUNARY) == 0) { CALL(cu, (&operands[0])); }
    if (strcmp(types, TYPES_CREAL) == 0) { CALL(cr, (&operands[0], a[2])); }
    CALL(cp, (&operands[0], &operands[1]));
#undef CALL
}
static int parse_bits(char *text, double *values, size_t *count) {
    const char *part = NULL; char *context = NULL;
    *count = 0;
    if (strcmp(text, "-") == 0) { return 1; }
    for (part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        char *end = NULL; uint64_t bits;
        if (strlen(part) != 16 || strspn(part, "0123456789abcdef") != 16 || *count == 8) { return 0; }
        errno = 0; bits = strtoull(part, &end, 16);
        if (errno != 0 || *end != 0) { return 0; }
        memcpy(&values[(*count)++], &bits, sizeof(bits));
    }
    return *count != 0;
}
static int compare_result(const XLOPER12 *actual, const double *expected, size_t count, unsigned long status) {
    if (actual == NULL) { return 0; }
    if (status != 0) {
        unsigned long kind = status & 255u;
        return count == 0 && actual->xltype == xltypeErr && actual->val.err ==
            (kind == RM_ELLIPTIC_INVALID_INPUT || kind == RM_ELLIPTIC_NO_VALUE ? xlerrNum : xlerrValue);
    }
    if (count == 1) { return actual->xltype == xltypeNum && same_bits(actual->val.num, expected[0]); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)count) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = &actual->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !same_bits(cell->val.num, expected[i])) { return 0; }
    }
    return count != 0;
}
int xll_check_result(HMODULE module, const char *name, const char *types,
                     const double *args, const double *expected, size_t count) {
    return compare_result(invoke(module, name, types, args), expected, count, 0);
}
static int replay_row(HMODULE module, char **field, unsigned *skipped) {
    char *end = NULL;
    char name[96]; double args[8] = {0};
    double expected[8] = {0}; size_t inputs = 0;
    size_t outputs = 0;
    unsigned long number = strtoul(field[2], &end, 10);
    unsigned long status;
    if (*end != 0 || number >= sizeof(fixture_names) / sizeof(fixture_names[0])) { return 0; }
    if (strcmp(field[1], "f32") == 0) { ++*skipped; return 1; }
    if (strcmp(field[1], "f64") != 0) { return 0; }
    for (size_t i = 0; i < sizeof(replay_entries) / sizeof(replay_entries[0]); ++i) {
        struct replay_entry *entry = &replay_entries[i];
        if (strcmp(entry->name, fixture_names[number]) != 0) { continue; }
        status = strtoul(field[6], &end, 10);
        if (*end != 0 || !parse_bits(field[4], args, &inputs) || !parse_bits(field[5], expected, &outputs)) { return 0; }
        (void)snprintf(name, sizeof(name), "xll_%s", entry->name);
        if (!compare_result(invoke(module, name, entry->types, args), expected, outputs, status)) { return 0; }
        if (status == 0) { ++entry->valid; }
        return 1;
    }
    ++*skipped; return 1;
}
static size_t split_fields(char *line, char **fields) {
    char *context = NULL; size_t count = 0;
    char *newline = strpbrk(line, "\r\n");
    if (newline != NULL) { *newline = 0; }
    for (char *part = strtok_s(line, "\t", &context); part != NULL; part = strtok_s(NULL, "\t", &context)) {
        if (count == 8) { return 0; } fields[count++] = part;
    }
    return count;
}
static unsigned replay_coverage(void) {
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof(replay_entries) / sizeof(replay_entries[0]); ++i) {
        /* Metadata has no numerical fixture row; harness.c checks it against the C getters. */
        if (strcmp(replay_entries[i].types, "Q$") != 0 && replay_entries[i].valid == 0) { fprintf(stderr, "No valid replay: rm_elliptic_%s\n", replay_entries[i].name); ++missing; }
    }
    return missing;
}
int xll_replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); char line[2048]; unsigned rows = 0; unsigned skipped = 0; unsigned differences = 0; int ended = 0;
    if (file == NULL) { fprintf(stderr, "Missing results: %s\n", path); return 1; }
    while (fgets(line, sizeof(line), file) != NULL) {
        char *fields[8] = {0}; size_t count;
        if (strncmp(line, "END ", 4) == 0 && !ended) {
            char *end = NULL; unsigned long total = strtoul(line + 4, &end, 10);
            ended = total == rows && strspn(end, "\r\n") == strlen(end); continue;
        }
        count = split_fields(line, fields); ++rows;
        if (ended || count != 8 || strcmp(fields[0], "R") != 0 || !replay_row(module, fields, &skipped)) {
            if (differences++ < 10) { fprintf(stderr, "Replay difference at row %u\n", rows); }
        }
    }
    if (ferror(file) || !ended) { ++differences; }
    (void)fclose(file); differences += replay_coverage();
    printf("XLL replay: %u rows, %u replayed, %u skipped (f32 or unregistered), %u differences\n", rows, rows - skipped, skipped, differences);
    return differences != 0;
}
