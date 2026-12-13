# qinfo, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/qinfo.svg)](https://pkg.go.dev/ricemath.com/qinfo)

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

This page is for the Go package `qinfo`. It has 54 functions. All of them work with `float32` and `float64`. The package uses only the Go standard library. It needs no cgo and no other module.

## Install

The Go package is not released yet. `go get` does not work for it today. Build it from a checkout of the repository.

- You need Go 1.24 or later.
- The package works on every platform that Go supports. It needs no C compiler.

Get the code and run its tests:

```sh
git clone https://github.com/ricemath/ricemath-qinfo
cd ricemath-qinfo/go
go test ./...
```

To use the package in your own module, point your module at the checkout. Run this in the folder of your own module:

```sh
go mod edit -require ricemath.com/qinfo@v0.0.0 -replace ricemath.com/qinfo=/path/to/ricemath-qinfo/go
```

Import the package in your code:

```go
import qinfo "ricemath.com/qinfo"
```

## Quick start

This program gets a result. It calculates the Bloch vector of a qubit. The Bloch vector is three real numbers that show the state of one qubit as a point in a ball.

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

This program shows an error. The dimension 0 is not valid, so the function gives an error value. The program tests it with `errors.Is` and `errors.As`.

```go
package main

import (
	"errors"
	"fmt"

	qinfo "ricemath.com/qinfo"
)

func main() {
	err := qinfo.HermitianEigenvalues[float64](0, nil, nil, nil)
	fmt.Printf("Invalid input: %t\n", errors.Is(err, qinfo.ErrInvalidInput))
	var detail *qinfo.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
}
```

```text
Invalid input: true
Argument: d; reason: must be in 1 ..= MAX_DIM
Error: invalid input d: must be in 1 ..= MAX_DIM
```

## Words to know

- **Quantum system:** a very small object, such as an atom, that follows the rules of quantum physics.
- **Qubit:** the smallest quantum system. It is the quantum form of a bit and has two basic states.
- **State:** the full description of a system at one moment.
- **Ket:** a list of complex numbers that describes a pure state.
- **Pure state:** a state that you know exactly. A state that you know only in part is a mixed state.
- **Density matrix:** a square table of complex numbers that describes any state, pure or mixed.
- **Complex number:** a number with two parts, a real part and an imaginary part.
- **Row-major:** a way to store a table in one list. The list holds the first row, then the second row, and so on.
- **Dimension:** the size of one side of a state table. One qubit has dimension 2. Two qubits have dimension 4.
- **MAX_DIM:** the largest dimension that the library accepts. It is 64.
- **Hermitian:** a table that is equal to its own conjugate transpose. All density matrices are Hermitian.
- **Positive semidefinite:** a Hermitian table with no negative eigenvalue. All density matrices have this property.
- **Trace:** the sum of the numbers on the main diagonal of a table. A density matrix has trace 1.
- **Eigenvalue:** a number that a table gives when it acts on one of its special directions. The special direction is the eigenvector.
- **Cutoff:** a very small limit. An eigenvalue that is smaller than the cutoff counts as zero. This hides rounding errors.
- **Pauli matrices:** the four basic 2 by 2 tables I, X, Y and Z. A Pauli string is a list of them, one for each qubit.
- **Bloch vector:** three real numbers that show the state of one qubit as a point in a ball.
- **Subsystem:** one part of a system that has two or more parts. The parts are called A and B.
- **Channel:** a process that changes a state. Noise is one kind of channel.
- **Kraus operators:** a list of small tables that together describe a channel.
- **Choi matrix:** one big table that holds a whole channel.
- **Superoperator:** a table that turns the density matrix of the input into the density matrix of the output.
- **Pauli transfer matrix:** a table of real numbers that shows what a channel does to the Pauli matrices.
- **Entanglement:** a link between two parts of a system. It is stronger than any link that ordinary physics can make.
- **Entropy:** a number that measures how mixed or how uncertain a state is. Here it is counted in bits.
- **Fidelity:** a number that says how much two states look alike. 1 means they are equal.
- **Haar random:** random in the fairest way. No state or basis is more likely than another.
- **Work space:** an empty list that you give to a function. The function uses it for its own steps.
- **f32 and f64:** two sizes of decimal number. f64 is more exact than f32.

## Functions

Each function has its own section below. The first column of this table links to it.

| Function | Use |
| --- | --- |
| [`BlochVector`](#blochvector) | Tells you where the state of one qubit sits in the Bloch ball |
| [`DensityFromBloch`](#densityfrombloch) | Builds the density matrix of one qubit from its three Bloch numbers |
| [`PauliExpectation`](#pauliexpectation) | Tells you the average result of a Pauli measurement on a state |
| [`GellMannVector`](#gellmannvector) | Tells you the coordinates of a state that has more than two levels |
| [`DensityFromGellMann`](#densityfromgellmann) | Builds a density matrix back from the coordinates of `gell_mann_vector` |
| [`QubitChannelKraus`](#qubitchannelkraus) | Gives you the Kraus operators of a common kind of noise on one qubit |
| [`PauliChannelKraus`](#paulichannelkraus) | Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose |
| [`GeneralizedAmplitudeDampingKraus`](#generalizedamplitudedampingkraus) | Gives you the Kraus operators of a qubit that loses energy to a warm surrounding |
| [`ApplyKraus`](#applykraus) | Applies a channel to a state and gives you the new state |
| [`Depolarize`](#depolarize) | Mixes a state with pure noise |
| [`ProcessFidelity`](#processfidelity) | Tells you how close a noisy channel is to the gate that you wanted |
| [`AverageGateFidelity`](#averagegatefidelity) | Tells you how well a channel acts on an average input, compared with the gate that you wanted |
| [`Kron`](#kron) | Joins two systems into one bigger system |
| [`PartialTrace`](#partialtrace) | Cuts one part away from a two-part system and keeps the other |
| [`PartialTraceMulti`](#partialtracemulti) | Cuts away any set of parts from a system that has many parts |
| [`PermuteSubsystems`](#permutesubsystems) | Changes the order of the parts of a system |
| [`Concurrence`](#concurrence) | Tells you how strongly two qubits are linked |
| [`EntanglementOfFormation`](#entanglementofformation) | Tells you how many bits of entanglement two qubits hold |
| [`ConcurrencePure`](#concurrencepure) | Tells you how strongly two qubits are linked when you know their pure state exactly |
| [`IConcurrence`](#iconcurrence) | Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit |
| [`PartialTranspose`](#partialtranspose) | Flips one part of a two-part state and keeps the other |
| [`Negativity`](#negativity) | Tells you how entangled two parts are, for parts of any size |
| [`LogNegativity`](#lognegativity) | Tells you the entanglement of two parts as a number of bits |
| [`Realign`](#realign) | Rearranges the entries of a two-part state into a new table |
| [`CcnrNorm`](#ccnrnorm) | Gives you a number that can show that a state is entangled |
| [`Fidelity`](#fidelity) | Tells you how much two states look alike |
| [`TraceDistance`](#tracedistance) | Tells you how well an observer can tell two states apart |
| [`BuresDistance`](#buresdistance) | Tells you how far apart two states are, as a true distance that comes from the fidelity |
| [`HilbertSchmidtDistance`](#hilbertschmidtdistance) | Tells you how far apart two tables are, entry by entry |
| [`JensenShannonDivergence`](#jensenshannondivergence) | Tells you how different two states are, on a scale from 0 to 1 bit |
| [`HermitianEigenvalues`](#hermitianeigenvalues) | Gives you the eigenvalues of a Hermitian table, from small to large |
| [`HermitianEigen`](#hermitianeigen) | Gives you the eigenvalues and the eigenvectors of a Hermitian table |
| [`PsdSqrt`](#psdsqrt) | Gives you the square root of a table that has no negative eigenvalue |
| [`ShannonEntropy`](#shannonentropy) | Tells you how uncertain a set of chances is |
| [`VonNeumannEntropy`](#vonneumannentropy) | Tells you how mixed a quantum state is |
| [`RenyiEntropy`](#renyientropy) | Tells you how mixed a state is, with a setting that you choose |
| [`RelativeEntropy`](#relativeentropy) | Tells you how bad it is to take one state for another |
| [`ConditionalEntropy`](#conditionalentropy) | Tells you how much uncertainty is left in part A when you know part B |
| [`MutualInformation`](#mutualinformation) | Tells you how much part A and part B know about each other |
| [`HaarState`](#haarstate) | Turns random numbers into a random pure state of a system |
| [`HaarUnitary`](#haarunitary) | Turns random numbers into a random rotation of a system |
| [`ChoiFromKraus`](#choifromkraus) | Turns the Kraus operators of a channel into one big table, the Choi matrix |
| [`SuperoperatorFromKraus`](#superoperatorfromkraus) | Turns the Kraus operators of a channel into a table that you can multiply by a state |
| [`PtmFromKraus`](#ptmfromkraus) | Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix |
| [`KrausFromChoi`](#krausfromchoi) | Turns the Choi matrix of a channel back into Kraus operators |
| [`SuperoperatorFromChoi`](#superoperatorfromchoi) | Changes the Choi matrix of a channel into its superoperator |
| [`ChoiFromSuperoperator`](#choifromsuperoperator) | Changes the superoperator of a channel into its Choi matrix |
| [`TracePreservingDefect`](#tracepreservingdefect) | Tells you how far a channel is from keeping the total chance equal to 1 |
| [`UnitalDefect`](#unitaldefect) | Tells you how far a channel is from keeping the fully mixed state unchanged |
| [`StinespringFromKraus`](#stinespringfromkraus) | Packs the Kraus operators of a channel into one tall table |
| [`KrausFromStinespring`](#krausfromstinespring) | Takes the Kraus operators back out of the tall table of `stinespring_from_kraus` |
| [`ComplementaryChannel`](#complementarychannel) | Tells you what the surroundings of a system learn when a channel acts on it |
| [`DensityFromKet`](#densityfromket) | Turns the list of numbers of a pure state into its density matrix |
| [`Purity`](#purity) | Tells you how pure a state is |

All functions are generic over the type parameter `T`. `T` is `float32` or `float64`. A matrix is a slice of `qinfo.Complex[T]` in row-major order. Go does not allocate for you: you give each function the output slices and the work space that it needs.

### `BlochVector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `func BlochVector[T Float](rho []Complex[T]) ([3]T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `[]Complex[T]` | none | the density matrix of one qubit, 4 complex numbers, row-major, without units | All numbers must be finite. The table must be Hermitian. |

- **Result:** `([3]T, error)`. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
r, err := qinfo.BlochVector(rho)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
```

```text
1 0 0
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `DensityFromBloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `func DensityFromBloch[T Float](r [3]T, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `[3]T` | none | three finite real numbers (x, y, z), without units | A normal state has a length of at most 1, but the function does not check this. |
| `out` | `[]Complex[T]` | none | room for at least 4 complex numbers | See the meaning. |

- **Result:** `error`. The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: a number of `r` is not finite, or `out` has fewer than 4 entries. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
r := [3]float64{0, 0, 1}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.DensityFromBloch(r, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 0
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `PauliExpectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `func PauliExpectation[T Float](paulis []Pauli, rho []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `paulis` | `[]Pauli` | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit | The first letter acts on the first qubit. |
| `rho` | `[]Complex[T]` | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units | See the meaning. |

- **Result:** `(T, error)`. One real number, without units. For a normal state it is between -1 and 1.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}}
x, err := qinfo.PauliExpectation([]qinfo.Pauli{qinfo.PauliX}, rho)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", x)
```

```text
1
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `GellMannVector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `func GellMannVector[T Float](d int, rho []Complex[T], out []T) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 2 to 64 | See the meaning. |
| `rho` | `[]Complex[T]` | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units | See the meaning. |
| `out` | `[]T` | none | room for `d*d-1` real numbers | See the meaning. |

- **Result:** `error`. `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
out := make([]float64, 3)
if err := qinfo.GellMannVector(2, rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g %.6g\n", out[0], out[1], out[2])
```

```text
0 0 1
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `DensityFromGellMann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `func DensityFromGellMann[T Float](d int, r []T, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 2 to 64 | See the meaning. |
| `r` | `[]T` | none | `d*d-1` finite real numbers, without units | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | See the meaning. |

- **Result:** `error`. The density matrix with trace 1, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
r := []float64{0, 0, 1}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.DensityFromGellMann(2, r, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 0
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `QubitChannelKraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `func QubitChannelKraus[T Float](channel QubitChannel, p T, out []Complex[T]) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `channel` | `QubitChannel` | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping) | See the meaning. |
| `p` | `T` | none | the strength of the noise, without units, from 0 to 1 | See the meaning. |
| `out` | `[]Complex[T]` | none | room for at least 16 complex numbers | See the meaning. |

- **Result:** `(int, error)`. The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
out := make([]qinfo.Complex[float64], 16)
n, err := qinfo.QubitChannelKraus(qinfo.QubitChannelBitFlip, 0.25, out)
if err != nil {
	panic(err)
}
fmt.Printf("%d operators; first entry %.6g\n", n, out[0].Re)
```

```text
2 operators; first entry 0.866025
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `PauliChannelKraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `func PauliChannelKraus[T Float](px, py, pz T, out []Complex[T]) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `px` | `T` | none | `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1 | Their sum must not be more than 1. `out`: room for 16 complex numbers. |
| `py` | `T` | none | `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1 | Their sum must not be more than 1. `out`: room for 16 complex numbers. |
| `pz` | `T` | none | the chances of X, Y and Z errors, without units, each from 0 to 1 | Their sum must not be more than 1. |
| `out` | `[]Complex[T]` | none | room for 16 complex numbers | See the meaning. |

- **Result:** `(int, error)`. The number of operators (4). They are written into `out`, each as 4 numbers.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
out := make([]qinfo.Complex[float64], 16)
n, err := qinfo.PauliChannelKraus(0.1, 0.2, 0.3, out)
if err != nil {
	panic(err)
}
fmt.Printf("%d operators; first entry %.6g\n", n, out[0].Re)
```

```text
4 operators; first entry 0.632456
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `GeneralizedAmplitudeDampingKraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `func GeneralizedAmplitudeDampingKraus[T Float](gamma, p T, out []Complex[T]) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | `T` | none | the damping, without units, from 0 to 1 | See the meaning. |
| `p` | `T` | none | the share of the first level in the final state, without units, from 0 to 1 | See the meaning. |
| `out` | `[]Complex[T]` | none | room for 16 complex numbers | See the meaning. |

- **Result:** `(int, error)`. The number of operators (4). They are written into `out`, each as 4 numbers.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
out := make([]qinfo.Complex[float64], 16)
n, err := qinfo.GeneralizedAmplitudeDampingKraus(0.3, 0.5, out)
if err != nil {
	panic(err)
}
fmt.Printf("%d operators; first entry %.6g\n", n, out[0].Re)
```

```text
4 operators; first entry 0.707107
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `ApplyKraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `func ApplyKraus[T Float](d int, kraus, rho, out, work []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | See the meaning. |
| `kraus` | `[]Complex[T]` | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite | See the meaning. |
| `rho` | `[]Complex[T]` | none | the state, `d*d` finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d*d` entries | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `d*d` entries | See the meaning. |

- **Result:** `error`. The new table, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
out := make([]qinfo.Complex[float64], 4)
work := make([]qinfo.Complex[float64], 16)
if err := qinfo.ApplyKraus(2, kraus, rho, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 0
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `Depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `func Depolarize[T Float](d int, p T, rho, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | See the meaning. |
| `p` | `T` | none | the share of noise, without units, from 0 to 1 | 0 keeps the state and 1 gives the fully mixed state. |
| `rho` | `[]Complex[T]` | none | the state, `d*d` finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d*d` entries | See the meaning. |

- **Result:** `error`. The new table, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.Depolarize(2, 0.5, rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
0.75 0.25
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `ProcessFidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `func ProcessFidelity[T Float](d int, kraus, target []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | See the meaning. |
| `kraus` | `[]Complex[T]` | none | the operators of the channel, `d` times `d` blocks, finite | See the meaning. |
| `target` | `[]Complex[T]` | none | the table of the wanted gate, `d*d` finite complex numbers | See the meaning. |

- **Result:** `(T, error)`. One real number, without units. 1 means the channel is the gate.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
target := kraus
f, err := qinfo.ProcessFidelity(2, kraus, target)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", f)
```

```text
1
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `AverageGateFidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `func AverageGateFidelity[T Float](d int, kraus, target []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | The same as `process_fidelity`: `d`, `kraus` and `target` | See the meaning. |
| `kraus` | `[]Complex[T]` | none | The same as `process_fidelity`: `d`, `kraus` and `target` | See the meaning. |
| `target` | `[]Complex[T]` | none | The same as `process_fidelity`: `d`, `kraus` and `target` | See the meaning. |

- **Result:** `(T, error)`. One real number, without units. 1 means a perfect gate.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: the same inputs are wrong as for `process_fidelity`. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
target := kraus
f, err := qinfo.AverageGateFidelity(2, kraus, target)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", f)
```

```text
1
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `Kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `func Kron[T Float](da int, a []Complex[T], db int, b, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64 | A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries. |
| `a` | `[]Complex[T]` | none | `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64 | A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries. |
| `db` | `int` | none | the sizes of the two tables, at least 1, with `da*db` at most 64 | A qubit has size 2. `a`, |
| `b` | `[]Complex[T]` | none | the two tables, row-major, finite | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `(da*db)` squared entries | See the meaning. |

- **Result:** `error`. The joint table, written into `out`, row-major. The first system is the most significant.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.Kron(2, rho, 2, rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[15].Re)
```

```text
1 0
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `PartialTrace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `func PartialTrace[T Float](da, db int, keep Subsystem, rho, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64 | `keep`: the part to keep (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the kept table. |
| `db` | `int` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64 | See the meaning. |
| `keep` | `Subsystem` | none | the part to keep (A or B) | See the meaning. |
| `rho` | `[]Complex[T]` | none | the joint table, `(da*db)` squared finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for the kept table | See the meaning. |

- **Result:** `error`. The table of the kept part, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.PartialTrace(2, 2, qinfo.SubsystemA, rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
0.5 0.5
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `PartialTraceMulti`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `func PartialTraceMulti[T Float](dims []int, keep []bool, rho, out []Complex[T]) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dims` | `[]int` | none | the size of each part, each at least 1, with a product of at most 64 | See the meaning. |
| `keep` | `[]bool` | none | one yes or no for each part | See the meaning. |
| `rho` | `[]Complex[T]` | none | the joint table, finite | See the meaning. |
| `out` | `[]Complex[T]` | none | room for the kept table | See the meaning. |

- **Result:** `(int, error)`. The size of the kept table, and the table itself in `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 16)
n, err := qinfo.PartialTraceMulti([]int{2, 2}, []bool{true, false}, rho, out)
if err != nil {
	panic(err)
}
fmt.Printf("%d %.6g %.6g\n", n, out[0].Re, out[3].Re)
```

```text
2 0.5 0.5
```

- **Method:** It sums over the parts that you drop.

### `PermuteSubsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `func PermuteSubsystems[T Float](dims, perm []int, rho, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dims` | `[]int` | none | the size of each part, each at least 1, with a product of at most 64 | See the meaning. |
| `perm` | `[]int` | none | the new order | Output part `s` is input part `perm[s]`. |
| `rho` | `[]Complex[T]` | none | the table, finite | See the meaning. |
| `out` | `[]Complex[T]` | none | room for the table | See the meaning. |

- **Result:** `error`. The reordered table, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.PermuteSubsystems([]int{2, 2}, []int{1, 0}, rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[15].Re)
```

```text
0.5 0.5
```

- **Method:** It moves each entry to the place that the new order gives.

### `Concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `func Concurrence[T Float](rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `[]Complex[T]` | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least 64 entries | See the meaning. |

- **Result:** `(T, error)`. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
c, err := qinfo.Concurrence(rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
```

```text
1
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `EntanglementOfFormation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `func EntanglementOfFormation[T Float](rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `[]Complex[T]` | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least 64 entries | See the meaning. |

- **Result:** `(T, error)`. One real number from 0 to 1, in bits.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
e, err := qinfo.EntanglementOfFormation(rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", e)
```

```text
1
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `ConcurrencePure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `func ConcurrencePure[T Float](psi []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `psi` | `[]Complex[T]` | none | the ket of two qubits, 4 finite complex numbers | They need not be normal. |

- **Result:** `(T, error)`. One real number from 0 to 1.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `psi` does not have 4 entries, has an entry that is not finite, or has length zero. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
c, err := qinfo.ConcurrencePure(psi)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
```

```text
1
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `IConcurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `func IConcurrence[T Float](da, db int, psi []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`: the sizes of the two parts, at least 1 | `psi`: the ket, `da*db` finite complex numbers. |
| `db` | `int` | none | the sizes of the two parts, at least 1 | See the meaning. |
| `psi` | `[]Complex[T]` | none | the ket, `da*db` finite complex numbers | See the meaning. |

- **Result:** `(T, error)`. One real number, without units.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
psi := []qinfo.Complex[float64]{{Re: 0.7071067811865476}, {}, {}, {Re: 0.7071067811865476}}
c, err := qinfo.IConcurrence(2, 2, psi)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
```

```text
1
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `PartialTranspose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `func PartialTranspose[T Float](da, db int, which Subsystem, rho, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64 | `which`: the part to flip (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the same number of entries. |
| `db` | `int` | none | the sizes of part A and part B, at least 1, with `da*db` at most 64 | See the meaning. |
| `which` | `Subsystem` | none | the part to flip (A or B) | See the meaning. |
| `rho` | `[]Complex[T]` | none | the joint table, `(da*db)` squared finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for the same number of entries | See the meaning. |

- **Result:** `error`. The flipped table, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.PartialTranspose(2, 2, qinfo.SubsystemB, rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
```

```text
0.5 0
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `Negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `func Negativity[T Float](da, db int, rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64 | `rho`: the joint density matrix, finite and Hermitian, without units. `work`: work space of at least `2*(da*db)` squared entries. |
| `db` | `int` | none | the sizes of the two parts, at least 1, with `da*db` at most 64 | See the meaning. |
| `rho` | `[]Complex[T]` | none | the joint density matrix, finite and Hermitian, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `2*(da*db)` squared entries | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, without units. 0 means that the test finds no entanglement.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
n, err := qinfo.Negativity(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", n)
```

```text
0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `LogNegativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `func LogNegativity[T Float](da, db int, rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | The same as `negativity`: `da`, `db`, `rho` and `work` | See the meaning. |
| `db` | `int` | none | The same as `negativity`: `da`, `db`, `rho` and `work` | See the meaning. |
| `rho` | `[]Complex[T]` | none | The same as `negativity`: `da`, `db`, `rho` and `work` | See the meaning. |
| `work` | `[]Complex[T]` | none | The same as `negativity`: `da`, `db`, `rho` and `work` | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
n, err := qinfo.LogNegativity(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", n)
```

```text
1
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `Realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `func Realign[T Float](da, db int, rho, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64 | `rho`: the joint table, finite and Hermitian. `out`: room for `da*da*db*db` entries. |
| `db` | `int` | none | the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64 | See the meaning. |
| `rho` | `[]Complex[T]` | none | the joint table, finite and Hermitian | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `da*da*db*db` entries | See the meaning. |

- **Result:** `error`. The new table, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.Realign(2, 2, rho, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
```

```text
0.5 0.5
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `CcnrNorm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `func CcnrNorm[T Float](da, db int, rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`, `rho`: as for `realign` | `work`: work space of at least `da*da*db*db + 2*da` to the fourth power entries. |
| `db` | `int` | none | `da`, `db`, `rho`: as for `realign` | `work`: work space of at least `da*da*db*db + 2*da` to the fourth power entries. |
| `rho` | `[]Complex[T]` | none | as for `realign` | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `da*da*db*db + 2*da` to the fourth power entries | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, without units.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 64)
n, err := qinfo.CcnrNorm(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", n)
```

```text
2
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `Fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `func Fidelity[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | `rho`, |
| `rho` | `[]Complex[T]` | none | `d`: the dimension, from 1 to 64 | `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries. |
| `sigma` | `[]Complex[T]` | none | two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `4*d*d` entries | See the meaning. |

- **Result:** `(T, error)`. One real number from 0 to 1. 1 means that the states are equal.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 64)
f, err := qinfo.Fidelity(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", f)
```

```text
0.5
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `TraceDistance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `func TraceDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | `rho`, |
| `rho` | `[]Complex[T]` | none | `d`: the dimension, from 1 to 64 | `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. `work`: work space of at least `2*d*d` entries. |
| `sigma` | `[]Complex[T]` | none | two Hermitian tables, `d*d` finite complex numbers each, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `2*d*d` entries | See the meaning. |

- **Result:** `(T, error)`. One real number from 0 to 1 for states. 0 means that the states are equal.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 64)
t, err := qinfo.TraceDistance(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", t)
```

```text
0.5
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `BuresDistance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `func BuresDistance[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | `rho`, |
| `rho` | `[]Complex[T]` | none | `d`: the dimension, from 1 to 64 | `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries. |
| `sigma` | `[]Complex[T]` | none | two density matrices, finite, Hermitian and positive semidefinite, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `4*d*d` entries | See the meaning. |

- **Result:** `(T, error)`. One real number from 0 to the square root of 2. 0 means that the states are equal.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 64)
b, err := qinfo.BuresDistance(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", b)
```

```text
0.765367
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `HilbertSchmidtDistance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `func HilbertSchmidtDistance[T Float](d int, rho, sigma []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | `rho`, |
| `rho` | `[]Complex[T]` | none | `d`: the dimension, from 1 to 64 | `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. |
| `sigma` | `[]Complex[T]` | none | two Hermitian tables, `d*d` finite complex numbers each, without units | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more. 0 means that the tables are equal.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
h, err := qinfo.HilbertSchmidtDistance(2, rho, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", h)
```

```text
0.707107
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `JensenShannonDivergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `func JensenShannonDivergence[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | `rho`, |
| `rho` | `[]Complex[T]` | none | `d`: the dimension, from 1 to 64 | `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `2*d*d` entries. |
| `sigma` | `[]Complex[T]` | none | two density matrices, finite, Hermitian and positive semidefinite, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `2*d*d` entries | See the meaning. |

- **Result:** `(T, error)`. One real number from 0 to 1, in bits.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 64)
j, err := qinfo.JensenShannonDivergence(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", j)
```

```text
0.311278
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `HermitianEigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `func HermitianEigenvalues[T Float](d int, a []Complex[T], values []T, work []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the size, from 1 to 64 | See the meaning. |
| `a` | `[]Complex[T]` | none | the Hermitian table, `d*d` finite complex numbers, row-major | See the meaning. |
| `values` | `[]T` | none | room for `d` real numbers | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `d*d` entries | See the meaning. |

- **Result:** `error`. The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
a := []qinfo.Complex[float64]{{Re: 2}, {}, {}, {Re: 1}}
values := make([]float64, 2)
work := make([]qinfo.Complex[float64], 16)
if err := qinfo.HermitianEigenvalues(2, a, values, work); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", values[0], values[1])
```

```text
1 2
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `HermitianEigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `func HermitianEigen[T Float](d int, a []Complex[T], values []T, vectors, work []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the size, from 1 to 64 | See the meaning. |
| `a` | `[]Complex[T]` | none | the Hermitian table, `d*d` finite complex numbers | See the meaning. |
| `values` | `[]T` | none | room for `d` real numbers | See the meaning. |
| `vectors` | `[]Complex[T]` | none | room for `d*d` entries | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `d*d` entries | See the meaning. |

- **Result:** `error`. The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
a := []qinfo.Complex[float64]{{Re: 2}, {}, {}, {Re: 1}}
values := make([]float64, 2)
vectors := make([]qinfo.Complex[float64], 4)
work := make([]qinfo.Complex[float64], 16)
if err := qinfo.HermitianEigen(2, a, values, vectors, work); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", values[0], values[1])
```

```text
1 2
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `PsdSqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `func PsdSqrt[T Float](d int, a, out, work []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the size, from 1 to 64 | See the meaning. |
| `a` | `[]Complex[T]` | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d*d` entries | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `2*d*d` entries | See the meaning. |

- **Result:** `error`. The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
a := []qinfo.Complex[float64]{{Re: 4}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 4)
work := make([]qinfo.Complex[float64], 16)
if err := qinfo.PsdSqrt(2, a, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
2 1
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `ShannonEntropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `func ShannonEntropy[T Float](p []T) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `[]T` | none | a list of chances, finite, not negative, without units | The list must not be empty. They should add up to 1, but the function does not check this. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `p` is empty, has an entry that is not finite, or has a negative entry. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
p := []float64{0.5, 0.5}
h, err := qinfo.ShannonEntropy(p)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g bits\n", h)
```

```text
1 bits
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `VonNeumannEntropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `func VonNeumannEntropy[T Float](d int, rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the size, from 1 to 64 | See the meaning. |
| `rho` | `[]Complex[T]` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `d*d` entries | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 64)
s, err := qinfo.VonNeumannEntropy(2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g bits\n", s)
```

```text
1 bits
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `RenyiEntropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `func RenyiEntropy[T Float](d int, alpha T, rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the size, from 1 to 64 | See the meaning. |
| `alpha` | `T` | none | the setting, finite and more than 0, without units | See the meaning. |
| `rho` | `[]Complex[T]` | none | the density matrix, `d*d` finite complex numbers, Hermitian | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `d*d` entries | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
work := make([]qinfo.Complex[float64], 64)
s, err := qinfo.RenyiEntropy(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g bits\n", s)
```

```text
1 bits
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `RelativeEntropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `func RelativeEntropy[T Float](d int, rho, sigma, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the size, from 1 to 64 | `rho`, |
| `rho` | `[]Complex[T]` | none | `d`: the size, from 1 to 64 | `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units. `work`: work space of at least `3*d*d` entries. |
| `sigma` | `[]Complex[T]` | none | two density matrices, `d*d` finite complex numbers each, Hermitian, without units | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of at least `3*d*d` entries | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
sigma := []qinfo.Complex[float64]{{Re: 0.75}, {}, {}, {Re: 0.25}}
work := make([]qinfo.Complex[float64], 64)
s, err := qinfo.RelativeEntropy(2, rho, sigma, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g bits\n", s)
```

```text
0.415037 bits
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `ConditionalEntropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `func ConditionalEntropy[T Float](da, db int, rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | `da`, `db`: the sizes of the two parts, at least 1, with a product of at most 64 | `rho`: the joint density matrix, finite, Hermitian and positive semidefinite. `work`: work space for three full tables. |
| `db` | `int` | none | the sizes of the two parts, at least 1, with a product of at most 64 | See the meaning. |
| `rho` | `[]Complex[T]` | none | the joint density matrix, finite, Hermitian and positive semidefinite | See the meaning. |
| `work` | `[]Complex[T]` | none | work space for three full tables | See the meaning. |

- **Result:** `(T, error)`. One real number, in bits.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 128)
s, err := qinfo.ConditionalEntropy(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g bits\n", s)
```

```text
-1 bits
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `MutualInformation`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `func MutualInformation[T Float](da, db int, rho, work []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | `int` | none | The same as `conditional_entropy`: `da`, `db`, `rho` and `work` | See the meaning. |
| `db` | `int` | none | The same as `conditional_entropy`: `da`, `db`, `rho` and `work` | See the meaning. |
| `rho` | `[]Complex[T]` | none | The same as `conditional_entropy`: `da`, `db`, `rho` and `work` | See the meaning. |
| `work` | `[]Complex[T]` | none | The same as `conditional_entropy`: `da`, `db`, `rho` and `work` | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, in bits.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: the same inputs are wrong as for `conditional_entropy`. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := make([]qinfo.Complex[float64], 16)
rho[0].Re, rho[3].Re, rho[12].Re, rho[15].Re = 0.5, 0.5, 0.5, 0.5
work := make([]qinfo.Complex[float64], 128)
s, err := qinfo.MutualInformation(2, 2, rho, work)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g bits\n", s)
```

```text
2 bits
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `HaarState`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `func HaarState[T Float](d int, normals []T, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | See the meaning. |
| `normals` | `[]T` | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d` complex numbers | See the meaning. |

- **Result:** `error`. A ket of length 1, written into `out`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
normals := []float64{1, 0, 0, 0}
out := make([]qinfo.Complex[float64], 2)
if err := qinfo.HaarState(2, normals, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[1].Re)
```

```text
1 0
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `HaarUnitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `func HaarUnitary[T Float](d int, normals []T, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | See the meaning. |
| `normals` | `[]T` | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d*d` complex numbers | See the meaning. |

- **Result:** `error`. A unitary table, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
normals := []float64{1, 0, 0, 0, 0, 0, 1, 0}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.HaarUnitary(2, normals, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 1
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `ChoiFromKraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `func ChoiFromKraus[T Float](d int, kraus, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 8 (`d*d` at most 64) | See the meaning. |
| `kraus` | `[]Complex[T]` | none | the operators, each `d*d` finite complex numbers, row-major | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d` to the fourth power entries | See the meaning. |

- **Result:** `error`. The Choi matrix, written into `out`, row-major. It is not divided by `d`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.ChoiFromKraus(2, kraus, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 1
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `SuperoperatorFromKraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `func SuperoperatorFromKraus[T Float](d int, kraus, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 8 (`d*d` at most 64) | See the meaning. |
| `kraus` | `[]Complex[T]` | none | the operators, each `d*d` finite complex numbers, row-major | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d` to the fourth power entries | See the meaning. |

- **Result:** `error`. The table, written into `out`, row-major. It works on a state that is stored column by column.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.SuperoperatorFromKraus(2, kraus, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
```

```text
1 1
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `PtmFromKraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `func PtmFromKraus[T Float](nQubits int, kraus []Complex[T], out []T, work []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nQubits` | `int` | none | the number of qubits, from 1 to 3 | See the meaning. |
| `kraus` | `[]Complex[T]` | none | the operators, each `2^n` by `2^n` finite complex numbers | See the meaning. |
| `out` | `[]T` | none | room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits` | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of `3*d*d` entries | See the meaning. |

- **Result:** `error`. The real table, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]float64, 16)
work := make([]qinfo.Complex[float64], 16)
if err := qinfo.PtmFromKraus(1, kraus, out, work); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0], out[3])
```

```text
1 0
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `KrausFromChoi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `func KrausFromChoi[T Float](d int, choi, out, work []Complex[T]) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 8 (`d*d` at most 64) | See the meaning. |
| `choi` | `[]Complex[T]` | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `d` to the fourth power entries | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of twice that size | See the meaning. |

- **Result:** `(int, error)`. The number of operators, and the operators in `out`. The operators are not unique.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. Correct the argument that `invalid.Name` names. A second error, `qinfo.ErrNoValue`, means that the inputs are valid but the calculation has no value (for example, the eigenvalue steps did not converge). Read `*qinfo.NoValueError` for the reason.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
choi := make([]qinfo.Complex[float64], 16)
if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
	panic(err)
}
out := make([]qinfo.Complex[float64], 16)
work := make([]qinfo.Complex[float64], 64)
n, err := qinfo.KrausFromChoi(2, choi, out, work)
if err != nil {
	panic(err)
}
fmt.Printf("%d operator\n", n)
```

```text
1 operator
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `SuperoperatorFromChoi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `func SuperoperatorFromChoi[T Float](d int, choi, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 8 | See the meaning. |
| `choi` | `[]Complex[T]` | none | `d` to the fourth power finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for the same number of entries | See the meaning. |

- **Result:** `error`. The superoperator, written into `out`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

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
fmt.Printf("%.6g %.6g\n", out[0].Re, out[5].Re)
```

```text
1 1
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `ChoiFromSuperoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `func ChoiFromSuperoperator[T Float](d int, superop, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 8 | See the meaning. |
| `superop` | `[]Complex[T]` | none | `d` to the fourth power finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for the same number of entries | See the meaning. |

- **Result:** `error`. The Choi matrix, written into `out`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
superop := make([]qinfo.Complex[float64], 16)
if err := qinfo.SuperoperatorFromKraus(2, kraus, superop); err != nil {
	panic(err)
}
out := make([]qinfo.Complex[float64], 16)
if err := qinfo.ChoiFromSuperoperator(2, superop, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 1
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `TracePreservingDefect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `func TracePreservingDefect[T Float](d int, choi []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 8 | See the meaning. |
| `choi` | `[]Complex[T]` | none | the Choi matrix, `d` to the fourth power finite complex numbers | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, without units.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
choi := make([]qinfo.Complex[float64], 16)
if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
	panic(err)
}
x, err := qinfo.TracePreservingDefect(2, choi)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", x)
```

```text
0
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `UnitalDefect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `func UnitalDefect[T Float](d int, choi []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 8 | See the meaning. |
| `choi` | `[]Complex[T]` | none | the Choi matrix, `d` to the fourth power finite complex numbers | See the meaning. |

- **Result:** `(T, error)`. One real number, 0 or more, without units.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
choi := make([]qinfo.Complex[float64], 16)
if err := qinfo.ChoiFromKraus(2, kraus, choi); err != nil {
	panic(err)
}
x, err := qinfo.UnitalDefect(2, choi)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", x)
```

```text
0
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `StinespringFromKraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `func StinespringFromKraus[T Float](d int, kraus, out []Complex[T]) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension | See the meaning. |
| `kraus` | `[]Complex[T]` | none | the operators, each `d*d` finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for one entry for each entry of `kraus` | See the meaning. |

- **Result:** `(int, error)`. The number of operators, and the tall table in `out`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 4)
n, err := qinfo.StinespringFromKraus(2, kraus, out)
if err != nil {
	panic(err)
}
fmt.Printf("%d operator; first entry %.6g\n", n, out[0].Re)
```

```text
1 operator; first entry 1
```

- **Method:** It places the operators one above the other in a fixed order.

### `KrausFromStinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `func KrausFromStinespring[T Float](d, n int, v, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension | See the meaning. |
| `n` | `int` | none | the number of operators | See the meaning. |
| `v` | `[]Complex[T]` | none | the tall table, `n*d` by `d`, finite | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `n*d*d` entries | See the meaning. |

- **Result:** `error`. The `n` operators, written into `out`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
v := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.KrausFromStinespring(2, 1, v, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 1
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `ComplementaryChannel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `func ComplementaryChannel[T Float](d int, kraus, rho, out, work []Complex[T]) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension | See the meaning. |
| `kraus` | `[]Complex[T]` | none | the operators, finite | See the meaning. |
| `rho` | `[]Complex[T]` | none | the state, `d*d` finite complex numbers | See the meaning. |
| `out` | `[]Complex[T]` | none | room for `n*n` entries, with `n` the number of operators | See the meaning. |
| `work` | `[]Complex[T]` | none | work space of `n*d*d` entries | See the meaning. |

- **Result:** `(int, error)`. The number of operators `n`, and the `n` by `n` table in `out`.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: an input is not valid, or `out` or `work` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
kraus := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {Re: 1}}
rho := []qinfo.Complex[float64]{{Re: 1}, {}, {}, {}}
out := make([]qinfo.Complex[float64], 1)
work := make([]qinfo.Complex[float64], 4)
n, err := qinfo.ComplementaryChannel(2, kraus, rho, out, work)
if err != nil {
	panic(err)
}
fmt.Printf("%d %.6g\n", n, out[0].Re)
```

```text
1 1
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `DensityFromKet`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `func DensityFromKet[T Float](d int, ket, out []Complex[T]) error`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | See the meaning. |
| `ket` | `[]Complex[T]` | none | exactly `d` finite complex numbers, without units | Make the length 1 first if you want trace 1. |
| `out` | `[]Complex[T]` | none | room for `d*d` entries | See the meaning. |

- **Result:** `error`. The density matrix, written into `out`, row-major.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
ket := []qinfo.Complex[float64]{{Re: 1}, {}}
out := make([]qinfo.Complex[float64], 4)
if err := qinfo.DensityFromKet(2, ket, out); err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", out[0].Re, out[3].Re)
```

```text
1 0
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `Purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `func Purity[T Float](d int, rho []Complex[T]) (T, error)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `int` | none | the dimension, from 1 to 64 | See the meaning. |
| `rho` | `[]Complex[T]` | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units | See the meaning. |

- **Result:** `(T, error)`. One real number. For a normal state it is from 1 divided by `d` up to 1.

- **Errors:** the function gives an error value. Test it with `errors.Is(err, qinfo.ErrInvalidInput)` or `errors.As(err, &invalid)`, with `var invalid *qinfo.InvalidInputError`. The cause: `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the argument that `invalid.Name` names.

- **Example:** this body goes into `func main()`. The page test runs it and compares its output with the block after it.

```go
rho := []qinfo.Complex[float64]{{Re: 0.5}, {}, {}, {Re: 0.5}}
p, err := qinfo.Purity(2, rho)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", p)
```

```text
0.5
```

- **Method:** It takes the trace of `rho` times `rho`.

## Errors

A function returns an `error`, or a value and an `error`. It does not panic on bad input.

- `errors.Is(err, qinfo.ErrInvalidInput)` is true when an argument is not valid. Use `errors.As` with `*qinfo.InvalidInputError` to read `Name` (the argument) and `Reason`.
- `errors.Is(err, qinfo.ErrNoValue)` is true when the inputs are valid but the value does not exist or a calculation did not converge. Use `errors.As` with `*qinfo.NoValueError` to read `Reason`.
- The error texts are `invalid input {name}: {reason}` and `no value: {reason}`.

## Number types

- `Float` is a type constraint. It admits `float32` and `float64`. Use `float64` unless you need to save memory. `float32` functions calculate in `float64` and round the result.
- `Complex[T]` is a struct with two fields, `Re` and `Im`. Make one with `qinfo.NewComplex(re, im)`, `qinfo.ComplexReal(re)`, `qinfo.ComplexZero[T]()` or `qinfo.ComplexOne[T]()`.
- `Subsystem` is `SubsystemA` or `SubsystemB`. `Pauli` is `PauliI`, `PauliX`, `PauliY` or `PauliZ`.
- `QubitChannel` is `QubitChannelBitFlip`, `QubitChannelPhaseFlip`, `QubitChannelBitPhaseFlip`, `QubitChannelDepolarizing`, `QubitChannelAmplitudeDamping` or `QubitChannelPhaseDamping`.
- `MaxDim` is the largest dimension, 64. `Version` is the version of the library.

## Accuracy

Each Go function takes the same steps as the Rust function. The `math` functions of Go differ a little from the maths library of Rust, so a result can differ from the Rust result in the last bits.

The tests compared every Go result with a table of reference values. The reference values come from a high-precision calculation of a different kind. Every result is within the error limit of its table row. The tests use both `float64` and `float32`.

The error limit is a small multiple of the rounding size of the type. The limits are the same as the limits of the Rust tests.

## Release notes

The Go package is not released yet. It is in this repository and in no package registry. These notes list what a Go user can see. The newest entry is first.

- **Unreleased:** the Go package has the same functions as the Rust crate, and more. It has 54 functions. Each works with `float32` and `float64`. It uses no cgo.
- **Rust 0.1.1 (2026-12-08):** the first release of the Rust crate has 31 functions. The Go package follows the steps of that crate.

For the full list, read [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

To report a problem or ask a question, open an issue: https://github.com/ricemath/ricemath-qinfo/issues

## Technical notes

These notes are for people who work on the package.

- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/go/CHANGELOG.md).
- The maintainer guide is [docs/go.md](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/go.md). The install guide is [go/INSTALL.md](https://github.com/ricemath/ricemath-qinfo/blob/main/go/INSTALL.md).
- The optional package `ricemath.com/qinfo/cgo` calls the Rust C library through cgo. It needs a C compiler and the Rust static library.
- The package documentation is at https://pkg.go.dev/ricemath.com/qinfo.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
