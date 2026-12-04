/* MEX gateway over the ricemath-qinfo C library. The table of calls is generated. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_qinfo_mex_table.h"

#define ARG_ERR(msg) mexErrMsgIdAndTxt("ricemath:qinfo:invalid_input", "%s", (msg))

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
    size_t n = (size_t)mxGetNumberOfElements(m);
    size_t es = sp ? sizeof(float) : sizeof(double);
    void *buf = mxCalloc(n * (cplx ? 2U : 1U) + 1U, es);
    const void *re = mxGetData(m);
    const void *im = mxIsComplex(m) ? mxGetImagData(m) : NULL;
    for (size_t k = 0; k < n; k++) {
        size_t src = (side > 0U) ? ((k % side) * side + k / side) : k;
        if (cplx) {
            put_elem(buf, sp, 2U * k, get_elem(re, sp, src));
            put_elem(buf, sp, 2U * k + 1U, im ? get_elem(im, sp, src) : 0.0);
        } else {
            put_elem(buf, sp, k, get_elem(re, sp, src));
        }
    }
    return buf;
}

static void raise_status(int32_t status, const rm_qinfo_error_detail *det)
{
    char id[96];
    char msg[sizeof(det->reason) + 1U];
    const char *kind = rm_qinfo_error_kind_name(status);
    (void)snprintf(id, sizeof id, "ricemath:qinfo:%s", kind);
    memcpy(msg, det->reason, sizeof(det->reason));
    msg[sizeof(det->reason)] = '\0';
    mexErrMsgIdAndTxt(id, "%s", (msg[0] != '\0') ? msg : kind);
}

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
        if (!is_real_float(prhs[i])) {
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
    size_t na = (size_t)mxGetNumberOfElements(prhs[1]);
    job->d = 0U;
    if (f->rule == 1) {
        job->d = isqrt_exact(na);
    } else if (f->rule == 2) {
        job->d = na;
    }
    if (f->rule != 0 && job->d == 0U) {
        ARG_ERR("the first argument has the wrong number of elements");
    }
    size_t want = (f->a_fixed > 0U) ? f->a_fixed : na;
    if (f->rule == 1) {
        want = job->d * job->d;
    }
    if (na != want) {
        ARG_ERR("the first argument has the wrong number of elements");
    }
    if (f->nin == 2 && (size_t)mxGetNumberOfElements(prhs[2]) != want) {
        ARG_ERR("the two matrices must have the same size");
    }
    job->nout = out_count(f, job->d);
}

static void load_inputs(const fn_desc *f, job_t *job, const mxArray *prhs[])
{
    for (int i = 0; i < f->nin; i++) {
        size_t n = (size_t)mxGetNumberOfElements(prhs[i + 1]);
        int cplx = (i > 0) || !f->a_real;
        size_t side = cplx ? isqrt_exact(n) : 0U;
        job->in[i] = pack(prhs[i + 1], job->sp, cplx, side);
        job->ilen[i] = n;
    }
}

/* Copy the C-order output of one call into the result array (column-major). */
static void store_matrix(mxArray *res, const job_t *job, const void *out, int cplx)
{
    size_t side = cplx ? isqrt_exact(job->nout) : 0U;
    void *re = mxGetData(res);
    void *im = cplx ? mxGetImagData(res) : NULL;
    for (size_t k = 0; k < job->nout; k++) {
        size_t dst = (side > 0U) ? ((k % side) * side + k / side) : k;
        put_elem(re, job->sp, dst, get_elem(out, job->sp, cplx ? 2U * k : k));
        if (im != NULL) {
            put_elem(im, job->sp, dst, get_elem(out, job->sp, 2U * k + 1U));
        }
    }
}

static mxArray *make_result(const fn_desc *f, const job_t *job, const mxArray *sarg)
{
    mxClassID cls = job->sp ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    mxComplexity cx = f->out_cplx ? mxCOMPLEX : mxREAL;
    if (f->out_cplx) {
        size_t side = isqrt_exact(job->nout);
        return mxCreateNumericMatrix((mwSize)side, (mwSize)side, cls, cx);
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
    size_t reps = (sarg != NULL) ? (size_t)mxGetNumberOfElements(sarg) : 1U;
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
        double s = (sarg != NULL) ? get_elem(mxGetData(sarg), job.sp, e) : 0.0;
        int32_t st = f->call(job.sp, job.d, job.in, job.ilen, s, out, job.nout, work, wlen, &det);
        if (st != 0) {
            raise_status(st, &det);
        }
        if (job.nout == 1U && !f->out_cplx) {
            put_elem(mxGetData(res), job.sp, e, get_elem(out, job.sp, 0U));
        }
    }
    if (job.nout > 1U || f->out_cplx) {
        store_matrix(res, &job, out, f->out_cplx);
    }
    plhs[0] = res;
    (void)nlhs;
}

static void list_functions(mxArray *plhs[])
{
    mxArray *cells = mxCreateCellMatrix((mwSize)FN_COUNT, 1);
    for (size_t i = 0; i < (size_t)FN_COUNT; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(FN_TABLE[i].name));
    }
    plhs[0] = cells;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[96];
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        ARG_ERR("the first argument must be a function name");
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
