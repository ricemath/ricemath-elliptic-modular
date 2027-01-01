/* Stateless, elementwise gateway. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <math.h>
#include "ricemath_elliptic.h"

typedef mxArray *(*Invoke)(const mxArray *const *, int, mwSize, const mwSize *);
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
static void shape(const mxArray *a, mwSize *dims, int *narrow) {
    if (mxIsStruct(a)) {
        if (mxGetNumberOfElements(a) != 1) { invalid("expected scalar C-field struct"); }
        for (int k = 0; k < mxGetNumberOfFields(a); ++k) {
            const mxArray *v = mxGetFieldByNumber(a, 0, k);
            if (v == NULL) { invalid("empty C struct field"); }
            shape(v, dims, narrow);
        }
        return;
    }
    if (mxIsSparse(a) || mxIsComplex(a) || !(mxIsDouble(a) || mxIsSingle(a) ||
        mxIsInt64(a) || mxIsInt32(a) || mxIsUint64(a) || mxIsUint8(a))) { invalid("expected dense real numeric arrays"); }
    *narrow |= mxIsSingle(a);
    const mwSize *ad = mxGetDimensions(a);
    for (mwSize d = 0; d < mxGetNumberOfDimensions(a); ++d) {
        if (dims[d] != ad[d] && dims[d] != 1 && ad[d] != 1) { invalid("incompatible shapes"); }
        if (dims[d] == 1) { dims[d] = ad[d]; }
    }
}
static mwSize dimensions(const mxArray *a) {
    mwSize nd = mxGetNumberOfDimensions(a);
    if (mxIsStruct(a)) {
        if (mxGetNumberOfElements(a) != 1) { invalid("expected scalar C-field struct"); }
        for (int k = 0; k < mxGetNumberOfFields(a); ++k) {
            const mxArray *v = mxGetFieldByNumber(a, 0, k);
            if (v == NULL) { invalid("empty C struct field"); }
            const mwSize n = dimensions(v);
            if (n > nd) { nd = n; }
        }
    }
    return nd;
}
static mwSize offset(const mxArray *a, mwSize i, mwSize nd, const mwSize *dims) {
    mwSize index = 0;
    mwSize stride = 1;
    const mwSize *ad = mxGetDimensions(a);
    for (mwSize d = 0; d < nd; ++d) {
        const mwSize coordinate = i % dims[d];
        i /= dims[d];
        if (d < mxGetNumberOfDimensions(a)) {
            if (ad[d] != 1) { index += coordinate * stride; }
            stride *= ad[d];
        }
    }
    return index;
}
static double number(const mxArray *a, mwSize i, mwSize nd, const mwSize *dims) {
    if (!(mxIsDouble(a) || mxIsSingle(a))) { invalid("expected single or double array"); }
    const mwSize at = offset(a, i, nd, dims);
    return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[at] :
        ((const double *)mxGetData(a))[at];
}
static int64_t integer(const mxArray *a, mwSize i, mwSize nd, const mwSize *dims) {
    const mwSize at = offset(a, i, nd, dims);
    if (mxIsInt64(a)) { return ((const int64_t *)mxGetData(a))[at]; }
    if (mxIsInt32(a)) { return ((const int32_t *)mxGetData(a))[at]; }
    if (mxIsUint8(a)) { return ((const uint8_t *)mxGetData(a))[at]; }
    const double v = number(a, i, nd, dims);
    if (!isfinite(v) || v < -9007199254740991.0 || v > 9007199254740991.0 || trunc(v) != v) {
        invalid("matrix fields must be exact integers");
    }
    return (int64_t)v;
}
static uint64_t unsigned_integer(const mxArray *a, mwSize i, mwSize nd, const mwSize *dims) {
    if (mxIsUint64(a)) {
        return ((const uint64_t *)mxGetData(a))[offset(a, i, nd, dims)];
    }
    const int64_t value = integer(a, i, nd, dims);
    if (value < 0) { invalid("expected unsigned integer"); }
    return (uint64_t)value;
}
static const char *kind_name(int32_t code) {
    switch (code & 255) {
        case 8: return "bad_std_dev";
        case 9: return "bad_correlation";
        case 10: return "unavailable";
        default: return rm_elliptic_error_kind_name(code);
    }
}
static void check(int32_t code, const rm_elliptic_error_detail *detail) {
    if (code != 0) {
        char identifier[96];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:ellipticmodular:%s",
                       kind_name(code));
        mexErrMsgIdAndTxt(identifier, "%s: %s (code %d)", detail->field, detail->reason, (int)code);
    }
}
static uint8_t byte(const mxArray *a, mwSize i, mwSize nd, const mwSize *dims) {
    const int64_t v = integer(a, i, nd, dims);
    if (v < 0 || v > 255) { invalid("eta_root must fit uint8"); }
    return (uint8_t)v;
}
#include "ricemath_ellipticmodular_mex_table.h"
#include "mex_uncertain.h"
static mxArray *command(const char *name, int nrhs) {
    if (strcmp(name, "version") != 0 && strcmp(name, "functions") != 0) { return NULL; }
    if (nrhs != 1) { invalid("command takes no inputs"); }
    if (strcmp(name, "version") == 0) { return mxCreateString(rm_elliptic_version()); }
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    mxArray *result = mxCreateCellMatrix(1, (mwSize)count + 1);
    for (size_t k = 0; k < count; ++k) { mxSetCell(result, (mwIndex)k, mxCreateString(entries[k].name)); }
    mxSetCell(result, (mwIndex)count, mxCreateString("version"));
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("expected function name"); }
    const size_t count = sizeof(entries) / sizeof(entries[0]);
    if (strcmp(name, "propagate") == 0) { plhs[0] = propagate_command(prhs + 1, nrhs - 1); return; }
    mxArray *special = command(name, nrhs);
    if (special != NULL) { plhs[0] = special; return; }
    for (size_t k = 0; k < count; ++k) {
        if (strcmp(entries[k].name, name) != 0) { continue; }
        if (nrhs - 1 != entries[k].count) { invalid("wrong argument count"); }
        if (strncmp(name, "l_", 2) == 0) {
            const mwSize scalar[] = {1, 1};
            plhs[0] = entries[k].invoke(prhs + 1, 0, 2, scalar);
            return;
        }
        mwSize nd = 2;
        for (int j = 1; j < nrhs; ++j) {
            const mwSize n = dimensions(prhs[j]);
            if (n > nd) { nd = n; }
        }
        mwSize *dims = mxCalloc((size_t)nd, sizeof(*dims));
        for (mwSize d = 0; d < nd; ++d) { dims[d] = 1; }
        int narrow = 0;
        for (int j = 1; j < nrhs; ++j) { shape(prhs[j], dims, &narrow); }
        plhs[0] = entries[k].invoke(prhs + 1, narrow, nd, dims);
        mxFree(dims);
        return;
    }
    invalid("unknown function");
}
