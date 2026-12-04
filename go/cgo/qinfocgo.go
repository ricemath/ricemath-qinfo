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

func r64(op int, a ...any) result[float64] { return run[float64](op, a...) }
func r32(op int, a ...any) result[float32] { return run[float32](op, a...) }

// HermitianEigenvalues calls the C hermitian_eigenvalues function; buffers and errors follow qinfo.HermitianEigenvalues.
func HermitianEigenvalues(a int, b []z64, c []float64, d []z64) error { return r64(0, a, b, c, d).err }

// HermitianEigenvaluesF32 calls the C hermitian_eigenvalues function; buffers and errors follow qinfo.HermitianEigenvalues.
func HermitianEigenvaluesF32(a int, b []z32, c []float32, d []z32) error {
	return r32(0, a, b, c, d).err
}

// HermitianEigen calls the C hermitian_eigen function; buffers and errors follow qinfo.HermitianEigen.
func HermitianEigen(a int, b []z64, c []float64, d, e []z64) error { return r64(1, a, b, c, d, e).err }

// HermitianEigenF32 calls the C hermitian_eigen function; buffers and errors follow qinfo.HermitianEigen.
func HermitianEigenF32(a int, b []z32, c []float32, d, e []z32) error {
	return r32(1, a, b, c, d, e).err
}

// PsdSqrt calls the C psd_sqrt function; buffers and errors follow qinfo.PsdSqrt.
func PsdSqrt(a int, b, c, d []z64) error { return r64(2, a, b, c, d).err }

// PsdSqrtF32 calls the C psd_sqrt function; buffers and errors follow qinfo.PsdSqrt.
func PsdSqrtF32(a int, b, c, d []z32) error { return r32(2, a, b, c, d).err }

// DensityFromKet calls the C density_from_ket function; buffers and errors follow qinfo.DensityFromKet.
func DensityFromKet(a int, b, c []z64) error { return r64(3, a, b, c).err }

// DensityFromKetF32 calls the C density_from_ket function; buffers and errors follow qinfo.DensityFromKet.
func DensityFromKetF32(a int, b, c []z32) error { return r32(3, a, b, c).err }

// Purity calls the C purity function; buffers and errors follow qinfo.Purity.
func Purity(a int, b []z64) (float64, error) { return r64(4, a, b).scalar() }

// PurityF32 calls the C purity function; buffers and errors follow qinfo.Purity.
func PurityF32(a int, b []z32) (float32, error) { return r32(4, a, b).scalar() }

// Kron calls the C kron function; buffers and errors follow qinfo.Kron.
func Kron(a int, b []z64, c int, d, e []z64) error { return r64(5, a, c, b, d, e).err }

// KronF32 calls the C kron function; buffers and errors follow qinfo.Kron.
func KronF32(a int, b []z32, c int, d, e []z32) error { return r32(5, a, c, b, d, e).err }

// PartialTrace calls the C partial_trace function; buffers and errors follow qinfo.PartialTrace.
func PartialTrace(a, b int, c qinfo.Subsystem, d, e []z64) error { return r64(6, a, b, c, d, e).err }

// PartialTraceF32 calls the C partial_trace function; buffers and errors follow qinfo.PartialTrace.
func PartialTraceF32(a, b int, c qinfo.Subsystem, d, e []z32) error { return r32(6, a, b, c, d, e).err }

// PartialTranspose calls the C partial_transpose function; buffers and errors follow qinfo.PartialTranspose.
func PartialTranspose(a, b int, c qinfo.Subsystem, d, e []z64) error {
	return r64(7, a, b, c, d, e).err
}

// PartialTransposeF32 calls the C partial_transpose function; buffers and errors follow qinfo.PartialTranspose.
func PartialTransposeF32(a, b int, c qinfo.Subsystem, d, e []z32) error {
	return r32(7, a, b, c, d, e).err
}

// Negativity calls the C negativity function; buffers and errors follow qinfo.Negativity.
func Negativity(a, b int, c, d []z64) (float64, error) { return r64(8, a, b, c, d).scalar() }

// NegativityF32 calls the C negativity function; buffers and errors follow qinfo.Negativity.
func NegativityF32(a, b int, c, d []z32) (float32, error) { return r32(8, a, b, c, d).scalar() }

// LogNegativity calls the C log_negativity function; buffers and errors follow qinfo.LogNegativity.
func LogNegativity(a, b int, c, d []z64) (float64, error) { return r64(9, a, b, c, d).scalar() }

// LogNegativityF32 calls the C log_negativity function; buffers and errors follow qinfo.LogNegativity.
func LogNegativityF32(a, b int, c, d []z32) (float32, error) { return r32(9, a, b, c, d).scalar() }

// ShannonEntropy calls the C shannon_entropy function; buffers and errors follow qinfo.ShannonEntropy.
func ShannonEntropy(a []float64) (float64, error) { return r64(10, a).scalar() }

// ShannonEntropyF32 calls the C shannon_entropy function; buffers and errors follow qinfo.ShannonEntropy.
func ShannonEntropyF32(a []float32) (float32, error) { return r32(10, a).scalar() }

// VonNeumannEntropy calls the C von_neumann_entropy function; buffers and errors follow qinfo.VonNeumannEntropy.
func VonNeumannEntropy(a int, b, c []z64) (float64, error) { return r64(11, a, b, c).scalar() }

// VonNeumannEntropyF32 calls the C von_neumann_entropy function; buffers and errors follow qinfo.VonNeumannEntropy.
func VonNeumannEntropyF32(a int, b, c []z32) (float32, error) { return r32(11, a, b, c).scalar() }

// RenyiEntropy calls the C renyi_entropy function; buffers and errors follow qinfo.RenyiEntropy.
func RenyiEntropy(a int, b float64, c, d []z64) (float64, error) { return r64(12, a, b, c, d).scalar() }

// RenyiEntropyF32 calls the C renyi_entropy function; buffers and errors follow qinfo.RenyiEntropy.
func RenyiEntropyF32(a int, b float32, c, d []z32) (float32, error) {
	return r32(12, a, b, c, d).scalar()
}

// RelativeEntropy calls the C relative_entropy function; buffers and errors follow qinfo.RelativeEntropy.
func RelativeEntropy(a int, b, c, d []z64) (float64, error) { return r64(13, a, b, c, d).scalar() }

// RelativeEntropyF32 calls the C relative_entropy function; buffers and errors follow qinfo.RelativeEntropy.
func RelativeEntropyF32(a int, b, c, d []z32) (float32, error) { return r32(13, a, b, c, d).scalar() }

// Fidelity calls the C fidelity function; buffers and errors follow qinfo.Fidelity.
func Fidelity(a int, b, c, d []z64) (float64, error) { return r64(14, a, b, c, d).scalar() }

// FidelityF32 calls the C fidelity function; buffers and errors follow qinfo.Fidelity.
func FidelityF32(a int, b, c, d []z32) (float32, error) { return r32(14, a, b, c, d).scalar() }

// TraceDistance calls the C trace_distance function; buffers and errors follow qinfo.TraceDistance.
func TraceDistance(a int, b, c, d []z64) (float64, error) { return r64(15, a, b, c, d).scalar() }

// TraceDistanceF32 calls the C trace_distance function; buffers and errors follow qinfo.TraceDistance.
func TraceDistanceF32(a int, b, c, d []z32) (float32, error) { return r32(15, a, b, c, d).scalar() }

// BuresDistance calls the C bures_distance function; buffers and errors follow qinfo.BuresDistance.
func BuresDistance(a int, b, c, d []z64) (float64, error) { return r64(16, a, b, c, d).scalar() }

// BuresDistanceF32 calls the C bures_distance function; buffers and errors follow qinfo.BuresDistance.
func BuresDistanceF32(a int, b, c, d []z32) (float32, error) { return r32(16, a, b, c, d).scalar() }

// Concurrence calls the C concurrence function; buffers and errors follow qinfo.Concurrence.
func Concurrence(a, b []z64) (float64, error) { return r64(17, a, b).scalar() }

// ConcurrenceF32 calls the C concurrence function; buffers and errors follow qinfo.Concurrence.
func ConcurrenceF32(a, b []z32) (float32, error) { return r32(17, a, b).scalar() }

// EntanglementOfFormation calls the C entanglement_of_formation function; buffers and errors follow qinfo.EntanglementOfFormation.
func EntanglementOfFormation(a, b []z64) (float64, error) { return r64(18, a, b).scalar() }

// EntanglementOfFormationF32 calls the C entanglement_of_formation function; buffers and errors follow qinfo.EntanglementOfFormation.
func EntanglementOfFormationF32(a, b []z32) (float32, error) { return r32(18, a, b).scalar() }

// BlochVector calls the C bloch_vector function; buffers and errors follow qinfo.BlochVector.
func BlochVector(a []z64) ([3]float64, error) { return r64(19, a).bloch() }

// BlochVectorF32 calls the C bloch_vector function; buffers and errors follow qinfo.BlochVector.
func BlochVectorF32(a []z32) ([3]float32, error) { return r32(19, a).bloch() }

// DensityFromBloch calls the C density_from_bloch function; buffers and errors follow qinfo.DensityFromBloch.
func DensityFromBloch(a [3]float64, b []z64) error { return r64(20, a[:], b).err }

// DensityFromBlochF32 calls the C density_from_bloch function; buffers and errors follow qinfo.DensityFromBloch.
func DensityFromBlochF32(a [3]float32, b []z32) error { return r32(20, a[:], b).err }

// PauliExpectation calls the C pauli_expectation function; buffers and errors follow qinfo.PauliExpectation.
func PauliExpectation(a []qinfo.Pauli, b []z64) (float64, error) { return r64(21, a, b).scalar() }

// PauliExpectationF32 calls the C pauli_expectation function; buffers and errors follow qinfo.PauliExpectation.
func PauliExpectationF32(a []qinfo.Pauli, b []z32) (float32, error) { return r32(21, a, b).scalar() }

// QubitChannelKraus calls the C qubit_channel_kraus function; buffers and errors follow qinfo.QubitChannelKraus.
func QubitChannelKraus(a qinfo.QubitChannel, b float64, c []z64) (int, error) {
	return r64(22, a, b, c).count()
}

// QubitChannelKrausF32 calls the C qubit_channel_kraus function; buffers and errors follow qinfo.QubitChannelKraus.
func QubitChannelKrausF32(a qinfo.QubitChannel, b float32, c []z32) (int, error) {
	return r32(22, a, b, c).count()
}

// ApplyKraus calls the C apply_kraus function; buffers and errors follow qinfo.ApplyKraus.
func ApplyKraus(a int, b, c, d, e []z64) error { return r64(23, a, b, c, d, e).err }

// ApplyKrausF32 calls the C apply_kraus function; buffers and errors follow qinfo.ApplyKraus.
func ApplyKrausF32(a int, b, c, d, e []z32) error { return r32(23, a, b, c, d, e).err }

// Depolarize calls the C depolarize function; buffers and errors follow qinfo.Depolarize.
func Depolarize(a int, b float64, c, d []z64) error { return r64(24, a, b, c, d).err }

// DepolarizeF32 calls the C depolarize function; buffers and errors follow qinfo.Depolarize.
func DepolarizeF32(a int, b float32, c, d []z32) error { return r32(24, a, b, c, d).err }

// ChoiFromKraus calls the C choi_from_kraus function; buffers and errors follow qinfo.ChoiFromKraus.
func ChoiFromKraus(a int, b, c []z64) error { return r64(25, a, b, c).err }

// ChoiFromKrausF32 calls the C choi_from_kraus function; buffers and errors follow qinfo.ChoiFromKraus.
func ChoiFromKrausF32(a int, b, c []z32) error { return r32(25, a, b, c).err }

// SuperoperatorFromKraus calls the C superoperator_from_kraus function; buffers and errors follow qinfo.SuperoperatorFromKraus.
func SuperoperatorFromKraus(a int, b, c []z64) error { return r64(26, a, b, c).err }

// SuperoperatorFromKrausF32 calls the C superoperator_from_kraus function; buffers and errors follow qinfo.SuperoperatorFromKraus.
func SuperoperatorFromKrausF32(a int, b, c []z32) error { return r32(26, a, b, c).err }

// PtmFromKraus calls the C ptm_from_kraus function; buffers and errors follow qinfo.PtmFromKraus.
func PtmFromKraus(a int, b []z64, c []float64, d []z64) error { return r64(27, a, b, c, d).err }

// PtmFromKrausF32 calls the C ptm_from_kraus function; buffers and errors follow qinfo.PtmFromKraus.
func PtmFromKrausF32(a int, b []z32, c []float32, d []z32) error { return r32(27, a, b, c, d).err }

// KrausFromChoi calls the C kraus_from_choi function; buffers and errors follow qinfo.KrausFromChoi.
func KrausFromChoi(a int, b, c, d []z64) (int, error) { return r64(28, a, b, c, d).count() }

// KrausFromChoiF32 calls the C kraus_from_choi function; buffers and errors follow qinfo.KrausFromChoi.
func KrausFromChoiF32(a int, b, c, d []z32) (int, error) { return r32(28, a, b, c, d).count() }

// HaarState calls the C haar_state function; buffers and errors follow qinfo.HaarState.
func HaarState(a int, b []float64, c []z64) error { return r64(29, a, b, c).err }

// HaarStateF32 calls the C haar_state function; buffers and errors follow qinfo.HaarState.
func HaarStateF32(a int, b []float32, c []z32) error { return r32(29, a, b, c).err }

// HaarUnitary calls the C haar_unitary function; buffers and errors follow qinfo.HaarUnitary.
func HaarUnitary(a int, b []float64, c []z64) error { return r64(30, a, b, c).err }

// HaarUnitaryF32 calls the C haar_unitary function; buffers and errors follow qinfo.HaarUnitary.
func HaarUnitaryF32(a int, b []float32, c []z32) error { return r32(30, a, b, c).err }

// GellMannVector calls the C gell_mann_vector function; buffers and errors follow qinfo.GellMannVector.
func GellMannVector(a int, b []z64, c []float64) error { return r64(31, a, b, c).err }

// GellMannVectorF32 calls the C gell_mann_vector function; buffers and errors follow qinfo.GellMannVector.
func GellMannVectorF32(a int, b []z32, c []float32) error { return r32(31, a, b, c).err }

// DensityFromGellMann calls the C density_from_gell_mann function; buffers and errors follow qinfo.DensityFromGellMann.
func DensityFromGellMann(a int, b []float64, c []z64) error { return r64(32, a, b, c).err }

// DensityFromGellMannF32 calls the C density_from_gell_mann function; buffers and errors follow qinfo.DensityFromGellMann.
func DensityFromGellMannF32(a int, b []float32, c []z32) error { return r32(32, a, b, c).err }

// PauliChannelKraus calls the C pauli_channel_kraus function; buffers and errors follow qinfo.PauliChannelKraus.
func PauliChannelKraus(a, b, c float64, d []z64) (int, error) { return r64(33, a, b, c, d).count() }

// PauliChannelKrausF32 calls the C pauli_channel_kraus function; buffers and errors follow qinfo.PauliChannelKraus.
func PauliChannelKrausF32(a, b, c float32, d []z32) (int, error) { return r32(33, a, b, c, d).count() }

// GeneralizedAmplitudeDampingKraus calls the C generalized_amplitude_damping_kraus function; buffers and errors follow qinfo.GeneralizedAmplitudeDampingKraus.
func GeneralizedAmplitudeDampingKraus(a, b float64, c []z64) (int, error) {
	return r64(34, a, b, c).count()
}

// GeneralizedAmplitudeDampingKrausF32 calls the C generalized_amplitude_damping_kraus function; buffers and errors follow qinfo.GeneralizedAmplitudeDampingKraus.
func GeneralizedAmplitudeDampingKrausF32(a, b float32, c []z32) (int, error) {
	return r32(34, a, b, c).count()
}

// ProcessFidelity calls the C process_fidelity function; buffers and errors follow qinfo.ProcessFidelity.
func ProcessFidelity(a int, b, c []z64) (float64, error) { return r64(35, a, b, c).scalar() }

// ProcessFidelityF32 calls the C process_fidelity function; buffers and errors follow qinfo.ProcessFidelity.
func ProcessFidelityF32(a int, b, c []z32) (float32, error) { return r32(35, a, b, c).scalar() }

// AverageGateFidelity calls the C average_gate_fidelity function; buffers and errors follow qinfo.AverageGateFidelity.
func AverageGateFidelity(a int, b, c []z64) (float64, error) { return r64(36, a, b, c).scalar() }

// AverageGateFidelityF32 calls the C average_gate_fidelity function; buffers and errors follow qinfo.AverageGateFidelity.
func AverageGateFidelityF32(a int, b, c []z32) (float32, error) { return r32(36, a, b, c).scalar() }

// PartialTraceMulti calls the C partial_trace_multi function; buffers and errors follow qinfo.PartialTraceMulti.
func PartialTraceMulti(a []int, b []bool, c, d []z64) (int, error) {
	return r64(37, a, b, c, d).count()
}

// PartialTraceMultiF32 calls the C partial_trace_multi function; buffers and errors follow qinfo.PartialTraceMulti.
func PartialTraceMultiF32(a []int, b []bool, c, d []z32) (int, error) {
	return r32(37, a, b, c, d).count()
}

// PermuteSubsystems calls the C permute_subsystems function; buffers and errors follow qinfo.PermuteSubsystems.
func PermuteSubsystems(a, b []int, c, d []z64) error { return r64(38, a, b, c, d).err }

// PermuteSubsystemsF32 calls the C permute_subsystems function; buffers and errors follow qinfo.PermuteSubsystems.
func PermuteSubsystemsF32(a, b []int, c, d []z32) error { return r32(38, a, b, c, d).err }

// ConcurrencePure calls the C concurrence_pure function; buffers and errors follow qinfo.ConcurrencePure.
func ConcurrencePure(a []z64) (float64, error) { return r64(39, a).scalar() }

// ConcurrencePureF32 calls the C concurrence_pure function; buffers and errors follow qinfo.ConcurrencePure.
func ConcurrencePureF32(a []z32) (float32, error) { return r32(39, a).scalar() }

// IConcurrence calls the C i_concurrence function; buffers and errors follow qinfo.IConcurrence.
func IConcurrence(a, b int, c []z64) (float64, error) { return r64(40, a, b, c).scalar() }

// IConcurrenceF32 calls the C i_concurrence function; buffers and errors follow qinfo.IConcurrence.
func IConcurrenceF32(a, b int, c []z32) (float32, error) { return r32(40, a, b, c).scalar() }

// ConditionalEntropy calls the C conditional_entropy function; buffers and errors follow qinfo.ConditionalEntropy.
func ConditionalEntropy(a, b int, c, d []z64) (float64, error) { return r64(41, a, b, c, d).scalar() }

// ConditionalEntropyF32 calls the C conditional_entropy function; buffers and errors follow qinfo.ConditionalEntropy.
func ConditionalEntropyF32(a, b int, c, d []z32) (float32, error) {
	return r32(41, a, b, c, d).scalar()
}

// MutualInformation calls the C mutual_information function; buffers and errors follow qinfo.MutualInformation.
func MutualInformation(a, b int, c, d []z64) (float64, error) { return r64(42, a, b, c, d).scalar() }

// MutualInformationF32 calls the C mutual_information function; buffers and errors follow qinfo.MutualInformation.
func MutualInformationF32(a, b int, c, d []z32) (float32, error) { return r32(42, a, b, c, d).scalar() }

// HilbertSchmidtDistance calls the C hilbert_schmidt_distance function; buffers and errors follow qinfo.HilbertSchmidtDistance.
func HilbertSchmidtDistance(a int, b, c []z64) (float64, error) { return r64(43, a, b, c).scalar() }

// HilbertSchmidtDistanceF32 calls the C hilbert_schmidt_distance function; buffers and errors follow qinfo.HilbertSchmidtDistance.
func HilbertSchmidtDistanceF32(a int, b, c []z32) (float32, error) { return r32(43, a, b, c).scalar() }

// JensenShannonDivergence calls the C jensen_shannon_divergence function; buffers and errors follow qinfo.JensenShannonDivergence.
func JensenShannonDivergence(a int, b, c, d []z64) (float64, error) {
	return r64(44, a, b, c, d).scalar()
}

// JensenShannonDivergenceF32 calls the C jensen_shannon_divergence function; buffers and errors follow qinfo.JensenShannonDivergence.
func JensenShannonDivergenceF32(a int, b, c, d []z32) (float32, error) {
	return r32(44, a, b, c, d).scalar()
}

// Realign calls the C realign function; buffers and errors follow qinfo.Realign.
func Realign(a, b int, c, d []z64) error { return r64(45, a, b, c, d).err }

// RealignF32 calls the C realign function; buffers and errors follow qinfo.Realign.
func RealignF32(a, b int, c, d []z32) error { return r32(45, a, b, c, d).err }

// CcnrNorm calls the C ccnr_norm function; buffers and errors follow qinfo.CcnrNorm.
func CcnrNorm(a, b int, c, d []z64) (float64, error) { return r64(46, a, b, c, d).scalar() }

// CcnrNormF32 calls the C ccnr_norm function; buffers and errors follow qinfo.CcnrNorm.
func CcnrNormF32(a, b int, c, d []z32) (float32, error) { return r32(46, a, b, c, d).scalar() }

// SuperoperatorFromChoi calls the C superoperator_from_choi function; buffers and errors follow qinfo.SuperoperatorFromChoi.
func SuperoperatorFromChoi(a int, b, c []z64) error { return r64(47, a, b, c).err }

// SuperoperatorFromChoiF32 calls the C superoperator_from_choi function; buffers and errors follow qinfo.SuperoperatorFromChoi.
func SuperoperatorFromChoiF32(a int, b, c []z32) error { return r32(47, a, b, c).err }

// ChoiFromSuperoperator calls the C choi_from_superoperator function; buffers and errors follow qinfo.ChoiFromSuperoperator.
func ChoiFromSuperoperator(a int, b, c []z64) error { return r64(48, a, b, c).err }

// ChoiFromSuperoperatorF32 calls the C choi_from_superoperator function; buffers and errors follow qinfo.ChoiFromSuperoperator.
func ChoiFromSuperoperatorF32(a int, b, c []z32) error { return r32(48, a, b, c).err }

// TracePreservingDefect calls the C trace_preserving_defect function; buffers and errors follow qinfo.TracePreservingDefect.
func TracePreservingDefect(a int, b []z64) (float64, error) { return r64(49, a, b).scalar() }

// TracePreservingDefectF32 calls the C trace_preserving_defect function; buffers and errors follow qinfo.TracePreservingDefect.
func TracePreservingDefectF32(a int, b []z32) (float32, error) { return r32(49, a, b).scalar() }

// UnitalDefect calls the C unital_defect function; buffers and errors follow qinfo.UnitalDefect.
func UnitalDefect(a int, b []z64) (float64, error) { return r64(50, a, b).scalar() }

// UnitalDefectF32 calls the C unital_defect function; buffers and errors follow qinfo.UnitalDefect.
func UnitalDefectF32(a int, b []z32) (float32, error) { return r32(50, a, b).scalar() }

// StinespringFromKraus calls the C stinespring_from_kraus function; buffers and errors follow qinfo.StinespringFromKraus.
func StinespringFromKraus(a int, b, c []z64) (int, error) { return r64(51, a, b, c).count() }

// StinespringFromKrausF32 calls the C stinespring_from_kraus function; buffers and errors follow qinfo.StinespringFromKraus.
func StinespringFromKrausF32(a int, b, c []z32) (int, error) { return r32(51, a, b, c).count() }

// KrausFromStinespring calls the C kraus_from_stinespring function; buffers and errors follow qinfo.KrausFromStinespring.
func KrausFromStinespring(a, b int, c, d []z64) error { return r64(52, a, b, c, d).err }

// KrausFromStinespringF32 calls the C kraus_from_stinespring function; buffers and errors follow qinfo.KrausFromStinespring.
func KrausFromStinespringF32(a, b int, c, d []z32) error { return r32(52, a, b, c, d).err }

// ComplementaryChannel calls the C complementary_channel function; buffers and errors follow qinfo.ComplementaryChannel.
func ComplementaryChannel(a int, b, c, d, e []z64) (int, error) {
	return r64(53, a, b, c, d, e).count()
}

// ComplementaryChannelF32 calls the C complementary_channel function; buffers and errors follow qinfo.ComplementaryChannel.
func ComplementaryChannelF32(a int, b, c, d, e []z32) (int, error) {
	return r32(53, a, b, c, d, e).count()
}
