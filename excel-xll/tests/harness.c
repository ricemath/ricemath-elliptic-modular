/* Given the XLL, opening registers every UDF once; calls preserve C bits and errors. */
#include "xll_abi.h"
#include "ricemath_elliptic.h"
#include <corecrt.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>

#include <stdint.h>
static unsigned registrations, frees, failures;
static int seen[52];
static const char *const names[] = {
#define UDF(name, id, shape, help, units) #id,
#include "udf_list.h"
#undef UDF
};
static const char *const required_exports[] = {
    "xll_ellipk", "xll_ellipe", "xll_nome", "xll_parameter_from_nome",
    "xll_jacobi_sn", "xll_jacobi_cn", "xll_jacobi_dn", "xll_jacobi_am",
    "xll_jacobi_sn_cn_dn", "xll_jacobi_sn_complex", "xll_jacobi_cn_complex", "xll_jacobi_dn_complex",
    "xll_jacobi_sn_cn_dn_complex", "xll_theta1", "xll_theta2", "xll_theta3",
    "xll_theta4", "xll_dedekind_eta", "xll_eisenstein_e4", "xll_eisenstein_e6",
    "xll_modular_discriminant", "xll_klein_j", "xll_weierstrass_g2", "xll_weierstrass_g3",
    "xll_weierstrass_p", "xll_weierstrass_p_prime", "xll_reduce_tau", "xll_carlson_rf",
    "xll_carlson_rd", "xll_carlson_rc", "xll_ellipf", "xll_ellipe_incomplete",
    "xll_carlson_rj", "xll_carlson_rg", "xll_ellippi", "xll_ellippi_incomplete",
    "xll_jacobi_sn_cn_dn_any_m", "xll_jacobi_sn_any_m", "xll_jacobi_cn_any_m", "xll_jacobi_dn_any_m",
    "xll_jacobi_arcsn", "xll_jacobi_arccn", "xll_jacobi_arcdn", "xll_jacobi_epsilon",
    "xll_jacobi_zeta", "xll_theta1_prime", "xll_theta2_prime", "xll_theta3_prime",
    "xll_theta4_prime", "xll_theta_tau", "xll_weierstrass_zeta", "xll_weierstrass_sigma",
};
static int same_bits(double actual, double expected);
// NOLINTNEXTLINE(bugprone-suspicious-include): The gate links one harness translation unit.
#include "replay.c"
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
        check(equal_text(args[2], replay_entries[i].types), "thread safe type text");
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
        (void)symbol(module, required_exports[i]);
    }
    check(argc >= 3 && replay(module, argv[2]) == 0, "fixture replay");
    test_lifecycle(module);
    check(FreeLibrary(module) != 0, "FreeLibrary");
    printf("XLL: 52 registrations, fixture bit comparisons, 4 invalid inputs; %u failures\n", failures);
    return failures == 0 ? 0 : 1;
}
