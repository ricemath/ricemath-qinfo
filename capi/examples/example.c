/* Bell reduction, Werner entanglement, a channel and caller-owned error details. */
#include "ricemath_qinfo.h"
#include <inttypes.h>
#include <stdio.h>
int main(void) {
    const rm_qinfo_complex bell[16] = {
        [0] = {0.5, 0}, [3] = {0.5, 0}, [12] = {0.5, 0}, [15] = {0.5, 0}
    };
    const rm_qinfo_complex mixed[4] = {{0.5, 0}, {0, 0}, {0, 0}, {0.5, 0}};
    rm_qinfo_complex werner[16];
    rm_qinfo_complex reduced[4];
    rm_qinfo_complex work[64] = {{0, 0}};
    rm_qinfo_complex kraus[16];
    rm_qinfo_complex_f32 werner_f32[16];
    rm_qinfo_complex_f32 work_f32[64] = {{0, 0}};
    rm_qinfo_error_detail detail;
    double result;
    float result_f32;
    size_t count;
    int32_t code;
    for (size_t i = 0; i < 16; ++i) {
        werner[i].re = 0.7 * bell[i].re + (i % 5 == 0 ? 0.075 : 0);
        werner[i].im = 0;
        werner_f32[i].re = (float)werner[i].re;
        werner_f32[i].im = 0;
    }
    if (rm_qinfo_partial_trace(2, 2, RM_QINFO_SUBSYSTEM_A, bell, 16, reduced, 4, NULL) != RM_QINFO_OK) { return 1; }
    (void)printf("partial_trace: %.15g %.15g %.15g %.15g\n",
                 reduced[0].re, reduced[1].re, reduced[2].re, reduced[3].re);
    if (rm_qinfo_von_neumann_entropy(2, reduced, 4, work, 4, &result, NULL) != RM_QINFO_OK) { return 1; }
    (void)printf("von_neumann_entropy (bits): %.15g\n", result);
    if (rm_qinfo_concurrence(werner, 16, work, 64, &result, NULL) != RM_QINFO_OK) { return 1; }
    (void)printf("concurrence: %.15g\n", result);
    if (rm_qinfo_negativity(2, 2, werner, 16, work, 32, &result, NULL) != RM_QINFO_OK) { return 1; }
    (void)printf("negativity: %.15g\n", result);
    if (rm_qinfo_fidelity(2, reduced, 4, mixed, 4, work, 16, &result, NULL) != RM_QINFO_OK) { return 1; }
    (void)printf("fidelity: %.15g\n", result);
    if (rm_qinfo_qubit_channel_kraus(RM_QINFO_CHANNEL_DEPOLARIZING, 0.3,
                                     kraus, 16, &count, NULL) != RM_QINFO_OK) { return 1; }
    (void)printf("depolarizing Kraus count: %zu\n", count);
    if (rm_qinfo_concurrence_f32(werner_f32, 16, work_f32, 64, &result_f32, NULL) != RM_QINFO_OK) { return 1; }
    (void)printf("concurrence_f32: %.6g\n", (double)result_f32);
    code = rm_qinfo_purity(0, reduced, 4, &result, &detail);
    (void)printf("purity error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
                 " field=%s reason=%s\n", code, rm_qinfo_error_kind(code),
                 rm_qinfo_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return 0;
}
