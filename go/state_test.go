package qinfo

import (
	"io/fs"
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
