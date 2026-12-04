#include "xll_abi.h"
#include "ricemath_qinfo.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <float.h>
#include <string.h>
static XllCallback callback;
static _Thread_local XLOPER12 result, output[8192];
static XLOPER12 *error(int32_t status) {
    int32_t kind = rm_qinfo_error_kind(status);
    result.xltype = xltypeErr; result.val.err = (kind == RM_QINFO_INVALID_INPUT || kind == RM_QINFO_NO_VALUE) ? xlerrNum : xlerrValue; return &result;
}
static XLOPER12 *answer(int32_t status, const double *values, size_t n) {
    if (status != 0) { return error(status); }
    if (n == 1) { result.xltype = xltypeNum; result.val.num = values[0]; }
    else {
        for (size_t i = 0; i < n && i < 8192; ++i) { output[i].xltype = xltypeNum; output[i].val.num = values[i]; }
        result.xltype = xltypeMulti; result.val.array.lparray = output; result.val.array.rows = 1; result.val.array.columns = (int32_t)n;
    }
    return &result;
}
static int read_slice(XLOPER12 *input, double *values, size_t capacity, size_t *length) {
    XLOPER12 coerced = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || callback == NULL || callback(xlCoerce, 2, args, &coerced) != xlretSuccess) { return 0; }
    int valid = 0;
    if ((coerced.xltype & 0x0fffU) == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0 && coerced.val.array.lparray != NULL) {
        size_t rows = (size_t)coerced.val.array.rows; size_t columns = (size_t)coerced.val.array.columns;
        if (rows <= capacity / columns) {
            *length = rows * columns; valid = 1;
            for (size_t i = 0; i < *length; ++i) {
                const XLOPER12 *cell = &coerced.val.array.lparray[i];
                if (cell->xltype != xltypeNum || !(cell->val.num >= -DBL_MAX && cell->val.num <= DBL_MAX)) { valid = 0; break; }
                values[i] = cell->val.num;
            }
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)callback(xlFree, 1, release, NULL); return valid;
}
static int read_matrix(XLOPER12 *input, rm_qinfo_complex *matrix, size_t *length) {
    double values[8192]; size_t n = 0;
    if (!read_slice(input, values, 8192, &n) || n % 2 != 0) { return 0; }
    *length = n / 2;
    for (size_t i = 0; i < *length; ++i) { matrix[i].re = values[2*i]; matrix[i].im = values[2*i+1]; } return 1;
}
static XLOPER12 *vector(XLOPER12 *rho) {
    rm_qinfo_complex matrix[4096]; double values[3]; size_t n = 0;
    if (!read_matrix(rho, matrix, &n)) { return error(RM_QINFO_INVALID_INPUT); }
    int32_t status = rm_qinfo_bloch_vector(matrix, n, values, NULL); return answer(status, values, 3);
}
static XLOPER12 *density(XLOPER12 *r) {
    double values[3]; double flat[8]; size_t n = 0; rm_qinfo_complex matrix[4];
    if (!read_slice(r, values, 3, &n) || n != 3) { return error(RM_QINFO_INVALID_INPUT); }
    int32_t status = rm_qinfo_density_from_bloch(values, matrix, 4, NULL);
    if (status != 0) { return error(status); }
    for (size_t i = 0; i < 4; ++i) { flat[2*i] = matrix[i].re; flat[2*i+1] = matrix[i].im; } return answer(0, flat, 8);
}
static XLOPER12 *pauli(XLOPER12 *paulis, XLOPER12 *rho) {
    double values[6]; double value = 0; int32_t codes[6] = {0}; size_t n = 0; size_t m = 0; rm_qinfo_complex matrix[4096];
    if (!read_slice(paulis, values, 6, &n) || !read_matrix(rho, matrix, &m)) { return error(RM_QINFO_INVALID_INPUT); }
    for (size_t i = 0; i < n && i < 6; ++i) {
        if (values[i] < 0 || values[i] > 3 || floor(values[i]) != values[i]) { return error(RM_QINFO_INVALID_INPUT); } codes[i] = (int32_t)values[i];
    }
    int32_t status = rm_qinfo_pauli_expectation(codes, n, matrix, m, &value, NULL); return answer(status, &value, 1);
}
static XLOPER12 *gell(double d, XLOPER12 *rho) {
    rm_qinfo_complex matrix[4096]; double values[4095]; size_t n = 0;
    if (!(d >= -DBL_MAX && d <= DBL_MAX) || d < 2 || d > 64 || floor(d) != d || !read_matrix(rho, matrix, &n)) { return error(RM_QINFO_INVALID_INPUT); }
    size_t dimension = (size_t)d; size_t count = dimension * dimension - 1;
    int32_t status = rm_qinfo_gell_mann_vector(dimension, matrix, n, values, count, NULL); return answer(status, values, count);
}
#define ARGS_vector XLOPER12 *a
#define ARGS_density XLOPER12 *a
#define ARGS_pauli XLOPER12 *a, XLOPER12 *b
#define ARGS_gell double a, XLOPER12 *b
#define CALL_vector vector(a)
#define CALL_density density(a)
#define CALL_pauli pauli(a, b)
#define CALL_gell gell(a, b)
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape); __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape) { return CALL_##shape; }
#include "udf_list.h"
#undef UDF
static void text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t n = strlen(source); if (n > 255) { n = 255; }
    for (size_t i = 0; i < n; ++i) { buffer[i+1] = (unsigned char)source[i]; }
    buffer[0] = (XCHAR)n; value->xltype = xltypeStr; value->val.str = buffer;
}
#define TYPE_vector "QQ$"
#define TYPE_density "QQ$"
#define TYPE_pauli "QQQ$"
#define TYPE_gell "QBQ$"
static int register_udf(XLOPER12 *module, const char *proc, const char *type, const char *name, const char *help) {
    XLOPER12 values[9] = {0}; XLOPER12 registered = {0}; XCHAR strings[9][256];
    const char *texts[] = {proc, type, name, "", "", "ricemath qinfo", "", "", help};
    XLOPER12 *args[10]; args[0] = module;
    for (size_t i = 0; i < 9; ++i) { text(&values[i], strings[i], texts[i]); }
    values[4].xltype = xltypeNum; values[4].val.num = 1;
    for (size_t i = 0; i < 9; ++i) { args[i+1] = &values[i]; }
    return callback(xlfRegister, 10, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0}; if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(fn, id, shape, help) ok = register_udf(&module, "xll_" #fn, TYPE_##shape, "QINFO." #id, help) && ok;
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)callback(xlFree, 1, release, NULL); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[256];
    if (action == NULL || !((action->xltype == xltypeInt && action->val.w == 1) || (action->xltype == xltypeNum && action->val.num == 1))) { return error(RM_QINFO_UNKNOWN_ERROR); }
    text(&result, name, "ricemath qinfo"); return &result;
}
