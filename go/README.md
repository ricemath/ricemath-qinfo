# qinfo

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qinfo.svg)](https://pkg.go.dev/ricemath.com/qinfo)

Package `qinfo` calculates quantum information quantities for small dense systems: Bloch vectors, channels, entropies, distances, concurrence, negativity and more.
It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/qinfo@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	qinfo "ricemath.com/qinfo"
)

func main() {
	rho := []qinfo.Complex[float64]{{Re: 1.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}}
	r, err := qinfo.BlochVector(rho)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Bloch: %.10g %.10g %.10g\n", r[0], r[1], r[2])
}
```

```text
Bloch: 0 0 1
```

## Functions

| Function or type | Use |
| --- | --- |
| `BlochVector`, `DensityFromBloch`, `PauliExpectation` | Bloch vector and Pauli expectation of a qubit |
| `GellMannVector`, `DensityFromGellMann` | Gell-Mann vector of a state and its inverse |
| `QubitChannelKraus`, `PauliChannelKraus`, `GeneralizedAmplitudeDampingKraus` | Kraus operators of qubit channels |
| `ApplyKraus`, `Depolarize` | Apply a channel to a state |
| `ProcessFidelity`, `AverageGateFidelity` | Fidelity of a channel |
| `Kron`, `PartialTrace`, `PartialTraceMulti`, `PermuteSubsystems` | Composite systems |
| `Concurrence`, `ConcurrencePure`, `IConcurrence`, `EntanglementOfFormation` | Entanglement measures |
| `Fidelity`, `TraceDistance`, `BuresDistance`, `HilbertSchmidtDistance`, `JensenShannonDivergence` | Distances between states |
| `HermitianEigen`, `HermitianEigenvalues`, `PsdSqrt` | Hermitian eigen solver and square root |
| `ShannonEntropy`, `VonNeumannEntropy`, `RenyiEntropy`, `RelativeEntropy`, `ConditionalEntropy`, `MutualInformation` | Entropies in bits |
| `HaarState`, `HaarUnitary` | Haar random samples |
| `PartialTranspose`, `Negativity`, `LogNegativity`, `Realign`, `CcnrNorm` | Separability tests |
| `SuperoperatorFromChoi`, `ChoiFromSuperoperator`, `TracePreservingDefect`, `UnitalDefect`, `ChoiFromKraus`, `SuperoperatorFromKraus`, `PtmFromKraus`, `KrausFromChoi`, `StinespringFromKraus`, `KrausFromStinespring`, `ComplementaryChannel` | Channel representations |
| `DensityFromKet`, `Purity` | State functions |
| `Float`, `Complex`, `Subsystem`, `Pauli`, `QubitChannel`, `MaxDim`, `Version` | Types and constants |

## Errors

A function returns an `error`, or a value and an `error`.
Use `errors.Is` with `ErrInvalidInput` or `ErrNoValue`.
Use `errors.As` with `*InvalidInputError` (`Name`, `Reason`) or `*NoValueError` (`Reason`) to read the details.
The error texts are the Rust texts: `invalid input {name}: {reason}` and `no value: {reason}`.

## Accuracy

Go functions take the steps of the Rust code.
The `math` functions of Go differ from `libm` of Rust, so results can differ in the last bits.
The tests hold every replayed result within the tolerance of its fixture row.
`float32` functions calculate in `float64` before they round.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/qinfo
- https://github.com/ricemath/ricemath-qinfo/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
