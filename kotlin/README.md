# qinfo, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light.

The package `com.ricemath.qinfo.kotlin` is a thin Kotlin layer over the Java package of this library. It gives named arguments, results with field names and a note for each name. It does no calculation. It makes no native call of its own: each function calls the Java class, and the Java class calls the C library.

It is for the desktop and server JVM, with Java 22 or later. It is not for Android.

## Install

Build the package from the source folder with `javac` and `kotlinc`. Run these steps from the root of the repository. The Kotlin compiler needs `kotlin-stdlib.jar`, which is in the `lib` folder of the Kotlin install.

```
cargo build --release -p ricemath-qinfo-capi
mkdir -p target/kotlin-classes
javac --release 22 -d target/kotlin-classes $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp target/kotlin-classes -d target/kotlin-classes \
  $(find kotlin/src/main/kotlin -name '*.kt')
```

Put `target/kotlin-classes` and `kotlin-stdlib.jar` on the class path. Run with `--enable-native-access=ALL-UNNAMED`, and set the system property `ricemath.qinfo.lib` (or the environment variable `RICEMATH_QINFO_LIB`) to the full path of the C library file in `target/release/`.

## Quick start

```kotlin
import com.ricemath.qinfo.kotlin.Qinfo
import com.ricemath.qinfo.kotlin.QinfoException

fun main() {
    val mixed = doubleArrayOf(0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0) // one qubit, half and half
    println("purity %.4f".format(Qinfo.purity(d = 2, rho = mixed)))
    println("entropy %.4f".format(Qinfo.vonNeumannEntropy(d = 2, rho = mixed)))
    try {
        Qinfo.purity(d = 2, rho = doubleArrayOf(1.0))
    } catch (e: QinfoException) {
        println("error ${e.kind()} in ${e.field()}")
    }
}
```

Output:

```
purity 0.5000
entropy 1.0000
error INVALID_INPUT in rho
```

## How to read an error

A call that fails throws a `QinfoException`. Call `kind()` for the kind of the error (`INVALID_INPUT`, `NO_VALUE` and others), `field()` for the name of the input that is not valid, and `reason()` for the text. For a size error, `expected()` and `found()` give the size that the function needs and the size that you gave.

## How to read a result with a standard deviation

This version has no call that gives a result with a standard deviation and a note. Each function gives one value, or a list of values, without a standard deviation.

## Results with field names

A function that gives more than one list returns a data class with field names. `Qinfo.hermitianEigen` gives `Eigen(values, vectors)`. The functions that give a list of matrices and a count return `Counted(count, out)`. The `Float` forms return `EigenF32` and `CountedF32`. A matrix is a list of complex numbers: pairs of real and imaginary parts, row by row.

## Functions

Every function is in the object `Qinfo`. The name is the Java name. Each function has a `Double` form and a `Float` form; both are on one line of the table. A matrix of size `d` has `d*d` complex numbers, so `2*d*d` numbers in the list. Other C functions are named in `kotlin/not-in-this-package.tsv`, with the reason: they are part of the Java exception, not of the function list.

<!-- generated: function table begin -->

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `Qinfo.version` | none (the `Float` form takes `FloatArray` and `Float`) | `String`: the version text |
| `Qinfo.hermitianEigenvalues` | `d: Int` the dimension of the square matrix (1 to 64); `a: DoubleArray` the matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.hermitianEigen` | `d: Int` the dimension of the square matrix (1 to 64); `a: DoubleArray` the matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Eigen`: the eigenvalues and the eigenvectors |
| `Qinfo.psdSqrt` | `d: Int` the dimension of the square matrix (1 to 64); `a: DoubleArray` the matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.densityFromKet` | `d: Int` the dimension of the square matrix (1 to 64); `ket: DoubleArray` the state vector as complex entries (re, im pairs) (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.purity` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.kron` | `da: Int` the dimension of part A; `a: DoubleArray` the matrix as complex entries (re, im pairs), row-major; `db: Int` the dimension of part B; `b: DoubleArray` the second matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.partialTrace` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `keep: Subsystem` the part to keep; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.partialTranspose` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `which: Subsystem` the part to transpose; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.negativity` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.logNegativity` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.shannonEntropy` | `p: DoubleArray` the probability or noise strength (dimensionless, 0 to 1) (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.vonNeumannEntropy` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.renyiEntropy` | `d: Int` the dimension of the square matrix (1 to 64); `alpha: Double` the Renyi order, not 1 (dimensionless); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.relativeEntropy` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major; `sigma: DoubleArray` the second state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.fidelity` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major; `sigma: DoubleArray` the second state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.traceDistance` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major; `sigma: DoubleArray` the second state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.buresDistance` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major; `sigma: DoubleArray` the second state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.concurrence` | `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.entanglementOfFormation` | `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.blochVector` | `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the three real coordinates |
| `Qinfo.densityFromBloch` | `r: DoubleArray` the coordinates (real numbers) (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.pauliExpectation` | `paulis: Array<Pauli>` the Pauli operator of each qubit; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.qubitChannelKraus` | `channel: QubitChannel` the channel; `p: Double` the probability or noise strength (dimensionless, 0 to 1) (the `Float` form takes `FloatArray` and `Float`) | `Counted`: the count and the output complex entries (re, im pairs) |
| `Qinfo.applyKraus` | `d: Int` the dimension of the square matrix (1 to 64); `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.depolarize` | `d: Int` the dimension of the square matrix (1 to 64); `p: Double` the probability or noise strength (dimensionless, 0 to 1); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.choiFromKraus` | `d: Int` the dimension of the square matrix (1 to 64); `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.superoperatorFromKraus` | `d: Int` the dimension of the square matrix (1 to 64); `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.ptmFromKraus` | `nQubits: Int` the number of qubits; `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the real output values |
| `Qinfo.krausFromChoi` | `d: Int` the dimension of the square matrix (1 to 64); `choi: DoubleArray` the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Counted`: the count and the output complex entries (re, im pairs) |
| `Qinfo.haarState` | `d: Int` the dimension of the square matrix (1 to 64); `normals: DoubleArray` independent standard normal samples (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.haarUnitary` | `d: Int` the dimension of the square matrix (1 to 64); `normals: DoubleArray` independent standard normal samples (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.gellMannVector` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the real output values |
| `Qinfo.densityFromGellMann` | `d: Int` the dimension of the square matrix (1 to 64); `r: DoubleArray` the coordinates (real numbers) (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.pauliChannelKraus` | `px: Double` the probability of an X error; `py: Double` the probability of a Y error; `pz: Double` the probability of a Z error (the `Float` form takes `FloatArray` and `Float`) | `Counted`: the count and the output complex entries (re, im pairs) |
| `Qinfo.generalizedAmplitudeDampingKraus` | `gamma: Double` the damping strength (dimensionless, 0 to 1); `p: Double` the probability or noise strength (dimensionless, 0 to 1) (the `Float` form takes `FloatArray` and `Float`) | `Counted`: the count and the output complex entries (re, im pairs) |
| `Qinfo.processFidelity` | `d: Int` the dimension of the square matrix (1 to 64); `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major; `target: DoubleArray` the target operator, d times d complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.averageGateFidelity` | `d: Int` the dimension of the square matrix (1 to 64); `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major; `target: DoubleArray` the target operator, d times d complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.partialTraceMulti` | `dims: IntArray` the dimension of each part; `keep: BooleanArray` true for each part to keep; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Counted`: the count and the output complex entries (re, im pairs) |
| `Qinfo.permuteSubsystems` | `dims: IntArray` the dimension of each part; `perm: IntArray` the new order of the parts, from 0; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.concurrencePure` | `psi: DoubleArray` the state vector as complex entries (re, im pairs) (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.iConcurrence` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `psi: DoubleArray` the state vector as complex entries (re, im pairs) (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.conditionalEntropy` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.mutualInformation` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.hilbertSchmidtDistance` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major; `sigma: DoubleArray` the second state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.jensenShannonDivergence` | `d: Int` the dimension of the square matrix (1 to 64); `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major; `sigma: DoubleArray` the second state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result (in bits) |
| `Qinfo.realign` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.ccnrNorm` | `da: Int` the dimension of part A; `db: Int` the dimension of part B; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.superoperatorFromChoi` | `d: Int` the dimension of the square matrix (1 to 64); `choi: DoubleArray` the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.choiFromSuperoperator` | `d: Int` the dimension of the square matrix (1 to 64); `superop: DoubleArray` the superoperator, d^2 times d^2 complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.tracePreservingDefect` | `d: Int` the dimension of the square matrix (1 to 64); `choi: DoubleArray` the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.unitalDefect` | `d: Int` the dimension of the square matrix (1 to 64); `choi: DoubleArray` the Choi matrix, d^2 times d^2 complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Double`: the result |
| `Qinfo.stinespringFromKraus` | `d: Int` the dimension of the square matrix (1 to 64); `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Counted`: the count and the output complex entries (re, im pairs) |
| `Qinfo.krausFromStinespring` | `d: Int` the dimension of the square matrix (1 to 64); `n: Int` the number of output parts; `v: DoubleArray` the Stinespring isometry as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `DoubleArray`: the output complex entries (re, im pairs), row-major |
| `Qinfo.complementaryChannel` | `d: Int` the dimension of the square matrix (1 to 64); `kraus: DoubleArray` the Kraus operators one after the other, each d times d complex entries (re, im pairs), row-major; `rho: DoubleArray` the state matrix as complex entries (re, im pairs), row-major (the `Float` form takes `FloatArray` and `Float`) | `Counted`: the count and the output complex entries (re, im pairs) |

<!-- generated: function table end -->

<!-- generated: function sections begin -->

### bloch_vector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Call:** `Qinfo.blochVector(rho: DoubleArray): DoubleArray`

### density_from_bloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Call:** `Qinfo.densityFromBloch(r: DoubleArray): DoubleArray`

### pauli_expectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Call:** `Qinfo.pauliExpectation(paulis: Array<Pauli>, rho: DoubleArray): Double`

### gell_mann_vector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `Qinfo.gellMannVector(d: Int, rho: DoubleArray): DoubleArray`

### density_from_gell_mann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `Qinfo.densityFromGellMann(d: Int, r: DoubleArray): DoubleArray`

### qubit_channel_kraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Call:** `Qinfo.qubitChannelKraus(channel: QubitChannel, p: Double): Counted`

### pauli_channel_kraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `Qinfo.pauliChannelKraus(px: Double, py: Double, pz: Double): Counted`

### generalized_amplitude_damping_kraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `Qinfo.generalizedAmplitudeDampingKraus(gamma: Double, p: Double): Counted`

### apply_kraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Call:** `Qinfo.applyKraus(d: Int, kraus: DoubleArray, rho: DoubleArray): DoubleArray`

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Call:** `Qinfo.depolarize(d: Int, p: Double, rho: DoubleArray): DoubleArray`

### process_fidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `Qinfo.processFidelity(d: Int, kraus: DoubleArray, target: DoubleArray): Double`

### average_gate_fidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `Qinfo.averageGateFidelity(d: Int, kraus: DoubleArray, target: DoubleArray): Double`

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Call:** `Qinfo.kron(da: Int, a: DoubleArray, db: Int, b: DoubleArray): DoubleArray`

### partial_trace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Call:** `Qinfo.partialTrace(da: Int, db: Int, keep: Subsystem, rho: DoubleArray): DoubleArray`

### partial_trace_multi

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `Qinfo.partialTraceMulti(dims: IntArray, keep: BooleanArray, rho: DoubleArray): Counted`

### permute_subsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `Qinfo.permuteSubsystems(dims: IntArray, perm: IntArray, rho: DoubleArray): DoubleArray`

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Call:** `Qinfo.concurrence(rho: DoubleArray): Double`

### entanglement_of_formation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Call:** `Qinfo.entanglementOfFormation(rho: DoubleArray): Double`

### concurrence_pure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `Qinfo.concurrencePure(psi: DoubleArray): Double`

### i_concurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `Qinfo.iConcurrence(da: Int, db: Int, psi: DoubleArray): Double`

### partial_transpose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Call:** `Qinfo.partialTranspose(da: Int, db: Int, which: Subsystem, rho: DoubleArray): DoubleArray`

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Call:** `Qinfo.negativity(da: Int, db: Int, rho: DoubleArray): Double`

### log_negativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Call:** `Qinfo.logNegativity(da: Int, db: Int, rho: DoubleArray): Double`

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `Qinfo.realign(da: Int, db: Int, rho: DoubleArray): DoubleArray`

### ccnr_norm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `Qinfo.ccnrNorm(da: Int, db: Int, rho: DoubleArray): Double`

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Call:** `Qinfo.fidelity(d: Int, rho: DoubleArray, sigma: DoubleArray): Double`

### trace_distance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Call:** `Qinfo.traceDistance(d: Int, rho: DoubleArray, sigma: DoubleArray): Double`

### bures_distance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Call:** `Qinfo.buresDistance(d: Int, rho: DoubleArray, sigma: DoubleArray): Double`

### hilbert_schmidt_distance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `Qinfo.hilbertSchmidtDistance(d: Int, rho: DoubleArray, sigma: DoubleArray): Double`

### jensen_shannon_divergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `Qinfo.jensenShannonDivergence(d: Int, rho: DoubleArray, sigma: DoubleArray): Double`

### hermitian_eigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Call:** `Qinfo.hermitianEigenvalues(d: Int, a: DoubleArray): DoubleArray`

### hermitian_eigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Call:** `Qinfo.hermitianEigen(d: Int, a: DoubleArray): Eigen`

### psd_sqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Call:** `Qinfo.psdSqrt(d: Int, a: DoubleArray): DoubleArray`

### shannon_entropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Call:** `Qinfo.shannonEntropy(p: DoubleArray): Double`

### von_neumann_entropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Call:** `Qinfo.vonNeumannEntropy(d: Int, rho: DoubleArray): Double`

### renyi_entropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Call:** `Qinfo.renyiEntropy(d: Int, alpha: Double, rho: DoubleArray): Double`

### relative_entropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Call:** `Qinfo.relativeEntropy(d: Int, rho: DoubleArray, sigma: DoubleArray): Double`

### conditional_entropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `Qinfo.conditionalEntropy(da: Int, db: Int, rho: DoubleArray): Double`

### mutual_information

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `Qinfo.mutualInformation(da: Int, db: Int, rho: DoubleArray): Double`

### haar_state

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Call:** `Qinfo.haarState(d: Int, normals: DoubleArray): DoubleArray`

### haar_unitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Call:** `Qinfo.haarUnitary(d: Int, normals: DoubleArray): DoubleArray`

### choi_from_kraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Call:** `Qinfo.choiFromKraus(d: Int, kraus: DoubleArray): DoubleArray`

### superoperator_from_kraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Call:** `Qinfo.superoperatorFromKraus(d: Int, kraus: DoubleArray): DoubleArray`

### ptm_from_kraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Call:** `Qinfo.ptmFromKraus(nQubits: Int, kraus: DoubleArray): DoubleArray`

### kraus_from_choi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Call:** `Qinfo.krausFromChoi(d: Int, choi: DoubleArray): Counted`

### superoperator_from_choi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `Qinfo.superoperatorFromChoi(d: Int, choi: DoubleArray): DoubleArray`

### choi_from_superoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `Qinfo.choiFromSuperoperator(d: Int, superop: DoubleArray): DoubleArray`

### trace_preserving_defect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `Qinfo.tracePreservingDefect(d: Int, choi: DoubleArray): Double`

### unital_defect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `Qinfo.unitalDefect(d: Int, choi: DoubleArray): Double`

### stinespring_from_kraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `Qinfo.stinespringFromKraus(d: Int, kraus: DoubleArray): Counted`

### kraus_from_stinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `Qinfo.krausFromStinespring(d: Int, n: Int, v: DoubleArray): DoubleArray`

### complementary_channel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `Qinfo.complementaryChannel(d: Int, kraus: DoubleArray, rho: DoubleArray): Counted`

### density_from_ket

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Call:** `Qinfo.densityFromKet(d: Int, ket: DoubleArray): DoubleArray`

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Call:** `Qinfo.purity(d: Int, rho: DoubleArray): Double`

<!-- generated: function sections end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
