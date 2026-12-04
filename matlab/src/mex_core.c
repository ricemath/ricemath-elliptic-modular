/* Stateless, elementwise gateway. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <math.h>
#include "ricemath_elliptic.h"

typedef mxArray *(*Invoke)(const mxArray *const *, int, size_t, const mwSize *);
typedef struct { const char *name; int count; Invoke invoke; } Entry;
static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:ellipticmodular:invalid_input", "%s", reason);
}
static const mxArray *field(const mxArray *a, const char *name) {
    if (!mxIsStruct(a) || mxGetNumberOfElements(a) != 1) { invalid("expected scalar C-field struct"); }
    const mxArray *v = mxGetField(a, 0, name);
    if (v == NULL) { invalid("missing C struct field"); }
    return v;
}
static void shape(const mxArray *a, mwSize *dims, size_t nd, int *narrow) {
    if (mxIsStruct(a)) {
        if (mxGetNumberOfElements(a) != 1) { invalid("expected scalar C-field struct"); }
        for (int k = 0; k < mxGetNumberOfFields(a); ++k) {
            const mxArray *v = mxGetFieldByNumber(a, 0, k);
            if (v == NULL) { invalid("empty C struct field"); }
            shape(v, dims, nd, narrow);
        }
        return;
    }
    if (mxIsSparse(a) || mxIsComplex(a) || !(mxIsDouble(a) || mxIsSingle(a) ||
        mxIsInt64(a) || mxIsUint8(a))) { invalid("expected dense real numeric arrays"); }
    *narrow |= mxIsSingle(a);
    const mwSize *ad = mxGetDimensions(a);
    for (size_t d = 0; d < mxGetNumberOfDimensions(a); ++d) {
        if (d >= nd) { invalid("too many dimensions"); }
        if (dims[d] != ad[d] && dims[d] != 1 && ad[d] != 1) { invalid("incompatible shapes"); }
        if (dims[d] == 1) { dims[d] = ad[d]; }
    }
}
static size_t dimensions(const mxArray *a) {
    size_t nd = mxGetNumberOfDimensions(a);
    if (mxIsStruct(a)) {
        if (mxGetNumberOfElements(a) != 1) { invalid("expected scalar C-field struct"); }
        for (int k = 0; k < mxGetNumberOfFields(a); ++k) {
            const mxArray *v = mxGetFieldByNumber(a, 0, k);
            if (v == NULL) { invalid("empty C struct field"); }
            const size_t n = dimensions(v);
            if (n > nd) { nd = n; }
        }
    }
    return nd;
}
static size_t offset(const mxArray *a, size_t i, size_t nd, const mwSize *dims) {
    size_t index = 0;
    size_t stride = 1;
    const mwSize *ad = mxGetDimensions(a);
    for (size_t d = 0; d < nd; ++d) {
        const size_t coordinate = i % dims[d];
        i /= dims[d];
        if (d < mxGetNumberOfDimensions(a)) {
            if (ad[d] != 1) { index += coordinate * stride; }
            stride *= ad[d];
        }
    }
    return index;
}
static double number(const mxArray *a, size_t i, size_t nd, const mwSize *dims) {
    if (!(mxIsDouble(a) || mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a)) {
        invalid("expected single or double real array");
    }
    const size_t at = offset(a, i, nd, dims);
    return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[at] :
        ((const double *)mxGetData(a))[at];
}
static int64_t integer(const mxArray *a, size_t i, size_t nd, const mwSize *dims) {
    const size_t at = offset(a, i, nd, dims);
    if (mxIsInt64(a)) { return ((const int64_t *)mxGetData(a))[at]; }
    if (mxIsUint8(a)) { return ((const uint8_t *)mxGetData(a))[at]; }
    const double v = number(a, i, nd, dims);
    if (!isfinite(v) || v < -9007199254740991.0 || v > 9007199254740991.0 || trunc(v) != v) {
        invalid("matrix fields must be exact integers");
    }
    return (int64_t)v;
}
static void check(int32_t code, const rm_elliptic_error_detail *detail) {
    if (code != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:ellipticmodular:%s",
                       rm_elliptic_error_kind_name(code));
        mexErrMsgIdAndTxt(identifier, "%s: %s (code %d)", detail->field, detail->reason, (int)code);
    }
}
#include "ricemath_ellipticmodular_mex_table.h"
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("expected function name"); }
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { invalid("command takes no inputs"); }
        if (strcmp(name, "version") == 0) { plhs[0] = mxCreateString(rm_elliptic_version()); }
        else {
            plhs[0] = mxCreateCellMatrix(1, count + 1);
            for (size_t k = 0; k < count; ++k) { mxSetCell(plhs[0], k, mxCreateString(entries[k].name)); }
            mxSetCell(plhs[0], count, mxCreateString("version"));
        }
        return;
    }
    for (size_t k = 0; k < count; ++k) {
        if (strcmp(entries[k].name, name) != 0) { continue; }
        if (nrhs - 1 != entries[k].count) { invalid("wrong argument count"); }
        size_t nd = 2;
        for (int j = 1; j < nrhs; ++j) {
            const size_t n = dimensions(prhs[j]);
            if (n > nd) { nd = n; }
        }
        mwSize *dims = mxCalloc(nd, sizeof(*dims));
        for (size_t d = 0; d < nd; ++d) { dims[d] = 1; }
        int narrow = 0;
        for (int j = 1; j < nrhs; ++j) { shape(prhs[j], dims, nd, &narrow); }
        plhs[0] = entries[k].invoke(prhs + 1, narrow, nd, dims);
        mxFree(dims);
        return;
    }
    invalid("unknown function");
}
