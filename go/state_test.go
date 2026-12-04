package qinfo

import (
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

// Given public Rust modules, when names are scanned, then each has a compiled Go function value.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"bloch_vector": BlochVector[float64], "density_from_bloch": DensityFromBloch[float64], "pauli_expectation": PauliExpectation[float64], "gell_mann_vector": GellMannVector[float64], "density_from_gell_mann": DensityFromGellMann[float64],
		"qubit_channel_kraus": QubitChannelKraus[float64], "pauli_channel_kraus": PauliChannelKraus[float64], "generalized_amplitude_damping_kraus": GeneralizedAmplitudeDampingKraus[float64], "apply_kraus": ApplyKraus[float64], "depolarize": Depolarize[float64], "process_fidelity": ProcessFidelity[float64], "average_gate_fidelity": AverageGateFidelity[float64],
		"kron": Kron[float64], "partial_trace": PartialTrace[float64], "partial_trace_multi": PartialTraceMulti[float64], "permute_subsystems": PermuteSubsystems[float64],
		"concurrence": Concurrence[float64], "concurrence_pure": ConcurrencePure[float64], "i_concurrence": IConcurrence[float64], "entanglement_of_formation": EntanglementOfFormation[float64],
		"fidelity": Fidelity[float64], "trace_distance": TraceDistance[float64], "bures_distance": BuresDistance[float64], "hilbert_schmidt_distance": HilbertSchmidtDistance[float64], "jensen_shannon_divergence": JensenShannonDivergence[float64],
		"hermitian_eigen": HermitianEigen[float64], "hermitian_eigenvalues": HermitianEigenvalues[float64], "psd_sqrt": PsdSqrt[float64],
		"shannon_entropy": ShannonEntropy[float64], "von_neumann_entropy": VonNeumannEntropy[float64], "renyi_entropy": RenyiEntropy[float64], "relative_entropy": RelativeEntropy[float64], "conditional_entropy": ConditionalEntropy[float64], "mutual_information": MutualInformation[float64],
		"haar_state": HaarState[float64], "haar_unitary": HaarUnitary[float64], "partial_transpose": PartialTranspose[float64], "negativity": Negativity[float64], "log_negativity": LogNegativity[float64], "realign": Realign[float64], "ccnr_norm": CcnrNorm[float64],
		"superoperator_from_choi": SuperoperatorFromChoi[float64], "choi_from_superoperator": ChoiFromSuperoperator[float64], "trace_preserving_defect": TracePreservingDefect[float64], "unital_defect": UnitalDefect[float64], "choi_from_kraus": ChoiFromKraus[float64], "superoperator_from_kraus": SuperoperatorFromKraus[float64], "ptm_from_kraus": PtmFromKraus[float64], "kraus_from_choi": KrausFromChoi[float64], "stinespring_from_kraus": StinespringFromKraus[float64], "kraus_from_stinespring": KrausFromStinespring[float64], "complementary_channel": ComplementaryChannel[float64],
		"density_from_ket": DensityFromKet[float64], "purity": Purity[float64],
	}
	names := map[string]bool{}
	re := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"bloch", "channel", "composite", "concurrence", "distance", "eigen", "entropy", "haar", "ppt", "represent", "state"} {
		b, e := fs.ReadFile(os.DirFS("../src"), module+".rs")
		mustOK(t, e)
		for _, m := range re.FindAllStringSubmatch(strings.SplitN(string(b), "#[cfg(test)]", 2)[0], -1) {
			requireProperty(t, !names[m[1]], "duplicate", m[1])
			names[m[1]] = true
			requireProperty(t, ports[m[1]] != nil, "missing Go function", m[1])
		}
	}
	for name := range ports {
		requireProperty(t, names[name], "no Rust function", name)
	}
}

// Given normalized and scaled kets, when converted, then trace is squared norm and purity is trace squared.
func TestDensityFromKetPurityAndTrace(t *testing.T) {
	stateProperties[float64](t)
	stateProperties[float32](t)
}

func stateProperties[T Float](t *testing.T) {
	for _, a := range [][]T{{0.6, 0, 0, 0.8}, {0.5, 0, 0, 0.5, -0.5, 0, 0.5, 0}, {2, 0, 0, -1}, {0, 0}} {
		ket := cm(a)
		d := len(ket)
		rho := zeros[T](d*d + 1)
		rho[d*d] = NewComplex(T(17), T(-19))
		mustOK(t, DensityFromKet(d, ket, rho))
		norm, trace := T(0), T(0)
		for i, z := range ket {
			norm += z.NormSqr()
			trace += rho[i*d+i].Re
		}
		p, err := Purity(d, rho[:d*d])
		mustOK(t, err)
		requireProperty(t, closeTo(trace, norm, 4) && closeTo(p, T(norm*norm), 8), a, p, trace)
		requireProperty(t, rho[d*d] == NewComplex(T(17), T(-19)), "density tail")
	}
	rho := zeros[T](4)
	mustOK(t, DensityFromKet(2, cm([]T{0.6, 0, 0, 0.8}), rho))
	requireProperty(t, closeTo(rho[1].Re, T(0), 8) && closeTo(rho[1].Im, T(-0.48), 8), rho)
	for _, d := range []int{1, 2, 3, 8} {
		mixed := zeros[T](d * d)
		for i := range d {
			mixed[i*d+i] = ComplexReal(T(1) / T(d))
		}
		p, err := Purity(d, mixed)
		mustOK(t, err)
		requireProperty(t, closeTo(p, T(1)/T(d), 8), d, p)
	}
}

// Given multiple bad inputs, when state functions run, then the first argument determines the named error.
func TestDensityFromKetPurityInputChecks(t *testing.T) {
	stateInputChecks[float64](t)
	stateInputChecks[float32](t)
}

func stateInputChecks[T Float](t *testing.T) {
	one, nan := ComplexOne[T](), ComplexReal(T(math.NaN()))
	for _, tc := range []struct {
		d    int
		ket  []Complex[T]
		size int
		name string
	}{
		{0, nil, 0, "d"},
		{MaxDim + 1, nil, 0, "d"},
		{2, []Complex[T]{one}, 0, "ket"},
		{1, []Complex[T]{nan}, 0, "ket"},
		{2, []Complex[T]{one, {}}, 3, "out"},
	} {
		requireProperty(t, matchesError("InvalidInput:"+tc.name, DensityFromKet(tc.d, tc.ket, zeros[T](tc.size))), tc)
	}
	for _, tc := range []struct {
		d    int
		rho  []Complex[T]
		name string
	}{
		{0, []Complex[T]{nan}, "d"},
		{1, nil, "rho"},
		{1, []Complex[T]{nan}, "rho"},
		{1, []Complex[T]{NewComplex(T(1), T(0.5))}, "rho"},
	} {
		_, err := Purity(tc.d, tc.rho)
		requireProperty(t, matchesError("InvalidInput:"+tc.name, err), tc, err)
	}
}
