#include <stddef.h>
/* Give cross-target analysis the compiler header that defines size_t. */
#ifdef __clang__
#include <__stddef_size_t.h>
#endif
/* Exercise the real DLL through the same callback ABI used by Excel. */
#include "xll_abi.h"
#include "ricemath_qinfo.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <wchar.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <windows.h>
#include <winnt.h>
#include <processthreadsapi.h>
#include <synchapi.h>
#include <handleapi.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <winnls.h>
static unsigned failures, registrations, frees;
static unsigned seen[55];
static const char *const names[] = {
#define UDF(fn, id, shape, help) "QINFO." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {"QQ$","Q$","QQ$","QQQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBQBQ$","QBBBQ$","QBBBQ$","QBBQ$","QBBQ$","QQ$","QBQ$","QBBQ$","QBQQ$","QBQQ$","QBQQ$","QBQQ$","QQ$","QQ$","QBB$","QBQQ$","QBBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBBB$","QBB$","QBQQ$","QBQQ$","QQQQ$","QQQQ$","QQ$","QBBQ$","QBBQ$","QBBQ$","QBQQ$","QBQQ$","QBBQ$","QBBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBQ$","QBBQ$","QBQQ$"};
static void check(int condition) { if (!condition) { ++failures; } }
static int matches(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; }
    else if (fn == xlFree) { ++frees; }
    else if (fn == xlCoerce) { check(count == 2); *result = *args[0]; }
    else if (fn == xlfRegister) {
        check(count == 10); ++registrations;
        for (size_t i = 0; i < 55; ++i) {
            if (matches(args[3], names[i])) { ++seen[i]; check(matches(args[2], types[i])); }
        }
        check(matches(args[6], "ricemath qinfo")); result->xltype = xltypeNum; result->val.num = 1;
    } else { ++failures; return 1; }
    return xlretSuccess;
}
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name); if (address == NULL) { (void)printf("missing export: %s\n", name); } check(address != NULL); return address;
}
static XLOPER12 cells(const double *values, size_t n, XLOPER12 *storage) {
    for (size_t i = 0; i < n; ++i) { storage[i].xltype = xltypeNum; storage[i].val.num = values[i]; }
    XLOPER12 array = {0}; array.xltype = xltypeMulti;
    array.val.array.lparray = storage; array.val.array.rows = 1; array.val.array.columns = (int32_t)n; return array;
}
static uint64_t bits(double value) { uint64_t representation = 0; memcpy(&representation, &value, sizeof(value)); return representation; }
static void expect_num(const XLOPER12 *value) { check(value->xltype == xltypeErr && value->val.err == xlerrNum); }
static void equal_result(const XLOPER12 *result, const double *expected, size_t n) {
    if (n == 1) { check(result->xltype == xltypeNum); check(bits(result->val.num) == bits(*expected)); return; }
    check(result->xltype == xltypeMulti);
    if (result->xltype != xltypeMulti) { return; }
    check(result->val.array.rows == 1 && result->val.array.columns == (int32_t)n);
    for (size_t i = 0; i < n; ++i) { check(result->val.array.lparray[i].xltype == xltypeNum); check(bits(result->val.array.lparray[i].val.num) == bits(expected[i])); }
}
#define XLL_TEST_SOURCE 1
#include "replay.inc"
#include "docs.inc"
#undef XLL_TEST_SOURCE
typedef struct { XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); const XLOPER12 *parent; double purity; } ThreadCheck;
static DWORD WINAPI thread_result(void *argument) {
    ThreadCheck *test = argument;
    const double mixed[] = {0.5, 0, 0, 0, 0, 0, 0.5, 0};
    XLOPER12 storage[8]; XLOPER12 input = cells(mixed, 8, storage);
    const XLOPER12 *value = test->fn(2, &input);
    if (value->xltype == xltypeNum) { test->purity = value->val.num; }
    return value != test->parent && value->xltype == xltypeNum && bits(value->val.num) == bits(0.5) ? 0 : 1;
}
/* Given concurrent callers, each thread retains its own returned XLOPER12. */
static void thread_checks(HMODULE dll) {
    ThreadCheck test = {0}; FARPROC address = symbol(dll, "xll_purity");
    memcpy((void *)&test.fn, (const void *)&address, sizeof(address));
    if (test.fn == NULL) { return; }
    const double pure[] = {1, 0, 0, 0, 0, 0, 0, 0};
    XLOPER12 storage[8]; XLOPER12 input = cells(pure, 8, storage);
    test.parent = test.fn(2, &input);
    HANDLE worker = CreateThread(NULL, 0, thread_result, &test, 0, NULL);
    check(worker != NULL); if (worker == NULL) { return; }
    if (WaitForSingleObject(worker, 10000) != WAIT_OBJECT_0) { ExitProcess(1); }
    DWORD code = 1;
    check(GetExitCodeThread(worker, &code) != 0 && code == 0); check(CloseHandle(worker) != 0);
    check(bits(test.purity) == bits(0.5));
    equal_result(test.parent, pure, 1);
}
int main(int argc, char **argv) {
    if (argc < 4) { return 1; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path); if (dll == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_addin)(void); FARPROC address = symbol(dll, "xlAutoOpen"); memcpy((void *)&open_addin, (const void *)&address, sizeof(address));
    if (open_addin == NULL) { return 1; } check(open_addin() == 1); check(registrations == 55);
    for (size_t i = 0; i < 55; ++i) { check(seen[i] == 1); }
    /* Given the linked C library, when QINFO.VERSION runs, then its text matches exactly. */
    XLOPER12 *(WINAPI *version)(void);
    address = symbol(dll, "xll_version"); memcpy((void *)&version, (const void *)&address, sizeof(address));
    if (version == NULL) { return 1; }
    check(matches(version(), rm_qinfo_version()));
    check(matches(version(), rm_qinfo_version()));
    const double raw[] = {0.75, 0, 0.125, -0.25, 0.125, 0.25, 0.25, 0}; const double r[] = {0.25, 0.5, 0.5}; const double p[] = {2};
    rm_qinfo_complex rho[] = {{0.75, 0}, {0.125, -0.25}, {0.125, 0.25}, {0.25, 0}}; rm_qinfo_complex out[4];
    XLOPER12 storage[8]; XLOPER12 rs[3]; XLOPER12 ps[1]; XLOPER12 a = cells(raw, 8, storage); XLOPER12 b = cells(r, 3, rs); XLOPER12 c = cells(p, 1, ps);
    double expected[8]; int32_t pauli = 2;
    XLOPER12 * (WINAPI *one)(XLOPER12 *); XLOPER12 * (WINAPI *two)(XLOPER12 *, XLOPER12 *); XLOPER12 * (WINAPI *dim)(double, XLOPER12 *);
    address = symbol(dll, "xll_bloch_vector"); memcpy((void *)&one, (const void *)&address, sizeof(address)); if (one == NULL) { return 1; }
    check(rm_qinfo_bloch_vector(rho, 4, expected, NULL) == 0); equal_result(one(&a), expected, 3);
    XLOPER12 bad = a; bad.val.array.columns = 7; expect_num(one(&bad));
    bad = a; bad.val.array.rows = 2; bad.val.array.columns = 4; equal_result(one(&bad), expected, 3);
    bad.val.array.rows = 0; expect_num(one(&bad)); bad.val.array.rows = -1; expect_num(one(&bad));
    bad = a; bad.val.array.columns = 8193; expect_num(one(&bad));
    bad = a; bad.val.array.lparray = NULL; expect_num(one(&bad)); expect_num(one(NULL));
    a.val.array.lparray[0].xltype = xltypeErr; expect_num(one(&a)); a.val.array.lparray[0].xltype = xltypeNum;
    address = symbol(dll, "xll_density_from_bloch"); memcpy((void *)&one, (const void *)&address, sizeof(address)); if (one == NULL) { return 1; }
    check(rm_qinfo_density_from_bloch(r, out, 4, NULL) == 0);
    for (size_t i = 0; i < 4; ++i) { expected[2*i] = out[i].re; expected[2*i+1] = out[i].im; }
    equal_result(one(&b), expected, 8); bad = b; bad.val.array.columns = 2; expect_num(one(&bad));
    address = symbol(dll, "xll_pauli_expectation"); memcpy((void *)&two, (const void *)&address, sizeof(address)); if (two == NULL) { return 1; }
    check(rm_qinfo_pauli_expectation(&pauli, 1, rho, 4, expected, NULL) == 0); equal_result(two(&c, &a), expected, 1);
    c.val.array.lparray[0].val.num = 4; expect_num(two(&c, &a)); c.val.array.lparray[0].val.num = 1.5; expect_num(two(&c, &a));
    address = symbol(dll, "xll_gell_mann_vector"); memcpy((void *)&dim, (const void *)&address, sizeof(address)); if (dim == NULL) { return 1; }
    check(rm_qinfo_gell_mann_vector(2, rho, 4, expected, 3, NULL) == 0); equal_result(dim(2, &a), expected, 3); expect_num(dim(1.5, &a));
    thread_checks(dll); valid_checks(dll); check(replay(dll, argv[2])); check(docs_check(dll));
    int (WINAPI *close_addin)(void); address = symbol(dll, "xlAutoClose"); memcpy((void *)&close_addin, (const void *)&address, sizeof(address));
    if (close_addin == NULL) { return 1; } check(close_addin() == 1);
    check(frees > 0); check(FreeLibrary(dll) != 0);
    (void)printf("XLL harness: %u registrations, %u failures\n", registrations, failures); return failures == 0 ? 0 : 1;
}
