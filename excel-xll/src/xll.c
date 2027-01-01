#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_elliptic.h"
#include "ricemath_elliptic_uncertain.h"
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>

#include <stdint.h>
#define EXPORT __declspec(dllexport)
EXPORT int WINAPI xlAutoOpen(void);
EXPORT int WINAPI xlAutoClose(void);
EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
static XllCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_elliptic_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_ELLIPTIC_INVALID_INPUT || kind == RM_ELLIPTIC_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
#define ONE(name) \
    EXPORT XLOPER12 *xll_##name(double m); \
    XLOPER12 *xll_##name(double m) { double value = 0; int32_t code = rm_elliptic_##name(m, &value, NULL); return finish(code, value); }
#define THREE(name) \
    EXPORT XLOPER12 *xll_##name(double x, double y, double z); \
    XLOPER12 *xll_##name(double x, double y, double z) { double value = 0; int32_t code = rm_elliptic_##name(x, y, z, &value, NULL); return finish(code, value); }
static _Thread_local XLOPER12 cells[8];
static XLOPER12 *pack(int32_t code, const double *values, size_t count) {
    if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
static int complex_arg(const XLOPER12 *input, rm_elliptic_complex *value) {
    XLOPER12 converted = {0};
    XLOPER12 target = {0};
    XLOPER12 ignored = {0};
    XLOPER12 copy;
    XLOPER12 *args[] = {&copy, &target};
    XLOPER12 *release[] = {&converted}; int ok = 0;
    if (input == NULL || callback == NULL) { return 0; }
    copy = *input; target.xltype = xltypeInt; target.val.w = xltypeMulti;
    if (callback(xlCoerce, 2, args, &converted) != xlretSuccess) { return 0; }
    if ((converted.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && converted.val.array.lparray != NULL &&
        ((converted.val.array.rows == 1 && converted.val.array.columns == 2) ||
         (converted.val.array.rows == 2 && converted.val.array.columns == 1))) {
        const XLOPER12 *items = converted.val.array.lparray;
        ok = items[0].xltype == xltypeNum && items[1].xltype == xltypeNum;
        if (ok) { value->re = items[0].val.num; value->im = items[1].val.num; }
    }
    if ((converted.xltype & xlbitXLFree) != 0 && callback(xlFree, 1, release, &ignored) != xlretSuccess) { ok = 0; }
    return ok;
}
#define TWO(name) \
    EXPORT XLOPER12 *xll_##name(double x, double y); \
    XLOPER12 *xll_##name(double x, double y) { double value = 0; int32_t code = rm_elliptic_##name(x, y, &value, NULL); return finish(code, value); }
#define FOUR(name) \
    EXPORT XLOPER12 *xll_##name(double x, double y, double z, double p); \
    XLOPER12 *xll_##name(double x, double y, double z, double p) { double value = 0; int32_t code = rm_elliptic_##name(x, y, z, p, &value, NULL); return finish(code, value); }
#define JREAL(name) \
    EXPORT XLOPER12 *xll_##name(double u, double m); \
    XLOPER12 *xll_##name(double u, double m) { rm_elliptic_sn_cn_dn v = {0};  \
        int32_t code = rm_elliptic_##name(u, m, &v, NULL); const double values[] = {v.sn, v.cn, v.dn}; return pack(code, values, sizeof(values) / sizeof(values[0])); }
#define CREAL(name) \
    EXPORT XLOPER12 *xll_##name(const XLOPER12 *input, double m); \
    XLOPER12 *xll_##name(const XLOPER12 *input, double m) { rm_elliptic_complex v = {0}; rm_elliptic_complex z = {0}; if (!complex_arg(input, &z)) { return finish(RM_ELLIPTIC_UNSUPPORTED, 0); } \
        int32_t code = rm_elliptic_##name(z, m, &v, NULL); const double values[] = {v.re, v.im}; return pack(code, values, sizeof(values) / sizeof(values[0])); }
#define JCOMP(name) \
    EXPORT XLOPER12 *xll_##name(const XLOPER12 *input, double m); \
    XLOPER12 *xll_##name(const XLOPER12 *input, double m) { rm_elliptic_sn_cn_dn_complex v = {0}; rm_elliptic_complex z = {0}; if (!complex_arg(input, &z)) { return finish(RM_ELLIPTIC_UNSUPPORTED, 0); } \
        int32_t code = rm_elliptic_##name(z, m, &v, NULL); const double values[] = {v.sn.re, v.sn.im, v.cn.re, v.cn.im, v.dn.re, v.dn.im}; return pack(code, values, sizeof(values) / sizeof(values[0])); }
#define CUNARY(name) \
    EXPORT XLOPER12 *xll_##name(const XLOPER12 *input); \
    XLOPER12 *xll_##name(const XLOPER12 *input) { rm_elliptic_complex v = {0}; rm_elliptic_complex z = {0}; if (!complex_arg(input, &z)) { return finish(RM_ELLIPTIC_UNSUPPORTED, 0); } \
        int32_t code = rm_elliptic_##name(z, &v, NULL); const double values[] = {v.re, v.im}; return pack(code, values, sizeof(values) / sizeof(values[0])); }
#define REDUCE(name) \
    EXPORT XLOPER12 *xll_##name(const XLOPER12 *input); \
    XLOPER12 *xll_##name(const XLOPER12 *input) { rm_elliptic_reduced v = {0}; rm_elliptic_complex z = {0}; if (!complex_arg(input, &z)) { return finish(RM_ELLIPTIC_UNSUPPORTED, 0); } \
        int32_t code = rm_elliptic_##name(z, &v, NULL); const double values[] = {v.tau.re, v.tau.im, (double)v.a, (double)v.b, (double)v.c, (double)v.d, v.eta_root}; return pack(code, values, sizeof(values) / sizeof(values[0])); }
#define CPAIR(name) \
    EXPORT XLOPER12 *xll_##name(const XLOPER12 *input, const XLOPER12 *other); \
    XLOPER12 *xll_##name(const XLOPER12 *input, const XLOPER12 *other) { rm_elliptic_complex v = {0}; rm_elliptic_complex z = {0}; rm_elliptic_complex q = {0}; if (!complex_arg(input, &z) || !complex_arg(other, &q)) { return finish(RM_ELLIPTIC_UNSUPPORTED, 0); } \
        int32_t code = rm_elliptic_##name(z, q, &v, NULL); const double values[] = {v.re, v.im}; return pack(code, values, sizeof(values) / sizeof(values[0])); }
#define THETA(name) \
    EXPORT XLOPER12 *xll_##name(const XLOPER12 *input, const XLOPER12 *other); \
    XLOPER12 *xll_##name(const XLOPER12 *input, const XLOPER12 *other) { rm_elliptic_theta v = {0}; rm_elliptic_complex z = {0}; rm_elliptic_complex q = {0}; if (!complex_arg(input, &z) || !complex_arg(other, &q)) { return finish(RM_ELLIPTIC_UNSUPPORTED, 0); } \
        int32_t code = rm_elliptic_##name(z, q, &v, NULL); const double values[] = {v.theta1.re, v.theta1.im, v.theta2.re, v.theta2.im, v.theta3.re, v.theta3.im, v.theta4.re, v.theta4.im}; return pack(code, values, sizeof(values) / sizeof(values[0])); }
static void text(XLOPER12 *operand, XCHAR *buffer, const char *value);
#define LIMIT(name) \
    EXPORT XLOPER12 *xll_##name(void); \
    XLOPER12 *xll_##name(void) { return finish(0, rm_elliptic_##name()); }
#define STEPS(name) \
    EXPORT XLOPER12 *xll_##name(void); \
    XLOPER12 *xll_##name(void) { return finish(0, (double)rm_elliptic_##name()); }
#define VERSION(name) \
    EXPORT XLOPER12 *xll_##name(void); \
    XLOPER12 *xll_##name(void) { static _Thread_local XCHAR buffer[256]; \
        text(&result, buffer, rm_elliptic_##name()); return &result; }
#define UDF(name, id, shape, help, units) shape(name)
#include "udf_list.h"
#undef UDF
static void text(XLOPER12 *operand, XCHAR *buffer, const char *value);
/* Uncertain call: the cells are rows of value, std_dev and note (one row for each output). */
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_elliptic_error_detail *);
static _Thread_local XLOPER12 ucells[9];
static _Thread_local XCHAR unotes[3][256];
static int32_t uncertain_error(int32_t code) {
    const int32_t kind = rm_elliptic_error_kind(code);
    if (kind == RM_ELLIPTIC_UNAVAILABLE) { return xlerrNA; }
    if (kind == RM_ELLIPTIC_BAD_STD_DEV || kind == RM_ELLIPTIC_BAD_CORRELATION) { return xlerrNum; }
    return kind == RM_ELLIPTIC_INVALID_INPUT || kind == RM_ELLIPTIC_NO_VALUE ? xlerrNum : xlerrValue;
}
static void uncertain_row(size_t k, double value, double deviation, int32_t note) {
    const int unavailable = (note & 255) == RM_ELLIPTIC_NOTE_UNAVAILABLE;
    for (size_t j = 0; j < 2; ++j) {
        XLOPER12 *cell = &ucells[k * 3 + j];
        cell->xltype = unavailable ? xltypeErr : xltypeNum;
        if (unavailable) { cell->val.err = xlerrNA; } else { cell->val.num = j == 0 ? value : deviation; }
    }
    text(&ucells[k * 3 + 2], unotes[k], note == 0 ? "" : rm_elliptic_note_text(note));
}
static XLOPER12 *uncertain(propagate_fn call, const double *in, size_t inputs, size_t outputs) {
    double values[3] = {0}; double deviations[3] = {0}; int32_t notes[3] = {0};
    int32_t code = call(in, in + inputs, NULL, values, deviations, notes, NULL, NULL);
    if (code != 0) { result.xltype = xltypeErr; result.val.err = uncertain_error(code); return &result; }
    for (size_t k = 0; k < outputs; ++k) { uncertain_row(k, values[k], deviations[k], notes[k]); }
    result.xltype = xltypeMulti; result.val.array.lparray = ucells;
    result.val.array.rows = (int32_t)outputs; result.val.array.columns = 3; return &result;
}
#define XU1(name, outs) \
    EXPORT XLOPER12 *xll_##name##_u(double a, double sa); \
    XLOPER12 *xll_##name##_u(double a, double sa) { const double in[] = {a, sa}; return uncertain(rm_elliptic_##name##_propagate, in, 1, outs); }
#define XU2(name, outs) \
    EXPORT XLOPER12 *xll_##name##_u(double a, double b, double sa, double sb); \
    XLOPER12 *xll_##name##_u(double a, double b, double sa, double sb) { const double in[] = {a, b, sa, sb}; return uncertain(rm_elliptic_##name##_propagate, in, 2, outs); }
#define XU3(name, outs) \
    EXPORT XLOPER12 *xll_##name##_u(double a, double b, double c, double sa, double sb, double sc); \
    XLOPER12 *xll_##name##_u(double a, double b, double c, double sa, double sb, double sc) { const double in[] = {a, b, c, sa, sb, sc}; return uncertain(rm_elliptic_##name##_propagate, in, 3, outs); }
#define XU4(name, outs) \
    EXPORT XLOPER12 *xll_##name##_u(double a, double b, double c, double d, double sa, double sb, double sc, double sd); \
    XLOPER12 *xll_##name##_u(double a, double b, double c, double d, double sa, double sb, double sc, double sd) { const double in[] = {a, b, c, d, sa, sb, sc, sd}; return uncertain(rm_elliptic_##name##_propagate, in, 4, outs); }
#define UDFU(name, id, inputs, outs, arguments, help) XU##inputs(name, outs)
#include "udf_u_list.h"
#undef UDFU
static void text(XLOPER12 *operand, XCHAR *buffer, const char *value) {
    size_t length = strlen(value);
    if (length > 255) { length = 255; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)value[i]; }
    buffer[0] = (XCHAR)length; operand->xltype = xltypeStr; operand->val.str = buffer;
}
static int register_udf(const XLOPER12 *module, const char *procedure, const char *id,
                        const char *types, const char *arguments, const char *help) {
    XLOPER12 operands[10] = {0}; XLOPER12 registered = {0};
    XLOPER12 *args[10]; XCHAR buffers[10][256];
    const char *values[] = {"", procedure, types, id, arguments, "", "ricemath elliptic", "", "", help};
    for (size_t i = 0; i < 10; ++i) { text(&operands[i], buffers[i], values[i]); }
    operands[0] = *module; operands[5].xltype = xltypeNum; operands[5].val.num = 1;
    for (size_t i = 0; i < 10; ++i) { args[i] = &operands[i]; }
    return callback(xlfRegister, 10, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    XLOPER12 module = {0}; XLOPER12 ignored = {0}; XLOPER12 *args[] = {&module}; int ok = 1; int registered = 0;
    _Static_assert(sizeof(address) == sizeof(callback), "callback pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL || callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    if ((module.xltype & ~(uint32_t)xlbitXLFree) != xltypeStr) { return 0; }
#define TYPES_LIMIT "Q$"
#define TYPES_STEPS "Q$"
#define TYPES_VERSION "Q$"
#define ARGS_LIMIT ""
#define ARGS_STEPS ""
#define ARGS_VERSION ""
#define TYPES_ONE "QB$"
#define TYPES_THREE "QBBB$"
#define TYPES_TWO "QBB$"
#define TYPES_FOUR "QBBBB$"
#define TYPES_JREAL TYPES_TWO
#define TYPES_CREAL "QQB$"
#define TYPES_JCOMP TYPES_CREAL
#define TYPES_CUNARY "QQ$"
#define TYPES_REDUCE TYPES_CUNARY
#define TYPES_CPAIR "QQQ$"
#define TYPES_THETA TYPES_CPAIR
#define ARGS_TWO "x,m"
#define ARGS_FOUR "x,y,z,p"
#define ARGS_JREAL "u,m"
#define ARGS_CREAL "z,m"
#define ARGS_JCOMP ARGS_CREAL
#define ARGS_CUNARY "tau"
#define ARGS_REDUCE ARGS_CUNARY
#define ARGS_CPAIR "z,q_or_tau"
#define ARGS_THETA "z,tau"
#define ARGS_ONE "m"
#define ARGS_THREE "x,y,z"
#define UDF(name, id, shape, help, units) registered = register_udf(&module, "xll_" #name, "ELLIPTIC." #id, TYPES_##shape, ARGS_##shape, help " " units); ok &= registered;
#include "udf_list.h"
#undef UDF
#define TYPES_U1 "QBB$"
#define TYPES_U2 "QBBBB$"
#define TYPES_U3 "QBBBBBB$"
#define TYPES_U4 "QBBBBBBBB$"
#define UDFU(name, id, inputs, outs, arguments, help) registered = register_udf(&module, "xll_" #name "_u", "ELLIPTIC." #id "_U", TYPES_U##inputs, arguments, help); ok &= registered;
#include "udf_u_list.h"
#undef UDFU
    if (callback(xlFree, 1, args, &ignored) != xlretSuccess) { ok = 0; }
    return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action != NULL && ((action->xltype == xltypeNum && action->val.num == 1) ||
                           (action->xltype == xltypeInt && action->val.w == 1))) {
        text(&result, buffer, "ricemath elliptic"); return &result;
    }
    return finish(RM_ELLIPTIC_UNSUPPORTED, 0);
}
