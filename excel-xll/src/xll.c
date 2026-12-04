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
static _Thread_local XLOPER12 result, output[8257];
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
static XLOPER12 *shape_hermitian_eigenvalues(int32_t (*fn)(size_t d, const rm_qinfo_complex *a, size_t a_len, double *values, size_t values_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *a) {
    size_t d = 0; size_t a_len = 0; if (!integer(d_arg, 64) || !read_matrix(a, matrices[0], &a_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], a_len, flat_out, 64, scratch, 16384, NULL);
    return answer(status, flat_out, d);
}
#define ARGS_hermitian_eigenvalues double d_arg, XLOPER12 *a
#define CALL_hermitian_eigenvalues(fn) shape_hermitian_eigenvalues(rm_qinfo_##fn, d_arg, a)
#define TYPE_hermitian_eigenvalues "QBQ$"
static XLOPER12 *shape_hermitian_eigen(int32_t (*fn)(size_t d, const rm_qinfo_complex *a, size_t a_len, double *values, size_t values_len, rm_qinfo_complex *vectors, size_t vectors_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *a) {
    size_t d = 0; size_t a_len = 0; if (!integer(d_arg, 64) || !read_matrix(a, matrices[0], &a_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], a_len, flat_out, 64, vectors_out, 4096, scratch, 16384, NULL);
    if (status != 0) { return error(status); } for (size_t i = 0; i < d*d; ++i) { flat_out[d+2*i] = vectors_out[i].re; flat_out[d+2*i+1] = vectors_out[i].im; } return answer(0, flat_out, d+2*d*d);
}
#define ARGS_hermitian_eigen double d_arg, XLOPER12 *a
#define CALL_hermitian_eigen(fn) shape_hermitian_eigen(rm_qinfo_##fn, d_arg, a)
#define TYPE_hermitian_eigen "QBQ$"
static XLOPER12 *shape_psd_sqrt(int32_t (*fn)(size_t d, const rm_qinfo_complex *a, size_t a_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *a) {
    size_t d = 0; size_t a_len = 0; if (!integer(d_arg, 64) || !read_matrix(a, matrices[0], &a_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], a_len, complex_out, 4096, scratch, 16384, NULL);
    return complex_answer(status, d*d, 0, 0);
}
#define ARGS_psd_sqrt double d_arg, XLOPER12 *a
#define CALL_psd_sqrt(fn) shape_psd_sqrt(rm_qinfo_##fn, d_arg, a)
#define TYPE_psd_sqrt "QBQ$"
static XLOPER12 *shape_density_from_ket(int32_t (*fn)(size_t d, const rm_qinfo_complex *ket, size_t ket_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *ket) {
    size_t d = 0; size_t ket_len = 0; if (!integer(d_arg, 64) || !read_matrix(ket, matrices[0], &ket_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], ket_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d, 0, 0);
}
#define ARGS_density_from_ket double d_arg, XLOPER12 *ket
#define CALL_density_from_ket(fn) shape_density_from_ket(rm_qinfo_##fn, d_arg, ket)
#define TYPE_density_from_ket "QBQ$"
static XLOPER12 *shape_purity(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho) {
    size_t d = 0; size_t rho_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_purity double d_arg, XLOPER12 *rho
#define CALL_purity(fn) shape_purity(rm_qinfo_##fn, d_arg, rho)
#define TYPE_purity "QBQ$"
static XLOPER12 *shape_kron(int32_t (*fn)(size_t da, const rm_qinfo_complex *a, size_t a_len, size_t db, const rm_qinfo_complex *b, size_t b_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double da_arg, XLOPER12 *a, double db_arg, XLOPER12 *b) {
    size_t da = 0; size_t a_len = 0; size_t db = 0; size_t b_len = 0; if (!integer(da_arg, 64) || !read_matrix(a, matrices[0], &a_len) || !integer(db_arg, 64) || !read_matrix(b, matrices[1], &b_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, matrices[0], a_len, db, matrices[1], b_len, complex_out, 4096, NULL);
    return complex_answer(status, da*da*db*db, 0, 0);
}
#define ARGS_kron double da_arg, XLOPER12 *a, double db_arg, XLOPER12 *b
#define CALL_kron(fn) shape_kron(rm_qinfo_##fn, da_arg, a, db_arg, b)
#define TYPE_kron "QBQBQ$"
static XLOPER12 *shape_partial_trace(int32_t (*fn)(size_t da, size_t db, int32_t keep, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double da_arg, double db_arg, double keep_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; int32_t keep = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !integer(keep_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; keep = (int32_t)keep_arg; int32_t status = fn(da, db, keep, matrices[0], rho_len, complex_out, 4096, NULL);
    return complex_answer(status, (keep == 0 ? da*da : db*db), 0, 0);
}
#define ARGS_partial_trace double da_arg, double db_arg, double keep_arg, XLOPER12 *rho
#define CALL_partial_trace(fn) shape_partial_trace(rm_qinfo_##fn, da_arg, db_arg, keep_arg, rho)
#define TYPE_partial_trace "QBBBQ$"
static XLOPER12 *shape_partial_transpose(int32_t (*fn)(size_t da, size_t db, int32_t which, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double da_arg, double db_arg, double which_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; int32_t which = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !integer(which_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; which = (int32_t)which_arg; int32_t status = fn(da, db, which, matrices[0], rho_len, complex_out, 4096, NULL);
    return complex_answer(status, da*da*db*db, 0, 0);
}
#define ARGS_partial_transpose double da_arg, double db_arg, double which_arg, XLOPER12 *rho
#define CALL_partial_transpose(fn) shape_partial_transpose(rm_qinfo_##fn, da_arg, db_arg, which_arg, rho)
#define TYPE_partial_transpose "QBBBQ$"
static XLOPER12 *shape_negativity(int32_t (*fn)(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double da_arg, double db_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, db, matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_negativity double da_arg, double db_arg, XLOPER12 *rho
#define CALL_negativity(fn) shape_negativity(rm_qinfo_##fn, da_arg, db_arg, rho)
#define TYPE_negativity "QBBQ$"
static XLOPER12 *shape_log_negativity(int32_t (*fn)(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double da_arg, double db_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, db, matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_log_negativity double da_arg, double db_arg, XLOPER12 *rho
#define CALL_log_negativity(fn) shape_log_negativity(rm_qinfo_##fn, da_arg, db_arg, rho)
#define TYPE_log_negativity "QBBQ$"
static XLOPER12 *shape_shannon_entropy(int32_t (*fn)(const double *p, size_t p_len, double *result, rm_qinfo_error_detail *detail), XLOPER12 *p) {
    size_t p_len = 0; if (!read_slice(p, real_in[0], 8192, &p_len)) { return error(RM_QINFO_INVALID_INPUT); }
     int32_t status = fn(real_in[0], p_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_shannon_entropy XLOPER12 *p
#define CALL_shannon_entropy(fn) shape_shannon_entropy(rm_qinfo_##fn, p)
#define TYPE_shannon_entropy "QQ$"
static XLOPER12 *shape_von_neumann_entropy(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho) {
    size_t d = 0; size_t rho_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_von_neumann_entropy double d_arg, XLOPER12 *rho
#define CALL_von_neumann_entropy(fn) shape_von_neumann_entropy(rm_qinfo_##fn, d_arg, rho)
#define TYPE_von_neumann_entropy "QBQ$"
static XLOPER12 *shape_renyi_entropy(int32_t (*fn)(size_t d, double alpha, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double d_arg, double alpha_arg, XLOPER12 *rho) {
    size_t d = 0; double alpha = alpha_arg; size_t rho_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, alpha, matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_renyi_entropy double d_arg, double alpha_arg, XLOPER12 *rho
#define CALL_renyi_entropy(fn) shape_renyi_entropy(rm_qinfo_##fn, d_arg, alpha_arg, rho)
#define TYPE_renyi_entropy "QBBQ$"
static XLOPER12 *shape_relative_entropy(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho, XLOPER12 *sigma) {
    size_t d = 0; size_t rho_len = 0; size_t sigma_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len) || !read_matrix(sigma, matrices[1], &sigma_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, matrices[1], sigma_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_relative_entropy double d_arg, XLOPER12 *rho, XLOPER12 *sigma
#define CALL_relative_entropy(fn) shape_relative_entropy(rm_qinfo_##fn, d_arg, rho, sigma)
#define TYPE_relative_entropy "QBQQ$"
static XLOPER12 *shape_fidelity(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho, XLOPER12 *sigma) {
    size_t d = 0; size_t rho_len = 0; size_t sigma_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len) || !read_matrix(sigma, matrices[1], &sigma_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, matrices[1], sigma_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_fidelity double d_arg, XLOPER12 *rho, XLOPER12 *sigma
#define CALL_fidelity(fn) shape_fidelity(rm_qinfo_##fn, d_arg, rho, sigma)
#define TYPE_fidelity "QBQQ$"
static XLOPER12 *shape_trace_distance(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho, XLOPER12 *sigma) {
    size_t d = 0; size_t rho_len = 0; size_t sigma_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len) || !read_matrix(sigma, matrices[1], &sigma_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, matrices[1], sigma_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_trace_distance double d_arg, XLOPER12 *rho, XLOPER12 *sigma
#define CALL_trace_distance(fn) shape_trace_distance(rm_qinfo_##fn, d_arg, rho, sigma)
#define TYPE_trace_distance "QBQQ$"
static XLOPER12 *shape_bures_distance(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho, XLOPER12 *sigma) {
    size_t d = 0; size_t rho_len = 0; size_t sigma_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len) || !read_matrix(sigma, matrices[1], &sigma_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, matrices[1], sigma_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_bures_distance double d_arg, XLOPER12 *rho, XLOPER12 *sigma
#define CALL_bures_distance(fn) shape_bures_distance(rm_qinfo_##fn, d_arg, rho, sigma)
#define TYPE_bures_distance "QBQQ$"
static XLOPER12 *shape_concurrence(int32_t (*fn)(const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), XLOPER12 *rho) {
    size_t rho_len = 0; if (!read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
     int32_t status = fn(matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_concurrence XLOPER12 *rho
#define CALL_concurrence(fn) shape_concurrence(rm_qinfo_##fn, rho)
#define TYPE_concurrence "QQ$"
static XLOPER12 *shape_entanglement_of_formation(int32_t (*fn)(const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), XLOPER12 *rho) {
    size_t rho_len = 0; if (!read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
     int32_t status = fn(matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_entanglement_of_formation XLOPER12 *rho
#define CALL_entanglement_of_formation(fn) shape_entanglement_of_formation(rm_qinfo_##fn, rho)
#define TYPE_entanglement_of_formation "QQ$"
static XLOPER12 *shape_qubit_channel_kraus(int32_t (*fn)(int32_t channel, double p, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail), double channel_arg, double p_arg) {
    int32_t channel = 0; double p = p_arg; size_t count = 0; if (!integer(channel_arg, 64)) { return error(RM_QINFO_INVALID_INPUT); }
    channel = (int32_t)channel_arg; int32_t status = fn(channel, p, complex_out, 4096, &count, NULL);
    return complex_answer(status, 4*count, 1, count);
}
#define ARGS_qubit_channel_kraus double channel_arg, double p_arg
#define CALL_qubit_channel_kraus(fn) shape_qubit_channel_kraus(rm_qinfo_##fn, channel_arg, p_arg)
#define TYPE_qubit_channel_kraus "QBB$"
static XLOPER12 *shape_apply_kraus(int32_t (*fn)(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *kraus, XLOPER12 *rho) {
    size_t d = 0; size_t kraus_len = 0; size_t rho_len = 0; if (!integer(d_arg, 64) || !read_matrix(kraus, matrices[0], &kraus_len) || !read_matrix(rho, matrices[1], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], kraus_len, matrices[1], rho_len, complex_out, 4096, scratch, 16384, NULL);
    return complex_answer(status, d*d, 0, 0);
}
#define ARGS_apply_kraus double d_arg, XLOPER12 *kraus, XLOPER12 *rho
#define CALL_apply_kraus(fn) shape_apply_kraus(rm_qinfo_##fn, d_arg, kraus, rho)
#define TYPE_apply_kraus "QBQQ$"
static XLOPER12 *shape_depolarize(int32_t (*fn)(size_t d, double p, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, double p_arg, XLOPER12 *rho) {
    size_t d = 0; double p = p_arg; size_t rho_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, p, matrices[0], rho_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d, 0, 0);
}
#define ARGS_depolarize double d_arg, double p_arg, XLOPER12 *rho
#define CALL_depolarize(fn) shape_depolarize(rm_qinfo_##fn, d_arg, p_arg, rho)
#define TYPE_depolarize "QBBQ$"
static XLOPER12 *shape_choi_from_kraus(int32_t (*fn)(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *kraus) {
    size_t d = 0; size_t kraus_len = 0; if (!integer(d_arg, 64) || !read_matrix(kraus, matrices[0], &kraus_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], kraus_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d*d*d, 0, 0);
}
#define ARGS_choi_from_kraus double d_arg, XLOPER12 *kraus
#define CALL_choi_from_kraus(fn) shape_choi_from_kraus(rm_qinfo_##fn, d_arg, kraus)
#define TYPE_choi_from_kraus "QBQ$"
static XLOPER12 *shape_superoperator_from_kraus(int32_t (*fn)(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *kraus) {
    size_t d = 0; size_t kraus_len = 0; if (!integer(d_arg, 64) || !read_matrix(kraus, matrices[0], &kraus_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], kraus_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d*d*d, 0, 0);
}
#define ARGS_superoperator_from_kraus double d_arg, XLOPER12 *kraus
#define CALL_superoperator_from_kraus(fn) shape_superoperator_from_kraus(rm_qinfo_##fn, d_arg, kraus)
#define TYPE_superoperator_from_kraus "QBQ$"
static XLOPER12 *shape_ptm_from_kraus(int32_t (*fn)(size_t n_qubits, const rm_qinfo_complex *kraus, size_t kraus_len, double *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, rm_qinfo_error_detail *detail), double n_qubits_arg, XLOPER12 *kraus) {
    size_t n_qubits = 0; size_t kraus_len = 0; if (!integer(n_qubits_arg, 3) || !read_matrix(kraus, matrices[0], &kraus_len)) { return error(RM_QINFO_INVALID_INPUT); }
    n_qubits = (size_t)n_qubits_arg; int32_t status = fn(n_qubits, matrices[0], kraus_len, flat_out, 4096, scratch, 16384, NULL);
    return answer(status, flat_out, ((size_t)1 << (4*n_qubits)));
}
#define ARGS_ptm_from_kraus double n_qubits_arg, XLOPER12 *kraus
#define CALL_ptm_from_kraus(fn) shape_ptm_from_kraus(rm_qinfo_##fn, n_qubits_arg, kraus)
#define TYPE_ptm_from_kraus "QBQ$"
static XLOPER12 *shape_kraus_from_choi(int32_t (*fn)(size_t d, const rm_qinfo_complex *choi, size_t choi_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *choi) {
    size_t d = 0; size_t choi_len = 0; size_t count = 0; if (!integer(d_arg, 64) || !read_matrix(choi, matrices[0], &choi_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], choi_len, complex_out, 4096, scratch, 16384, &count, NULL);
    return complex_answer(status, count*d*d, 1, count);
}
#define ARGS_kraus_from_choi double d_arg, XLOPER12 *choi
#define CALL_kraus_from_choi(fn) shape_kraus_from_choi(rm_qinfo_##fn, d_arg, choi)
#define TYPE_kraus_from_choi "QBQ$"
static XLOPER12 *shape_haar_state(int32_t (*fn)(size_t d, const double *normals, size_t normals_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *normals) {
    size_t d = 0; size_t normals_len = 0; if (!integer(d_arg, 64) || !read_slice(normals, real_in[0], 8192, &normals_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, real_in[0], normals_len, complex_out, 4096, NULL);
    return complex_answer(status, d, 0, 0);
}
#define ARGS_haar_state double d_arg, XLOPER12 *normals
#define CALL_haar_state(fn) shape_haar_state(rm_qinfo_##fn, d_arg, normals)
#define TYPE_haar_state "QBQ$"
static XLOPER12 *shape_haar_unitary(int32_t (*fn)(size_t d, const double *normals, size_t normals_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *normals) {
    size_t d = 0; size_t normals_len = 0; if (!integer(d_arg, 64) || !read_slice(normals, real_in[0], 8192, &normals_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, real_in[0], normals_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d, 0, 0);
}
#define ARGS_haar_unitary double d_arg, XLOPER12 *normals
#define CALL_haar_unitary(fn) shape_haar_unitary(rm_qinfo_##fn, d_arg, normals)
#define TYPE_haar_unitary "QBQ$"
static XLOPER12 *shape_density_from_gell_mann(int32_t (*fn)(size_t d, const double *r, size_t r_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *r) {
    size_t d = 0; size_t r_len = 0; if (!integer(d_arg, 64) || !read_slice(r, real_in[0], 8192, &r_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, real_in[0], r_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d, 0, 0);
}
#define ARGS_density_from_gell_mann double d_arg, XLOPER12 *r
#define CALL_density_from_gell_mann(fn) shape_density_from_gell_mann(rm_qinfo_##fn, d_arg, r)
#define TYPE_density_from_gell_mann "QBQ$"
static XLOPER12 *shape_pauli_channel_kraus(int32_t (*fn)(double px, double py, double pz, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail), double px_arg, double py_arg, double pz_arg) {
    double px = px_arg; double py = py_arg; double pz = pz_arg; size_t count = 0; if (0) { return error(RM_QINFO_INVALID_INPUT); }
     int32_t status = fn(px, py, pz, complex_out, 4096, &count, NULL);
    return complex_answer(status, 4*count, 1, count);
}
#define ARGS_pauli_channel_kraus double px_arg, double py_arg, double pz_arg
#define CALL_pauli_channel_kraus(fn) shape_pauli_channel_kraus(rm_qinfo_##fn, px_arg, py_arg, pz_arg)
#define TYPE_pauli_channel_kraus "QBBB$"
static XLOPER12 *shape_generalized_amplitude_damping_kraus(int32_t (*fn)(double gamma, double p, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail), double gamma_arg, double p_arg) {
    double gamma = gamma_arg; double p = p_arg; size_t count = 0; if (0) { return error(RM_QINFO_INVALID_INPUT); }
     int32_t status = fn(gamma, p, complex_out, 4096, &count, NULL);
    return complex_answer(status, 4*count, 1, count);
}
#define ARGS_generalized_amplitude_damping_kraus double gamma_arg, double p_arg
#define CALL_generalized_amplitude_damping_kraus(fn) shape_generalized_amplitude_damping_kraus(rm_qinfo_##fn, gamma_arg, p_arg)
#define TYPE_generalized_amplitude_damping_kraus "QBB$"
static XLOPER12 *shape_process_fidelity(int32_t (*fn)(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *target, size_t target_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *kraus, XLOPER12 *target) {
    size_t d = 0; size_t kraus_len = 0; size_t target_len = 0; if (!integer(d_arg, 64) || !read_matrix(kraus, matrices[0], &kraus_len) || !read_matrix(target, matrices[1], &target_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], kraus_len, matrices[1], target_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_process_fidelity double d_arg, XLOPER12 *kraus, XLOPER12 *target
#define CALL_process_fidelity(fn) shape_process_fidelity(rm_qinfo_##fn, d_arg, kraus, target)
#define TYPE_process_fidelity "QBQQ$"
static XLOPER12 *shape_average_gate_fidelity(int32_t (*fn)(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *target, size_t target_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *kraus, XLOPER12 *target) {
    size_t d = 0; size_t kraus_len = 0; size_t target_len = 0; if (!integer(d_arg, 64) || !read_matrix(kraus, matrices[0], &kraus_len) || !read_matrix(target, matrices[1], &target_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], kraus_len, matrices[1], target_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_average_gate_fidelity double d_arg, XLOPER12 *kraus, XLOPER12 *target
#define CALL_average_gate_fidelity(fn) shape_average_gate_fidelity(rm_qinfo_##fn, d_arg, kraus, target)
#define TYPE_average_gate_fidelity "QBQQ$"
static XLOPER12 *shape_partial_trace_multi(int32_t (*fn)(const size_t *dims, size_t dims_len, const int32_t *keep, size_t keep_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail), XLOPER12 *dims, XLOPER12 *keep, XLOPER12 *rho) {
    size_t dims_len = 0; size_t  dims_codes[64]; /* Integer slice validated before conversion. */ size_t keep_len = 0; int32_t  keep_codes[64]; /* Integer slice validated before conversion. */ size_t rho_len = 0; size_t count = 0; if (!read_slice(dims, real_in[0], 8192, &dims_len) || dims_len > 64 || !read_slice(keep, real_in[1], 8192, &keep_len) || keep_len > 64 || !read_matrix(rho, matrices[2], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    for (size_t i = 0; i < dims_len; ++i) { if (!integer(real_in[0][i], 64)) { return error(RM_QINFO_INVALID_INPUT); } dims_codes[i] = (size_t)real_in[0][i]; } for (size_t i = 0; i < keep_len; ++i) { if (!integer(real_in[1][i], 1)) { return error(RM_QINFO_INVALID_INPUT); } keep_codes[i] = (int32_t)real_in[1][i]; } int32_t status = fn(dims_codes, dims_len, keep_codes, keep_len, matrices[2], rho_len, complex_out, 4096, &count, NULL);
    return complex_answer(status, count*count, 1, count);
}
#define ARGS_partial_trace_multi XLOPER12 *dims, XLOPER12 *keep, XLOPER12 *rho
#define CALL_partial_trace_multi(fn) shape_partial_trace_multi(rm_qinfo_##fn, dims, keep, rho)
#define TYPE_partial_trace_multi "QQQQ$"
static XLOPER12 *shape_permute_subsystems(int32_t (*fn)(const size_t *dims, size_t dims_len, const size_t *perm, size_t perm_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), XLOPER12 *dims, XLOPER12 *perm, XLOPER12 *rho) {
    size_t dims_len = 0; size_t  dims_codes[64]; /* Integer slice validated before conversion. */ size_t perm_len = 0; size_t  perm_codes[64]; /* Integer slice validated before conversion. */ size_t rho_len = 0; if (!read_slice(dims, real_in[0], 8192, &dims_len) || dims_len > 64 || !read_slice(perm, real_in[1], 8192, &perm_len) || perm_len > 64 || !read_matrix(rho, matrices[2], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    for (size_t i = 0; i < dims_len; ++i) { if (!integer(real_in[0][i], 64)) { return error(RM_QINFO_INVALID_INPUT); } dims_codes[i] = (size_t)real_in[0][i]; } for (size_t i = 0; i < perm_len; ++i) { if (!integer(real_in[1][i], 64)) { return error(RM_QINFO_INVALID_INPUT); } perm_codes[i] = (size_t)real_in[1][i]; } int32_t status = fn(dims_codes, dims_len, perm_codes, perm_len, matrices[2], rho_len, complex_out, 4096, NULL);
    return complex_answer(status, rho_len, 0, 0);
}
#define ARGS_permute_subsystems XLOPER12 *dims, XLOPER12 *perm, XLOPER12 *rho
#define CALL_permute_subsystems(fn) shape_permute_subsystems(rm_qinfo_##fn, dims, perm, rho)
#define TYPE_permute_subsystems "QQQQ$"
static XLOPER12 *shape_concurrence_pure(int32_t (*fn)(const rm_qinfo_complex *psi, size_t psi_len, double *result, rm_qinfo_error_detail *detail), XLOPER12 *psi) {
    size_t psi_len = 0; if (!read_matrix(psi, matrices[0], &psi_len)) { return error(RM_QINFO_INVALID_INPUT); }
     int32_t status = fn(matrices[0], psi_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_concurrence_pure XLOPER12 *psi
#define CALL_concurrence_pure(fn) shape_concurrence_pure(rm_qinfo_##fn, psi)
#define TYPE_concurrence_pure "QQ$"
static XLOPER12 *shape_i_concurrence(int32_t (*fn)(size_t da, size_t db, const rm_qinfo_complex *psi, size_t psi_len, double *result, rm_qinfo_error_detail *detail), double da_arg, double db_arg, XLOPER12 *psi) {
    size_t da = 0; size_t db = 0; size_t psi_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !read_matrix(psi, matrices[0], &psi_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, db, matrices[0], psi_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_i_concurrence double da_arg, double db_arg, XLOPER12 *psi
#define CALL_i_concurrence(fn) shape_i_concurrence(rm_qinfo_##fn, da_arg, db_arg, psi)
#define TYPE_i_concurrence "QBBQ$"
static XLOPER12 *shape_conditional_entropy(int32_t (*fn)(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double da_arg, double db_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, db, matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_conditional_entropy double da_arg, double db_arg, XLOPER12 *rho
#define CALL_conditional_entropy(fn) shape_conditional_entropy(rm_qinfo_##fn, da_arg, db_arg, rho)
#define TYPE_conditional_entropy "QBBQ$"
static XLOPER12 *shape_mutual_information(int32_t (*fn)(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double da_arg, double db_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, db, matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_mutual_information double da_arg, double db_arg, XLOPER12 *rho
#define CALL_mutual_information(fn) shape_mutual_information(rm_qinfo_##fn, da_arg, db_arg, rho)
#define TYPE_mutual_information "QBBQ$"
static XLOPER12 *shape_hilbert_schmidt_distance(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho, XLOPER12 *sigma) {
    size_t d = 0; size_t rho_len = 0; size_t sigma_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len) || !read_matrix(sigma, matrices[1], &sigma_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, matrices[1], sigma_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_hilbert_schmidt_distance double d_arg, XLOPER12 *rho, XLOPER12 *sigma
#define CALL_hilbert_schmidt_distance(fn) shape_hilbert_schmidt_distance(rm_qinfo_##fn, d_arg, rho, sigma)
#define TYPE_hilbert_schmidt_distance "QBQQ$"
static XLOPER12 *shape_jensen_shannon_divergence(int32_t (*fn)(size_t d, const rm_qinfo_complex *rho, size_t rho_len, const rm_qinfo_complex *sigma, size_t sigma_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *rho, XLOPER12 *sigma) {
    size_t d = 0; size_t rho_len = 0; size_t sigma_len = 0; if (!integer(d_arg, 64) || !read_matrix(rho, matrices[0], &rho_len) || !read_matrix(sigma, matrices[1], &sigma_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], rho_len, matrices[1], sigma_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_jensen_shannon_divergence double d_arg, XLOPER12 *rho, XLOPER12 *sigma
#define CALL_jensen_shannon_divergence(fn) shape_jensen_shannon_divergence(rm_qinfo_##fn, d_arg, rho, sigma)
#define TYPE_jensen_shannon_divergence "QBQQ$"
static XLOPER12 *shape_realign(int32_t (*fn)(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double da_arg, double db_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, db, matrices[0], rho_len, complex_out, 4096, NULL);
    return complex_answer(status, da*da*db*db, 0, 0);
}
#define ARGS_realign double da_arg, double db_arg, XLOPER12 *rho
#define CALL_realign(fn) shape_realign(rm_qinfo_##fn, da_arg, db_arg, rho)
#define TYPE_realign "QBBQ$"
static XLOPER12 *shape_ccnr_norm(int32_t (*fn)(size_t da, size_t db, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *work, size_t work_len, double *result, rm_qinfo_error_detail *detail), double da_arg, double db_arg, XLOPER12 *rho) {
    size_t da = 0; size_t db = 0; size_t rho_len = 0; if (!integer(da_arg, 64) || !integer(db_arg, 64) || !read_matrix(rho, matrices[0], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    da = (size_t)da_arg; db = (size_t)db_arg; int32_t status = fn(da, db, matrices[0], rho_len, scratch, 16384, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_ccnr_norm double da_arg, double db_arg, XLOPER12 *rho
#define CALL_ccnr_norm(fn) shape_ccnr_norm(rm_qinfo_##fn, da_arg, db_arg, rho)
#define TYPE_ccnr_norm "QBBQ$"
static XLOPER12 *shape_superoperator_from_choi(int32_t (*fn)(size_t d, const rm_qinfo_complex *choi, size_t choi_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *choi) {
    size_t d = 0; size_t choi_len = 0; if (!integer(d_arg, 64) || !read_matrix(choi, matrices[0], &choi_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], choi_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d*d*d, 0, 0);
}
#define ARGS_superoperator_from_choi double d_arg, XLOPER12 *choi
#define CALL_superoperator_from_choi(fn) shape_superoperator_from_choi(rm_qinfo_##fn, d_arg, choi)
#define TYPE_superoperator_from_choi "QBQ$"
static XLOPER12 *shape_choi_from_superoperator(int32_t (*fn)(size_t d, const rm_qinfo_complex *superop, size_t superop_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *superop) {
    size_t d = 0; size_t superop_len = 0; if (!integer(d_arg, 64) || !read_matrix(superop, matrices[0], &superop_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], superop_len, complex_out, 4096, NULL);
    return complex_answer(status, d*d*d*d, 0, 0);
}
#define ARGS_choi_from_superoperator double d_arg, XLOPER12 *superop
#define CALL_choi_from_superoperator(fn) shape_choi_from_superoperator(rm_qinfo_##fn, d_arg, superop)
#define TYPE_choi_from_superoperator "QBQ$"
static XLOPER12 *shape_trace_preserving_defect(int32_t (*fn)(size_t d, const rm_qinfo_complex *choi, size_t choi_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *choi) {
    size_t d = 0; size_t choi_len = 0; if (!integer(d_arg, 64) || !read_matrix(choi, matrices[0], &choi_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], choi_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_trace_preserving_defect double d_arg, XLOPER12 *choi
#define CALL_trace_preserving_defect(fn) shape_trace_preserving_defect(rm_qinfo_##fn, d_arg, choi)
#define TYPE_trace_preserving_defect "QBQ$"
static XLOPER12 *shape_unital_defect(int32_t (*fn)(size_t d, const rm_qinfo_complex *choi, size_t choi_len, double *result, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *choi) {
    size_t d = 0; size_t choi_len = 0; if (!integer(d_arg, 64) || !read_matrix(choi, matrices[0], &choi_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], choi_len, flat_out, NULL);
    return answer(status, flat_out, 1);
}
#define ARGS_unital_defect double d_arg, XLOPER12 *choi
#define CALL_unital_defect(fn) shape_unital_defect(rm_qinfo_##fn, d_arg, choi)
#define TYPE_unital_defect "QBQ$"
static XLOPER12 *shape_stinespring_from_kraus(int32_t (*fn)(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, rm_qinfo_complex *out, size_t out_len, size_t *count, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *kraus) {
    size_t d = 0; size_t kraus_len = 0; size_t count = 0; if (!integer(d_arg, 64) || !read_matrix(kraus, matrices[0], &kraus_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], kraus_len, complex_out, 4096, &count, NULL);
    return complex_answer(status, kraus_len, 1, count);
}
#define ARGS_stinespring_from_kraus double d_arg, XLOPER12 *kraus
#define CALL_stinespring_from_kraus(fn) shape_stinespring_from_kraus(rm_qinfo_##fn, d_arg, kraus)
#define TYPE_stinespring_from_kraus "QBQ$"
static XLOPER12 *shape_kraus_from_stinespring(int32_t (*fn)(size_t d, size_t n, const rm_qinfo_complex *v, size_t v_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_error_detail *detail), double d_arg, double n_arg, XLOPER12 *v) {
    size_t d = 0; size_t n = 0; size_t v_len = 0; if (!integer(d_arg, 64) || !integer(n_arg, 64) || !read_matrix(v, matrices[0], &v_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; n = (size_t)n_arg; int32_t status = fn(d, n, matrices[0], v_len, complex_out, 4096, NULL);
    return complex_answer(status, v_len, 0, 0);
}
#define ARGS_kraus_from_stinespring double d_arg, double n_arg, XLOPER12 *v
#define CALL_kraus_from_stinespring(fn) shape_kraus_from_stinespring(rm_qinfo_##fn, d_arg, n_arg, v)
#define TYPE_kraus_from_stinespring "QBBQ$"
static XLOPER12 *shape_complementary_channel(int32_t (*fn)(size_t d, const rm_qinfo_complex *kraus, size_t kraus_len, const rm_qinfo_complex *rho, size_t rho_len, rm_qinfo_complex *out, size_t out_len, rm_qinfo_complex *work, size_t work_len, size_t *count, rm_qinfo_error_detail *detail), double d_arg, XLOPER12 *kraus, XLOPER12 *rho) {
    size_t d = 0; size_t kraus_len = 0; size_t rho_len = 0; size_t count = 0; if (!integer(d_arg, 64) || !read_matrix(kraus, matrices[0], &kraus_len) || !read_matrix(rho, matrices[1], &rho_len)) { return error(RM_QINFO_INVALID_INPUT); }
    d = (size_t)d_arg; int32_t status = fn(d, matrices[0], kraus_len, matrices[1], rho_len, complex_out, 4096, scratch, 16384, &count, NULL);
    return complex_answer(status, count*count, 1, count);
}
#define ARGS_complementary_channel double d_arg, XLOPER12 *kraus, XLOPER12 *rho
#define CALL_complementary_channel(fn) shape_complementary_channel(rm_qinfo_##fn, d_arg, kraus, rho)
#define TYPE_complementary_channel "QBQQ$"
#define ARGS_vector XLOPER12 *a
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
