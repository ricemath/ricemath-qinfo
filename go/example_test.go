package qinfo_test

import (
	"errors"
	"fmt"

	qinfo "github.com/ricemath/ricemath-qinfo-rust/go"
)

// Uses the first successful bloch_vector row of values.tsv.
func ExampleBlochVector() {
	// docs:start
	rho := []qinfo.Complex[float64]{{Re: 1.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}}
	r, err := qinfo.BlochVector(rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Bloch: %.10g %.10g %.10g\n", r[0], r[1], r[2])
	// docs:end

	// Output:
	// Bloch: 0 0 1
}

// Pauli-channel rows are in pauli_channels.tsv; the first is the identity channel.
func ExamplePauliChannelKraus() {
	out := make([]qinfo.Complex[float64], 16)
	n, err := qinfo.PauliChannelKraus(0, 0, 0, out)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Kraus operators: %d; K0 diagonal: %.10g %.10g\n", n, out[0].Re, out[3].Re)
	// Output:
	// Kraus operators: 4; K0 diagonal: 1 1
}

// Uses the first successful hermitian_eigenvalues row of values.tsv.
func ExampleHermitianEigenvalues() {
	a := []qinfo.Complex[float64]{{Re: -0.3651694357395172, Im: 0.0}}
	values := make([]float64, 1)
	work := make([]qinfo.Complex[float64], 1)
	if err := qinfo.HermitianEigenvalues(1, a, values, work); err != nil {
		panic(err)
	}
	fmt.Printf("Eigenvalue: %.10g\n", values[0])
	// Output:
	// Eigenvalue: -0.3651694357
}

// Uses the first successful fidelity row of values.tsv.
func ExampleFidelity() {
	rho := []qinfo.Complex[float64]{{Re: 0.37278783321380615, Im: 0.0}, {Re: -0.01912546530365944, Im: -0.20820072293281555}, {Re: -0.01912546530365944, Im: 0.20820072293281555}, {Re: 0.6272121667861938, Im: 0.0}}
	sigma := []qinfo.Complex[float64]{{Re: 0.5492867231369019, Im: 0.0}, {Re: 0.0912332534790039, Im: -0.24545525014400482}, {Re: 0.0912332534790039, Im: 0.24545525014400482}, {Re: 0.45071327686309814, Im: 0.0}}
	work := make([]qinfo.Complex[float64], 16)
	fidelity, err := qinfo.Fidelity(2, rho, sigma, work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Fidelity: %.10g\n", fidelity)
	// Output:
	// Fidelity: 0.9551141111
}

// Uses the first error row of values.tsv: hermitian_eigenvalues, InvalidInput:d.
func Example_errors() {
	// docs:start
	err := qinfo.HermitianEigenvalues[float64](0, nil, nil, nil)
	fmt.Printf("Invalid input: %t\n", errors.Is(err, qinfo.ErrInvalidInput))
	var detail *qinfo.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
	// docs:end

	// Output:
	// Invalid input: true
	// Argument: d; reason: must be in 1 ..= MAX_DIM
	// Error: invalid input d: must be in 1 ..= MAX_DIM
}
