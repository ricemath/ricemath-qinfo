#include <stddef.h>
/* Give cross-target analysis the compiler header that defines size_t. */
#ifdef __clang__
#include <__stddef_size_t.h>
#endif
#include "xll_abi.h"
#include "ricemath_qinfo.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <math.h>
#include <float.h>
#include <string.h>
static XllCallback callback;
static _Thread_local XLOPER12 result, output[8257];
static void text(XLOPER12 *value, XCHAR *buffer, const char *source);
static XLOPER12 *library_version(void) {
    static _Thread_local XCHAR buffer[256];
    text(&result, buffer, rm_qinfo_version()); return &result;
}
static XLOPER12 *error(int32_t status) {
    int32_t kind = rm_qinfo_error_kind(status);
    result.xltype = xltypeErr; result.val.err = (kind == RM_QINFO_INVALID_INPUT || kind == RM_QINFO_NO_VALUE) ? xlerrNum : xlerrValue; return &result;
}
static XLOPER12 *answer(int32_t status, const double *values, size_t n) {
    if (status != 0) { return error(status); }
    if (n == 1) { result.xltype = xltypeNum; result.val.num = values[0]; }
    else {
        for (size_t i = 0; i < n && i < 8257; ++i) { output[i].xltype = xltypeNum; output[i].val.num = values[i]; }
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
static _Thread_local rm_qinfo_complex scratch[16384], matrices[3][4096], complex_out[4096], vectors_out[4096];
static _Thread_local double real_in[3][8192], flat_out[8257];
static int integer(double value, size_t limit) { return value >= 0 && value <= (double)limit && floor(value) == value; }
static XLOPER12 *complex_answer(int32_t status, size_t n, size_t prefix, size_t count) {
    if (status != 0) { return error(status); } if (n > 4096 || prefix + 2*n > 8257) { return error(RM_QINFO_INVALID_INPUT); }
    if (prefix != 0) { flat_out[0] = (double)count; } for (size_t i = 0; i < n; ++i) { flat_out[prefix+2*i] = complex_out[i].re; flat_out[prefix+2*i+1] = complex_out[i].im; } return answer(0, flat_out, prefix+2*n);
}
static XLOPER12 *shape_s0(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , double *, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, flat_out, 64, scratch, 16384, NULL);     return answer(status, flat_out, v0); }
#define ARGS_s0 double v0_arg, XLOPER12 *v1
#define CALL_s0(fn) shape_s0(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s0 "QBQ$"
static XLOPER12 *shape_s1(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , double *, size_t , rm_qinfo_complex *, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, flat_out, 64, vectors_out, 4096, scratch, 16384, NULL);     if (status != 0) { return error(status); } for (size_t i = 0; i < v0*v0; ++i) { flat_out[v0+2*i] = vectors_out[i].re; flat_out[v0+2*i+1] = vectors_out[i].im; } return answer(0, flat_out, v0+2*v0*v0); }
#define ARGS_s1 double v0_arg, XLOPER12 *v1
#define CALL_s1(fn) shape_s1(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s1 "QBQ$"
static XLOPER12 *shape_s2(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , rm_qinfo_complex *, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, complex_out, 4096, scratch, 16384, NULL);     return complex_answer(status, v0*v0, 0, 0); }
#define ARGS_s2 double v0_arg, XLOPER12 *v1
#define CALL_s2(fn) shape_s2(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s2 "QBQ$"
static XLOPER12 *shape_s3(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, complex_out, 4096, NULL);     return complex_answer(status, v0*v0, 0, 0); }
#define ARGS_s3 double v0_arg, XLOPER12 *v1
#define CALL_s3(fn) shape_s3(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s3 "QBQ$"
static XLOPER12 *shape_s4(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , double *, rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s4 double v0_arg, XLOPER12 *v1
#define CALL_s4(fn) shape_s4(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s4 "QBQ$"
static XLOPER12 *shape_s5(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , size_t v2, const rm_qinfo_complex *v3, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1, double v2_arg, XLOPER12 *v3) {     size_t v0 = 0; size_t v1_len = 0; size_t v2 = 0; size_t v3_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len) || !integer(v2_arg, 64) || !read_matrix(v3, matrices[1], &v3_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; v2 = (size_t)v2_arg; int32_t status = fn(v0, matrices[0], v1_len, v2, matrices[1], v3_len, complex_out, 4096, NULL);     return complex_answer(status, v0*v0*v2*v2, 0, 0); }
#define ARGS_s5 double v0_arg, XLOPER12 *v1, double v2_arg, XLOPER12 *v3
#define CALL_s5(fn) shape_s5(rm_qinfo_##fn, v0_arg, v1, v2_arg, v3)
#define TYPE_s5 "QBQBQ$"
static XLOPER12 *shape_s6(int32_t (*fn)(size_t v0, size_t v1, int32_t v2, const rm_qinfo_complex *v3, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, double v1_arg, double v2_arg, XLOPER12 *v3) {     size_t v0 = 0; size_t v1 = 0; int32_t v2 = 0; size_t v3_len = 0; if (!integer(v0_arg, 64) || !integer(v1_arg, 64) || !integer(v2_arg, 64) || !read_matrix(v3, matrices[0], &v3_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; v1 = (size_t)v1_arg; v2 = (int32_t)v2_arg; int32_t status = fn(v0, v1, v2, matrices[0], v3_len, complex_out, 4096, NULL);     return complex_answer(status, (v2 == 0 ? v0*v0 : v1*v1), 0, 0); }
#define ARGS_s6 double v0_arg, double v1_arg, double v2_arg, XLOPER12 *v3
#define CALL_s6(fn) shape_s6(rm_qinfo_##fn, v0_arg, v1_arg, v2_arg, v3)
#define TYPE_s6 "QBBBQ$"
static XLOPER12 *shape_s7(int32_t (*fn)(size_t v0, size_t v1, int32_t v2, const rm_qinfo_complex *v3, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, double v1_arg, double v2_arg, XLOPER12 *v3) {     size_t v0 = 0; size_t v1 = 0; int32_t v2 = 0; size_t v3_len = 0; if (!integer(v0_arg, 64) || !integer(v1_arg, 64) || !integer(v2_arg, 64) || !read_matrix(v3, matrices[0], &v3_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; v1 = (size_t)v1_arg; v2 = (int32_t)v2_arg; int32_t status = fn(v0, v1, v2, matrices[0], v3_len, complex_out, 4096, NULL);     return complex_answer(status, v0*v0*v1*v1, 0, 0); }
#define ARGS_s7 double v0_arg, double v1_arg, double v2_arg, XLOPER12 *v3
#define CALL_s7(fn) shape_s7(rm_qinfo_##fn, v0_arg, v1_arg, v2_arg, v3)
#define TYPE_s7 "QBBBQ$"
static XLOPER12 *shape_s8(int32_t (*fn)(size_t v0, size_t v1, const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , double *, rm_qinfo_error_detail *), double v0_arg, double v1_arg, XLOPER12 *v2) {     size_t v0 = 0; size_t v1 = 0; size_t v2_len = 0; if (!integer(v0_arg, 64) || !integer(v1_arg, 64) || !read_matrix(v2, matrices[0], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; v1 = (size_t)v1_arg; int32_t status = fn(v0, v1, matrices[0], v2_len, scratch, 16384, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s8 double v0_arg, double v1_arg, XLOPER12 *v2
#define CALL_s8(fn) shape_s8(rm_qinfo_##fn, v0_arg, v1_arg, v2)
#define TYPE_s8 "QBBQ$"
static XLOPER12 *shape_s9(int32_t (*fn)(const double *v0, size_t , double *, rm_qinfo_error_detail *), XLOPER12 *v0) {     size_t v0_len = 0; if (!read_slice(v0, real_in[0], 8192, &v0_len)) { return error(RM_QINFO_INVALID_INPUT); }      int32_t status = fn(real_in[0], v0_len, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s9 XLOPER12 *v0
#define CALL_s9(fn) shape_s9(rm_qinfo_##fn, v0)
#define TYPE_s9 "QQ$"
static XLOPER12 *shape_s10(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , rm_qinfo_complex *, size_t , double *, rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, scratch, 16384, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s10 double v0_arg, XLOPER12 *v1
#define CALL_s10(fn) shape_s10(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s10 "QBQ$"
static XLOPER12 *shape_s11(int32_t (*fn)(size_t v0, double v1, const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , double *, rm_qinfo_error_detail *), double v0_arg, double v1_arg, XLOPER12 *v2) {     size_t v0 = 0; double v1 = v1_arg; size_t v2_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v2, matrices[0], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, v1, matrices[0], v2_len, scratch, 16384, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s11 double v0_arg, double v1_arg, XLOPER12 *v2
#define CALL_s11(fn) shape_s11(rm_qinfo_##fn, v0_arg, v1_arg, v2)
#define TYPE_s11 "QBBQ$"
static XLOPER12 *shape_s12(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , double *, rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1, XLOPER12 *v2) {     size_t v0 = 0; size_t v1_len = 0; size_t v2_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len) || !read_matrix(v2, matrices[1], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, matrices[1], v2_len, scratch, 16384, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s12 double v0_arg, XLOPER12 *v1, XLOPER12 *v2
#define CALL_s12(fn) shape_s12(rm_qinfo_##fn, v0_arg, v1, v2)
#define TYPE_s12 "QBQQ$"
static XLOPER12 *shape_s13(int32_t (*fn)(const rm_qinfo_complex *v0, size_t , rm_qinfo_complex *, size_t , double *, rm_qinfo_error_detail *), XLOPER12 *v0) {     size_t v0_len = 0; if (!read_matrix(v0, matrices[0], &v0_len)) { return error(RM_QINFO_INVALID_INPUT); }      int32_t status = fn(matrices[0], v0_len, scratch, 16384, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s13 XLOPER12 *v0
#define CALL_s13(fn) shape_s13(rm_qinfo_##fn, v0)
#define TYPE_s13 "QQ$"
static XLOPER12 *shape_s14(int32_t (*fn)(int32_t v0, double v1, rm_qinfo_complex *, size_t , size_t *, rm_qinfo_error_detail *), double v0_arg, double v1_arg) {     int32_t v0 = 0; double v1 = v1_arg; size_t count = 0; if (!integer(v0_arg, 64)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (int32_t)v0_arg; int32_t status = fn(v0, v1, complex_out, 4096, &count, NULL);     return complex_answer(status, 4*count, 1, count); }
#define ARGS_s14 double v0_arg, double v1_arg
#define CALL_s14(fn) shape_s14(rm_qinfo_##fn, v0_arg, v1_arg)
#define TYPE_s14 "QBB$"
static XLOPER12 *shape_s15(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1, XLOPER12 *v2) {     size_t v0 = 0; size_t v1_len = 0; size_t v2_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len) || !read_matrix(v2, matrices[1], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, matrices[1], v2_len, complex_out, 4096, scratch, 16384, NULL);     return complex_answer(status, v0*v0, 0, 0); }
#define ARGS_s15 double v0_arg, XLOPER12 *v1, XLOPER12 *v2
#define CALL_s15(fn) shape_s15(rm_qinfo_##fn, v0_arg, v1, v2)
#define TYPE_s15 "QBQQ$"
static XLOPER12 *shape_s16(int32_t (*fn)(size_t v0, double v1, const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, double v1_arg, XLOPER12 *v2) {     size_t v0 = 0; double v1 = v1_arg; size_t v2_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v2, matrices[0], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, v1, matrices[0], v2_len, complex_out, 4096, NULL);     return complex_answer(status, v0*v0, 0, 0); }
#define ARGS_s16 double v0_arg, double v1_arg, XLOPER12 *v2
#define CALL_s16(fn) shape_s16(rm_qinfo_##fn, v0_arg, v1_arg, v2)
#define TYPE_s16 "QBBQ$"
static XLOPER12 *shape_s17(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, complex_out, 4096, NULL);     return complex_answer(status, v0*v0*v0*v0, 0, 0); }
#define ARGS_s17 double v0_arg, XLOPER12 *v1
#define CALL_s17(fn) shape_s17(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s17 "QBQ$"
static XLOPER12 *shape_s18(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , double *, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 3) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, flat_out, 4096, scratch, 16384, NULL);     return answer(status, flat_out, ((size_t)1 << (4*v0))); }
#define ARGS_s18 double v0_arg, XLOPER12 *v1
#define CALL_s18(fn) shape_s18(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s18 "QBQ$"
static XLOPER12 *shape_s19(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , rm_qinfo_complex *, size_t , rm_qinfo_complex *, size_t , size_t *, rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; size_t count = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, complex_out, 4096, scratch, 16384, &count, NULL);     return complex_answer(status, count*v0*v0, 1, count); }
#define ARGS_s19 double v0_arg, XLOPER12 *v1
#define CALL_s19(fn) shape_s19(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s19 "QBQ$"
static XLOPER12 *shape_s20(int32_t (*fn)(size_t v0, const double *v1, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_slice(v1, real_in[0], 8192, &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, real_in[0], v1_len, complex_out, 4096, NULL);     return complex_answer(status, v0, 0, 0); }
#define ARGS_s20 double v0_arg, XLOPER12 *v1
#define CALL_s20(fn) shape_s20(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s20 "QBQ$"
static XLOPER12 *shape_s21(int32_t (*fn)(size_t v0, const double *v1, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; if (!integer(v0_arg, 64) || !read_slice(v1, real_in[0], 8192, &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, real_in[0], v1_len, complex_out, 4096, NULL);     return complex_answer(status, v0*v0, 0, 0); }
#define ARGS_s21 double v0_arg, XLOPER12 *v1
#define CALL_s21(fn) shape_s21(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s21 "QBQ$"
static XLOPER12 *shape_s22(int32_t (*fn)(double v0, double v1, double v2, rm_qinfo_complex *, size_t , size_t *, rm_qinfo_error_detail *), double v0_arg, double v1_arg, double v2_arg) {     double v0 = v0_arg; double v1 = v1_arg; double v2 = v2_arg; size_t count = 0; if (0) { return error(RM_QINFO_INVALID_INPUT); }      int32_t status = fn(v0, v1, v2, complex_out, 4096, &count, NULL);     return complex_answer(status, 4*count, 1, count); }
#define ARGS_s22 double v0_arg, double v1_arg, double v2_arg
#define CALL_s22(fn) shape_s22(rm_qinfo_##fn, v0_arg, v1_arg, v2_arg)
#define TYPE_s22 "QBBB$"
static XLOPER12 *shape_s23(int32_t (*fn)(double v0, double v1, rm_qinfo_complex *, size_t , size_t *, rm_qinfo_error_detail *), double v0_arg, double v1_arg) {     double v0 = v0_arg; double v1 = v1_arg; size_t count = 0; if (0) { return error(RM_QINFO_INVALID_INPUT); }      int32_t status = fn(v0, v1, complex_out, 4096, &count, NULL);     return complex_answer(status, 4*count, 1, count); }
#define ARGS_s23 double v0_arg, double v1_arg
#define CALL_s23(fn) shape_s23(rm_qinfo_##fn, v0_arg, v1_arg)
#define TYPE_s23 "QBB$"
static XLOPER12 *shape_s24(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , const rm_qinfo_complex *v2, size_t , double *, rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1, XLOPER12 *v2) {     size_t v0 = 0; size_t v1_len = 0; size_t v2_len = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len) || !read_matrix(v2, matrices[1], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, matrices[1], v2_len, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s24 double v0_arg, XLOPER12 *v1, XLOPER12 *v2
#define CALL_s24(fn) shape_s24(rm_qinfo_##fn, v0_arg, v1, v2)
#define TYPE_s24 "QBQQ$"
static XLOPER12 *shape_s25(int32_t (*fn)(const size_t *v0, size_t , const int32_t *v1, size_t , const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , size_t *, rm_qinfo_error_detail *), XLOPER12 *v0, XLOPER12 *v1, XLOPER12 *v2) {     size_t v0_len = 0; size_t  v0_codes[64]; /* Integer slice validated before conversion. */ size_t v1_len = 0; int32_t  v1_codes[64]; /* Integer slice validated before conversion. */ size_t v2_len = 0; size_t count = 0; if (!read_slice(v0, real_in[0], 8192, &v0_len) || v0_len > 64 || !read_slice(v1, real_in[1], 8192, &v1_len) || v1_len > 64 || !read_matrix(v2, matrices[2], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     for (size_t i = 0; i < v0_len; ++i) { if (!integer(real_in[0][i], 64)) { return error(RM_QINFO_INVALID_INPUT); } v0_codes[i] = (size_t)real_in[0][i]; } for (size_t i = 0; i < v1_len; ++i) { if (!integer(real_in[1][i], 1)) { return error(RM_QINFO_INVALID_INPUT); } v1_codes[i] = (int32_t)real_in[1][i]; } int32_t status = fn(v0_codes, v0_len, v1_codes, v1_len, matrices[2], v2_len, complex_out, 4096, &count, NULL);     return complex_answer(status, count*count, 1, count); }
#define ARGS_s25 XLOPER12 *v0, XLOPER12 *v1, XLOPER12 *v2
#define CALL_s25(fn) shape_s25(rm_qinfo_##fn, v0, v1, v2)
#define TYPE_s25 "QQQQ$"
static XLOPER12 *shape_s26(int32_t (*fn)(const size_t *v0, size_t , const size_t *v1, size_t , const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), XLOPER12 *v0, XLOPER12 *v1, XLOPER12 *v2) {     size_t v0_len = 0; size_t  v0_codes[64]; /* Integer slice validated before conversion. */ size_t v1_len = 0; size_t  v1_codes[64]; /* Integer slice validated before conversion. */ size_t v2_len = 0; if (!read_slice(v0, real_in[0], 8192, &v0_len) || v0_len > 64 || !read_slice(v1, real_in[1], 8192, &v1_len) || v1_len > 64 || !read_matrix(v2, matrices[2], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     for (size_t i = 0; i < v0_len; ++i) { if (!integer(real_in[0][i], 64)) { return error(RM_QINFO_INVALID_INPUT); } v0_codes[i] = (size_t)real_in[0][i]; } for (size_t i = 0; i < v1_len; ++i) { if (!integer(real_in[1][i], 64)) { return error(RM_QINFO_INVALID_INPUT); } v1_codes[i] = (size_t)real_in[1][i]; } int32_t status = fn(v0_codes, v0_len, v1_codes, v1_len, matrices[2], v2_len, complex_out, 4096, NULL);     return complex_answer(status, v2_len, 0, 0); }
#define ARGS_s26 XLOPER12 *v0, XLOPER12 *v1, XLOPER12 *v2
#define CALL_s26(fn) shape_s26(rm_qinfo_##fn, v0, v1, v2)
#define TYPE_s26 "QQQQ$"
static XLOPER12 *shape_s27(int32_t (*fn)(const rm_qinfo_complex *v0, size_t , double *, rm_qinfo_error_detail *), XLOPER12 *v0) {     size_t v0_len = 0; if (!read_matrix(v0, matrices[0], &v0_len)) { return error(RM_QINFO_INVALID_INPUT); }      int32_t status = fn(matrices[0], v0_len, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s27 XLOPER12 *v0
#define CALL_s27(fn) shape_s27(rm_qinfo_##fn, v0)
#define TYPE_s27 "QQ$"
static XLOPER12 *shape_s28(int32_t (*fn)(size_t v0, size_t v1, const rm_qinfo_complex *v2, size_t , double *, rm_qinfo_error_detail *), double v0_arg, double v1_arg, XLOPER12 *v2) {     size_t v0 = 0; size_t v1 = 0; size_t v2_len = 0; if (!integer(v0_arg, 64) || !integer(v1_arg, 64) || !read_matrix(v2, matrices[0], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; v1 = (size_t)v1_arg; int32_t status = fn(v0, v1, matrices[0], v2_len, flat_out, NULL);     return answer(status, flat_out, 1); }
#define ARGS_s28 double v0_arg, double v1_arg, XLOPER12 *v2
#define CALL_s28(fn) shape_s28(rm_qinfo_##fn, v0_arg, v1_arg, v2)
#define TYPE_s28 "QBBQ$"
static XLOPER12 *shape_s29(int32_t (*fn)(size_t v0, size_t v1, const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, double v1_arg, XLOPER12 *v2) {     size_t v0 = 0; size_t v1 = 0; size_t v2_len = 0; if (!integer(v0_arg, 64) || !integer(v1_arg, 64) || !read_matrix(v2, matrices[0], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; v1 = (size_t)v1_arg; int32_t status = fn(v0, v1, matrices[0], v2_len, complex_out, 4096, NULL);     return complex_answer(status, v0*v0*v1*v1, 0, 0); }
#define ARGS_s29 double v0_arg, double v1_arg, XLOPER12 *v2
#define CALL_s29(fn) shape_s29(rm_qinfo_##fn, v0_arg, v1_arg, v2)
#define TYPE_s29 "QBBQ$"
static XLOPER12 *shape_s30(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , rm_qinfo_complex *, size_t , size_t *, rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1) {     size_t v0 = 0; size_t v1_len = 0; size_t count = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, complex_out, 4096, &count, NULL);     return complex_answer(status, v1_len, 1, count); }
#define ARGS_s30 double v0_arg, XLOPER12 *v1
#define CALL_s30(fn) shape_s30(rm_qinfo_##fn, v0_arg, v1)
#define TYPE_s30 "QBQ$"
static XLOPER12 *shape_s31(int32_t (*fn)(size_t v0, size_t v1, const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , rm_qinfo_error_detail *), double v0_arg, double v1_arg, XLOPER12 *v2) {     size_t v0 = 0; size_t v1 = 0; size_t v2_len = 0; if (!integer(v0_arg, 64) || !integer(v1_arg, 64) || !read_matrix(v2, matrices[0], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; v1 = (size_t)v1_arg; int32_t status = fn(v0, v1, matrices[0], v2_len, complex_out, 4096, NULL);     return complex_answer(status, v2_len, 0, 0); }
#define ARGS_s31 double v0_arg, double v1_arg, XLOPER12 *v2
#define CALL_s31(fn) shape_s31(rm_qinfo_##fn, v0_arg, v1_arg, v2)
#define TYPE_s31 "QBBQ$"
static XLOPER12 *shape_s32(int32_t (*fn)(size_t v0, const rm_qinfo_complex *v1, size_t , const rm_qinfo_complex *v2, size_t , rm_qinfo_complex *, size_t , rm_qinfo_complex *, size_t , size_t *, rm_qinfo_error_detail *), double v0_arg, XLOPER12 *v1, XLOPER12 *v2) {     size_t v0 = 0; size_t v1_len = 0; size_t v2_len = 0; size_t count = 0; if (!integer(v0_arg, 64) || !read_matrix(v1, matrices[0], &v1_len) || !read_matrix(v2, matrices[1], &v2_len)) { return error(RM_QINFO_INVALID_INPUT); }     v0 = (size_t)v0_arg; int32_t status = fn(v0, matrices[0], v1_len, matrices[1], v2_len, complex_out, 4096, scratch, 16384, &count, NULL);     return complex_answer(status, count*count, 1, count); }
#define ARGS_s32 double v0_arg, XLOPER12 *v1, XLOPER12 *v2
#define CALL_s32(fn) shape_s32(rm_qinfo_##fn, v0_arg, v1, v2)
#define TYPE_s32 "QBQQ$"
#define ARGS_vector XLOPER12 *a
#define ARGS_version void
#define CALL_version(fn) library_version()
#define TYPE_version "Q$"
#define ARGS_density XLOPER12 *a
#define ARGS_pauli XLOPER12 *a, XLOPER12 *b
#define ARGS_gell double a, XLOPER12 *b
#define CALL_vector(fn) vector(a)
#define CALL_density(fn) density(a)
#define CALL_pauli(fn) pauli(a, b)
#define CALL_gell(fn) gell(a, b)
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape); __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape) { return CALL_##shape(fn); }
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
#define UDF(fn, id, shape, help) ok = register_udf(&module, "xll_" #fn, TYPE_##shape, "QINFO." #id, help) & ok;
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
