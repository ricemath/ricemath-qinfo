package qinfo_test

import (
	"fmt"

	qinfo "ricemath.com/qinfo"
)

// Each function below holds the code that go/README.md shows for one function.
// TestDocsReadmeExamples compares the README blocks with the lines between the readme markers.

func Example_readmeBlochVector() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	r, err := qinfo.BlochVector(rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Bloch: %.6g %.6g %.6g\n", r[0], r[1], r[2])
	// readme:end

	// Output:
	// Bloch: 1 0 0
}

func Example_readmeDensityFromBloch() {
	// readme:start
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.DensityFromBloch([3]float64{0, 0, 0.5}, out); err != nil {
		panic(err)
	}
	fmt.Printf("Density: %.6g\n", out)
	// readme:end

	// Output:
	// Density: [{0.75 0} {0 -0} {0 0} {0.25 0}]
}

func Example_readmePauliExpectation() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	v, err := qinfo.PauliExpectation([]qinfo.Pauli{qinfo.PauliZ}, rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Expectation of Z: %.6g\n", v)
	// readme:end

	// Output:
	// Expectation of Z: 0.5
}

func Example_readmeGellMannVector() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	out := make([]float64, 3)
	if err := qinfo.GellMannVector(2, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("Vector: %.6g\n", out)
	// readme:end

	// Output:
	// Vector: [0 0 0.5]
}

func Example_readmeDensityFromGellMann() {
	// readme:start
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.DensityFromGellMann(2, []float64{0, 0, 0.5}, out); err != nil {
		panic(err)
	}
	fmt.Printf("Density: %.6g\n", out)
	// readme:end

	// Output:
	// Density: [{0.75 0} {0 -0} {0 0} {0.25 0}]
}

func Example_readmeQubitChannelKraus() {
	// readme:start
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.1, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Operators: %d\nK0: %.6g\nK1: %.6g\n", n, out[:4], out[4:8])
	// readme:end

	// Output:
	// Operators: 2
	// K0: [{0.948683 0} {0 0} {0 0} {0.948683 0}]
	// K1: [{0 0} {0.316228 0} {0.316228 0} {0 0}]
}

func Example_readmePauliChannelKraus() {
	// readme:start
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.PauliChannelKraus(0.1, 0, 0.05, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Operators: %d\nK0: %.6g\n", n, out[:4])
	// readme:end

	// Output:
	// Operators: 4
	// K0: [{0.921954 0} {0 0} {0 0} {0.921954 0}]
}

func Example_readmeGeneralizedAmplitudeDampingKraus() {
	// readme:start
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.GeneralizedAmplitudeDampingKraus(0.3, 0.5, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Operators: %d\nK0: %.6g\n", n, out[:4])
	// readme:end

	// Output:
	// Operators: 4
	// K0: [{0.707107 0} {0 0} {0 0} {0.591608 0}]
}

func Example_readmeApplyKraus() {
	// readme:start
	kraus := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.1, kraus)
	if err != nil {
		panic(err)
	}
	kraus = kraus[:n*4]
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]qinfo.Complex[float64], 4)
	work := make([]qinfo.Complex[float64], 4)
	if err := qinfo.ApplyKraus(2, kraus, rho, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("State: %.6g\n", out)
	// readme:end

	// Output:
	// State: [{0.9 0} {0 0} {0 0} {0.1 0}]
}

func Example_readmeDepolarize() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.Depolarize(2, 0.5, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("State: %.6g\n", out)
	// readme:end

	// Output:
	// State: [{0.75 0} {0 0} {0 0} {0.25 0}]
}

func Example_readmeProcessFidelity() {
	// readme:start
	kraus := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.1, kraus)
	if err != nil {
		panic(err)
	}
	kraus = kraus[:n*4]
	target := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	v, err := qinfo.ProcessFidelity(2, kraus, target)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Process fidelity: %.6g\n", v)
	// readme:end

	// Output:
	// Process fidelity: 0.9
}

func Example_readmeAverageGateFidelity() {
	// readme:start
	kraus := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.1, kraus)
	if err != nil {
		panic(err)
	}
	kraus = kraus[:n*4]
	target := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	v, err := qinfo.AverageGateFidelity(2, kraus, target)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Average gate fidelity: %.6g\n", v)
	// readme:end

	// Output:
	// Average gate fidelity: 0.933333
}

func Example_readmeKron() {
	// readme:start
	a := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	b := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.Kron(2, a, 2, b, out); err != nil {
		panic(err)
	}
	fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
	// readme:end

	// Output:
	// Diagonal: 0.5 0.5 0 0
}

func Example_readmePartialTrace() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.PartialTrace(2, 2, qinfo.SubsystemA, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("Kept: %.6g\n", out)
	// readme:end

	// Output:
	// Kept: [{0.5 0} {0 0} {0 0} {0.5 0}]
}

func Example_readmePartialTraceMulti() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 4)
	d, err := qinfo.PartialTraceMulti([]int{2, 2}, []bool{true, false}, rho, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Kept dimension: %d\nKept: %.6g\n", d, out)
	// readme:end

	// Output:
	// Kept dimension: 2
	// Kept: [{0.5 0} {0 0} {0 0} {0.5 0}]
}

func Example_readmePermuteSubsystems() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[5].Re = 0.5, 0.5
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.PermuteSubsystems([]int{2, 2}, []int{1, 0}, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
	// readme:end

	// Output:
	// Diagonal: 0.5 0 0.5 0
}

func Example_readmeConcurrence() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	v, err := qinfo.Concurrence(rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Concurrence: %.6g\n", v)
	// readme:end

	// Output:
	// Concurrence: 1
}

func Example_readmeEntanglementOfFormation() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	v, err := qinfo.EntanglementOfFormation(rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Entanglement of formation: %.6g bits\n", v)
	// readme:end

	// Output:
	// Entanglement of formation: 1 bits
}

func Example_readmeConcurrencePure() {
	// readme:start
	psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
	v, err := qinfo.ConcurrencePure(psi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Concurrence: %.6g\n", v)
	// readme:end

	// Output:
	// Concurrence: 1
}

func Example_readmeIConcurrence() {
	// readme:start
	psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
	v, err := qinfo.IConcurrence(2, 2, psi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("I-concurrence: %.6g\n", v)
	// readme:end

	// Output:
	// I-concurrence: 1
}

func Example_readmePartialTranspose() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.PartialTranspose(2, 2, qinfo.SubsystemB, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("Entry (1,2): %.6g\n", out[6])
	// readme:end

	// Output:
	// Entry (1,2): {0.5 0}
}

func Example_readmeNegativity() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	v, err := qinfo.Negativity(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Negativity: %.6g\n", v)
	// readme:end

	// Output:
	// Negativity: 0.5
}

func Example_readmeLogNegativity() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	v, err := qinfo.LogNegativity(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Logarithmic negativity: %.6g bits\n", v)
	// readme:end

	// Output:
	// Logarithmic negativity: 1 bits
}

func Example_readmeRealign() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.Realign(2, 2, rho, out); err != nil {
		panic(err)
	}
	fmt.Printf("Entries 0, 5, 10, 15: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
	// readme:end

	// Output:
	// Entries 0, 5, 10, 15: 0.5 0.5 0.5 0.5
}

func Example_readmeCcnrNorm() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 64)
	v, err := qinfo.CcnrNorm(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("CCNR norm: %.6g\n", v)
	// readme:end

	// Output:
	// CCNR norm: 2
}

func Example_readmeFidelity() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 16)
	v, err := qinfo.Fidelity(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Fidelity: %.6g\n", v)
	// readme:end

	// Output:
	// Fidelity: 0.5
}

func Example_readmeTraceDistance() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 8)
	v, err := qinfo.TraceDistance(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Trace distance: %.6g\n", v)
	// readme:end

	// Output:
	// Trace distance: 0.707107
}

func Example_readmeBuresDistance() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 16)
	v, err := qinfo.BuresDistance(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Bures distance: %.6g\n", v)
	// readme:end

	// Output:
	// Bures distance: 0.765367
}

func Example_readmeHilbertSchmidtDistance() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	v, err := qinfo.HilbertSchmidtDistance(2, rho, sigma)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Hilbert-Schmidt distance: %.6g\n", v)
	// readme:end

	// Output:
	// Hilbert-Schmidt distance: 1
}

func Example_readmeJensenShannonDivergence() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 8)
	v, err := qinfo.JensenShannonDivergence(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Jensen-Shannon divergence: %.6g bits\n", v)
	// readme:end

	// Output:
	// Jensen-Shannon divergence: 0.600876 bits
}

func Example_readmeHermitianEigenvalues() {
	// readme:start
	a := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
	values := make([]float64, 2)
	work := make([]qinfo.Complex[float64], 4)
	if err := qinfo.HermitianEigenvalues(2, a, values, work); err != nil {
		panic(err)
	}
	fmt.Printf("Eigenvalues: %.6g\n", values)
	// readme:end

	// Output:
	// Eigenvalues: [0 1]
}

func Example_readmeHermitianEigen() {
	// readme:start
	a := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	values := make([]float64, 2)
	vectors := make([]qinfo.Complex[float64], 4)
	work := make([]qinfo.Complex[float64], 4)
	if err := qinfo.HermitianEigen(2, a, values, vectors, work); err != nil {
		panic(err)
	}
	fmt.Printf("Eigenvalues: %.6g\nVectors: %.6g\n", values, vectors)
	// readme:end

	// Output:
	// Eigenvalues: [0.25 0.75]
	// Vectors: [{0 0} {1 0} {1 0} {0 0}]
}

func Example_readmePsdSqrt() {
	// readme:start
	a := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	out := make([]qinfo.Complex[float64], 4)
	work := make([]qinfo.Complex[float64], 8)
	if err := qinfo.PsdSqrt(2, a, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("Square root: %.6g\n", out)
	// readme:end

	// Output:
	// Square root: [{0.866025 0} {0 0} {0 0} {0.5 0}]
}

func Example_readmeShannonEntropy() {
	// readme:start
	v, err := qinfo.ShannonEntropy([]float64{0.5, 0.25, 0.25})
	if err != nil {
		panic(err)
	}
	fmt.Printf("Entropy: %.6g bits\n", v)
	// readme:end

	// Output:
	// Entropy: 1.5 bits
}

func Example_readmeVonNeumannEntropy() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 4)
	v, err := qinfo.VonNeumannEntropy(2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Entropy: %.6g bits\n", v)
	// readme:end

	// Output:
	// Entropy: 1 bits
}

func Example_readmeRenyiEntropy() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	work := make([]qinfo.Complex[float64], 4)
	v, err := qinfo.RenyiEntropy(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Entropy: %.6g bits\n", v)
	// readme:end

	// Output:
	// Entropy: 0.678072 bits
}

func Example_readmeRelativeEntropy() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
	work := make([]qinfo.Complex[float64], 12)
	v, err := qinfo.RelativeEntropy(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Relative entropy: %.6g bits\n", v)
	// readme:end

	// Output:
	// Relative entropy: 0.188722 bits
}

func Example_readmeConditionalEntropy() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 48)
	v, err := qinfo.ConditionalEntropy(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Conditional entropy: %.6g bits\n", v)
	// readme:end

	// Output:
	// Conditional entropy: -1 bits
}

func Example_readmeMutualInformation() {
	// readme:start
	rho := make([]qinfo.Complex[float64], 16)
	rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
	work := make([]qinfo.Complex[float64], 48)
	v, err := qinfo.MutualInformation(2, 2, rho, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Mutual information: %.6g bits\n", v)
	// readme:end

	// Output:
	// Mutual information: 2 bits
}

func Example_readmeHaarState() {
	// readme:start
	normals := []float64{0.3, -1.2, 0.8, 0.5}
	out := make([]qinfo.Complex[float64], 2)
	if err := qinfo.HaarState(2, normals, out); err != nil {
		panic(err)
	}
	fmt.Printf("State: %.6g\n", out)
	// readme:end

	// Output:
	// State: [{0.192847 -0.771389} {0.514259 0.321412}]
}

func Example_readmeHaarUnitary() {
	// readme:start
	normals := []float64{0.3, -1.2, 0.8, 0.5, 1.1, -0.4, 0.9, -0.7}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.HaarUnitary(2, normals, out); err != nil {
		panic(err)
	}
	fmt.Printf("Unitary: %.6g\n", out)
	// readme:end

	// Output:
	// Unitary: [{0.176166 -0.704664} {0.315936 0.610408} {0.645942 -0.234888} {0.34787 -0.637631}]
}

func Example_readmeChoiFromKraus() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, out); err != nil {
		panic(err)
	}
	fmt.Printf("Entries 0, 3, 12, 15: %.6g %.6g %.6g %.6g\n", out[0].Re, out[3].Re, out[12].Re, out[15].Re)
	// readme:end

	// Output:
	// Entries 0, 3, 12, 15: 1 1 1 1
}

func Example_readmeSuperoperatorFromKraus() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.SuperoperatorFromKraus(2, kraus, out); err != nil {
		panic(err)
	}
	fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
	// readme:end

	// Output:
	// Diagonal: 1 1 1 1
}

func Example_readmePtmFromKraus() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]float64, 16)
	work := make([]qinfo.Complex[float64], 12)
	if err := qinfo.PtmFromKraus(1, kraus, out, work); err != nil {
		panic(err)
	}
	fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0], out[5], out[10], out[15])
	// readme:end

	// Output:
	// Diagonal: 1 1 1 1
}

func Example_readmeKrausFromChoi() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	out := make([]qinfo.Complex[float64], 16)
	work := make([]qinfo.Complex[float64], 32)
	n, err := qinfo.KrausFromChoi(2, choi, out, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Operators: %d\n", n)
	// readme:end

	// Output:
	// Operators: 1
}

func Example_readmeSuperoperatorFromChoi() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.SuperoperatorFromChoi(2, choi, out); err != nil {
		panic(err)
	}
	fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
	// readme:end

	// Output:
	// Diagonal: 1 1 1 1
}

func Example_readmeChoiFromSuperoperator() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	superop := make([]qinfo.Complex[float64], 16)
	if err := qinfo.SuperoperatorFromChoi(2, choi, superop); err != nil {
		panic(err)
	}
	out := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromSuperoperator(2, superop, out); err != nil {
		panic(err)
	}
	fmt.Printf("Entries 0, 3, 12, 15: %.6g %.6g %.6g %.6g\n", out[0].Re, out[3].Re, out[12].Re, out[15].Re)
	// readme:end

	// Output:
	// Entries 0, 3, 12, 15: 1 1 1 1
}

func Example_readmeTracePreservingDefect() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	v, err := qinfo.TracePreservingDefect(2, choi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Trace-preserving defect: %.6f\n", v)
	// readme:end

	// Output:
	// Trace-preserving defect: 0.000000
}

func Example_readmeUnitalDefect() {
	// readme:start
	kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	choi := make([]qinfo.Complex[float64], 16)
	if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
		panic(err)
	}
	v, err := qinfo.UnitalDefect(2, choi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Unital defect: %.6f\n", v)
	// readme:end

	// Output:
	// Unital defect: 0.000000
}

func Example_readmeStinespringFromKraus() {
	// readme:start
	kraus := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.1, kraus)
	if err != nil {
		panic(err)
	}
	kraus = kraus[:n*4]
	out := make([]qinfo.Complex[float64], len(kraus))
	rows, err := qinfo.StinespringFromKraus(2, kraus, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Rows: %d\nTop block: %.6g\n", rows, out[:4])
	// readme:end

	// Output:
	// Rows: 2
	// Top block: [{0.948683 0} {0 0} {0 0} {0.316228 0}]
}

func Example_readmeKrausFromStinespring() {
	// readme:start
	v := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.KrausFromStinespring(2, 1, v, out); err != nil {
		panic(err)
	}
	fmt.Printf("Operator: %.6g\n", out)
	// readme:end

	// Output:
	// Operator: [{1 0} {0 0} {0 0} {1 0}]
}

func Example_readmeComplementaryChannel() {
	// readme:start
	kraus := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.1, kraus)
	if err != nil {
		panic(err)
	}
	kraus = kraus[:n*4]
	rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
	out := make([]qinfo.Complex[float64], 4)
	work := make([]qinfo.Complex[float64], 8)
	m, err := qinfo.ComplementaryChannel(2, kraus, rho, out, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Environment dimension: %d\nState: %.6g\n", m, out)
	// readme:end

	// Output:
	// Environment dimension: 2
	// State: [{0.9 0} {0 0} {0 0} {0.1 0}]
}

func Example_readmeDensityFromKet() {
	// readme:start
	ket := []qinfo.Complex[float64]{{Re: 0.6}, {Im: 0.8}}
	out := make([]qinfo.Complex[float64], 4)
	if err := qinfo.DensityFromKet(2, ket, out); err != nil {
		panic(err)
	}
	fmt.Printf("Density: %.6g\n", out)
	// readme:end

	// Output:
	// Density: [{0.36 0} {0 -0.48} {0 0.48} {0.64 0}]
}

func Example_readmePurity() {
	// readme:start
	rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
	v, err := qinfo.Purity(2, rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Purity: %.6g\n", v)
	// readme:end

	// Output:
	// Purity: 0.625
}
