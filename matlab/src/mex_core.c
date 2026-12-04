/* MEX gateway over the ricemath-qinfo C library. The table of calls is generated. */
#include <math.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

#include "mex.h"
#include "ricemath_qinfo.h"

#define ARG_ERR(msg) (mexErrMsgIdAndTxt("ricemath:qinfo:invalid_input", "%s", (msg)), abort())

typedef struct {
    int sp;
    size_t d;
    size_t nout;
    const void *in[2];
    size_t ilen[2];
} job_t;

static double get_elem(const void *p, int sp, size_t i)
{
    return sp ? (double)((const float *)p)[i] : ((const double *)p)[i];
}

static void put_elem(void *p, int sp, size_t i, double v)
{
    if (sp) {
        ((float *)p)[i] = (float)v;
    } else {
        ((double *)p)[i] = v;
    }
}

static size_t isqrt_exact(size_t n)
{
    size_t r = (size_t)sqrt((double)n);
    return (r * r == n) ? r : 0U;
}

/* Copy a column-major array into C order; a square matrix is transposed when side > 0. */
static void *pack(const mxArray *m, int sp, int cplx, size_t side)
{
    size_t n = mxGetNumberOfElements(m);
    size_t es = sp ? sizeof(float) : sizeof(double);
    void *buf = mxCalloc(n * (cplx ? 2U : 1U) + 1U, es);
    const void *re = mxGetData(m);
    int source_sp = mxIsSingle(m);
    const void *im = mxIsComplex(m) ? mxGetImagData(m) : NULL;
    for (size_t k = 0; k < n; k++) {
        size_t src = (side > 0U) ? ((k % side) * side + k / side) : k;
        if (cplx) {
            put_elem(buf, sp, 2U * k, get_elem(re, source_sp, src));
            put_elem(buf, sp, 2U * k + 1U, im ? get_elem(im, source_sp, src) : 0.0);
        } else {
            put_elem(buf, sp, k, get_elem(re, source_sp, src));
        }
    }
    return buf;
}

/* The helper requests all value outputs followed by the optional error. */
static int return_status(int32_t status, const rm_qinfo_error_detail *det,
                         int nlhs, mxArray **plhs, int outputs)
{
    if (nlhs > outputs) {
        mxArray *err = mxCreateDoubleMatrix(0, 0, mxREAL);
        if (status != 0) {
            const char *fields[] = {"status", "code", "kind_name", "field", "reason", "set"};
            mxDestroyArray(err);
            err = mxCreateStructMatrix(1, 1, 6, fields);
            mxSetField(err, 0, "status", mxCreateDoubleScalar((double)status));
            mxSetField(err, 0, "code", mxCreateDoubleScalar((double)det->code));
            mxSetField(err, 0, "kind_name", mxCreateString(rm_qinfo_error_kind_name(status)));
            mxSetField(err, 0, "field", mxCreateString(det->field));
            mxSetField(err, 0, "reason", mxCreateString(det->reason));
            mxSetField(err, 0, "set", mxCreateDoubleScalar((double)det->set));
        }
        plhs[outputs] = err;
    }
    if (status == 0) { return 0; }
    for (int i = 0; i < outputs && i < nlhs; i++) {
        plhs[i] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return 1;
}

/* Slice dispatch uses independent typed copies, including integer metadata. */
static double slice_number(const mxArray *a, double limit)
{
    if (mxIsSparse(a) || mxIsComplex(a) || mxGetNumberOfElements(a) != 1U ||
        !(mxIsDouble(a) || mxIsSingle(a))) { ARG_ERR("expected a real scalar"); }
    double v = mxGetScalar(a);
    if (limit >= 0.0 && (!isfinite(v) || v < 0.0 || v > limit || floor(v) != v)) {
        ARG_ERR("integer scalar is out of range");
    }
    return v;
}

static int slice_single(int n, const mxArray **args)
{
    int single = 0;
    for (int i = 0; i < n; i++) {
        if (mxIsSparse(args[i]) || !(mxIsDouble(args[i]) || mxIsSingle(args[i])) ||
            mxGetNumberOfElements(args[i]) > 1048576U) { ARG_ERR("expected a dense numeric array"); }
        single = single || mxIsSingle(args[i]);
    }
    return single;
}

static void *slice_pack(const mxArray *a, int sp, int cplx, int integer)
{
    size_t n = mxGetNumberOfElements(a);
    if ((!cplx && mxIsComplex(a)) || (!cplx && mxGetM(a) > 1U && mxGetN(a) > 1U)) {
        ARG_ERR("expected a real vector");
    }
    size_t side = cplx && mxGetM(a) == mxGetN(a) ? mxGetM(a) : 0U;
    if (!integer) { return pack(a, sp, cplx, side); }
    size_t es = integer == 2 ? sizeof(size_t) : sizeof(int32_t);
    void *buf = mxCalloc(n + 1U, es);
    for (size_t k = 0; k < n; k++) {
        double v = get_elem(mxGetData(a), mxIsSingle(a), k);
        if (!isfinite(v) || v < 0.0 || v > 64.0 || floor(v) != v) {
            ARG_ERR("integer slice entry is out of range");
        }
        if (integer == 2) { ((size_t *)buf)[k] = (size_t)v; }
        else { ((int32_t *)buf)[k] = (int32_t)v; }
    }
    return buf;
}

static void slice_capacity(size_t olen, size_t wlen)
{
    if (olen > 1048576U || wlen > 2097152U) { ARG_ERR("buffer size exceeds limit"); }
}

static mxArray *slice_result(const void *out, int sp, int cplx, size_t n)
{
    mxArray *r = mxCreateNumericMatrix((mwSize)n, 1, sp ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                      cplx ? mxCOMPLEX : mxREAL);
    for (size_t k = 0; k < n; k++) {
        put_elem(mxGetData(r), sp, k, get_elem(out, sp, cplx ? 2U*k : k));
        if (cplx) { put_elem(mxGetImagData(r), sp, k, get_elem(out, sp, 2U*k+1U)); }
    }
    return r;
}

typedef struct {
    const char *name;
    void (*call)(int, mxArray **, const mxArray **);
    int nin;
} slice_desc;
#include "ricemath_qinfo_mex_table.h"

static const fn_desc *find_fn(const char *name)
{
    for (size_t i = 0; i < (size_t)FN_COUNT; i++) {
        if (strcmp(FN_TABLE[i].name, name) == 0) {
            return &FN_TABLE[i];
        }
    }
    return NULL;
}

static int is_real_float(const mxArray *m)
{
    return mxIsNumeric(m) && (mxIsDouble(m) || mxIsSingle(m));
}

static int any_single(int nrhs, const mxArray *prhs[])
{
    int sp = 0;
    for (int i = 1; i < nrhs; i++) {
        if (mxIsSparse(prhs[i]) || !is_real_float(prhs[i])) {
            ARG_ERR("arguments must be double or single arrays");
        }
        sp = sp || mxIsSingle(prhs[i]);
    }
    return sp;
}

static size_t out_count(const fn_desc *f, size_t d)
{
    if (f->o_fixed > 0U) {
        return f->o_fixed;
    }
    if (f->out_cplx) {
        return d * d;
    }
    return f->o_vec ? d : 1U;
}

static void check_sizes(const fn_desc *f, job_t *job, const mxArray *prhs[])
{
    size_t na = mxGetNumberOfElements(prhs[1]);
    job->d = 0U;
    if (f->rule == 1) {
        job->d = isqrt_exact(na);
    } else if (f->rule == 2) {
        job->d = na;
    }
    if (f->rule == 1 && job->d == 0U && na > 0U) {
        job->d = (size_t)ceil(sqrt((double)na));
    }
    /* The fixed Bloch input has no length parameter in the C ABI. */
    if (f->rule == 0 && f->out_cplx && na != f->a_fixed) {
        ARG_ERR("the Bloch vector must have three entries");
    }
    if (job->d > 64U || na > 1048576U) { ARG_ERR("input size exceeds limit"); }
    job->nout = out_count(f, job->d);
}

static void load_inputs(const fn_desc *f, job_t *job, const mxArray *prhs[])
{
    for (int i = 0; i < f->nin && i < 2; i++) {
        size_t n = mxGetNumberOfElements(prhs[i + 1]);
        int cplx = (i > 0) || !f->a_real;
        if (!cplx && (mxIsComplex(prhs[i + 1]) ||
            (mxGetM(prhs[i + 1]) > 1U && mxGetN(prhs[i + 1]) > 1U))) {
            ARG_ERR("expected a real vector");
        }
        size_t side = cplx && mxGetM(prhs[i + 1]) == mxGetN(prhs[i + 1]) ? isqrt_exact(n) : 0U;
        job->in[i] = pack(prhs[i + 1], job->sp, cplx, side);
        job->ilen[i] = n;
    }
}

/* Return caller buffers as columns, preserving the C entry order. */
static void store_matrix(const mxArray *res, const job_t *job, const void *out, int cplx)
{
    void *re = mxGetData(res);
    void *im = cplx ? mxGetImagData(res) : NULL;
    for (size_t k = 0; k < job->nout; k++) {
        put_elem(re, job->sp, k, get_elem(out, job->sp, cplx ? 2U * k : k));
        if (im != NULL) {
            put_elem(im, job->sp, k, get_elem(out, job->sp, 2U * k + 1U));
        }
    }
}

static mxArray *make_result(const fn_desc *f, const job_t *job, const mxArray *sarg)
{
    mxClassID cls = job->sp ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    mxComplexity cx = f->out_cplx ? mxCOMPLEX : mxREAL;
    if (f->out_cplx) {
        return mxCreateNumericMatrix((mwSize)job->nout, 1, cls, cx);
    }
    if (job->nout > 1U) {
        return mxCreateNumericMatrix((mwSize)job->nout, 1, cls, cx);
    }
    if (sarg != NULL) {
        return mxCreateNumericArray(mxGetNumberOfDimensions(sarg), mxGetDimensions(sarg), cls, cx);
    }
    return mxCreateNumericMatrix(1, 1, cls, cx);
}

static void run_call(const fn_desc *f, int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    job_t job;
    const mxArray *sarg = NULL;
    if (nrhs != 1 + f->nin + f->has_s) {
        ARG_ERR("wrong number of input arguments");
    }
    job.sp = any_single(nrhs, prhs);
    check_sizes(f, &job, prhs);
    if (f->has_s) {
        sarg = prhs[nrhs - 1];
        if (mxIsComplex(sarg)) {
            ARG_ERR("scalar parameters must be real");
        }
    }
    size_t reps = (sarg != NULL) ? mxGetNumberOfElements(sarg) : 1U;
    if (reps != 1U && (job.nout > 1U || f->out_cplx)) {
        ARG_ERR("an array parameter needs a scalar result");
    }
    load_inputs(f, &job, prhs);
    mxArray *res = make_result(f, &job, sarg);
    size_t es = job.sp ? sizeof(float) : sizeof(double);
    size_t wlen = (f->w_fixed > 0U) ? f->w_fixed : f->w_mul * job.d * job.d;
    void *out = mxCalloc(job.nout * 2U + 1U, es);
    void *work = mxCalloc(wlen * 2U + 1U, es);
    for (size_t e = 0; e < reps; e++) {
        rm_qinfo_error_detail det;
        memset(&det, 0, sizeof det);
        double s = (sarg != NULL) ? get_elem(mxGetData(sarg), mxIsSingle(sarg), e) : 0.0;
        int32_t st = f->call(job.sp, job.d, job.in, job.ilen, s, out, job.nout, work, wlen, &det);
        if (st != 0) {
            (void)return_status(st, &det, nlhs, plhs, 1);
            mxDestroyArray(res);
            return;
        }
        if (job.nout == 1U && !f->out_cplx) {
            put_elem(mxGetData(res), job.sp, e, get_elem(out, job.sp, 0U));
        }
    }
    if (job.nout > 1U || f->out_cplx) {
        store_matrix(res, &job, out, f->out_cplx);
    }
    plhs[0] = res;
    rm_qinfo_error_detail success = {0};
    (void)return_status(0, &success, nlhs, plhs, 1);
}

static void list_functions(mxArray *plhs[])
{
    mxArray *cells = mxCreateCellMatrix((mwSize)(FN_COUNT + SLICE_COUNT), 1);
    for (size_t i = 0; i < (size_t)SLICE_COUNT; i++) {
        mxSetCell(cells, (mwIndex)(FN_COUNT + i), mxCreateString(SLICE_TABLE[i].name));
    }
    for (size_t i = 0; i < (size_t)FN_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(FN_TABLE[i].name));
    }
    plhs[0] = cells;
}

static const char *command_name(int nlhs, int nrhs, const mxArray *prhs[],
                                char *buffer, size_t length)
{
    if (nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], buffer, (mwSize)length) != 0) {
        ARG_ERR("the first argument must be a function name");
    }
    /* The public helper opts into detail outputs; direct MEX calls keep their arity. */
    int detailed = strncmp(buffer, "status:", 7) == 0;
    const char *name = buffer + (detailed ? 7 : 0);
    int command = strcmp(name, "version") == 0 || strcmp(name, "functions") == 0;
    int max_outputs = command || find_fn(name) != NULL ? 1 : 2;
    if ((command && nrhs != 1) || nlhs > max_outputs + (detailed && !command)) {
        ARG_ERR("wrong argument count");
    }
    return name;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char buffer[96];
    const char *name = command_name(nlhs, nrhs, prhs, buffer, sizeof buffer);
    for (size_t i = 0; i < (size_t)SLICE_COUNT; i++) {
        if (strcmp(name, SLICE_TABLE[i].name) == 0) {
            if (nrhs != SLICE_TABLE[i].nin + 1) { ARG_ERR("wrong argument count"); }
            SLICE_TABLE[i].call(nlhs, plhs, prhs + 1);
            return;
        }
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_qinfo_version());
    } else if (strcmp(name, "functions") == 0) {
        list_functions(plhs);
    } else {
        const fn_desc *f = find_fn(name);
        if (f == NULL) {
            ARG_ERR("unknown function name");
        } else {
            run_call(f, nlhs, plhs, nrhs, prhs);
        }
    }
}
