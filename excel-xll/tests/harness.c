/* Given the XLL, opening registers every UDF once; calls preserve C bits and errors. */
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_elliptic.h"
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>

#include <stdint.h>
/* The gate compiles this translation unit, including its document checks. */
#include "docs.c" // NOLINT(bugprone-suspicious-include): The fixed gate compiles only harness.c and replay.c.

static unsigned registrations, frees, failures;
static int seen[52];
static const char *const names[] = {
#define UDF(name, id, shape, help, units) #id,
#include "udf_list.h"
#undef UDF
};
static const char *const required_exports[] = {
    "rm_elliptic_ellipk", "rm_elliptic_ellipe", "rm_elliptic_nome", "rm_elliptic_parameter_from_nome",
    "rm_elliptic_jacobi_sn", "rm_elliptic_jacobi_cn", "rm_elliptic_jacobi_dn", "rm_elliptic_jacobi_am",
    "rm_elliptic_jacobi_sn_cn_dn", "rm_elliptic_jacobi_sn_complex", "rm_elliptic_jacobi_cn_complex", "rm_elliptic_jacobi_dn_complex",
    "rm_elliptic_jacobi_sn_cn_dn_complex", "rm_elliptic_theta1", "rm_elliptic_theta2", "rm_elliptic_theta3",
    "rm_elliptic_theta4", "rm_elliptic_dedekind_eta", "rm_elliptic_eisenstein_e4", "rm_elliptic_eisenstein_e6",
    "rm_elliptic_modular_discriminant", "rm_elliptic_klein_j", "rm_elliptic_weierstrass_g2", "rm_elliptic_weierstrass_g3",
    "rm_elliptic_weierstrass_p", "rm_elliptic_weierstrass_p_prime", "rm_elliptic_reduce_tau", "rm_elliptic_carlson_rf",
    "rm_elliptic_carlson_rd", "rm_elliptic_carlson_rc", "rm_elliptic_ellipf", "rm_elliptic_ellipe_incomplete",
    "rm_elliptic_carlson_rj", "rm_elliptic_carlson_rg", "rm_elliptic_ellippi", "rm_elliptic_ellippi_incomplete",
    "rm_elliptic_jacobi_sn_cn_dn_any_m", "rm_elliptic_jacobi_sn_any_m", "rm_elliptic_jacobi_cn_any_m", "rm_elliptic_jacobi_dn_any_m",
    "rm_elliptic_jacobi_arcsn", "rm_elliptic_jacobi_arccn", "rm_elliptic_jacobi_arcdn", "rm_elliptic_jacobi_epsilon",
    "rm_elliptic_jacobi_zeta", "rm_elliptic_theta1_prime", "rm_elliptic_theta2_prime", "rm_elliptic_theta3_prime",
    "rm_elliptic_theta4_prime", "rm_elliptic_theta_tau", "rm_elliptic_weierstrass_zeta", "rm_elliptic_weierstrass_sigma",
};
int xll_replay(HMODULE module, const char *path);
const char *xll_replay_types(size_t index);
int xll_check_result(HMODULE module, const char *name, const char *types,
                     const double *args, const double *expected, size_t count);
/* Shape metadata mirrors the ABI, not the registration coverage list. */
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

static int equal_text(const XLOPER12 *value, const char *text) {
    const size_t length = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void check(int ok, const char *message) {
    if (!ok) { fprintf(stderr, "FAIL: %s\n", message); ++failures; }
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    if (function == xlGetName && count == 0) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (function == xlFree && count == 1) { ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count != 10) { ++failures; return 1; }
    ++registrations;
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        char name[64];
        int length = snprintf(name, sizeof(name), "ELLIPTIC.%s", names[i]);
        check(length > 0 && (size_t)length < sizeof(name), "Excel name fits");
        if (!equal_text(args[3], name)) { continue; }
        ++seen[i];
        check(equal_text(args[2], xll_replay_types(i)), "thread safe type text");
        check(equal_text(args[6], "ricemath elliptic"), "category");
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1, "worksheet function");
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0, "function help");
        result->xltype = xltypeNum; result->val.num = (double)registrations;
        return xlretSuccess;
    }
    ++failures; return 1;
}
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name);
    check(address != NULL, name); return address;
}
static int same_bits(double actual, double expected) {
    uint64_t actual_bits = 0; uint64_t expected_bits = 0;
    memcpy(&actual_bits, &actual, sizeof(actual)); memcpy(&expected_bits, &expected, sizeof(expected));
    return actual_bits == expected_bits;
}
static void test_one(HMODULE module, const char *name,
                     int32_t (*reference)(double, double *, rm_elliptic_error_detail *)) {
    XLOPER12 *(*call)(double) = NULL;
    FARPROC address = symbol(module, name);
    double expected = 0;
    const XLOPER12 *actual;
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { return; }
    check(reference(0.5, &expected, NULL) == 0, "C success");
    actual = call(0.5);
    check(actual->xltype == xltypeNum && same_bits(actual->val.num, expected), name);
    actual = call(2);
    check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "invalid input");
}
static void test_three(HMODULE module, const char *name,
                       int32_t (*reference)(double, double, double, double *, rm_elliptic_error_detail *)) {
    XLOPER12 *(*call)(double, double, double) = NULL;
    FARPROC address = symbol(module, name);
    double expected = 0;
    const XLOPER12 *actual;
    memcpy((void *)&call, (const void *)&address, sizeof(call));
    if (call == NULL) { return; }
    check(reference(1, 2, 3, &expected, NULL) == 0, "C success");
    actual = call(1, 2, 3);
    check(actual->xltype == xltypeNum && same_bits(actual->val.num, expected), name);
    actual = call(-1, 2, 3);
    check(actual->xltype == xltypeErr && actual->val.err == xlerrNum, "invalid input");
}
/* Given valid arguments, every registered export preserves the direct C result bits. */
#define SMOKE(name, shape, type, arguments, ...) \
    static void smoke_##name(HMODULE module) { type v = {0}; const double args[8] = {0.9, 0.5, 0.3, 0.2}; \
        rm_elliptic_complex z = {0.9, 0.5}; rm_elliptic_complex q = {0.3, 0.2}; \
        int32_t code = rm_elliptic_##name arguments; const double expected[] = {__VA_ARGS__}; \
        (void)z; (void)q; check(code == 0, "C valid input: " #name); \
        check(xll_check_result(module, "xll_" #name, TYPES_##shape, args, expected, sizeof(expected) / sizeof(expected[0])), "C bits: " #name); }
#define S_ONE(name) SMOKE(name, ONE, double, (0.9, &v, NULL), v)
#define S_TWO(name) SMOKE(name, TWO, double, (0.9, 0.5, &v, NULL), v)
#define S_THREE(name) SMOKE(name, THREE, double, (0.9, 0.5, 0.3, &v, NULL), v)
#define S_FOUR(name) SMOKE(name, FOUR, double, (0.9, 0.5, 0.3, 0.2, &v, NULL), v)
#define S_JREAL(name) SMOKE(name, JREAL, rm_elliptic_sn_cn_dn, (0.9, 0.5, &v, NULL), v.sn, v.cn, v.dn)
#define S_CREAL(name) SMOKE(name, CREAL, rm_elliptic_complex, (z, 0.3, &v, NULL), v.re, v.im)
#define S_JCOMP(name) SMOKE(name, JCOMP, rm_elliptic_sn_cn_dn_complex, (z, 0.3, &v, NULL), v.sn.re, v.sn.im, v.cn.re, v.cn.im, v.dn.re, v.dn.im)
#define S_CUNARY(name) SMOKE(name, CUNARY, rm_elliptic_complex, (z, &v, NULL), v.re, v.im)
#define S_REDUCE(name) SMOKE(name, REDUCE, rm_elliptic_reduced, (z, &v, NULL), v.tau.re, v.tau.im, (double)v.a, (double)v.b, (double)v.c, (double)v.d, v.eta_root)
#define S_CPAIR(name) SMOKE(name, CPAIR, rm_elliptic_complex, (z, q, &v, NULL), v.re, v.im)
#define S_THETA(name) SMOKE(name, THETA, rm_elliptic_theta, (z, q, &v, NULL), v.theta1.re, v.theta1.im, v.theta2.re, v.theta2.im, v.theta3.re, v.theta3.im, v.theta4.re, v.theta4.im)
#define UDF(name, id, shape, help, units) S_##shape(name)
#include "udf_list.h"
#undef UDF
static void test_all(HMODULE module) {
#define UDF(name, id, shape, help, units) smoke_##name(module);
#include "udf_list.h"
#undef UDF
}
static void test_lifecycle(HMODULE module) {
    XLOPER12 * (WINAPI *info)(const XLOPER12 *) = NULL;
    int (WINAPI *close_addin)(void) = NULL;
    XLOPER12 action = {0};
    FARPROC address = symbol(module, "xlAddInManagerInfo12");
    memcpy((void *)&info, (const void *)&address, sizeof(info));
    if (info != NULL) {
        action.xltype = xltypeInt; action.val.w = 1;
        check(equal_text(info(&action), "ricemath elliptic"), "manager integer action");
        action.xltype = xltypeNum; action.val.num = 1;
        check(equal_text(info(&action), "ricemath elliptic"), "manager numeric action");
        check(info(NULL)->xltype == xltypeErr, "manager missing action");
    }
    address = symbol(module, "xlAutoClose");
    memcpy((void *)&close_addin, (const void *)&address, sizeof(close_addin));
    check(close_addin != NULL && close_addin() == 1, "xlAutoClose");
}
int main(int argc, char **argv) {
    HMODULE module;
    int (WINAPI *open_addin)(void) = NULL;
    FARPROC open_address;
    WCHAR path[32768];
    if (argc < 2) { return 2; }
    if (MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 32768) == 0) { return 2; }
    module = LoadLibraryW(path);
    if (module == NULL) { fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 1; }
    open_address = symbol(module, "xlAutoOpen"); memcpy((void *)&open_addin, (const void *)&open_address, sizeof(open_addin));
    check(open_addin != NULL && open_addin() == 1, "xlAutoOpen");
    check(registrations == 52 && frees == 1, "registration count and module release");
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) { check(seen[i] == 1, "registered once"); }
    test_one(module, "xll_ellipk", rm_elliptic_ellipk);
    test_one(module, "xll_ellipe", rm_elliptic_ellipe);
    test_three(module, "xll_carlson_rf", rm_elliptic_carlson_rf);
    test_three(module, "xll_carlson_rd", rm_elliptic_carlson_rd);
    for (size_t i = 0; i < sizeof(required_exports) / sizeof(required_exports[0]); ++i) {
        char procedure[96];
        (void)snprintf(procedure, sizeof(procedure), "xll_%s", required_exports[i] + strlen("rm_elliptic_"));
        check(GetProcAddress(module, procedure) != NULL, required_exports[i]);
    }
    check(argc >= 3 && xll_replay(module, argv[2]) == 0, "fixture replay");
    check(xll_docs(module, argc > 4 ? argv[4] : "docs/excel-xll.md"), "document example and function table");
    test_all(module);
    test_lifecycle(module);
    check(FreeLibrary(module) != 0, "FreeLibrary");
    printf("XLL: 52 registrations, fixture bit comparisons, 4 invalid inputs; %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
