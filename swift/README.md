# qinfo, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light.

The Swift package `RiceMathQinfo` calls the C library of this project. It has functions that throw an error, a `Double` form and a `Float` form of each function, and result types that are safe to share between threads. It does no calculation of its own.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo, then use a path dependency on the `swift/` folder. Run the first step from the root of the repository.

```
cargo build --release -p ricemath-qinfo-capi
```

In the `Package.swift` of your program, add the dependency and the product:

```swift
dependencies: [
    .package(path: "../ricemath-qinfo/swift"),
],
targets: [
    .executableTarget(
        name: "App",
        dependencies: [.product(name: "RiceMathQinfo", package: "swift")]
    ),
]
```

Give the linker the folder of the C library when you build and when you run. Use the full path of `target/release`:

```
swift build -Xlinker -L/path/to/ricemath-qinfo/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-qinfo/target/release
```

## Quick start

```swift
import RiceMathQinfo

let mixed: [Double] = [0.5, 0, 0, 0, 0, 0, 0.5, 0] // one qubit, half and half
print("purity", try Qinfo.purity(d: 2, rho: mixed))
print("entropy", try Qinfo.vonNeumannEntropy(d: 2, rho: mixed))
do {
    _ = try Qinfo.purity(d: 2, rho: [1.0])
} catch let error as QinfoError {
    print("error \(error.kind) in \(error.field)")
}
```

Output:

```
purity 0.5
entropy 1.0
error invalidInput in rho
```

## How to read an error

A call that fails throws a `QinfoError`. Read `kind` for the kind of the error (`invalidInput`, `noValue` and others), `field` for the name of the input that is not valid, and `reason` for the text. For a size error, `expected` and `found` give the size that the function needs and the size that you gave. They are `nil` when the library gives no value.

## How to read a result with a standard deviation

This version has no call that gives a result with a standard deviation and a note. Each function gives one value, or a list of values, without a standard deviation. This version has no `bulk` or `batch` call.

## Results with field names

A function that gives more than one list returns a struct with field names. `Qinfo.hermitianEigen` gives `Eigen` with `values` and `vectors`. The functions that give a list of matrices and a count return `Counted` with `count` and `out`. Both types are `Sendable`. A matrix is a list of complex numbers: pairs of real and imaginary parts, row by row.

## Functions

Every function is in the enum `Qinfo`. The name is in camel case. Each function has a `Double` form and a `Float` form; both are on one line of the table. A matrix of size `d` has `d*d` complex numbers, so `2*d*d` numbers in the list. The function `Qinfo.version()` gives the version text of the C library. The C function that gives the name of an error kind is named in `swift/not-in-this-package.tsv`, with the reason.

<!-- generated: function table begin -->

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `Qinfo.hermitianEigenvalues` | `d: Int` size of the matrix (d by d), a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.hermitianEigen` | `d: Int` size of the matrix (d by d), a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Eigen<Double>`, no unit |
| `Qinfo.psdSqrt` | `d: Int` size of the matrix (d by d), a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.densityFromKet` | `d: Int` size of the matrix (d by d), a count; `ket: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.purity` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.kron` | `da: Int` size of the first part, a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row); `db: Int` size of the second part, a count; `b: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.partialTrace` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `keep: Subsystem` the part to keep; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.partialTranspose` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `which: Subsystem` the part to transpose; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.negativity` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.logNegativity` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.shannonEntropy` | `p: [Double]` probability, 0 to 1, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.vonNeumannEntropy` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.renyiEntropy` | `d: Int` size of the matrix (d by d), a count; `alpha: Double` order of the entropy, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.relativeEntropy` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.fidelity` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.traceDistance` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.buresDistance` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.concurrence` | `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.entanglementOfFormation` | `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.blochVector` | `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.densityFromBloch` | `r: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.pauliExpectation` | `paulis: [Pauli]` numbers, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.qubitChannelKraus` | `channel: QubitChannel` the named channel; `p: Double` probability, 0 to 1, no unit (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.applyKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.depolarize` | `d: Int` size of the matrix (d by d), a count; `p: Double` probability, 0 to 1, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.choiFromKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.superoperatorFromKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.ptmFromKraus` | `nQubits: Int` numbers, no unit; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.krausFromChoi` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.haarState` | `d: Int` size of the matrix (d by d), a count; `normals: [Double]` random normal numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.haarUnitary` | `d: Int` size of the matrix (d by d), a count; `normals: [Double]` random normal numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.gellMannVector` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.densityFromGellMann` | `d: Int` size of the matrix (d by d), a count; `r: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.pauliChannelKraus` | `px: Double` numbers, no unit; `py: Double` numbers, no unit; `pz: Double` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.generalizedAmplitudeDampingKraus` | `gamma: Double` numbers, no unit; `p: Double` probability, 0 to 1, no unit (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.processFidelity` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `target: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.averageGateFidelity` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `target: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.partialTraceMulti` | `dims: [Int]` numbers, no unit; `keep: [Bool]` the part to keep; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.permuteSubsystems` | `dims: [Int]` numbers, no unit; `perm: [Int]` numbers, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.concurrencePure` | `psi: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.iConcurrence` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `psi: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.conditionalEntropy` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.mutualInformation` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.hilbertSchmidtDistance` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.jensenShannonDivergence` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.realign` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.ccnrNorm` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.superoperatorFromChoi` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.choiFromSuperoperator` | `d: Int` size of the matrix (d by d), a count; `superop: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.tracePreservingDefect` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.unitalDefect` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.stinespringFromKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.krausFromStinespring` | `d: Int` size of the matrix (d by d), a count; `n: Int` numbers, no unit; `v: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.complementaryChannel` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |

<!-- generated: function table end -->

<!-- generated: function sections begin -->

### bloch_vector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Call:** `Qinfo.blochVector(rho: [Double]) throws -> [Double]`

### density_from_bloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Call:** `Qinfo.densityFromBloch(r: [Double]) throws -> [Double]`

### pauli_expectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Call:** `Qinfo.pauliExpectation(paulis: [Pauli], rho: [Double]) throws -> Double`

### gell_mann_vector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `Qinfo.gellMannVector(d: Int, rho: [Double]) throws -> [Double]`

### density_from_gell_mann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `Qinfo.densityFromGellMann(d: Int, r: [Double]) throws -> [Double]`

### qubit_channel_kraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Call:** `Qinfo.qubitChannelKraus(channel: QubitChannel, p: Double) throws -> Counted<Double>`

### pauli_channel_kraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `Qinfo.pauliChannelKraus(px: Double, py: Double, pz: Double) throws -> Counted<Double>`

### generalized_amplitude_damping_kraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `Qinfo.generalizedAmplitudeDampingKraus(gamma: Double, p: Double) throws -> Counted<Double>`

### apply_kraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Call:** `Qinfo.applyKraus(d: Int, kraus: [Double], rho: [Double]) throws -> [Double]`

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Call:** `Qinfo.depolarize(d: Int, p: Double, rho: [Double]) throws -> [Double]`

### process_fidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `Qinfo.processFidelity(d: Int, kraus: [Double], target: [Double]) throws -> Double`

### average_gate_fidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `Qinfo.averageGateFidelity(d: Int, kraus: [Double], target: [Double]) throws -> Double`

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Call:** `Qinfo.kron(da: Int, a: [Double], db: Int, b: [Double]) throws -> [Double]`

### partial_trace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Call:** `Qinfo.partialTrace(da: Int, db: Int, keep: Subsystem, rho: [Double]) throws -> [Double]`

### partial_trace_multi

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `Qinfo.partialTraceMulti(dims: [Int], keep: [Bool], rho: [Double]) throws -> Counted<Double>`

### permute_subsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `Qinfo.permuteSubsystems(dims: [Int], perm: [Int], rho: [Double]) throws -> [Double]`

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Call:** `Qinfo.concurrence(rho: [Double]) throws -> Double`

### entanglement_of_formation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Call:** `Qinfo.entanglementOfFormation(rho: [Double]) throws -> Double`

### concurrence_pure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `Qinfo.concurrencePure(psi: [Double]) throws -> Double`

### i_concurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `Qinfo.iConcurrence(da: Int, db: Int, psi: [Double]) throws -> Double`

### partial_transpose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Call:** `Qinfo.partialTranspose(da: Int, db: Int, which: Subsystem, rho: [Double]) throws -> [Double]`

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Call:** `Qinfo.negativity(da: Int, db: Int, rho: [Double]) throws -> Double`

### log_negativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Call:** `Qinfo.logNegativity(da: Int, db: Int, rho: [Double]) throws -> Double`

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `Qinfo.realign(da: Int, db: Int, rho: [Double]) throws -> [Double]`

### ccnr_norm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `Qinfo.ccnrNorm(da: Int, db: Int, rho: [Double]) throws -> Double`

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Call:** `Qinfo.fidelity(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### trace_distance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Call:** `Qinfo.traceDistance(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### bures_distance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Call:** `Qinfo.buresDistance(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### hilbert_schmidt_distance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `Qinfo.hilbertSchmidtDistance(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### jensen_shannon_divergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `Qinfo.jensenShannonDivergence(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### hermitian_eigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Call:** `Qinfo.hermitianEigenvalues(d: Int, a: [Double]) throws -> [Double]`

### hermitian_eigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Call:** `Qinfo.hermitianEigen(d: Int, a: [Double]) throws -> Eigen<Double>`

### psd_sqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Call:** `Qinfo.psdSqrt(d: Int, a: [Double]) throws -> [Double]`

### shannon_entropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Call:** `Qinfo.shannonEntropy(p: [Double]) throws -> Double`

### von_neumann_entropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Call:** `Qinfo.vonNeumannEntropy(d: Int, rho: [Double]) throws -> Double`

### renyi_entropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Call:** `Qinfo.renyiEntropy(d: Int, alpha: Double, rho: [Double]) throws -> Double`

### relative_entropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Call:** `Qinfo.relativeEntropy(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### conditional_entropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `Qinfo.conditionalEntropy(da: Int, db: Int, rho: [Double]) throws -> Double`

### mutual_information

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `Qinfo.mutualInformation(da: Int, db: Int, rho: [Double]) throws -> Double`

### haar_state

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Call:** `Qinfo.haarState(d: Int, normals: [Double]) throws -> [Double]`

### haar_unitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Call:** `Qinfo.haarUnitary(d: Int, normals: [Double]) throws -> [Double]`

### choi_from_kraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Call:** `Qinfo.choiFromKraus(d: Int, kraus: [Double]) throws -> [Double]`

### superoperator_from_kraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Call:** `Qinfo.superoperatorFromKraus(d: Int, kraus: [Double]) throws -> [Double]`

### ptm_from_kraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Call:** `Qinfo.ptmFromKraus(nQubits: Int, kraus: [Double]) throws -> [Double]`

### kraus_from_choi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Call:** `Qinfo.krausFromChoi(d: Int, choi: [Double]) throws -> Counted<Double>`

### superoperator_from_choi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `Qinfo.superoperatorFromChoi(d: Int, choi: [Double]) throws -> [Double]`

### choi_from_superoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `Qinfo.choiFromSuperoperator(d: Int, superop: [Double]) throws -> [Double]`

### trace_preserving_defect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `Qinfo.tracePreservingDefect(d: Int, choi: [Double]) throws -> Double`

### unital_defect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `Qinfo.unitalDefect(d: Int, choi: [Double]) throws -> Double`

### stinespring_from_kraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `Qinfo.stinespringFromKraus(d: Int, kraus: [Double]) throws -> Counted<Double>`

### kraus_from_stinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `Qinfo.krausFromStinespring(d: Int, n: Int, v: [Double]) throws -> [Double]`

### complementary_channel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `Qinfo.complementaryChannel(d: Int, kraus: [Double], rho: [Double]) throws -> Counted<Double>`

### density_from_ket

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Call:** `Qinfo.densityFromKet(d: Int, ket: [Double]) throws -> [Double]`

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Call:** `Qinfo.purity(d: Int, rho: [Double]) throws -> Double`

<!-- generated: function sections end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
<!-- generated: function table begin -->

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `Qinfo.hermitianEigenvalues` | `d: Int` size of the matrix (d by d), a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.hermitianEigen` | `d: Int` size of the matrix (d by d), a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Eigen<Double>`, no unit |
| `Qinfo.psdSqrt` | `d: Int` size of the matrix (d by d), a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.densityFromKet` | `d: Int` size of the matrix (d by d), a count; `ket: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.purity` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.kron` | `da: Int` size of the first part, a count; `a: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row); `db: Int` size of the second part, a count; `b: [Double]` matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.partialTrace` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `keep: Subsystem` the part to keep; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.partialTranspose` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `which: Subsystem` the part to transpose; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.negativity` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.logNegativity` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.shannonEntropy` | `p: [Double]` probability, 0 to 1, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.vonNeumannEntropy` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.renyiEntropy` | `d: Int` size of the matrix (d by d), a count; `alpha: Double` order of the entropy, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.relativeEntropy` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.fidelity` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.traceDistance` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.buresDistance` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.concurrence` | `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.entanglementOfFormation` | `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.blochVector` | `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.densityFromBloch` | `r: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.pauliExpectation` | `paulis: [Pauli]` numbers, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.qubitChannelKraus` | `channel: QubitChannel` the named channel; `p: Double` probability, 0 to 1, no unit (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.applyKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.depolarize` | `d: Int` size of the matrix (d by d), a count; `p: Double` probability, 0 to 1, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.choiFromKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.superoperatorFromKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.ptmFromKraus` | `nQubits: Int` numbers, no unit; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.krausFromChoi` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.haarState` | `d: Int` size of the matrix (d by d), a count; `normals: [Double]` random normal numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.haarUnitary` | `d: Int` size of the matrix (d by d), a count; `normals: [Double]` random normal numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.gellMannVector` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.densityFromGellMann` | `d: Int` size of the matrix (d by d), a count; `r: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.pauliChannelKraus` | `px: Double` numbers, no unit; `py: Double` numbers, no unit; `pz: Double` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.generalizedAmplitudeDampingKraus` | `gamma: Double` numbers, no unit; `p: Double` probability, 0 to 1, no unit (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.processFidelity` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `target: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.averageGateFidelity` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `target: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.partialTraceMulti` | `dims: [Int]` numbers, no unit; `keep: [Bool]` the part to keep; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.permuteSubsystems` | `dims: [Int]` numbers, no unit; `perm: [Int]` numbers, no unit; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.concurrencePure` | `psi: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.iConcurrence` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `psi: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.conditionalEntropy` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.mutualInformation` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.hilbertSchmidtDistance` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.jensenShannonDivergence` | `d: Int` size of the matrix (d by d), a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row); `sigma: [Double]` second density matrix, same size as rho (the `Float` form takes `Float` in place of `Double`) | `Double`, bits |
| `Qinfo.realign` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.ccnrNorm` | `da: Int` size of the first part, a count; `db: Int` size of the second part, a count; `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.superoperatorFromChoi` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.choiFromSuperoperator` | `d: Int` size of the matrix (d by d), a count; `superop: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.tracePreservingDefect` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.unitalDefect` | `d: Int` size of the matrix (d by d), a count; `choi: [Double]` Choi matrix (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Double`, no unit |
| `Qinfo.stinespringFromKraus` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |
| `Qinfo.krausFromStinespring` | `d: Int` size of the matrix (d by d), a count; `n: Int` numbers, no unit; `v: [Double]` numbers, no unit (the `Float` form takes `Float` in place of `Double`) | `[Double]`, no unit |
| `Qinfo.complementaryChannel` | `d: Int` size of the matrix (d by d), a count; `kraus: [Double]` Kraus operators, one after the other (re, im pairs); `rho: [Double]` density matrix, 2*d*d numbers (re, im pairs, row by row) (the `Float` form takes `Float` in place of `Double`) | `Counted<Double>`, no unit |

<!-- generated: function table end --><!-- generated: function sections begin -->

### bloch_vector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Call:** `Qinfo.blochVector(rho: [Double]) throws -> [Double]`

### density_from_bloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Call:** `Qinfo.densityFromBloch(r: [Double]) throws -> [Double]`

### pauli_expectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Call:** `Qinfo.pauliExpectation(paulis: [Pauli], rho: [Double]) throws -> Double`

### gell_mann_vector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `Qinfo.gellMannVector(d: Int, rho: [Double]) throws -> [Double]`

### density_from_gell_mann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `Qinfo.densityFromGellMann(d: Int, r: [Double]) throws -> [Double]`

### qubit_channel_kraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Call:** `Qinfo.qubitChannelKraus(channel: QubitChannel, p: Double) throws -> Counted<Double>`

### pauli_channel_kraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `Qinfo.pauliChannelKraus(px: Double, py: Double, pz: Double) throws -> Counted<Double>`

### generalized_amplitude_damping_kraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `Qinfo.generalizedAmplitudeDampingKraus(gamma: Double, p: Double) throws -> Counted<Double>`

### apply_kraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Call:** `Qinfo.applyKraus(d: Int, kraus: [Double], rho: [Double]) throws -> [Double]`

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Call:** `Qinfo.depolarize(d: Int, p: Double, rho: [Double]) throws -> [Double]`

### process_fidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `Qinfo.processFidelity(d: Int, kraus: [Double], target: [Double]) throws -> Double`

### average_gate_fidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `Qinfo.averageGateFidelity(d: Int, kraus: [Double], target: [Double]) throws -> Double`

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Call:** `Qinfo.kron(da: Int, a: [Double], db: Int, b: [Double]) throws -> [Double]`

### partial_trace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Call:** `Qinfo.partialTrace(da: Int, db: Int, keep: Subsystem, rho: [Double]) throws -> [Double]`

### partial_trace_multi

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `Qinfo.partialTraceMulti(dims: [Int], keep: [Bool], rho: [Double]) throws -> Counted<Double>`

### permute_subsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `Qinfo.permuteSubsystems(dims: [Int], perm: [Int], rho: [Double]) throws -> [Double]`

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Call:** `Qinfo.concurrence(rho: [Double]) throws -> Double`

### entanglement_of_formation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Call:** `Qinfo.entanglementOfFormation(rho: [Double]) throws -> Double`

### concurrence_pure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `Qinfo.concurrencePure(psi: [Double]) throws -> Double`

### i_concurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `Qinfo.iConcurrence(da: Int, db: Int, psi: [Double]) throws -> Double`

### partial_transpose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Call:** `Qinfo.partialTranspose(da: Int, db: Int, which: Subsystem, rho: [Double]) throws -> [Double]`

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Call:** `Qinfo.negativity(da: Int, db: Int, rho: [Double]) throws -> Double`

### log_negativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Call:** `Qinfo.logNegativity(da: Int, db: Int, rho: [Double]) throws -> Double`

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `Qinfo.realign(da: Int, db: Int, rho: [Double]) throws -> [Double]`

### ccnr_norm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `Qinfo.ccnrNorm(da: Int, db: Int, rho: [Double]) throws -> Double`

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Call:** `Qinfo.fidelity(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### trace_distance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Call:** `Qinfo.traceDistance(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### bures_distance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Call:** `Qinfo.buresDistance(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### hilbert_schmidt_distance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `Qinfo.hilbertSchmidtDistance(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### jensen_shannon_divergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `Qinfo.jensenShannonDivergence(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### hermitian_eigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Call:** `Qinfo.hermitianEigenvalues(d: Int, a: [Double]) throws -> [Double]`

### hermitian_eigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Call:** `Qinfo.hermitianEigen(d: Int, a: [Double]) throws -> Eigen<Double>`

### psd_sqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Call:** `Qinfo.psdSqrt(d: Int, a: [Double]) throws -> [Double]`

### shannon_entropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Call:** `Qinfo.shannonEntropy(p: [Double]) throws -> Double`

### von_neumann_entropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Call:** `Qinfo.vonNeumannEntropy(d: Int, rho: [Double]) throws -> Double`

### renyi_entropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Call:** `Qinfo.renyiEntropy(d: Int, alpha: Double, rho: [Double]) throws -> Double`

### relative_entropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Call:** `Qinfo.relativeEntropy(d: Int, rho: [Double], sigma: [Double]) throws -> Double`

### conditional_entropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `Qinfo.conditionalEntropy(da: Int, db: Int, rho: [Double]) throws -> Double`

### mutual_information

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `Qinfo.mutualInformation(da: Int, db: Int, rho: [Double]) throws -> Double`

### haar_state

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Call:** `Qinfo.haarState(d: Int, normals: [Double]) throws -> [Double]`

### haar_unitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Call:** `Qinfo.haarUnitary(d: Int, normals: [Double]) throws -> [Double]`

### choi_from_kraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Call:** `Qinfo.choiFromKraus(d: Int, kraus: [Double]) throws -> [Double]`

### superoperator_from_kraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Call:** `Qinfo.superoperatorFromKraus(d: Int, kraus: [Double]) throws -> [Double]`

### ptm_from_kraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Call:** `Qinfo.ptmFromKraus(nQubits: Int, kraus: [Double]) throws -> [Double]`

### kraus_from_choi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Call:** `Qinfo.krausFromChoi(d: Int, choi: [Double]) throws -> Counted<Double>`

### superoperator_from_choi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `Qinfo.superoperatorFromChoi(d: Int, choi: [Double]) throws -> [Double]`

### choi_from_superoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `Qinfo.choiFromSuperoperator(d: Int, superop: [Double]) throws -> [Double]`

### trace_preserving_defect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `Qinfo.tracePreservingDefect(d: Int, choi: [Double]) throws -> Double`

### unital_defect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `Qinfo.unitalDefect(d: Int, choi: [Double]) throws -> Double`

### stinespring_from_kraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `Qinfo.stinespringFromKraus(d: Int, kraus: [Double]) throws -> Counted<Double>`

### kraus_from_stinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `Qinfo.krausFromStinespring(d: Int, n: Int, v: [Double]) throws -> [Double]`

### complementary_channel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `Qinfo.complementaryChannel(d: Int, kraus: [Double], rho: [Double]) throws -> Counted<Double>`

### density_from_ket

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Call:** `Qinfo.densityFromKet(d: Int, ket: [Double]) throws -> [Double]`

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Call:** `Qinfo.purity(d: Int, rho: [Double]) throws -> Double`

<!-- generated: function sections end -->