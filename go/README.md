# qinfo, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qinfo.svg)](https://pkg.go.dev/ricemath.com/qinfo)

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

Package `qinfo` is the Go port of the Rust crate. It has 54 functions and needs no cgo and no other module.

## Install

Go has no release of this package yet, so `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-qinfo.git
cd ricemath-qinfo/go
go test ./...
```

Use Go 1.24 or later. The package works on every platform that Go supports. Its module path is `ricemath.com/qinfo`. Use this import line:

```go
import qinfo "ricemath.com/qinfo"
```

To use the package in your own module, add `replace ricemath.com/qinfo => /path/to/ricemath-qinfo/go` to your `go.mod` file.

## Quick start

This program gets a result. The Bloch vector is three numbers that place a qubit state in the Bloch ball.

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

This program shows an error. The input has 3 entries, and a qubit needs 4.

```go
package main

import (
	"errors"
	"fmt"

	qinfo "ricemath.com/qinfo"
)

func main() {
	_, err := qinfo.BlochVector([]qinfo.Complex[float64]{{Re: 1}, {}, {}})
	var bad *qinfo.InvalidInputError
	fmt.Println(errors.Is(err, qinfo.ErrInvalidInput), errors.As(err, &bad))
	fmt.Println(err)
}
```

```text
true true
invalid input rho: has the wrong length
```

## Functions

| Function | Use |
| --- | --- |
| [`BlochVector`](#blochvector) | Tells you where the state of one qubit sits in the Bloch ball. |
| [`DensityFromBloch`](#densityfrombloch) | Builds the density matrix of one qubit from its three Bloch numbers. |
| [`PauliExpectation`](#pauliexpectation) | Tells you the average result of a Pauli measurement on a state. |
| [`GellMannVector`](#gellmannvector) | Tells you the coordinates of a state that has more than two levels. |
| [`DensityFromGellMann`](#densityfromgellmann) | Builds a density matrix back from the coordinates of `gell_mann_vector`. |
| [`QubitChannelKraus`](#qubitchannelkraus) | Gives you the Kraus operators of a common kind of noise on one qubit. |
| [`PauliChannelKraus`](#paulichannelkraus) | Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. |
| [`GeneralizedAmplitudeDampingKraus`](#generalizedamplitudedampingkraus) | Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. |
| [`ApplyKraus`](#applykraus) | Applies a channel to a state and gives you the new state. |
| [`Depolarize`](#depolarize) | Mixes a state with pure noise. |
| [`ProcessFidelity`](#processfidelity) | Tells you how close a noisy channel is to the gate that you wanted. |
| [`AverageGateFidelity`](#averagegatefidelity) | Tells you how well a channel acts on an average input, compared with the gate that you wanted. |
| [`Kron`](#kron) | Joins two systems into one bigger system. |
| [`PartialTrace`](#partialtrace) | Cuts one part away from a two-part system and keeps the other. |
| [`PartialTraceMulti`](#partialtracemulti) | Cuts away any set of parts from a system that has many parts. |
| [`PermuteSubsystems`](#permutesubsystems) | Changes the order of the parts of a system. |
| [`Concurrence`](#concurrence) | Tells you how strongly two qubits are linked. |
| [`ConcurrencePure`](#concurrencepure) | Tells you how strongly two qubits are linked when you know their pure state exactly. |
| [`IConcurrence`](#iconcurrence) | Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. |
| [`EntanglementOfFormation`](#entanglementofformation) | Tells you how many bits of entanglement two qubits hold. |
| [`Fidelity`](#fidelity) | Tells you how much two states look alike. |
| [`TraceDistance`](#tracedistance) | Tells you how well an observer can tell two states apart. |
| [`BuresDistance`](#buresdistance) | Tells you how far apart two states are, as a true distance that comes from the fidelity. |
| [`HilbertSchmidtDistance`](#hilbertschmidtdistance) | Tells you how far apart two tables are, entry by entry. |
| [`JensenShannonDivergence`](#jensenshannondivergence) | Tells you how different two states are, on a scale from 0 to 1 bit. |
| [`HermitianEigen`](#hermitianeigen) | Gives you the eigenvalues and the eigenvectors of a Hermitian table. |
| [`HermitianEigenvalues`](#hermitianeigenvalues) | Gives you the eigenvalues of a Hermitian table, from small to large. |
| [`PsdSqrt`](#psdsqrt) | Gives you the square root of a table that has no negative eigenvalue. |
| [`ShannonEntropy`](#shannonentropy) | Tells you how uncertain a set of chances is. |
| [`VonNeumannEntropy`](#vonneumannentropy) | Tells you how mixed a quantum state is. |
| [`RenyiEntropy`](#renyientropy) | Tells you how mixed a state is, with a setting that you choose. |
| [`RelativeEntropy`](#relativeentropy) | Tells you how bad it is to take one state for another. |
| [`ConditionalEntropy`](#conditionalentropy) | Tells you how much uncertainty is left in part A when you know part B. |
| [`MutualInformation`](#mutualinformation) | Tells you how much part A and part B know about each other. |
| [`HaarState`](#haarstate) | Turns random numbers into a random pure state of a system. |
| [`HaarUnitary`](#haarunitary) | Turns random numbers into a random rotation of a system. |
| [`PartialTranspose`](#partialtranspose) | Flips one part of a two-part state and keeps the other. |
| [`Negativity`](#negativity) | Tells you how entangled two parts are, for parts of any size. |
| [`LogNegativity`](#lognegativity) | Tells you the entanglement of two parts as a number of bits. |
| [`Realign`](#realign) | Rearranges the entries of a two-part state into a new table. |
| [`CcnrNorm`](#ccnrnorm) | Gives you a number that can show that a state is entangled. |
| [`SuperoperatorFromChoi`](#superoperatorfromchoi) | Changes the Choi matrix of a channel into its superoperator. |
| [`ChoiFromSuperoperator`](#choifromsuperoperator) | Changes the superoperator of a channel into its Choi matrix. |
| [`TracePreservingDefect`](#tracepreservingdefect) | Tells you how far a channel is from keeping the total chance equal to 1. |
| [`UnitalDefect`](#unitaldefect) | Tells you how far a channel is from keeping the fully mixed state unchanged. |
| [`ChoiFromKraus`](#choifromkraus) | Turns the Kraus operators of a channel into one big table, the Choi matrix. |
| [`SuperoperatorFromKraus`](#superoperatorfromkraus) | Turns the Kraus operators of a channel into a table that you can multiply by a state. |
| [`PtmFromKraus`](#ptmfromkraus) | Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. |
| [`KrausFromChoi`](#krausfromchoi) | Turns the Choi matrix of a channel back into Kraus operators. |
| [`StinespringFromKraus`](#stinespringfromkraus) | Packs the Kraus operators of a channel into one tall table. |
| [`KrausFromStinespring`](#krausfromstinespring) | Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. |
| [`ComplementaryChannel`](#complementarychannel) | Tells you what the surroundings of a system learn when a channel acts on it. |
| [`DensityFromKet`](#densityfromket) | Turns the list of numbers of a pure state into its density matrix. |
| [`Purity`](#purity) | Tells you how pure a state is. |

The `Float`, `Complex`, `Subsystem`, `Pauli`, `QubitChannel`, `MaxDim` and `Version` names are types and constants. See [Number types](#number-types).

### `BlochVector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `func BlochVector[T Float](rho []Complex[T]) ([3]T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `[]Complex[T]` | none | the density matrix of one qubit, 4 complex numbers, row-major, without units. | All numbers must be finite. The table must be Hermitian. |

- **Result:** `([3]T, error)`. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
r, err := qinfo.BlochVector(rho)
if err != nil {
	panic(err)
}
fmt.Printf("Bloch: %.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
Bloch: 1 0 0
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `DensityFromBloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `func DensityFromBloch[T Float](r [3]T, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | `[3]T` | none | three finite real numbers (x, y, z), without units. | A normal state has a length of at most 1, but the function does not check this. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `r`: three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. `out`: room for at least 4 complex numbers.

- **Result:** `error`. The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). a number of `r` is not finite, or `out` has fewer than 4 entries. Correct the input that the error names.
- **Example:**

```go
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.DensityFromBloch([3]float64{0, 0, 0.5}, out); err != nil {
	panic(err)
}
fmt.Printf("Density: %.6g\n", out)
```

```text
Density: [{0.75 0} {0 -0} {0 0} {0.25 0}]
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `PauliExpectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `func PauliExpectation[T Float](paulis []Pauli, rho []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `paulis` | `[]Pauli` | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. | The first letter acts on the first qubit. |
  | `rho` | `[]Complex[T]` | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. | Finite values only. |

- **Result:** `(T, error)`. One real number, without units. For a normal state it is between -1 and 1.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
v, err := qinfo.PauliExpectation([]qinfo.Pauli{qinfo.PauliZ}, rho)
if err != nil {
	panic(err)
}
fmt.Printf("Expectation of Z: %.6g\n", v)
```

```text
Expectation of Z: 0.5
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `GellMannVector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `func GellMannVector[T Float](d int, rho []Complex[T], out []T) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 2 to 64. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. | Finite values only. |
  | `out` | `[]T` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 2 to 64. `rho`: the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. `out`: room for `d*d-1` real numbers.

- **Result:** `error`. `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
out := make([]float64, 3)
if err := qinfo.GellMannVector(2, rho, out); err != nil {
	panic(err)
}
fmt.Printf("Vector: %.6g\n", out)
```

```text
Vector: [0 0 0.5]
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `DensityFromGellMann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `func DensityFromGellMann[T Float](d int, r []T, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 2 to 64. | Finite values only. |
  | `r` | `[]T` | none | `d*d-1` finite real numbers, without units. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 2 to 64. `r`: `d*d-1` finite real numbers, without units. `out`: room for `d*d` complex numbers.

- **Result:** `error`. The density matrix with trace 1, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.DensityFromGellMann(2, []float64{0, 0, 0.5}, out); err != nil {
	panic(err)
}
fmt.Printf("Density: %.6g\n", out)
```

```text
Density: [{0.75 0} {0 -0} {0 0} {0.25 0}]
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `QubitChannelKraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `func QubitChannelKraus[T Float](channel QubitChannel, p T, out []Complex[T]) (int, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `channel` | `QubitChannel` | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | Finite values only. |
  | `p` | `T` | none | the strength of the noise, without units, from 0 to 1. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `channel`: the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). `p`: the strength of the noise, without units, from 0 to 1. `out`: room for at least 16 complex numbers.

- **Result:** `(int, error)`. The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the input that the error names.
- **Example:**

```go
out := make([]qinfo.Complex[float64], 16)
n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.1, out)
if err != nil {
	panic(err)
}
fmt.Printf("Operators: %d\nK0: %.6g\nK1: %.6g\n", n, out[:4], out[4:8])
```

```text
Operators: 2
K0: [{0.948683 0} {0 0} {0 0} {0.948683 0}]
K1: [{0 0} {0.316228 0} {0.316228 0} {0 0}]
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `PauliChannelKraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `func PauliChannelKraus[T Float](px, py, pz T, out []Complex[T]) (int, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `px` | `T` | none | See the input notes below the table. | Finite values only. |
  | `py` | `T` | none | See the input notes below the table. | Finite values only. |
  | `pz` | `T` | none | the chances of X, Y and Z errors, without units, each from 0 to 1. | Their sum must not be more than 1. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. `out`: room for 16 complex numbers.

- **Result:** `(int, error)`. The number of operators (4). They are written into `out`, each as 4 numbers.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. Correct the input that the error names.
- **Example:**

```go
out := make([]qinfo.Complex[float64], 16)
n, err := qinfo.PauliChannelKraus(0.1, 0, 0.05, out)
if err != nil {
	panic(err)
}
fmt.Printf("Operators: %d\nK0: %.6g\n", n, out[:4])
```

```text
Operators: 4
K0: [{0.921954 0} {0 0} {0 0} {0.921954 0}]
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `GeneralizedAmplitudeDampingKraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `func GeneralizedAmplitudeDampingKraus[T Float](gamma, p T, out []Complex[T]) (int, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | the damping, without units, from 0 to 1. | Finite values only. |
  | `p` | `T` | none | the share of the first level in the final state, without units, from 0 to 1. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `gamma`: the damping, without units, from 0 to 1. `p`: the share of the first level in the final state, without units, from 0 to 1. `out`: room for 16 complex numbers.

- **Result:** `(int, error)`. The number of operators (4). They are written into `out`, each as 4 numbers.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the input that the error names.
- **Example:**

```go
out := make([]qinfo.Complex[float64], 16)
n, err := qinfo.GeneralizedAmplitudeDampingKraus(0.3, 0.5, out)
if err != nil {
	panic(err)
}
fmt.Printf("Operators: %d\nK0: %.6g\n", n, out[:4])
```

```text
Operators: 4
K0: [{0.707107 0} {0 0} {0 0} {0.591608 0}]
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `ApplyKraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `func ApplyKraus[T Float](d int, kraus, rho, out, work []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | the state, `d*d` finite complex numbers. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 64. `kraus`: the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

- **Result:** `error`. The new table, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. Correct the input that the error names.
- **Example:**

```go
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
```

```text
State: [{0.9 0} {0 0} {0 0} {0.1 0}]
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `Depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `func Depolarize[T Float](d int, p T, rho, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | Finite values only. |
  | `p` | `T` | none | the share of noise, without units, from 0 to 1. | 0 keeps the state and 1 gives the fully mixed state. |
  | `rho` | `[]Complex[T]` | none | the state, `d*d` finite complex numbers. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 64. `p`: the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries.

- **Result:** `error`. The new table, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.Depolarize(2, 0.5, rho, out); err != nil {
	panic(err)
}
fmt.Printf("State: %.6g\n", out)
```

```text
State: [{0.75 0} {0 0} {0 0} {0.25 0}]
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `ProcessFidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `func ProcessFidelity[T Float](d int, kraus, target []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | the operators of the channel, `d` times `d` blocks, finite. | Finite values only. |
  | `target` | `[]Complex[T]` | none | the table of the wanted gate, `d*d` finite complex numbers. | Finite values only. |

- **Result:** `(T, error)`. One real number, without units. 1 means the channel is the gate.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Process fidelity: 0.9
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `AverageGateFidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `func AverageGateFidelity[T Float](d int, kraus, target []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | See the input notes below the table. | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | See the input notes below the table. | Finite values only. |
  | `target` | `[]Complex[T]` | none | See the input notes below the table. | Finite values only. |

  Input notes: The same as `process_fidelity`: `d`, `kraus` and `target`.

- **Result:** `(T, error)`. One real number, without units. 1 means a perfect gate.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). the same inputs are wrong as for `process_fidelity`. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Average gate fidelity: 0.933333
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `Kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `func Kron[T Float](da int, a []Complex[T], db int, b, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | See the input notes below the table. | Finite values only. |
  | `a` | `[]Complex[T]` | none | See the input notes below the table. | Finite values only. |
  | `db` | `int` | none | the sizes of the two tables, at least 1, with `da*db` at most 64. | A qubit has size 2. `a`, |
  | `b` | `[]Complex[T]` | none | the two tables, row-major, finite. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries.

- **Result:** `error`. The joint table, written into `out`, row-major. The first system is the most significant.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
a := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
b := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.Kron(2, a, 2, b, out); err != nil {
	panic(err)
}
fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
```

```text
Diagonal: 0.5 0.5 0 0
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `PartialTrace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `func PartialTrace[T Float](da, db int, keep Subsystem, rho, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | Finite values only. |
  | `db` | `int` | none | the part to keep (A or B). | Finite values only. |
  | `keep` | `Subsystem` | none | the joint table, `(da*db)` squared finite complex numbers. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | room for the kept table. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `error`. The table of the kept part, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.PartialTrace(2, 2, qinfo.SubsystemA, rho, out); err != nil {
	panic(err)
}
fmt.Printf("Kept: %.6g\n", out)
```

```text
Kept: [{0.5 0} {0 0} {0 0} {0.5 0}]
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `PartialTraceMulti`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `func PartialTraceMulti[T Float](dims []int, keep []bool, rho, out []Complex[T]) (int, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dims` | `[]int` | none | the size of each part, each at least 1, with a product of at most 64. | Finite values only. |
  | `keep` | `[]bool` | none | one yes or no for each part. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | the joint table, finite. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `dims`: the size of each part, each at least 1, with a product of at most 64. `keep`: one yes or no for each part. `rho`: the joint table, finite. `out`: room for the kept table.

- **Result:** `(int, error)`. The size of the kept table, and the table itself in `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 4)
d, err := qinfo.PartialTraceMulti([]int{2, 2}, []bool{true, false}, rho, out)
if err != nil {
	panic(err)
}
fmt.Printf("Kept dimension: %d\nKept: %.6g\n", d, out)
```

```text
Kept dimension: 2
Kept: [{0.5 0} {0 0} {0 0} {0.5 0}]
```

- **Method:** It sums over the parts that you drop.

### `PermuteSubsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `func PermuteSubsystems[T Float](dims, perm []int, rho, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dims` | `[]int` | none | the size of each part, each at least 1, with a product of at most 64. | Finite values only. |
  | `perm` | `[]int` | none | the new order. | Output part `s` is input part `perm[s]`. |
  | `rho` | `[]Complex[T]` | none | the table, finite. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `dims`: the size of each part, each at least 1, with a product of at most 64. `perm`: the new order. Output part `s` is input part `perm[s]`. `rho`: the table, finite. `out`: room for the table.

- **Result:** `error`. The reordered table, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[5].Re = 0.5, 0.5
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.PermuteSubsystems([]int{2, 2}, []int{1, 0}, rho, out); err != nil {
	panic(err)
}
fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
```

```text
Diagonal: 0.5 0 0.5 0
```

- **Method:** It moves each entry to the place that the new order gives.

### `Concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `func Concurrence[T Float](rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `[]Complex[T]` | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

- **Result:** `(T, error)`. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
v, err := qinfo.Concurrence(rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Concurrence: %.6g\n", v)
```

```text
Concurrence: 1
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `ConcurrencePure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `func ConcurrencePure[T Float](psi []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `psi` | `[]Complex[T]` | none | the ket of two qubits, 4 finite complex numbers. | They need not be normal. |

- **Result:** `(T, error)`. One real number from 0 to 1.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `psi` does not have 4 entries, has an entry that is not finite, or has length zero. Correct the input that the error names.
- **Example:**

```go
psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
v, err := qinfo.ConcurrencePure(psi)
if err != nil {
	panic(err)
}
fmt.Printf("Concurrence: %.6g\n", v)
```

```text
Concurrence: 1
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `IConcurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `func IConcurrence[T Float](da, db int, psi []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | See the input notes below the table. | Finite values only. |
  | `db` | `int` | none | the sizes of the two parts, at least 1. | Finite values only. |
  | `psi` | `[]Complex[T]` | none | the ket, `da*db` finite complex numbers. | Finite values only. |

  Input notes: `da`, `db`: the sizes of the two parts, at least 1. `psi`: the ket, `da*db` finite complex numbers.

- **Result:** `(T, error)`. One real number, without units.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. Correct the input that the error names.
- **Example:**

```go
psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
v, err := qinfo.IConcurrence(2, 2, psi)
if err != nil {
	panic(err)
}
fmt.Printf("I-concurrence: %.6g\n", v)
```

```text
I-concurrence: 1
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `EntanglementOfFormation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `func EntanglementOfFormation[T Float](rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `[]Complex[T]` | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

- **Result:** `(T, error)`. One real number from 0 to 1, in bits.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
v, err := qinfo.EntanglementOfFormation(rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Entanglement of formation: %.6g bits\n", v)
```

```text
Entanglement of formation: 1 bits
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `Fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `func Fidelity[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | `rho`, |
  | `rho` | `[]Complex[T]` | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | Finite values only. |
  | `sigma` | `[]Complex[T]` | none | work space of at least `4*d*d` entries. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `(T, error)`. One real number from 0 to 1. 1 means that the states are equal.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 16)
v, err := qinfo.Fidelity(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("Fidelity: %.6g\n", v)
```

```text
Fidelity: 0.5
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `TraceDistance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `func TraceDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | `rho`, |
  | `rho` | `[]Complex[T]` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | Finite values only. |
  | `sigma` | `[]Complex[T]` | none | work space of at least `2*d*d` entries. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `(T, error)`. One real number from 0 to 1 for states. 0 means that the states are equal.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 8)
v, err := qinfo.TraceDistance(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("Trace distance: %.6g\n", v)
```

```text
Trace distance: 0.707107
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `BuresDistance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `func BuresDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | `rho`, |
  | `rho` | `[]Complex[T]` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | Finite values only. |
  | `sigma` | `[]Complex[T]` | none | work space of at least `4*d*d` entries. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `(T, error)`. One real number from 0 to the square root of 2. 0 means that the states are equal.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 16)
v, err := qinfo.BuresDistance(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("Bures distance: %.6g\n", v)
```

```text
Bures distance: 0.765367
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `HilbertSchmidtDistance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `func HilbertSchmidtDistance[T Float](d int, rho, sigma []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | `rho`, |
  | `rho` | `[]Complex[T]` | none | See the input notes below the table. | Finite values only. |
  | `sigma` | `[]Complex[T]` | none | two Hermitian tables, `d*d` finite complex numbers each, without units. | Finite values only. |

  Input notes: `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units.

- **Result:** `(T, error)`. One real number, 0 or more. 0 means that the tables are equal.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
v, err := qinfo.HilbertSchmidtDistance(2, rho, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("Hilbert-Schmidt distance: %.6g\n", v)
```

```text
Hilbert-Schmidt distance: 1
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `JensenShannonDivergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `func JensenShannonDivergence[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | `rho`, |
  | `rho` | `[]Complex[T]` | none | two density matrices, finite, Hermitian and positive semidefinite, without units. | Finite values only. |
  | `sigma` | `[]Complex[T]` | none | work space of at least `2*d*d` entries. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `(T, error)`. One real number from 0 to 1, in bits.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 8)
v, err := qinfo.JensenShannonDivergence(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("Jensen-Shannon divergence: %.6g bits\n", v)
```

```text
Jensen-Shannon divergence: 0.600876 bits
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `HermitianEigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `func HermitianEigen[T Float](d int, a []Complex[T], values []T, vectors, work []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the size, from 1 to 64. | Finite values only. |
  | `a` | `[]Complex[T]` | none | the Hermitian table, `d*d` finite complex numbers. | Finite values only. |
  | `values` | `[]T` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `vectors` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers. `values`: room for `d` real numbers. `vectors`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

- **Result:** `error`. The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
a := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
values := make([]float64, 2)
vectors := make([]qinfo.Complex[float64], 4)
work := make([]qinfo.Complex[float64], 4)
if err := qinfo.HermitianEigen(2, a, values, vectors, work); err != nil {
	panic(err)
}
fmt.Printf("Eigenvalues: %.6g\nVectors: %.6g\n", values, vectors)
```

```text
Eigenvalues: [0.25 0.75]
Vectors: [{0 0} {1 0} {1 0} {0 0}]
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `HermitianEigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `func HermitianEigenvalues[T Float](d int, a []Complex[T], values []T, work []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the size, from 1 to 64. | Finite values only. |
  | `a` | `[]Complex[T]` | none | the Hermitian table, `d*d` finite complex numbers, row-major. | Finite values only. |
  | `values` | `[]T` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, row-major. `values`: room for `d` real numbers. `work`: work space of at least `d*d` entries.

- **Result:** `error`. The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
a := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
values := make([]float64, 2)
work := make([]qinfo.Complex[float64], 4)
if err := qinfo.HermitianEigenvalues(2, a, values, work); err != nil {
	panic(err)
}
fmt.Printf("Eigenvalues: %.6g\n", values)
```

```text
Eigenvalues: [0 1]
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `PsdSqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `func PsdSqrt[T Float](d int, a, out, work []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the size, from 1 to 64. | Finite values only. |
  | `a` | `[]Complex[T]` | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, positive semidefinite. `out`: room for `d*d` entries. `work`: work space of at least `2*d*d` entries.

- **Result:** `error`. The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
a := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
out := make([]qinfo.Complex[float64], 4)
work := make([]qinfo.Complex[float64], 8)
if err := qinfo.PsdSqrt(2, a, out, work); err != nil {
	panic(err)
}
fmt.Printf("Square root: %.6g\n", out)
```

```text
Square root: [{0.866025 0} {0 0} {0 0} {0.5 0}]
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `ShannonEntropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `func ShannonEntropy[T Float](p []T) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `[]T` | none | a list of chances, finite, not negative, without units. | The list must not be empty. They should add up to 1, but the function does not check this. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `p` is empty, has an entry that is not finite, or has a negative entry. Correct the input that the error names.
- **Example:**

```go
v, err := qinfo.ShannonEntropy([]float64{0.5, 0.25, 0.25})
if err != nil {
	panic(err)
}
fmt.Printf("Entropy: %.6g bits\n", v)
```

```text
Entropy: 1.5 bits
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `VonNeumannEntropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `func VonNeumannEntropy[T Float](d int, rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the size, from 1 to 64. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the size, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units. `work`: work space of at least `d*d` entries.

- **Result:** `(T, error)`. One real number, 0 or more, in bits.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 4)
v, err := qinfo.VonNeumannEntropy(2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Entropy: %.6g bits\n", v)
```

```text
Entropy: 1 bits
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `RenyiEntropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `func RenyiEntropy[T Float](d int, alpha T, rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the size, from 1 to 64. | Finite values only. |
  | `alpha` | `T` | none | the setting, finite and more than 0, without units. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | the density matrix, `d*d` finite complex numbers, Hermitian. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the size, from 1 to 64. `alpha`: the setting, finite and more than 0, without units. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian. `work`: work space of at least `d*d` entries.

- **Result:** `(T, error)`. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
work := make([]qinfo.Complex[float64], 4)
v, err := qinfo.RenyiEntropy(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Entropy: %.6g bits\n", v)
```

```text
Entropy: 0.678072 bits
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `RelativeEntropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `func RelativeEntropy[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the size, from 1 to 64. | `rho`, |
  | `rho` | `[]Complex[T]` | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | Finite values only. |
  | `sigma` | `[]Complex[T]` | none | work space of at least `3*d*d` entries. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 12)
v, err := qinfo.RelativeEntropy(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("Relative entropy: %.6g bits\n", v)
```

```text
Relative entropy: 0.188722 bits
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `ConditionalEntropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `func ConditionalEntropy[T Float](da, db int, rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | the sizes of the two parts, at least 1, with a product of at most 64. | Finite values only. |
  | `db` | `int` | none | the joint density matrix, finite, Hermitian and positive semidefinite. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | work space for three full tables. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `(T, error)`. One real number, in bits.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 48)
v, err := qinfo.ConditionalEntropy(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Conditional entropy: %.6g bits\n", v)
```

```text
Conditional entropy: -1 bits
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `MutualInformation`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `func MutualInformation[T Float](da, db int, rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | See the input notes below the table. | Finite values only. |
  | `db` | `int` | none | See the input notes below the table. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | See the input notes below the table. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: The same as `conditional_entropy`: `da`, `db`, `rho` and `work`.

- **Result:** `(T, error)`. One real number, 0 or more, in bits.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). the same inputs are wrong as for `conditional_entropy`. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 48)
v, err := qinfo.MutualInformation(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Mutual information: %.6g bits\n", v)
```

```text
Mutual information: 2 bits
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `HaarState`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `func HaarState[T Float](d int, normals []T, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | Finite values only. |
  | `normals` | `[]T` | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 64. `normals`: exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d` complex numbers.

- **Result:** `error`. A ket of length 1, written into `out`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. Correct the input that the error names.
- **Example:**

```go
normals := []float64{0.3, -1.2, 0.8, 0.5}
out := make([]qinfo.Complex[float64], 2)
if err := qinfo.HaarState(2, normals, out); err != nil {
	panic(err)
}
fmt.Printf("State: %.6g\n", out)
```

```text
State: [{0.192847 -0.771389} {0.514259 0.321412}]
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `HaarUnitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `func HaarUnitary[T Float](d int, normals []T, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | Finite values only. |
  | `normals` | `[]T` | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 64. `normals`: exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d*d` complex numbers.

- **Result:** `error`. A unitary table, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. Correct the input that the error names.
- **Example:**

```go
normals := []float64{0.3, -1.2, 0.8, 0.5, 1.1, -0.4, 0.9, -0.7}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.HaarUnitary(2, normals, out); err != nil {
	panic(err)
}
fmt.Printf("Unitary: %.6g\n", out)
```

```text
Unitary: [{0.176166 -0.704664} {0.315936 0.610408} {0.645942 -0.234888} {0.34787 -0.637631}]
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `PartialTranspose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `func PartialTranspose[T Float](da, db int, which Subsystem, rho, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64. | Finite values only. |
  | `db` | `int` | none | the part to flip (A or B). | Finite values only. |
  | `which` | `Subsystem` | none | the joint table, `(da*db)` squared finite complex numbers. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | room for the same number of entries. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `error`. The flipped table, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.PartialTranspose(2, 2, qinfo.SubsystemB, rho, out); err != nil {
	panic(err)
}
fmt.Printf("Entry (1,2): %.6g\n", out[6])
```

```text
Entry (1,2): {0.5 0}
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `Negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `func Negativity[T Float](da, db int, rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | the sizes of the two parts, at least 1, with `da*db` at most 64. | Finite values only. |
  | `db` | `int` | none | the joint density matrix, finite and Hermitian, without units. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | work space of at least `2*(da*db)` squared entries. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `(T, error)`. One real number, 0 or more, without units. 0 means that the test finds no entanglement.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
v, err := qinfo.Negativity(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Negativity: %.6g\n", v)
```

```text
Negativity: 0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `LogNegativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `func LogNegativity[T Float](da, db int, rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | See the input notes below the table. | Finite values only. |
  | `db` | `int` | none | See the input notes below the table. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | See the input notes below the table. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: The same as `negativity`: `da`, `db`, `rho` and `work`.

- **Result:** `(T, error)`. One real number, 0 or more, in bits.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
v, err := qinfo.LogNegativity(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("Logarithmic negativity: %.6g bits\n", v)
```

```text
Logarithmic negativity: 1 bits
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `Realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `func Realign[T Float](da, db int, rho, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. | Finite values only. |
  | `db` | `int` | none | the joint table, finite and Hermitian. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | room for `da*da*db*db` entries. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

- **Result:** `error`. The new table, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.Realign(2, 2, rho, out); err != nil {
	panic(err)
}
fmt.Printf("Entries 0, 5, 10, 15: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
```

```text
Entries 0, 5, 10, 15: 0.5 0.5 0.5 0.5
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `CcnrNorm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `func CcnrNorm[T Float](da, db int, rho, work []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `int` | none | See the input notes below the table. | Finite values only. |
  | `db` | `int` | none | See the input notes below the table. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | as for `realign`. | Finite values only. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `da`, `db`, `rho`: as for `realign`. `work`: work space of at least `da*da*db*db + 2*da` to the fourth power entries.

- **Result:** `(T, error)`. One real number, 0 or more, without units.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. Correct the input that the error names.
- **Example:**

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
v, err := qinfo.CcnrNorm(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("CCNR norm: %.6g\n", v)
```

```text
CCNR norm: 2
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `SuperoperatorFromChoi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `func SuperoperatorFromChoi[T Float](d int, choi, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 8. | Finite values only. |
  | `choi` | `[]Complex[T]` | none | `d` to the fourth power finite complex numbers. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 8. `choi`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

- **Result:** `error`. The superoperator, written into `out`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Diagonal: 1 1 1 1
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `ChoiFromSuperoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `func ChoiFromSuperoperator[T Float](d int, superop, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 8. | Finite values only. |
  | `superop` | `[]Complex[T]` | none | `d` to the fourth power finite complex numbers. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 8. `superop`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

- **Result:** `error`. The Choi matrix, written into `out`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Entries 0, 3, 12, 15: 1 1 1 1
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `TracePreservingDefect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `func TracePreservingDefect[T Float](d int, choi []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 8. | Finite values only. |
  | `choi` | `[]Complex[T]` | none | the Choi matrix, `d` to the fourth power finite complex numbers. | Finite values only. |

- **Result:** `(T, error)`. One real number, 0 or more, without units.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Trace-preserving defect: 0.000000
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `UnitalDefect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `func UnitalDefect[T Float](d int, choi []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 8. | Finite values only. |
  | `choi` | `[]Complex[T]` | none | the Choi matrix, `d` to the fourth power finite complex numbers. | Finite values only. |

- **Result:** `(T, error)`. One real number, 0 or more, without units.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Unital defect: 0.000000
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `ChoiFromKraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `func ChoiFromKraus[T Float](d int, kraus, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 8 (`d*d` at most 64). | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | the operators, each `d*d` finite complex numbers, row-major. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

- **Result:** `error`. The Choi matrix, written into `out`, row-major. It is not divided by `d`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.ChoiFromKraus(2, kraus, out); err != nil {
	panic(err)
}
fmt.Printf("Entries 0, 3, 12, 15: %.6g %.6g %.6g %.6g\n", out[0].Re, out[3].Re, out[12].Re, out[15].Re)
```

```text
Entries 0, 3, 12, 15: 1 1 1 1
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `SuperoperatorFromKraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `func SuperoperatorFromKraus[T Float](d int, kraus, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 8 (`d*d` at most 64). | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | the operators, each `d*d` finite complex numbers, row-major. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

- **Result:** `error`. The table, written into `out`, row-major. It works on a state that is stored column by column.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.SuperoperatorFromKraus(2, kraus, out); err != nil {
	panic(err)
}
fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0].Re, out[5].Re, out[10].Re, out[15].Re)
```

```text
Diagonal: 1 1 1 1
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `PtmFromKraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `func PtmFromKraus[T Float](nQubits int, kraus []Complex[T], out []T, work []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nQubits` | `int` | none | See the input notes below the table. | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | the operators, each `2^n` by `2^n` finite complex numbers. | Finite values only. |
  | `out` | `[]T` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `n_qubits`: the number of qubits, from 1 to 3. `kraus`: the operators, each `2^n` by `2^n` finite complex numbers. `out`: room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. `work`: work space of `3*d*d` entries.

- **Result:** `error`. The real table, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. Correct the input that the error names.
- **Example:**

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]float64, 16)
work := make([]qinfo.Complex[float64], 12)
if err := qinfo.PtmFromKraus(1, kraus, out, work); err != nil {
	panic(err)
}
fmt.Printf("Diagonal: %.6g %.6g %.6g %.6g\n", out[0], out[5], out[10], out[15])
```

```text
Diagonal: 1 1 1 1
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `KrausFromChoi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `func KrausFromChoi[T Float](d int, choi, out, work []Complex[T]) (int, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 8 (`d*d` at most 64). | Finite values only. |
  | `choi` | `[]Complex[T]` | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 8 (`d*d` at most 64). `choi`: the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. `out`: room for `d` to the fourth power entries. `work`: work space of twice that size.

- **Result:** `(int, error)`. The number of operators, and the operators in `out`. The operators are not unique.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Operators: 1
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `StinespringFromKraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `func StinespringFromKraus[T Float](d int, kraus, out []Complex[T]) (int, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension. | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | the operators, each `d*d` finite complex numbers. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension. `kraus`: the operators, each `d*d` finite complex numbers. `out`: room for one entry for each entry of `kraus`.

- **Result:** `(int, error)`. The number of operators, and the tall table in `out`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Rows: 2
Top block: [{0.948683 0} {0 0} {0 0} {0.316228 0}]
```

- **Method:** It places the operators one above the other in a fixed order.

### `KrausFromStinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `func KrausFromStinespring[T Float](d, n int, v, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension. | Finite values only. |
  | `n` | `int` | none | the number of operators. | Finite values only. |
  | `v` | `[]Complex[T]` | none | the tall table, `n*d` by `d`, finite. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension. `n`: the number of operators. `v`: the tall table, `n*d` by `d`, finite. `out`: room for `n*d*d` entries.

- **Result:** `error`. The `n` operators, written into `out`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
v := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.KrausFromStinespring(2, 1, v, out); err != nil {
	panic(err)
}
fmt.Printf("Operator: %.6g\n", out)
```

```text
Operator: [{1 0} {0 0} {0 0} {1 0}]
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `ComplementaryChannel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `func ComplementaryChannel[T Float](d int, kraus, rho, out, work []Complex[T]) (int, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension. | Finite values only. |
  | `kraus` | `[]Complex[T]` | none | the operators, finite. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | the state, `d*d` finite complex numbers. | Finite values only. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |
  | `work` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension. `kraus`: the operators, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `n*n` entries, with `n` the number of operators. `work`: work space of `n*d*d` entries.

- **Result:** `(int, error)`. The number of operators `n`, and the `n` by `n` table in `out`.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). an input is not valid, or `out` or `work` is too short. Correct the input that the error names.
- **Example:**

```go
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
```

```text
Environment dimension: 2
State: [{0.9 0} {0 0} {0 0} {0.1 0}]
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `DensityFromKet`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `func DensityFromKet[T Float](d int, ket, out []Complex[T]) error`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | Finite values only. |
  | `ket` | `[]Complex[T]` | none | exactly `d` finite complex numbers, without units. | Make the length 1 first if you want trace 1. |
  | `out` | `[]Complex[T]` | none | A slice that you give. The function writes its result or its work values here. | Long enough for the result. The error names the slice if it is too short. |

  Input notes: `d`: the dimension, from 1 to 64. `ket`: exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. `out`: room for `d*d` entries.

- **Result:** `error`. The density matrix, written into `out`, row-major.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. Correct the input that the error names.
- **Example:**

```go
ket := []qinfo.Complex[float64]{{Re: 0.6}, {Im: 0.8}}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.DensityFromKet(2, ket, out); err != nil {
	panic(err)
}
fmt.Printf("Density: %.6g\n", out)
```

```text
Density: [{0.36 0} {0 -0.48} {0 0.48} {0.64 0}]
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `Purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `func Purity[T Float](d int, rho []Complex[T]) (T, error)`
- **Inputs:** `T` is `float32` or `float64`. Matrices are `[]qinfo.Complex[T]` in row-major order.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | the dimension, from 1 to 64. | Finite values only. |
  | `rho` | `[]Complex[T]` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | Finite values only. |

- **Result:** `(T, error)`. One real number. For a normal state it is from 1 divided by `d` up to 1.
- **Errors:** The function returns `ErrInvalidInput` (`*InvalidInputError`) or `ErrNoValue` (`*NoValueError`). `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the input that the error names.
- **Example:**

```go
rho := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
v, err := qinfo.Purity(2, rho)
if err != nil {
	panic(err)
}
fmt.Printf("Purity: %.6g\n", v)
```

```text
Purity: 0.625
```

- **Method:** It takes the trace of `rho` times `rho`.

## Errors

A function returns an `error`, or a value and an `error`.
Use `errors.Is` with `ErrInvalidInput` or `ErrNoValue`.
Use `errors.As` with `*InvalidInputError` (`Name`, `Reason`) or `*NoValueError` (`Reason`) to read the details.
The error texts are `invalid input {name}: {reason}` and `no value: {reason}`.
An invalid-input error names the first argument that is wrong. A no-value error means that the inputs were valid but the quantity has no finite value, or an iteration did not converge.

## Number types

- `Float` is the constraint `float32 | float64`. Each function is generic in `T Float`.
- `Complex[T]` has the fields `Re` and `Im`. Matrices are slices of `Complex[T]` in row-major order.
- `Subsystem` selects the first or the second part of a pair of systems. `Pauli` is one of `PauliI`, `PauliX`, `PauliY`, `PauliZ`. `QubitChannel` names a qubit channel.
- `MaxDim` is the largest dimension that a function accepts. `Version` is the version string of the package.
- `float32` functions calculate in `float64` before they round the result.

## Accuracy

Go functions take the same steps as the Rust code. The `math` functions of Go differ from `libm` of Rust, so results can differ in the last bits. Every replayed result agrees with its reference row within the tolerance of that row.


## Release notes

The newest release is first. Go has no release in a package registry yet. These notes show what a user of Go sees.

#### Go 0.1.1

- First Go release.
- All 54 functions of the Rust crate, as listed in docs/go.md: Bloch and Gell-Mann vectors, channels and Kraus operators, composite systems, entropies, distances, concurrence, partial transpose, negativity, realignment, channel representations, Hermitian eigen solver and Haar samples.
- Each release is the git tag `go/v0.1.1`.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- The Go code follows the steps of the Rust code. The tests replay the reference rows and hold each result within the tolerance of its row.
- More about the port: [docs/go.md](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/go.md) and https://pkg.go.dev/ricemath.com/qinfo.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
