/* Given the C ABI, when both precisions are called, then layouts, values and errors agree. */
#include "ricemath_qinfo.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
static size_t checks;
static int failed;
static void check(int ok, const char *name) {
    ++checks; if (!ok) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(ok) check((ok), #ok)
#define CALL(name, ...) CHECK(F(name)(__VA_ARGS__, NULL) == 0)
#define VALUE(name, ...) (check(F(name)(__VA_ARGS__, &result, NULL) == 0, #name), \
    check(isfinite(result), #name " finite"))
#define SUITE(suffix, T, C, tolerance) \
static void finite##suffix(const C *a, size_t n) { \
    for (size_t i = 0; i < n; ++i) { CHECK(isfinite(a[i].re) && isfinite(a[i].im)); } } \
static void smoke_core##suffix(void) { \
    static const C pure[4] = {{1,0},{0,0},{0,0},{0,0}}; static const C ket[2] = {{1,0},{0,0}}; \
    static const C diag[4] = {{0.25,0},{0,0},{0,0},{0.75,0}}; \
    static const C bell[16] = {[0]={0.5,0},[3]={0.5,0},[12]={0.5,0},[15]={0.5,0}}; \
    static const T probabilities[2] = {0.5,0.5}; \
    C out[16] = {{0,0}}; C work[64] = {{0,0}}; C vectors[4] = {{0,0}}; C reduced[4] = {{0,0}}; \
    T result = 0; T values[2] = {0,0}; \
    CHECK(sizeof(C) == 2 * sizeof(T)); CHECK(offsetof(C, im) == sizeof(T)); \
    VALUE(purity, 2, pure, 4); CHECK(result == (T)1); \
    CALL(hermitian_eigenvalues, 2, diag, 4, values, 2, work, 4); \
    CHECK(values[0] == (T)0.25 && values[1] == (T)0.75); \
    CALL(hermitian_eigen, 2, diag, 4, values, 2, vectors, 4, work, 4); \
    CHECK(isfinite(values[0]) && isfinite(values[1])); finite##suffix(vectors, 4); \
    CALL(psd_sqrt, 2, diag, 4, out, 4, work, 8); finite##suffix(out, 4); \
    CALL(density_from_ket, 2, ket, 2, out, 4); finite##suffix(out, 4); \
    CALL(kron, 2, pure, 4, 2, pure, 4, out, 16); finite##suffix(out, 16); \
    CALL(partial_trace, 2, 2, RM_QINFO_SUBSYSTEM_A, bell, 16, reduced, 4); \
    for (size_t i = 0; i < 4; ++i) { \
        CHECK(reduced[i].re == ((i == 0 || i == 3) ? (T)0.5 : (T)0)); \
        CHECK(reduced[i].im == (T)0); \
    } \
    CALL(partial_transpose, 2, 2, RM_QINFO_SUBSYSTEM_B, bell, 16, out, 16); finite##suffix(out, 16); \
    VALUE(negativity, 2, 2, bell, 16, work, 32); VALUE(log_negativity, 2, 2, bell, 16, work, 32); \
    VALUE(shannon_entropy, probabilities, 2); CHECK(result == (T)1); \
    VALUE(von_neumann_entropy, 2, reduced, 4, work, 4); CHECK(fabs((double)result - 1) <= (tolerance)); \
    VALUE(renyi_entropy, 2, (T)2, reduced, 4, work, 4); \
    VALUE(relative_entropy, 2, diag, 4, reduced, 4, work, 12); \
    VALUE(fidelity, 2, diag, 4, reduced, 4, work, 16); \
    VALUE(trace_distance, 2, diag, 4, reduced, 4, work, 8); \
    VALUE(bures_distance, 2, diag, 4, reduced, 4, work, 16); \
    VALUE(concurrence, bell, 16, work, 64); CHECK(fabs((double)result - 1) <= (tolerance)); \
    VALUE(entanglement_of_formation, bell, 16, work, 64); \
} \
static void smoke_row##suffix(void) { \
    static const C pure[4] = {{1,0},{0,0},{0,0},{0,0}}; \
    static const C bell[16] = {[0]={0.5,0},[3]={0.5,0},[12]={0.5,0},[15]={0.5,0}}; \
    static const T normals[8] = {(T)0.3,(T)-1.2,(T)0.5,(T)0.8,(T)0.7,(T)-0.2,(T)0.9,(T)0.4}; \
    static const C ident[4] = {{1,0},{0,0},{0,0},{1,0}}; static const C psi[4] = {{1,0},{0,0},{0,0},{1,0}}; \
    static const size_t dims[2] = {2,2}; static const size_t perm[2] = {1,0}; static const int32_t keep[2] = {1,0}; \
    static const T r[3] = {0,0,1}; \
    static const int32_t paulis[2] = {RM_QINFO_PAULI_Z,RM_QINFO_PAULI_Z}; \
    C out[16] = {{0,0}}; C work[64] = {{0,0}}; C reduced[4] = {{0,0}}; C kraus[16] = {{0,0}}; C choi[16] = {{0,0}}; \
    T result = 0; T bloch[3] = {0,0,0}; T ptm[16] = {0}; \
    size_t count = 0; \
    CALL(bloch_vector, pure, 4, bloch); CHECK(bloch[0] == (T)0 && bloch[1] == (T)0 && bloch[2] == (T)1); \
    CALL(density_from_bloch, r, out, 4); finite##suffix(out, 4); \
    VALUE(pauli_expectation, paulis, 2, bell, 16); \
    CALL(qubit_channel_kraus, RM_QINFO_CHANNEL_DEPOLARIZING, (T)0.25, kraus, 16, &count); CHECK(count == 4); finite##suffix(kraus, 16); \
    CALL(apply_kraus, 2, kraus, 16, pure, 4, out, 4, work, 4); finite##suffix(out, 4); \
    CALL(depolarize, 2, (T)0.25, pure, 4, out, 4); finite##suffix(out, 4); \
    CALL(choi_from_kraus, 2, kraus, 16, choi, 16); finite##suffix(choi, 16); \
    CALL(superoperator_from_kraus, 2, kraus, 16, out, 16); finite##suffix(out, 16); \
    CALL(ptm_from_kraus, 1, kraus, 16, ptm, 16, work, 12); \
    for (size_t i = 0; i < 16; ++i) { CHECK(isfinite(ptm[i])); } \
    CALL(kraus_from_choi, 2, choi, 16, out, 16, work, 32, &count); \
    CHECK(count > 0 && count <= 4); finite##suffix(out, count * 4); \
    CALL(haar_state, 2, normals, 4, out, 2); finite##suffix(out, 2); \
    CALL(haar_unitary, 2, normals, 8, out, 4); finite##suffix(out, 4); \
    CALL(gell_mann_vector, 2, pure, 4, bloch, 3); CHECK(bloch[2] == (T)1); \
    CALL(density_from_gell_mann, 2, r, 3, out, 4); finite##suffix(out, 4); \
    CALL(pauli_channel_kraus, (T)0.25, (T)0.25, (T)0.25, kraus, 16, &count); CHECK(count > 0 && count <= 4); finite##suffix(kraus, 16); \
    CALL(generalized_amplitude_damping_kraus, (T)0.25, (T)0.5, kraus, 16, &count); CHECK(count > 0 && count <= 4); finite##suffix(kraus, 16); \
    VALUE(process_fidelity, 2, ident, 4, ident, 4); CHECK(fabs((double)result - 1) <= (tolerance)); \
    VALUE(average_gate_fidelity, 2, ident, 4, ident, 4); CHECK(fabs((double)result - 1) <= (tolerance)); \
    CALL(partial_trace_multi, dims, 2, keep, 2, bell, 16, reduced, 4, &count); CHECK(count == 2); finite##suffix(reduced, 4); \
    CALL(permute_subsystems, dims, 2, perm, 2, bell, 16, out, 16); finite##suffix(out, 16); \
    VALUE(concurrence_pure, psi, 4); CHECK(fabs((double)result - 1) <= (tolerance)); \
    VALUE(i_concurrence, 2, 2, psi, 4); CHECK(fabs((double)result - 1) <= (tolerance)); \
    VALUE(conditional_entropy, 2, 2, bell, 16, work, 64); CHECK(fabs((double)result + 1) <= (tolerance)); \
    VALUE(mutual_information, 2, 2, bell, 16, work, 64); CHECK(fabs((double)result - 2) <= (tolerance)); \
    VALUE(hilbert_schmidt_distance, 2, pure, 4, pure, 4); CHECK(fabs((double)result) <= (tolerance)); \
    VALUE(jensen_shannon_divergence, 2, pure, 4, pure, 4, work, 64); CHECK(fabs((double)result) <= (tolerance)); \
    CALL(realign, 2, 2, bell, 16, out, 16); finite##suffix(out, 16); \
    VALUE(ccnr_norm, 2, 2, bell, 16, work, 64); CHECK(isfinite(result)); \
    CALL(superoperator_from_choi, 2, choi, 16, out, 16); finite##suffix(out, 16); \
    CALL(choi_from_superoperator, 2, choi, 16, out, 16); finite##suffix(out, 16); \
    VALUE(trace_preserving_defect, 2, choi, 16); CHECK(isfinite(result)); \
    VALUE(unital_defect, 2, choi, 16); CHECK(isfinite(result)); \
    CALL(stinespring_from_kraus, 2, kraus, 16, out, 16, &count); CHECK(count == 4); finite##suffix(out, 16); \
    CALL(kraus_from_stinespring, 2, 4, out, 16, work, 16); finite##suffix(work, 16); \
    CALL(complementary_channel, 2, kraus, 16, pure, 4, out, 16, work, 16, &count); CHECK(count == 4); finite##suffix(out, 16); \
} \
static void smoke_errors##suffix(void) { \
    static const C pure[4] = {{1,0},{0,0},{0,0},{0,0}}; static const C zero[16] = {{0,0}}; \
    static const C bell[16] = {[0]={0.5,0},[3]={0.5,0},[12]={0.5,0},[15]={0.5,0}}; \
    static const size_t dims[2] = {2,2}; static const size_t perm[2] = {1,0}; static const int32_t bad_keep[2] = {2,0}; \
    C out[16] = {{0,0}}; C work[64] = {{0,0}}; C reduced[4] = {{0,0}}; C kraus[16] = {{0,0}}; C overlap[4] = {{1,0}}; \
    T result = 0; size_t count = 0; \
    CALL(qubit_channel_kraus, RM_QINFO_CHANNEL_DEPOLARIZING, (T)0.25, kraus, 16, &count); \
    CHECK(F(permute_subsystems)(dims, 2, perm, 1, bell, 16, out, 16, NULL) != 0); \
    CHECK(F(partial_trace_multi)(dims, 2, bad_keep, 2, bell, 16, reduced, 4, &count, NULL) == 1 + 256 * 3); \
    result = (T)7.5; CHECK(F(purity)(0, pure, 4, &result, NULL) == 257); CHECK(result == (T)7.5); \
    CHECK(F(purity)(2, pure, 4, NULL, NULL) == 1027); CHECK(F(partial_trace)(2, 2, 2, bell, 16, out, 4, NULL) == 769); \
    CHECK(F(apply_kraus)(2, kraus, 16, overlap, 4, overlap, 4, work, 4, NULL) == 1537); \
    CHECK(F(log_negativity)(2, 2, zero, 16, work, 32, &result, NULL) == 2); CHECK(result == (T)7.5); \
    rm_qinfo_error_detail detail; rm_qinfo_error_detail cleared; \
    (void)memset(&cleared, 0, sizeof(cleared)); \
    (void)memset(&detail, 0x5A, sizeof(detail)); \
    CHECK(F(purity)(0, pure, 4, &result, &detail) == 257); \
    CHECK(detail.code == 257); CHECK(detail.set == 0); \
    CHECK(strcmp(detail.field, "d") == 0); \
    CHECK(strcmp(detail.reason, "must be in 1 ..= MAX_DIM") == 0); \
    CHECK(F(purity)(2, pure, 4, &result, &detail) == 0); \
    /* Success must clear every byte, including the floating-point representations. */ \
    CHECK(memcmp((const unsigned char *)&detail, (const unsigned char *)&cleared, sizeof(detail)) == 0); \
    (void)memset(&detail, 0x5A, sizeof(detail)); \
    CHECK(F(purity)(2, pure, 4, NULL, &detail) == 1027); \
    CHECK(detail.code == 1027); CHECK(detail.set == 0); \
    CHECK(strcmp(detail.field, "result") == 0); \
    CHECK(strcmp(detail.reason, "the pointer is null") == 0); \
    (void)memset(&detail, 0x5A, sizeof(detail)); \
    CHECK(F(log_negativity)(2, 2, zero, 16, work, 32, &result, &detail) == 2); \
    CHECK(detail.code == 2); CHECK(detail.set == 0); \
    CHECK(strcmp(detail.field, "") == 0); \
    CHECK(strcmp(detail.reason, "the trace norm is 0") == 0); \
} \
static void smoke##suffix(void) { smoke_core##suffix(); smoke_row##suffix(); smoke_errors##suffix(); }
#define F(name) rm_qinfo_##name
SUITE(_f64, double, rm_qinfo_complex, 1e-12)
#undef F
#define F(name) rm_qinfo_##name##_f32
SUITE(_f32, float, rm_qinfo_complex_f32, 1e-5)
#undef F
int main(void) {
    static const char *const names[6] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    CHECK(sizeof(rm_qinfo_complex) == 16 && offsetof(rm_qinfo_complex, im) == 8);
    CHECK(sizeof(rm_qinfo_complex_f32) == 8 && offsetof(rm_qinfo_complex_f32, im) == 4);
    CHECK(sizeof(rm_qinfo_error_detail) == 208);
    CHECK(offsetof(rm_qinfo_error_detail, code) == 0);
    CHECK(offsetof(rm_qinfo_error_detail, set) == 4);
    CHECK(offsetof(rm_qinfo_error_detail, expected) == 8);
    CHECK(offsetof(rm_qinfo_error_detail, found) == 16);
    CHECK(offsetof(rm_qinfo_error_detail, index) == 24);
    CHECK(offsetof(rm_qinfo_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_qinfo_error_detail, found_value) == 40);
    CHECK(offsetof(rm_qinfo_error_detail, field) == 48);
    CHECK(offsetof(rm_qinfo_error_detail, reason) == 80);
    CHECK(RM_QINFO_DETAIL_EXPECTED == 1); CHECK(RM_QINFO_DETAIL_FOUND == 2);
    CHECK(RM_QINFO_DETAIL_INDEX == 4); CHECK(RM_QINFO_DETAIL_EXPECTED_VALUE == 8);
    CHECK(RM_QINFO_DETAIL_FOUND_VALUE == 16);
    smoke_f64(); smoke_f32();
    CHECK(rm_qinfo_error_kind(257) == 1); CHECK(strcmp(rm_qinfo_error_kind_name(257), "invalid_input") == 0);
    CHECK(strcmp(rm_qinfo_error_kind_name(2), "no_value") == 0);
    for (int32_t i = 0; i < 6; ++i) { CHECK(strcmp(rm_qinfo_error_kind_name(i), names[(size_t)i]) == 0); }
    CHECK(strcmp(rm_qinfo_error_kind_name(99), "unknown") == 0); CHECK(rm_qinfo_version()[0] != '\0');
    (void)printf("%zu checks\n", checks);
    return failed;
}
