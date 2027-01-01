/* .Call entry of the R package: one dispatcher over the C library of capi/. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_qinfo.h"

#define CP(p) ((rm_qinfo_complex *)(p))
#define CK(p) ((const rm_qinfo_complex *)(p))
#define MAXBUF ((size_t)1 << 26)

static size_t cap(size_t n) { return n > MAXBUF ? MAXBUF : n; }

static double *zeros(size_t n) {
  n = cap(n);
  double *p = (double *)R_alloc(n ? n : 1, sizeof(double));
  memset(p, 0, (n ? n : 1) * sizeof(double));
  return p;
}

typedef struct {
  const char *name;
  const double *iv;
  size_t ni;
  const double *a;
  size_t na;
  double *out;
  size_t nout;
  rm_qinfo_error_detail det;
} call_t;

typedef int32_t (*pair_fn)(size_t, const rm_qinfo_complex *, size_t, const rm_qinfo_complex *,
                           size_t, rm_qinfo_complex *, size_t, double *, rm_qinfo_error_detail *);

static double arg_i(const call_t *c, size_t k) { return k < c->ni ? c->iv[k] : 0.0; }
static size_t arg_u(const call_t *c, size_t k) {
  double x = arg_i(c, k);
  return x < 0 ? (size_t)-1 : (size_t)x;
}
static size_t split(const call_t *c, size_t first) { return first < c->na ? first : c->na; }


/* Reads a counted list of integers from c->iv at *pos (count, then values) into a new array. */
static size_t *take_sizes(const call_t *c, size_t *pos, size_t *len) {
  size_t n = (size_t)arg_i(c, *pos), room = *pos + 1 <= c->ni ? c->ni - *pos - 1 : 0;
  if (n > room) n = room;
  size_t *v = (size_t *)R_alloc(n ? n : 1, sizeof(size_t));
  for (size_t i = 0; i < n; i++) v[i] = arg_u(c, *pos + 1 + i);
  *len = n;
  *pos += 1 + n;
  return v;
}

/* Product of the entries, held at MAXBUF so that a bad input cannot overflow. */
static size_t prod(const size_t *v, size_t n) {
  size_t p = 1;
  for (size_t i = 0; i < n; i++) p = cap(p * (v[i] < MAXBUF ? v[i] : MAXBUF));
  return p;
}

/* Runs one of the functions added late; gives -2 when the name is not one of them. */
static int32_t dispatch_more(call_t *c) {
  const char *n = c->name;
  rm_qinfo_error_detail *e = &c->det;
  const double *a = c->a;
  size_t na = c->na, d = arg_u(c, 0), dd = cap(d * d), db = arg_u(c, 1);
  size_t pair = cap(cap(d * db) * cap(d * db)), kk = arg_u(c, 1);
  int32_t st = 0;
  double *o;
  size_t k;
  if (!strcmp(n, "process_fidelity") || !strcmp(n, "average_gate_fidelity")) {
    k = kk > na / 2 ? na / 2 : kk;
    o = zeros(1);
    st = (n[0] == 'p' ? rm_qinfo_process_fidelity : rm_qinfo_average_gate_fidelity)(
        d, CK(a), k, CK(a + 2 * k), na / 2 - k, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "ccnr_norm") || !strcmp(n, "conditional_entropy") ||
             !strcmp(n, "mutual_information")) {
    rm_qinfo_complex *w = CP(zeros(2 * (8 * pair + 64)));
    o = zeros(1);
    st = (n[0] == 'c' && n[1] == 'c' ? rm_qinfo_ccnr_norm
          : n[0] == 'c'              ? rm_qinfo_conditional_entropy
                                     : rm_qinfo_mutual_information)(
        d, db, CK(a), na / 2, w, 8 * pair + 64, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "realign")) {
    o = zeros(2 * pair);
    st = rm_qinfo_realign(d, db, CK(a), na / 2, CP(o), pair, e);
    c->out = o;
    c->nout = 2 * pair;
  } else if (!strcmp(n, "choi_from_superoperator") || !strcmp(n, "superoperator_from_choi")) {
    size_t m = cap(dd * dd);
    o = zeros(2 * m);
    st = (n[0] == 'c' ? rm_qinfo_choi_from_superoperator : rm_qinfo_superoperator_from_choi)(
        d, CK(a), na / 2, CP(o), m, e);
    c->out = o;
    c->nout = 2 * m;
  } else if (!strcmp(n, "trace_preserving_defect") || !strcmp(n, "unital_defect")) {
    o = zeros(1);
    st = (n[0] == 't' ? rm_qinfo_trace_preserving_defect : rm_qinfo_unital_defect)(
        d, CK(a), na / 2, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "complementary_channel")) {
    size_t blocks, m, count = 0;
    k = kk > na / 2 ? na / 2 : kk;
    blocks = dd ? k / dd : 0;
    m = cap(blocks * blocks);
    o = zeros(1 + 2 * m);
    st = rm_qinfo_complementary_channel(d, CK(a), k, CK(a + 2 * k), na / 2 - k, CP(o + 1), m,
                                        CP(zeros(2 * cap(blocks * dd) + 2)), cap(blocks * dd),
                                        &count, e);
    if (count > blocks) count = blocks;
    o[0] = (double)count;
    c->out = o;
    c->nout = 1 + 2 * count * count;
  } else if (!strcmp(n, "stinespring_from_kraus")) {
    size_t count = 0, m = cap(na / 2);
    o = zeros(1 + 2 * m);
    st = rm_qinfo_stinespring_from_kraus(d, CK(a), na / 2, CP(o + 1), m, &count, e);
    if (dd && count * dd > m) count = m / dd;
    o[0] = (double)count;
    c->out = o;
    c->nout = 1 + 2 * count * dd;
  } else if (!strcmp(n, "kraus_from_stinespring")) {
    size_t m = cap(cap(db) * dd);
    o = zeros(2 * m);
    st = rm_qinfo_kraus_from_stinespring(d, db, CK(a), na / 2, CP(o), m, e);
    c->out = o;
    c->nout = 2 * m;
  } else if (!strcmp(n, "concurrence_pure")) {
    o = zeros(1);
    st = rm_qinfo_concurrence_pure(CK(a), na / 2, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "i_concurrence")) {
    o = zeros(1);
    st = rm_qinfo_i_concurrence(d, db, CK(a), na / 2, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "density_from_gell_mann")) {
    o = zeros(2 * dd);
    st = rm_qinfo_density_from_gell_mann(d, a, na, CP(o), dd, e);
    c->out = o;
    c->nout = 2 * dd;
  } else if (!strcmp(n, "gell_mann_vector")) {
    size_t m = dd ? dd - 1 : 0;
    o = zeros(m);
    st = rm_qinfo_gell_mann_vector(d, CK(a), na / 2, o, m, e);
    c->out = o;
    c->nout = m;
  } else if (!strcmp(n, "generalized_amplitude_damping_kraus") ||
             !strcmp(n, "pauli_channel_kraus")) {
    size_t count = 0;
    double x = na > 0 ? a[0] : 0.0, y = na > 1 ? a[1] : 0.0, z = na > 2 ? a[2] : 0.0;
    o = zeros(33);
    st = n[0] == 'g' ? rm_qinfo_generalized_amplitude_damping_kraus(x, y, CP(o + 1), 16, &count, e)
                     : rm_qinfo_pauli_channel_kraus(x, y, z, CP(o + 1), 16, &count, e);
    if (count > 4) count = 4;
    o[0] = (double)count;
    c->out = o;
    c->nout = 1 + 8 * count;
  } else if (!strcmp(n, "hilbert_schmidt_distance") ||
             !strcmp(n, "jensen_shannon_divergence")) {
    size_t h = split(c, 2 * dd), w = cap(8 * dd + 64);
    o = zeros(1);
    if (n[0] == 'h')
      st = rm_qinfo_hilbert_schmidt_distance(d, CK(a), h / 2, CK(a + h), (na - h) / 2, o, e);
    else
      st = rm_qinfo_jensen_shannon_divergence(d, CK(a), h / 2, CK(a + h), (na - h) / 2,
                                              CP(zeros(2 * w)), w, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "partial_trace_multi") || !strcmp(n, "permute_subsystems")) {
    size_t pos = 0, nd, nk, count = 0;
    size_t *dims = take_sizes(c, &pos, &nd);
    size_t *second = take_sizes(c, &pos, &nk);
    size_t m = cap(prod(dims, nd) * prod(dims, nd));
    o = zeros(1 + 2 * m);
    if (n[1] == 'e') {
      st = rm_qinfo_permute_subsystems(dims, nd, second, nk, CK(a), na / 2, CP(o + 1), m, e);
      count = m ? (size_t)(prod(dims, nd)) : 0;
    } else {
      int32_t *keep = (int32_t *)R_alloc(nk ? nk : 1, sizeof(int32_t));
      for (size_t i = 0; i < nk; i++) keep[i] = (int32_t)c->iv[pos - nk + i];
      st = rm_qinfo_partial_trace_multi(dims, nd, keep, nk, CK(a), na / 2, CP(o + 1), m, &count,
                                        e);
    }
    if (count * count > m) count = 0;
    o[0] = (double)count;
    c->out = o;
    c->nout = 1 + 2 * count * count;
  } else {
    return -2;
  }
  return st;
}

/* Runs the function of c->name; gives the status, or -1 for an unknown name. */
static int32_t dispatch(call_t *c) {
  const char *n = c->name;
  rm_qinfo_error_detail *e = &c->det;
  const double *a = c->a;
  size_t na = c->na, d = arg_u(c, 0), dd = cap(d * d), db = arg_u(c, 1);
  int32_t st = 0;
  double *o;
  if (!strcmp(n, "hermitian_eigenvalues")) {
    o = zeros(d);
    st = rm_qinfo_hermitian_eigenvalues(d, CK(a), na / 2, o, d, CP(zeros(2 * dd)), dd, e);
    c->out = o;
    c->nout = cap(d);
  } else if (!strcmp(n, "hermitian_eigen")) {
    o = zeros(d + 2 * dd);
    st = rm_qinfo_hermitian_eigen(d, CK(a), na / 2, o, d, CP(o + cap(d)), dd,
                                  CP(zeros(2 * dd)), dd, e);
    c->out = o;
    c->nout = cap(d) + 2 * dd;
  } else if (!strcmp(n, "psd_sqrt")) {
    o = zeros(2 * dd);
    st = rm_qinfo_psd_sqrt(d, CK(a), na / 2, CP(o), dd, CP(zeros(4 * dd)), 2 * dd, e);
    c->out = o;
    c->nout = 2 * dd;
  } else if (!strcmp(n, "density_from_ket")) {
    o = zeros(2 * dd);
    st = rm_qinfo_density_from_ket(d, CK(a), na / 2, CP(o), dd, e);
    c->out = o;
    c->nout = 2 * dd;
  } else if (!strcmp(n, "purity")) {
    o = zeros(1);
    st = rm_qinfo_purity(d, CK(a), na / 2, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "kron")) {
    size_t k = split(c, 2 * dd), m = cap(d * db) * cap(d * db);
    m = cap(m);
    o = zeros(2 * m);
    st = rm_qinfo_kron(d, CK(a), k / 2, db, CK(a + k), (na - k) / 2, CP(o), m, e);
    c->out = o;
    c->nout = 2 * m;
  } else if (!strcmp(n, "partial_trace")) {
    size_t k = arg_i(c, 2) != 0 ? db : d, m = cap(cap(k) * cap(k));
    o = zeros(2 * m);
    st = rm_qinfo_partial_trace(d, db, (int32_t)arg_i(c, 2), CK(a), na / 2, CP(o), m, e);
    c->out = o;
    c->nout = 2 * m;
  } else if (!strcmp(n, "partial_transpose")) {
    size_t m = cap(cap(d * db) * cap(d * db));
    o = zeros(2 * m);
    st = rm_qinfo_partial_transpose(d, db, (int32_t)arg_i(c, 2), CK(a), na / 2, CP(o), m, e);
    c->out = o;
    c->nout = 2 * m;
  } else if (!strcmp(n, "negativity") || !strcmp(n, "log_negativity")) {
    size_t m = cap(cap(d * db) * cap(d * db));
    o = zeros(1);
    st = (n[0] == 'n' ? rm_qinfo_negativity : rm_qinfo_log_negativity)(
        d, db, CK(a), na / 2, CP(zeros(4 * m)), 2 * m, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "shannon_entropy")) {
    o = zeros(1);
    st = rm_qinfo_shannon_entropy(a, na, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "concurrence") || !strcmp(n, "entanglement_of_formation")) {
    o = zeros(1);
    st = (n[0] == 'c' ? rm_qinfo_concurrence : rm_qinfo_entanglement_of_formation)(
        CK(a), na / 2, CP(zeros(128)), 64, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "bloch_vector")) {
    o = zeros(3);
    st = rm_qinfo_bloch_vector(CK(a), na / 2, o, e);
    c->out = o;
    c->nout = 3;
  } else if (!strcmp(n, "density_from_bloch")) {
    o = zeros(8);
    st = rm_qinfo_density_from_bloch(a, CP(o), 4, e);
    c->out = o;
    c->nout = 8;
  } else if (!strcmp(n, "pauli_expectation")) {
    int32_t *p = (int32_t *)R_alloc(c->ni ? c->ni : 1, sizeof(int32_t));
    for (size_t i = 0; i < c->ni; i++) p[i] = (int32_t)c->iv[i];
    o = zeros(1);
    st = rm_qinfo_pauli_expectation(p, c->ni, CK(a), na / 2, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "von_neumann_entropy")) {
    o = zeros(1);
    st = rm_qinfo_von_neumann_entropy(d, CK(a), na / 2, CP(zeros(8 * dd)), 4 * dd, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "renyi_entropy")) {
    size_t k = split(c, 1);
    o = zeros(1);
    st = rm_qinfo_renyi_entropy(d, k ? a[0] : 0.0, CK(a + k), (na - k) / 2,
                                CP(zeros(8 * dd)), 4 * dd, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "relative_entropy") || !strcmp(n, "fidelity") ||
             !strcmp(n, "trace_distance") || !strcmp(n, "bures_distance")) {
    size_t k = split(c, 2 * dd);
    pair_fn f = n[0] == 'r'   ? rm_qinfo_relative_entropy
                : n[0] == 'f' ? rm_qinfo_fidelity
                : n[0] == 't' ? rm_qinfo_trace_distance
                              : rm_qinfo_bures_distance;
    o = zeros(1);
    st = f(d, CK(a), k / 2, CK(a + k), (na - k) / 2, CP(zeros(8 * dd)), 4 * dd, o, e);
    c->out = o;
    c->nout = 1;
  } else if (!strcmp(n, "qubit_channel_kraus")) {
    size_t count = 0;
    o = zeros(33);
    st = rm_qinfo_qubit_channel_kraus((int32_t)arg_i(c, 0), na ? a[0] : 0.0, CP(o + 1), 16,
                                      &count, e);
    if (count > 4) count = 4;
    o[0] = (double)count;
    c->out = o;
    c->nout = 1 + 8 * count;
  } else if (!strcmp(n, "apply_kraus")) {
    size_t k = split(c, na > 2 * dd ? na - 2 * dd : 0);
    o = zeros(2 * dd);
    st = rm_qinfo_apply_kraus(d, CK(a), k / 2, CK(a + k), (na - k) / 2, CP(o), dd,
                              CP(zeros(2 * dd)), dd, e);
    c->out = o;
    c->nout = 2 * dd;
  } else if (!strcmp(n, "depolarize")) {
    size_t k = split(c, 1);
    o = zeros(2 * dd);
    st = rm_qinfo_depolarize(d, k ? a[0] : 0.0, CK(a + k), (na - k) / 2, CP(o), dd, e);
    c->out = o;
    c->nout = 2 * dd;
  } else if (!strcmp(n, "choi_from_kraus") || !strcmp(n, "superoperator_from_kraus")) {
    size_t m = cap(dd * dd);
    o = zeros(2 * m);
    st = (n[0] == 'c' ? rm_qinfo_choi_from_kraus : rm_qinfo_superoperator_from_kraus)(
        d, CK(a), na / 2, CP(o), m, e);
    c->out = o;
    c->nout = 2 * m;
  } else if (!strcmp(n, "ptm_from_kraus")) {
    size_t dim = d < 8 ? ((size_t)1 << d) : 1, m = dim * dim * dim * dim;
    o = zeros(m);
    st = rm_qinfo_ptm_from_kraus(d, CK(a), na / 2, o, m, CP(zeros(6 * dim * dim)),
                                 3 * dim * dim, e);
    c->out = o;
    c->nout = m;
  } else if (!strcmp(n, "kraus_from_choi")) {
    size_t size = cap(dd * dd), count = 0;
    o = zeros(1 + 2 * size);
    st = rm_qinfo_kraus_from_choi(d, CK(a), na / 2, CP(o + 1), size, CP(zeros(4 * size)),
                                  2 * size, &count, e);
    if (dd && count * dd > size) count = size / dd;
    o[0] = (double)count;
    c->out = o;
    c->nout = 1 + 2 * count * dd;
  } else if (!strcmp(n, "haar_state")) {
    o = zeros(2 * d);
    st = rm_qinfo_haar_state(d, a, na, CP(o), cap(d), e);
    c->out = o;
    c->nout = 2 * cap(d);
  } else if (!strcmp(n, "haar_unitary")) {
    o = zeros(2 * dd);
    st = rm_qinfo_haar_unitary(d, a, na, CP(o), dd, e);
    c->out = o;
    c->nout = 2 * dd;
  } else {
    st = dispatch_more(c);
    if (st == -2) return -1;
  }
  return st;
}

/* rq_call(name, ints, reals): list(status, field, reason, values). A library error never stops R. */
SEXP rq_call(SEXP name, SEXP ints, SEXP reals) {
  if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(ints) != REALSXP ||
      TYPEOF(reals) != REALSXP)
    Rf_error("rq_call: bad argument types");
  call_t c;
  memset(&c, 0, sizeof c);
  c.name = CHAR(STRING_ELT(name, 0));
  c.iv = REAL(ints);
  c.ni = (size_t)XLENGTH(ints);
  c.a = REAL(reals);
  c.na = (size_t)XLENGTH(reals);
  int32_t st = dispatch(&c);
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 4));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 4));
  const char *labels[4] = {"status", "field", "reason", "values"};
  for (int i = 0; i < 4; i++) SET_STRING_ELT(names, i, Rf_mkChar(labels[i]));
  Rf_setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(st));
  c.det.field[sizeof c.det.field - 1] = 0;
  c.det.reason[sizeof c.det.reason - 1] = 0;
  SET_VECTOR_ELT(res, 1, Rf_mkString(c.det.field));
  SET_VECTOR_ELT(res, 2, Rf_mkString(c.det.reason));
  size_t m = st == 0 ? c.nout : 0;
  SEXP v = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)m));
  if (m) memcpy(REAL(v), c.out, m * sizeof(double));
  SET_VECTOR_ELT(res, 3, v);
  UNPROTECT(3);
  return res;
}

/* The fixed version function returns text rather than numerical replay values. */
SEXP rq_version(void) {
  return Rf_mkString(rm_qinfo_version());
}

static const R_CallMethodDef call_table[] = {
    {"rq_version", (DL_FUNC)&rq_version, 0},
    {"rq_call", (DL_FUNC)&rq_call, 3},
    {NULL, NULL, 0},
};

void R_init_ricemathqinfo(DllInfo *dll) {
  R_registerRoutines(dll, NULL, call_table, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
