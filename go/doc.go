// Package qinfo calculates quantum information quantities for small dense systems.
// It is a port of the Rust crate ricemath-qinfo of the same repository.
// It uses only the Go standard library. It needs no cgo and no other module.
//
// # Functions
//
// The package has 54 functions. They calculate Bloch vectors, Gell-Mann vectors,
// qubit channels and Kraus operators, composite systems, entropies, distances,
// concurrence, partial transpose, negativity, realignment, channel representations,
// Hermitian eigenvalues and Haar samples. Matrices have row-major entries.
// Entropies are in bits. Dimensions satisfy 1 <= d <= [MaxDim].
//
// # Types
//
// [Float] admits float32 and float64. [Complex] holds the fields Re and Im.
// [Subsystem], [Pauli] and [QubitChannel] are enumeration types.
// [Version] is the version of the Rust crate that this module ports.
//
// # Errors
//
// Each function returns an error, or a value and an error. It does not panic on bad input.
// Use [errors.Is] with [ErrInvalidInput] or [ErrNoValue].
// Use [errors.As] with [*InvalidInputError] or [*NoValueError] to read the details.
//
// # Examples
//
// See [ExampleBlochVector] and Example_errors in the file example_test.go,
// and the file README.md of this module.
package qinfo
