#include "xll_abi.h"
#include "ricemath_elliptic.h"
#include <string.h>
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <corecrt.h>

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
#define UDF(name, id, shape, help, units) shape(name)
#include "udf_list.h"
#undef UDF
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
    XLOPER12 module = {0}; XLOPER12 ignored = {0}; XLOPER12 *args[] = {&module}; int ok = 1;
    _Static_assert(sizeof(address) == sizeof(callback), "callback pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL || callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    if ((module.xltype & ~(uint32_t)xlbitXLFree) != xltypeStr) { return 0; }
#define TYPES_ONE "QB$"
#define TYPES_THREE "QBBB$"
#define ARGS_ONE "m"
#define ARGS_THREE "x,y,z"
#define UDF(name, id, shape, help, units) ok = register_udf(&module, "xll_" #name, "ELLIPTIC." #id, TYPES_##shape, ARGS_##shape, help " " units) && ok;
#include "udf_list.h"
#undef UDF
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
