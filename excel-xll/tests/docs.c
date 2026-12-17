/* Given the guide, exported UDF results and registered ids must match its text. */
#include <stddef.h>
#include "xll_abi.h"
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "docs.h"

static const char *const doc_ids[] = {
#define UDF(name, id, shape, help, units) "| `ELLIPTIC." #id "` |",
#include "udf_list.h"
#undef UDF
};

static int doc_example(HMODULE module, char lines[4][160]) {
    XLOPER12 *(*one)(double) = NULL;
    XLOPER12 *(*two)(double, double) = NULL;
    const XLOPER12 *value;
    FARPROC address = GetProcAddress(module, "xll_ellipk");
    memcpy((void *)&one, (const void *)&address, sizeof(one));
    if (one == NULL) { return 0; }
    value = one(0.5);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[0], 160, "ELLIPTIC.ELLIPK(0.5) = %.12g", value->val.num);
    value = one(2);
    if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], 160, "ELLIPTIC.ELLIPK(2) = #NUM!");
    address = GetProcAddress(module, "xll_jacobi_sn");
    memcpy((void *)&two, (const void *)&address, sizeof(two));
    if (two == NULL) { return 0; }
    value = two(0.3, 0.5);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[1], 160, "ELLIPTIC.JACOBI_SN(0.3,0.5) = %.12g", value->val.num);
    address = GetProcAddress(module, "xll_nome");
    memcpy((void *)&one, (const void *)&address, sizeof(one));
    if (one == NULL) { return 0; }
    value = one(0.5);
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    (void)snprintf(lines[2], 160, "ELLIPTIC.NOME(0.5) = %.12g", value->val.num);
    for (size_t i = 0; i < 4; ++i) { puts(lines[i]); }
    return 1;
}

static int doc_line(FILE *file, char *line, size_t size, size_t *number) {
    if (fgets(line, (int)size, file) == NULL) { return 0; }
    ++*number;
    char *const end = strpbrk(line, "\r\n");
    if (end != NULL) { *end = '\0'; }
    return 1;
}

static int doc_output(FILE *file, size_t *number, const char *const expected[4]) {
    char line[2048] = {0};
    for (size_t i = 0; i < 6; ++i) {
        const char *want = "```";
        if (i == 0) { want = "```text"; }
        else if (i < 5) { want = expected[i - 1]; }
        if (!doc_line(file, line, sizeof(line), number) || strcmp(line, want) != 0) {
            fprintf(stderr, "XLL docs line %llu: expected [%s], found [%s]\n",
                    (unsigned long long)*number, want, line);
            return 0;
        }
    }
    return 1;
}

int xll_docs(HMODULE module, const char *path) {
    char output[4][160];
    const char *const expected[] = {output[0], output[1], output[2], output[3]};
    char line[2048];
    unsigned found[sizeof(doc_ids) / sizeof(doc_ids[0])] = {0};
    size_t number = 0;
    unsigned blocks = 0;
    int ok = 1;
    FILE *file;
    if (!doc_example(module, output)) { fputs("XLL docs: example UDF failed\n", stderr); return 0; }
    file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "XLL docs: cannot open %s\n", path); return 0; }
    while (doc_line(file, line, sizeof(line), &number)) {
        for (size_t i = 0; i < sizeof(doc_ids) / sizeof(doc_ids[0]); ++i) {
            if (strncmp(line, doc_ids[i], strlen(doc_ids[i])) == 0) { ++found[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (!doc_output(file, &number, expected)) { ok = 0; break; }
        }
    }
    if (ferror(file) != 0) { ok = 0; }
    if (fclose(file) != 0) { ok = 0; }
    for (size_t i = 0; i < sizeof(doc_ids) / sizeof(doc_ids[0]); ++i) {
        if (found[i] != 1) {
            fprintf(stderr, "XLL docs: expected one function row for %s; found %u\n", doc_ids[i], found[i]);
            ok = 0;
        }
    }
    if (blocks != 1) { fputs("XLL docs: expected one example block\n", stderr); ok = 0; }
    return ok;
}
