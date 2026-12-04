//go:build cgo

package qinfocgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_qinfo_capi.a -ldl -lpthread -lm
#include "ricemath_qinfo.h"
// Only this dispatcher knows the C argument expansion. No pointer is retained.
#define DISPATCH(S, R) \
static int32_t dispatch##S(int op, size_t u0, size_t u1, size_t u2, \
 R x0, R x1, R x2, void *a0, size_t l0, void *a1, size_t l1, \
 void *a2, size_t l2, void *a3, size_t l3, void *a4, size_t l4, \
 R *result, size_t *count, rm_qinfo_error_detail *detail) { switch(op) { \
case 0: return rm_qinfo_hermitian_eigenvalues##S(u0, a0, l0, a1, l1, a2, l2, detail); \
case 1: return rm_qinfo_hermitian_eigen##S(u0, a0, l0, a1, l1, a2, l2, a3, l3, detail); \
case 2: return rm_qinfo_psd_sqrt##S(u0, a0, l0, a1, l1, a2, l2, detail); \
case 3: return rm_qinfo_density_from_ket##S(u0, a0, l0, a1, l1, detail); \
case 4: return rm_qinfo_purity##S(u0, a0, l0, result, detail); \
case 5: return rm_qinfo_kron##S(u0, a0, l0, u1, a1, l1, a2, l2, detail); \
case 6: return rm_qinfo_partial_trace##S(u0, u1, (int32_t)u2, a0, l0, a1, l1, detail); \
case 7: return rm_qinfo_partial_transpose##S(u0, u1, (int32_t)u2, a0, l0, a1, l1, detail); \
case 8: return rm_qinfo_negativity##S(u0, u1, a0, l0, a1, l1, result, detail); \
case 9: return rm_qinfo_log_negativity##S(u0, u1, a0, l0, a1, l1, result, detail); \
case 10: return rm_qinfo_shannon_entropy##S(a0, l0, result, detail); \
case 11: return rm_qinfo_von_neumann_entropy##S(u0, a0, l0, a1, l1, result, detail); \
case 12: return rm_qinfo_renyi_entropy##S(u0, x0, a0, l0, a1, l1, result, detail); \
case 13: return rm_qinfo_relative_entropy##S(u0, a0, l0, a1, l1, a2, l2, result, detail); \
case 14: return rm_qinfo_fidelity##S(u0, a0, l0, a1, l1, a2, l2, result, detail); \
case 15: return rm_qinfo_trace_distance##S(u0, a0, l0, a1, l1, a2, l2, result, detail); \
case 16: return rm_qinfo_bures_distance##S(u0, a0, l0, a1, l1, a2, l2, result, detail); \
case 17: return rm_qinfo_concurrence##S(a0, l0, a1, l1, result, detail); \
case 18: return rm_qinfo_entanglement_of_formation##S(a0, l0, a1, l1, result, detail); \
case 19: return rm_qinfo_bloch_vector##S(a0, l0, result, detail); \
case 20: return rm_qinfo_density_from_bloch##S(a0, a1, l1, detail); \
case 21: return rm_qinfo_pauli_expectation##S(a0, l0, a1, l1, result, detail); \
case 22: return rm_qinfo_qubit_channel_kraus##S((int32_t)u0, x0, a0, l0, count, detail); \
case 23: return rm_qinfo_apply_kraus##S(u0, a0, l0, a1, l1, a2, l2, a3, l3, detail); \
case 24: return rm_qinfo_depolarize##S(u0, x0, a0, l0, a1, l1, detail); \
case 25: return rm_qinfo_choi_from_kraus##S(u0, a0, l0, a1, l1, detail); \
case 26: return rm_qinfo_superoperator_from_kraus##S(u0, a0, l0, a1, l1, detail); \
case 27: return rm_qinfo_ptm_from_kraus##S(u0, a0, l0, a1, l1, a2, l2, detail); \
case 28: return rm_qinfo_kraus_from_choi##S(u0, a0, l0, a1, l1, a2, l2, count, detail); \
case 29: return rm_qinfo_haar_state##S(u0, a0, l0, a1, l1, detail); \
case 30: return rm_qinfo_haar_unitary##S(u0, a0, l0, a1, l1, detail); \
case 31: return rm_qinfo_gell_mann_vector##S(u0, a0, l0, a1, l1, detail); \
case 32: return rm_qinfo_density_from_gell_mann##S(u0, a0, l0, a1, l1, detail); \
case 33: return rm_qinfo_pauli_channel_kraus##S(x0, x1, x2, a0, l0, count, detail); \
case 34: return rm_qinfo_generalized_amplitude_damping_kraus##S(x0, x1, a0, l0, count, detail); \
case 35: return rm_qinfo_process_fidelity##S(u0, a0, l0, a1, l1, result, detail); \
case 36: return rm_qinfo_average_gate_fidelity##S(u0, a0, l0, a1, l1, result, detail); \
case 37: return rm_qinfo_partial_trace_multi##S(a0, l0, a1, l1, a2, l2, a3, l3, count, detail); \
case 38: return rm_qinfo_permute_subsystems##S(a0, l0, a1, l1, a2, l2, a3, l3, detail); \
case 39: return rm_qinfo_concurrence_pure##S(a0, l0, result, detail); \
case 40: return rm_qinfo_i_concurrence##S(u0, u1, a0, l0, result, detail); \
case 41: return rm_qinfo_conditional_entropy##S(u0, u1, a0, l0, a1, l1, result, detail); \
case 42: return rm_qinfo_mutual_information##S(u0, u1, a0, l0, a1, l1, result, detail); \
case 43: return rm_qinfo_hilbert_schmidt_distance##S(u0, a0, l0, a1, l1, result, detail); \
case 44: return rm_qinfo_jensen_shannon_divergence##S(u0, a0, l0, a1, l1, a2, l2, result, detail); \
case 45: return rm_qinfo_realign##S(u0, u1, a0, l0, a1, l1, detail); \
case 46: return rm_qinfo_ccnr_norm##S(u0, u1, a0, l0, a1, l1, result, detail); \
case 47: return rm_qinfo_superoperator_from_choi##S(u0, a0, l0, a1, l1, detail); \
case 48: return rm_qinfo_choi_from_superoperator##S(u0, a0, l0, a1, l1, detail); \
case 49: return rm_qinfo_trace_preserving_defect##S(u0, a0, l0, result, detail); \
case 50: return rm_qinfo_unital_defect##S(u0, a0, l0, result, detail); \
case 51: return rm_qinfo_stinespring_from_kraus##S(u0, a0, l0, a1, l1, count, detail); \
case 52: return rm_qinfo_kraus_from_stinespring##S(u0, u1, a0, l0, a1, l1, detail); \
case 53: return rm_qinfo_complementary_channel##S(u0, a0, l0, a1, l1, a2, l2, a3, l3, count, detail); \
default: return RM_QINFO_UNKNOWN_ERROR; } }
DISPATCH(, double)
DISPATCH(_f32, float)
*/
import "C"

import (
	"fmt"
	"runtime"
	"unsafe"

	qinfo "github.com/ricemath/ricemath-qinfo-rust/go"
)

type (
	z64 = qinfo.Complex[float64]
	z32 = qinfo.Complex[float32]
)

type result[T qinfo.Float] struct {
	values [3]T
	n      int
	err    error
}

func (r result[T]) scalar() (T, error)   { return r.values[0], r.err }
func (r result[T]) count() (int, error)  { return r.n, r.err }
func (r result[T]) bloch() ([3]T, error) { return r.values, r.err }

// address borrows scalar-only Go storage for one synchronous C call. Empty slices
// get a non-null dummy so C reports a core length error rather than a null pointer.
func address[T any](a []T) (unsafe.Pointer, int, any) {
	if len(a) == 0 {
		p := new(T)
		return unsafe.Pointer(p), 0, p
	}
	return unsafe.Pointer(unsafe.SliceData(a)), len(a), a
}

func buffer[T qinfo.Float](a any) (unsafe.Pointer, int, any) {
	switch a := a.(type) {
	case []qinfo.Complex[T]:
		return address(a)
	case []T:
		return address(a)
	case []int:
		b := make([]C.size_t, len(a))
		for i, n := range a {
			b[i] = C.size_t(n)
		}
		return address(b)
	case []bool:
		b := make([]C.int32_t, len(a))
		for i, n := range a {
			if n {
				b[i] = 1
			}
		}
		return address(b)
	case []qinfo.Pauli:
		b := make([]C.int32_t, len(a))
		for i, n := range a {
			b[i] = C.int32_t(min(max(int(n), -1), 1<<31-1))
		}
		return address(b)
	default:
		panic("unsupported C buffer")
	}
}

func run[T qinfo.Float](op int, args ...any) result[T] {
	var u [3]C.size_t
	var x [3]T
	var p [5]unsafe.Pointer
	var lengths [5]C.size_t
	var owners [5]any
	ni, nx, nb := 0, 0, 0
	for _, a := range args {
		switch a := a.(type) {
		case int:
			u[ni] = C.size_t(a)
			ni++
		case qinfo.Subsystem:
			u[ni] = C.size_t(min(max(int(a), -1), 1<<31-1))
			ni++
		case qinfo.QubitChannel:
			u[ni] = C.size_t(min(max(int(a), -1), 1<<31-1))
			ni++
		case T:
			x[nx] = a
			nx++
		default:
			ptr, n, owner := buffer[T](a)
			p[nb], lengths[nb], owners[nb] = ptr, C.size_t(n), owner
			nb++
		}
	}
	var r result[T]
	var count C.size_t
	var detail C.rm_qinfo_error_detail
	var status C.int32_t
	// All pointers refer to scalar storage and remain live until the synchronous call returns.
	if unsafe.Sizeof(x[0]) == 4 {
		status = C.dispatch_f32(C.int(op), u[0], u[1], u[2], C.float(x[0]), C.float(x[1]), C.float(x[2]), p[0], lengths[0], p[1], lengths[1], p[2], lengths[2], p[3], lengths[3], p[4], lengths[4], (*C.float)(unsafe.Pointer(&r.values[0])), &count, &detail)
	} else {
		status = C.dispatch(C.int(op), u[0], u[1], u[2], C.double(x[0]), C.double(x[1]), C.double(x[2]), p[0], lengths[0], p[1], lengths[1], p[2], lengths[2], p[3], lengths[3], p[4], lengths[4], (*C.double)(unsafe.Pointer(&r.values[0])), &count, &detail)
	}
	runtime.KeepAlive(owners)
	r.n = int(count)
	r.err = statusError(status, &detail)
	return r
}

func statusError(status C.int32_t, detail *C.rm_qinfo_error_detail) error {
	if status == 0 {
		return nil
	}
	field, reason := C.GoString(&detail.field[0]), C.GoString(&detail.reason[0])
	switch C.rm_qinfo_error_kind(status) {
	case C.RM_QINFO_INVALID_INPUT:
		return &qinfo.InvalidInputError{Name: field, Reason: reason}
	case C.RM_QINFO_NO_VALUE:
		return &qinfo.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("qinfocgo: status %d (%s): %s", int32(status), C.GoString(C.rm_qinfo_error_kind_name(status)), reason)
	}
}

// HermitianEigenvalues calls the C hermitian_eigenvalues function; buffers and errors follow qinfo.HermitianEigenvalues.
func HermitianEigenvalues(d int, a []z64, values []float64, work []z64) error {
	return run[float64](0, d, a, values, work).err
}

// HermitianEigenvaluesF32 calls the C hermitian_eigenvalues function; buffers and errors follow qinfo.HermitianEigenvalues.
func HermitianEigenvaluesF32(d int, a []z32, values []float32, work []z32) error {
	return run[float32](0, d, a, values, work).err
}

// HermitianEigen calls the C hermitian_eigen function; buffers and errors follow qinfo.HermitianEigen.
func HermitianEigen(d int, a []z64, values []float64, vectors []z64, work []z64) error {
	return run[float64](1, d, a, values, vectors, work).err
}

// HermitianEigenF32 calls the C hermitian_eigen function; buffers and errors follow qinfo.HermitianEigen.
func HermitianEigenF32(d int, a []z32, values []float32, vectors []z32, work []z32) error {
	return run[float32](1, d, a, values, vectors, work).err
}

// PsdSqrt calls the C psd_sqrt function; buffers and errors follow qinfo.PsdSqrt.
func PsdSqrt(d int, a []z64, out []z64, work []z64) error {
	return run[float64](2, d, a, out, work).err
}

// PsdSqrtF32 calls the C psd_sqrt function; buffers and errors follow qinfo.PsdSqrt.
func PsdSqrtF32(d int, a []z32, out []z32, work []z32) error {
	return run[float32](2, d, a, out, work).err
}

// DensityFromKet calls the C density_from_ket function; buffers and errors follow qinfo.DensityFromKet.
func DensityFromKet(d int, ket []z64, out []z64) error { return run[float64](3, d, ket, out).err }

// DensityFromKetF32 calls the C density_from_ket function; buffers and errors follow qinfo.DensityFromKet.
func DensityFromKetF32(d int, ket []z32, out []z32) error { return run[float32](3, d, ket, out).err }

// Purity calls the C purity function; buffers and errors follow qinfo.Purity.
func Purity(d int, rho []z64) (float64, error) { return run[float64](4, d, rho).scalar() }

// PurityF32 calls the C purity function; buffers and errors follow qinfo.Purity.
func PurityF32(d int, rho []z32) (float32, error) { return run[float32](4, d, rho).scalar() }

// Kron calls the C kron function; buffers and errors follow qinfo.Kron.
func Kron(da int, a []z64, db int, b []z64, out []z64) error {
	return run[float64](5, da, db, a, b, out).err
}

// KronF32 calls the C kron function; buffers and errors follow qinfo.Kron.
func KronF32(da int, a []z32, db int, b []z32, out []z32) error {
	return run[float32](5, da, db, a, b, out).err
}

// PartialTrace calls the C partial_trace function; buffers and errors follow qinfo.PartialTrace.
func PartialTrace(da int, db int, keep qinfo.Subsystem, rho []z64, out []z64) error {
	return run[float64](6, da, db, keep, rho, out).err
}

// PartialTraceF32 calls the C partial_trace function; buffers and errors follow qinfo.PartialTrace.
func PartialTraceF32(da int, db int, keep qinfo.Subsystem, rho []z32, out []z32) error {
	return run[float32](6, da, db, keep, rho, out).err
}

// PartialTranspose calls the C partial_transpose function; buffers and errors follow qinfo.PartialTranspose.
func PartialTranspose(da int, db int, which qinfo.Subsystem, rho []z64, out []z64) error {
	return run[float64](7, da, db, which, rho, out).err
}

// PartialTransposeF32 calls the C partial_transpose function; buffers and errors follow qinfo.PartialTranspose.
func PartialTransposeF32(da int, db int, which qinfo.Subsystem, rho []z32, out []z32) error {
	return run[float32](7, da, db, which, rho, out).err
}

// Negativity calls the C negativity function; buffers and errors follow qinfo.Negativity.
func Negativity(da int, db int, rho []z64, work []z64) (float64, error) {
	return run[float64](8, da, db, rho, work).scalar()
}

// NegativityF32 calls the C negativity function; buffers and errors follow qinfo.Negativity.
func NegativityF32(da int, db int, rho []z32, work []z32) (float32, error) {
	return run[float32](8, da, db, rho, work).scalar()
}

// LogNegativity calls the C log_negativity function; buffers and errors follow qinfo.LogNegativity.
func LogNegativity(da int, db int, rho []z64, work []z64) (float64, error) {
	return run[float64](9, da, db, rho, work).scalar()
}

// LogNegativityF32 calls the C log_negativity function; buffers and errors follow qinfo.LogNegativity.
func LogNegativityF32(da int, db int, rho []z32, work []z32) (float32, error) {
	return run[float32](9, da, db, rho, work).scalar()
}

// ShannonEntropy calls the C shannon_entropy function; buffers and errors follow qinfo.ShannonEntropy.
func ShannonEntropy(p []float64) (float64, error) { return run[float64](10, p).scalar() }

// ShannonEntropyF32 calls the C shannon_entropy function; buffers and errors follow qinfo.ShannonEntropy.
func ShannonEntropyF32(p []float32) (float32, error) { return run[float32](10, p).scalar() }

// VonNeumannEntropy calls the C von_neumann_entropy function; buffers and errors follow qinfo.VonNeumannEntropy.
func VonNeumannEntropy(d int, rho []z64, work []z64) (float64, error) {
	return run[float64](11, d, rho, work).scalar()
}

// VonNeumannEntropyF32 calls the C von_neumann_entropy function; buffers and errors follow qinfo.VonNeumannEntropy.
func VonNeumannEntropyF32(d int, rho []z32, work []z32) (float32, error) {
	return run[float32](11, d, rho, work).scalar()
}

// RenyiEntropy calls the C renyi_entropy function; buffers and errors follow qinfo.RenyiEntropy.
func RenyiEntropy(d int, alpha float64, rho []z64, work []z64) (float64, error) {
	return run[float64](12, d, alpha, rho, work).scalar()
}

// RenyiEntropyF32 calls the C renyi_entropy function; buffers and errors follow qinfo.RenyiEntropy.
func RenyiEntropyF32(d int, alpha float32, rho []z32, work []z32) (float32, error) {
	return run[float32](12, d, alpha, rho, work).scalar()
}

// RelativeEntropy calls the C relative_entropy function; buffers and errors follow qinfo.RelativeEntropy.
func RelativeEntropy(d int, rho []z64, sigma []z64, work []z64) (float64, error) {
	return run[float64](13, d, rho, sigma, work).scalar()
}

// RelativeEntropyF32 calls the C relative_entropy function; buffers and errors follow qinfo.RelativeEntropy.
func RelativeEntropyF32(d int, rho []z32, sigma []z32, work []z32) (float32, error) {
	return run[float32](13, d, rho, sigma, work).scalar()
}

// Fidelity calls the C fidelity function; buffers and errors follow qinfo.Fidelity.
func Fidelity(d int, rho []z64, sigma []z64, work []z64) (float64, error) {
	return run[float64](14, d, rho, sigma, work).scalar()
}

// FidelityF32 calls the C fidelity function; buffers and errors follow qinfo.Fidelity.
func FidelityF32(d int, rho []z32, sigma []z32, work []z32) (float32, error) {
	return run[float32](14, d, rho, sigma, work).scalar()
}

// TraceDistance calls the C trace_distance function; buffers and errors follow qinfo.TraceDistance.
func TraceDistance(d int, rho []z64, sigma []z64, work []z64) (float64, error) {
	return run[float64](15, d, rho, sigma, work).scalar()
}

// TraceDistanceF32 calls the C trace_distance function; buffers and errors follow qinfo.TraceDistance.
func TraceDistanceF32(d int, rho []z32, sigma []z32, work []z32) (float32, error) {
	return run[float32](15, d, rho, sigma, work).scalar()
}

// BuresDistance calls the C bures_distance function; buffers and errors follow qinfo.BuresDistance.
func BuresDistance(d int, rho []z64, sigma []z64, work []z64) (float64, error) {
	return run[float64](16, d, rho, sigma, work).scalar()
}

// BuresDistanceF32 calls the C bures_distance function; buffers and errors follow qinfo.BuresDistance.
func BuresDistanceF32(d int, rho []z32, sigma []z32, work []z32) (float32, error) {
	return run[float32](16, d, rho, sigma, work).scalar()
}

// Concurrence calls the C concurrence function; buffers and errors follow qinfo.Concurrence.
func Concurrence(rho []z64, work []z64) (float64, error) { return run[float64](17, rho, work).scalar() }

// ConcurrenceF32 calls the C concurrence function; buffers and errors follow qinfo.Concurrence.
func ConcurrenceF32(rho []z32, work []z32) (float32, error) {
	return run[float32](17, rho, work).scalar()
}

// EntanglementOfFormation calls the C entanglement_of_formation function; buffers and errors follow qinfo.EntanglementOfFormation.
func EntanglementOfFormation(rho []z64, work []z64) (float64, error) {
	return run[float64](18, rho, work).scalar()
}

// EntanglementOfFormationF32 calls the C entanglement_of_formation function; buffers and errors follow qinfo.EntanglementOfFormation.
func EntanglementOfFormationF32(rho []z32, work []z32) (float32, error) {
	return run[float32](18, rho, work).scalar()
}

// BlochVector calls the C bloch_vector function; buffers and errors follow qinfo.BlochVector.
func BlochVector(rho []z64) ([3]float64, error) { return run[float64](19, rho).bloch() }

// BlochVectorF32 calls the C bloch_vector function; buffers and errors follow qinfo.BlochVector.
func BlochVectorF32(rho []z32) ([3]float32, error) { return run[float32](19, rho).bloch() }

// DensityFromBloch calls the C density_from_bloch function; buffers and errors follow qinfo.DensityFromBloch.
func DensityFromBloch(r [3]float64, out []z64) error { return run[float64](20, r[:], out).err }

// DensityFromBlochF32 calls the C density_from_bloch function; buffers and errors follow qinfo.DensityFromBloch.
func DensityFromBlochF32(r [3]float32, out []z32) error { return run[float32](20, r[:], out).err }

// PauliExpectation calls the C pauli_expectation function; buffers and errors follow qinfo.PauliExpectation.
func PauliExpectation(paulis []qinfo.Pauli, rho []z64) (float64, error) {
	return run[float64](21, paulis, rho).scalar()
}

// PauliExpectationF32 calls the C pauli_expectation function; buffers and errors follow qinfo.PauliExpectation.
func PauliExpectationF32(paulis []qinfo.Pauli, rho []z32) (float32, error) {
	return run[float32](21, paulis, rho).scalar()
}

// QubitChannelKraus calls the C qubit_channel_kraus function; buffers and errors follow qinfo.QubitChannelKraus.
func QubitChannelKraus(channel qinfo.QubitChannel, p float64, out []z64) (int, error) {
	return run[float64](22, channel, p, out).count()
}

// QubitChannelKrausF32 calls the C qubit_channel_kraus function; buffers and errors follow qinfo.QubitChannelKraus.
func QubitChannelKrausF32(channel qinfo.QubitChannel, p float32, out []z32) (int, error) {
	return run[float32](22, channel, p, out).count()
}

// ApplyKraus calls the C apply_kraus function; buffers and errors follow qinfo.ApplyKraus.
func ApplyKraus(d int, kraus []z64, rho []z64, out []z64, work []z64) error {
	return run[float64](23, d, kraus, rho, out, work).err
}

// ApplyKrausF32 calls the C apply_kraus function; buffers and errors follow qinfo.ApplyKraus.
func ApplyKrausF32(d int, kraus []z32, rho []z32, out []z32, work []z32) error {
	return run[float32](23, d, kraus, rho, out, work).err
}

// Depolarize calls the C depolarize function; buffers and errors follow qinfo.Depolarize.
func Depolarize(d int, p float64, rho []z64, out []z64) error {
	return run[float64](24, d, p, rho, out).err
}

// DepolarizeF32 calls the C depolarize function; buffers and errors follow qinfo.Depolarize.
func DepolarizeF32(d int, p float32, rho []z32, out []z32) error {
	return run[float32](24, d, p, rho, out).err
}

// ChoiFromKraus calls the C choi_from_kraus function; buffers and errors follow qinfo.ChoiFromKraus.
func ChoiFromKraus(d int, kraus []z64, out []z64) error { return run[float64](25, d, kraus, out).err }

// ChoiFromKrausF32 calls the C choi_from_kraus function; buffers and errors follow qinfo.ChoiFromKraus.
func ChoiFromKrausF32(d int, kraus []z32, out []z32) error {
	return run[float32](25, d, kraus, out).err
}

// SuperoperatorFromKraus calls the C superoperator_from_kraus function; buffers and errors follow qinfo.SuperoperatorFromKraus.
func SuperoperatorFromKraus(d int, kraus []z64, out []z64) error {
	return run[float64](26, d, kraus, out).err
}

// SuperoperatorFromKrausF32 calls the C superoperator_from_kraus function; buffers and errors follow qinfo.SuperoperatorFromKraus.
func SuperoperatorFromKrausF32(d int, kraus []z32, out []z32) error {
	return run[float32](26, d, kraus, out).err
}

// PtmFromKraus calls the C ptm_from_kraus function; buffers and errors follow qinfo.PtmFromKraus.
func PtmFromKraus(nQubits int, kraus []z64, out []float64, work []z64) error {
	return run[float64](27, nQubits, kraus, out, work).err
}

// PtmFromKrausF32 calls the C ptm_from_kraus function; buffers and errors follow qinfo.PtmFromKraus.
func PtmFromKrausF32(nQubits int, kraus []z32, out []float32, work []z32) error {
	return run[float32](27, nQubits, kraus, out, work).err
}

// KrausFromChoi calls the C kraus_from_choi function; buffers and errors follow qinfo.KrausFromChoi.
func KrausFromChoi(d int, choi []z64, out []z64, work []z64) (int, error) {
	return run[float64](28, d, choi, out, work).count()
}

// KrausFromChoiF32 calls the C kraus_from_choi function; buffers and errors follow qinfo.KrausFromChoi.
func KrausFromChoiF32(d int, choi []z32, out []z32, work []z32) (int, error) {
	return run[float32](28, d, choi, out, work).count()
}

// HaarState calls the C haar_state function; buffers and errors follow qinfo.HaarState.
func HaarState(d int, normals []float64, out []z64) error {
	return run[float64](29, d, normals, out).err
}

// HaarStateF32 calls the C haar_state function; buffers and errors follow qinfo.HaarState.
func HaarStateF32(d int, normals []float32, out []z32) error {
	return run[float32](29, d, normals, out).err
}

// HaarUnitary calls the C haar_unitary function; buffers and errors follow qinfo.HaarUnitary.
func HaarUnitary(d int, normals []float64, out []z64) error {
	return run[float64](30, d, normals, out).err
}

// HaarUnitaryF32 calls the C haar_unitary function; buffers and errors follow qinfo.HaarUnitary.
func HaarUnitaryF32(d int, normals []float32, out []z32) error {
	return run[float32](30, d, normals, out).err
}

// GellMannVector calls the C gell_mann_vector function; buffers and errors follow qinfo.GellMannVector.
func GellMannVector(d int, rho []z64, out []float64) error { return run[float64](31, d, rho, out).err }

// GellMannVectorF32 calls the C gell_mann_vector function; buffers and errors follow qinfo.GellMannVector.
func GellMannVectorF32(d int, rho []z32, out []float32) error {
	return run[float32](31, d, rho, out).err
}

// DensityFromGellMann calls the C density_from_gell_mann function; buffers and errors follow qinfo.DensityFromGellMann.
func DensityFromGellMann(d int, r []float64, out []z64) error { return run[float64](32, d, r, out).err }

// DensityFromGellMannF32 calls the C density_from_gell_mann function; buffers and errors follow qinfo.DensityFromGellMann.
func DensityFromGellMannF32(d int, r []float32, out []z32) error {
	return run[float32](32, d, r, out).err
}

// PauliChannelKraus calls the C pauli_channel_kraus function; buffers and errors follow qinfo.PauliChannelKraus.
func PauliChannelKraus(px float64, py float64, pz float64, out []z64) (int, error) {
	return run[float64](33, px, py, pz, out).count()
}

// PauliChannelKrausF32 calls the C pauli_channel_kraus function; buffers and errors follow qinfo.PauliChannelKraus.
func PauliChannelKrausF32(px float32, py float32, pz float32, out []z32) (int, error) {
	return run[float32](33, px, py, pz, out).count()
}

// GeneralizedAmplitudeDampingKraus calls the C generalized_amplitude_damping_kraus function; buffers and errors follow qinfo.GeneralizedAmplitudeDampingKraus.
func GeneralizedAmplitudeDampingKraus(gamma float64, p float64, out []z64) (int, error) {
	return run[float64](34, gamma, p, out).count()
}

// GeneralizedAmplitudeDampingKrausF32 calls the C generalized_amplitude_damping_kraus function; buffers and errors follow qinfo.GeneralizedAmplitudeDampingKraus.
func GeneralizedAmplitudeDampingKrausF32(gamma float32, p float32, out []z32) (int, error) {
	return run[float32](34, gamma, p, out).count()
}

// ProcessFidelity calls the C process_fidelity function; buffers and errors follow qinfo.ProcessFidelity.
func ProcessFidelity(d int, kraus []z64, target []z64) (float64, error) {
	return run[float64](35, d, kraus, target).scalar()
}

// ProcessFidelityF32 calls the C process_fidelity function; buffers and errors follow qinfo.ProcessFidelity.
func ProcessFidelityF32(d int, kraus []z32, target []z32) (float32, error) {
	return run[float32](35, d, kraus, target).scalar()
}

// AverageGateFidelity calls the C average_gate_fidelity function; buffers and errors follow qinfo.AverageGateFidelity.
func AverageGateFidelity(d int, kraus []z64, target []z64) (float64, error) {
	return run[float64](36, d, kraus, target).scalar()
}

// AverageGateFidelityF32 calls the C average_gate_fidelity function; buffers and errors follow qinfo.AverageGateFidelity.
func AverageGateFidelityF32(d int, kraus []z32, target []z32) (float32, error) {
	return run[float32](36, d, kraus, target).scalar()
}

// PartialTraceMulti calls the C partial_trace_multi function; buffers and errors follow qinfo.PartialTraceMulti.
func PartialTraceMulti(dims []int, keep []bool, rho []z64, out []z64) (int, error) {
	return run[float64](37, dims, keep, rho, out).count()
}

// PartialTraceMultiF32 calls the C partial_trace_multi function; buffers and errors follow qinfo.PartialTraceMulti.
func PartialTraceMultiF32(dims []int, keep []bool, rho []z32, out []z32) (int, error) {
	return run[float32](37, dims, keep, rho, out).count()
}

// PermuteSubsystems calls the C permute_subsystems function; buffers and errors follow qinfo.PermuteSubsystems.
func PermuteSubsystems(dims []int, perm []int, rho []z64, out []z64) error {
	return run[float64](38, dims, perm, rho, out).err
}

// PermuteSubsystemsF32 calls the C permute_subsystems function; buffers and errors follow qinfo.PermuteSubsystems.
func PermuteSubsystemsF32(dims []int, perm []int, rho []z32, out []z32) error {
	return run[float32](38, dims, perm, rho, out).err
}

// ConcurrencePure calls the C concurrence_pure function; buffers and errors follow qinfo.ConcurrencePure.
func ConcurrencePure(psi []z64) (float64, error) { return run[float64](39, psi).scalar() }

// ConcurrencePureF32 calls the C concurrence_pure function; buffers and errors follow qinfo.ConcurrencePure.
func ConcurrencePureF32(psi []z32) (float32, error) { return run[float32](39, psi).scalar() }

// IConcurrence calls the C i_concurrence function; buffers and errors follow qinfo.IConcurrence.
func IConcurrence(da int, db int, psi []z64) (float64, error) {
	return run[float64](40, da, db, psi).scalar()
}

// IConcurrenceF32 calls the C i_concurrence function; buffers and errors follow qinfo.IConcurrence.
func IConcurrenceF32(da int, db int, psi []z32) (float32, error) {
	return run[float32](40, da, db, psi).scalar()
}

// ConditionalEntropy calls the C conditional_entropy function; buffers and errors follow qinfo.ConditionalEntropy.
func ConditionalEntropy(da int, db int, rho []z64, work []z64) (float64, error) {
	return run[float64](41, da, db, rho, work).scalar()
}

// ConditionalEntropyF32 calls the C conditional_entropy function; buffers and errors follow qinfo.ConditionalEntropy.
func ConditionalEntropyF32(da int, db int, rho []z32, work []z32) (float32, error) {
	return run[float32](41, da, db, rho, work).scalar()
}

// MutualInformation calls the C mutual_information function; buffers and errors follow qinfo.MutualInformation.
func MutualInformation(da int, db int, rho []z64, work []z64) (float64, error) {
	return run[float64](42, da, db, rho, work).scalar()
}

// MutualInformationF32 calls the C mutual_information function; buffers and errors follow qinfo.MutualInformation.
func MutualInformationF32(da int, db int, rho []z32, work []z32) (float32, error) {
	return run[float32](42, da, db, rho, work).scalar()
}

// HilbertSchmidtDistance calls the C hilbert_schmidt_distance function; buffers and errors follow qinfo.HilbertSchmidtDistance.
func HilbertSchmidtDistance(d int, rho []z64, sigma []z64) (float64, error) {
	return run[float64](43, d, rho, sigma).scalar()
}

// HilbertSchmidtDistanceF32 calls the C hilbert_schmidt_distance function; buffers and errors follow qinfo.HilbertSchmidtDistance.
func HilbertSchmidtDistanceF32(d int, rho []z32, sigma []z32) (float32, error) {
	return run[float32](43, d, rho, sigma).scalar()
}

// JensenShannonDivergence calls the C jensen_shannon_divergence function; buffers and errors follow qinfo.JensenShannonDivergence.
func JensenShannonDivergence(d int, rho []z64, sigma []z64, work []z64) (float64, error) {
	return run[float64](44, d, rho, sigma, work).scalar()
}

// JensenShannonDivergenceF32 calls the C jensen_shannon_divergence function; buffers and errors follow qinfo.JensenShannonDivergence.
func JensenShannonDivergenceF32(d int, rho []z32, sigma []z32, work []z32) (float32, error) {
	return run[float32](44, d, rho, sigma, work).scalar()
}

// Realign calls the C realign function; buffers and errors follow qinfo.Realign.
func Realign(da int, db int, rho []z64, out []z64) error {
	return run[float64](45, da, db, rho, out).err
}

// RealignF32 calls the C realign function; buffers and errors follow qinfo.Realign.
func RealignF32(da int, db int, rho []z32, out []z32) error {
	return run[float32](45, da, db, rho, out).err
}

// CcnrNorm calls the C ccnr_norm function; buffers and errors follow qinfo.CcnrNorm.
func CcnrNorm(da int, db int, rho []z64, work []z64) (float64, error) {
	return run[float64](46, da, db, rho, work).scalar()
}

// CcnrNormF32 calls the C ccnr_norm function; buffers and errors follow qinfo.CcnrNorm.
func CcnrNormF32(da int, db int, rho []z32, work []z32) (float32, error) {
	return run[float32](46, da, db, rho, work).scalar()
}

// SuperoperatorFromChoi calls the C superoperator_from_choi function; buffers and errors follow qinfo.SuperoperatorFromChoi.
func SuperoperatorFromChoi(d int, choi []z64, out []z64) error {
	return run[float64](47, d, choi, out).err
}

// SuperoperatorFromChoiF32 calls the C superoperator_from_choi function; buffers and errors follow qinfo.SuperoperatorFromChoi.
func SuperoperatorFromChoiF32(d int, choi []z32, out []z32) error {
	return run[float32](47, d, choi, out).err
}

// ChoiFromSuperoperator calls the C choi_from_superoperator function; buffers and errors follow qinfo.ChoiFromSuperoperator.
func ChoiFromSuperoperator(d int, superop []z64, out []z64) error {
	return run[float64](48, d, superop, out).err
}

// ChoiFromSuperoperatorF32 calls the C choi_from_superoperator function; buffers and errors follow qinfo.ChoiFromSuperoperator.
func ChoiFromSuperoperatorF32(d int, superop []z32, out []z32) error {
	return run[float32](48, d, superop, out).err
}

// TracePreservingDefect calls the C trace_preserving_defect function; buffers and errors follow qinfo.TracePreservingDefect.
func TracePreservingDefect(d int, choi []z64) (float64, error) {
	return run[float64](49, d, choi).scalar()
}

// TracePreservingDefectF32 calls the C trace_preserving_defect function; buffers and errors follow qinfo.TracePreservingDefect.
func TracePreservingDefectF32(d int, choi []z32) (float32, error) {
	return run[float32](49, d, choi).scalar()
}

// UnitalDefect calls the C unital_defect function; buffers and errors follow qinfo.UnitalDefect.
func UnitalDefect(d int, choi []z64) (float64, error) { return run[float64](50, d, choi).scalar() }

// UnitalDefectF32 calls the C unital_defect function; buffers and errors follow qinfo.UnitalDefect.
func UnitalDefectF32(d int, choi []z32) (float32, error) { return run[float32](50, d, choi).scalar() }

// StinespringFromKraus calls the C stinespring_from_kraus function; buffers and errors follow qinfo.StinespringFromKraus.
func StinespringFromKraus(d int, kraus []z64, out []z64) (int, error) {
	return run[float64](51, d, kraus, out).count()
}

// StinespringFromKrausF32 calls the C stinespring_from_kraus function; buffers and errors follow qinfo.StinespringFromKraus.
func StinespringFromKrausF32(d int, kraus []z32, out []z32) (int, error) {
	return run[float32](51, d, kraus, out).count()
}

// KrausFromStinespring calls the C kraus_from_stinespring function; buffers and errors follow qinfo.KrausFromStinespring.
func KrausFromStinespring(d int, n int, v []z64, out []z64) error {
	return run[float64](52, d, n, v, out).err
}

// KrausFromStinespringF32 calls the C kraus_from_stinespring function; buffers and errors follow qinfo.KrausFromStinespring.
func KrausFromStinespringF32(d int, n int, v []z32, out []z32) error {
	return run[float32](52, d, n, v, out).err
}

// ComplementaryChannel calls the C complementary_channel function; buffers and errors follow qinfo.ComplementaryChannel.
func ComplementaryChannel(d int, kraus []z64, rho []z64, out []z64, work []z64) (int, error) {
	return run[float64](53, d, kraus, rho, out, work).count()
}

// ComplementaryChannelF32 calls the C complementary_channel function; buffers and errors follow qinfo.ComplementaryChannel.
func ComplementaryChannelF32(d int, kraus []z32, rho []z32, out []z32, work []z32) (int, error) {
	return run[float32](53, d, kraus, rho, out, work).count()
}
