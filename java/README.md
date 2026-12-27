# qinfo, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. The library does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

Package `com.ricemath.qinfo` is the Java binding. It calls the C library of this repository through the Foreign Function and Memory API of Java. It needs Java 22 or later, and no other Java library.

## Install

The Maven coordinates are `com.ricemath:ricemath-qinfo:0.1.2`.
When the package is on Maven Central, this command installs it:
With Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-qinfo</artifactId>
  <version>0.1.2</version>
</dependency>
```

With Gradle:

```groovy
implementation 'com.ricemath:ricemath-qinfo:0.1.2'
```

The jar includes the native library for Linux x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. No separate C library installation is needed. Java 22 or later is required;
run with `--enable-native-access=ALL-UNNAMED` when using the classpath.

The loader selects `native/<os>-<arch>/<file>` from the jar, extracts it into a private temporary
directory, and unloads and removes it at process exit. Windows aarch64 is not bundled.
On an unsupported platform the error names the platform and the `ricemath.qinfo.lib` property.
To use a separately built native library, set that property or `RICEMATH_QINFO_LIB` to its file path;
the property takes precedence.

Until then, build it from the source. Run these steps from the root of the repository:

```
cargo build --release -p ricemath-qinfo-capi
mkdir -p target/java-classes
javac --release 22 -d target/java-classes $(find java/src/main/java -name '*.java')
jar --create --file target/ricemath-qinfo.jar -C target/java-classes .
```

Put the jar on your class path. Set the system property `ricemath.qinfo.lib` (or the environment variable `RICEMATH_QINFO_LIB`) to the full path of the C library file in `target/release/`.

## Quick start

```java
import com.ricemath.qinfo.Qinfo;

double[] mixed = {0.5, 0, 0, 0, 0, 0, 0.5, 0};   // one qubit, half and half
System.out.println(Qinfo.purity(2, mixed));        // 0.5
System.out.println(Qinfo.vonNeumannEntropy(2, mixed)); // 1.0
```

## Functions

Every function of the C library is a static method of the class `Qinfo`. The name is the C name without `rm_qinfo_`, in camel case: `rm_qinfo_von_neumann_entropy` is `vonNeumannEntropy`. Each method has a `double` form and a `float` form (the C name with `_f32`). A complex matrix or vector is an array of interleaved pairs (real part, imaginary part), row-major. The dimension `d` is the side of the matrix. The functions need no work buffers from you: the package makes them and makes them larger when the library asks. The Javadoc of each method names its units, its inputs and its result.

The method `Qinfo.version()` gives the version of the native library. A test compares the list of C functions with the list of Java methods. Two C functions have no Java method, because the exception carries what they give:

- `rm_qinfo_error_kind` (the kind of an error code): the exception has `kind()`.
- `rm_qinfo_error_kind_name` (the name of that kind): the enum `ErrorKind` has the names.

Methods: blochVector, densityFromBloch, pauliExpectation, gellMannVector, densityFromGellMann, qubitChannelKraus, pauliChannelKraus, generalizedAmplitudeDampingKraus, applyKraus, depolarize, processFidelity, averageGateFidelity, kron, partialTrace, partialTraceMulti, permuteSubsystems, concurrence, entanglementOfFormation, concurrencePure, iConcurrence, partialTranspose, negativity, logNegativity, realign, ccnrNorm, fidelity, traceDistance, buresDistance, hilbertSchmidtDistance, jensenShannonDivergence, hermitianEigenvalues, hermitianEigen, psdSqrt, shannonEntropy, vonNeumannEntropy, renyiEntropy, relativeEntropy, conditionalEntropy, mutualInformation, haarState, haarUnitary, choiFromKraus, superoperatorFromKraus, ptmFromKraus, krausFromChoi, superoperatorFromChoi, choiFromSuperoperator, tracePreservingDefect, unitalDefect, stinespringFromKraus, krausFromStinespring, complementaryChannel, densityFromKet, purity.

### blochVector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Call:** `Qinfo.blochVector(double[] rho) -> double[]`

**Inputs:** `rho`: the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian.

**Result:** Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.

**It fails when:** `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian.

### densityFromBloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Call:** `Qinfo.densityFromBloch(double[] r) -> double[]`

**Inputs:** `r`: three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this.

**Result:** The 4 entries of the 2 by 2 density matrix, row-major.

**It fails when:** a number of `r` is not finite.

### pauliExpectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Call:** `Qinfo.pauliExpectation(Pauli[] paulis, double[] rho) -> double`

**Inputs:** `paulis`: a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. `rho`: the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units.

**Result:** One real number, without units. For a normal state it is between -1 and 1.

**It fails when:** the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### gellMannVector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `Qinfo.gellMannVector(int d, double[] rho) -> double[]`

**Inputs:** `d`: the dimension, from 2 to 64. `rho`: the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units.

**Result:** `d*d-1` real numbers. For `d` = 2 they are the three Bloch numbers.

**It fails when:** `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### densityFromGellMann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `Qinfo.densityFromGellMann(int d, double[] r) -> double[]`

**Inputs:** `d`: the dimension, from 2 to 64. `r`: `d*d-1` finite real numbers, without units.

**Result:** The density matrix with trace 1, row-major.

**It fails when:** `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite.

### Example: Qubit pictures and Pauli values

```java
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};   // the state |0>
double[] bloch = Qinfo.blochVector(zero);
System.out.printf("%.4f%n", bloch[2]);
```

Output:

```
1.0000
```

### qubitChannelKraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Call:** `Qinfo.qubitChannelKraus(QubitChannel channel, double p) -> Counted`

**Inputs:** `channel`: the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). `p`: the strength of the noise, without units, from 0 to 1.

**Result:** The number of operators (2 to 4). The operators are listed, each as 4 numbers, row-major. The result is a `Counted` value: `count()` is the number and `out()` is the table.

**It fails when:** `p` is not finite or is outside 0 to 1.

### pauliChannelKraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `Qinfo.pauliChannelKraus(double px, double py, double pz) -> Counted`

**Inputs:** `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1.

**Result:** The number of operators (4). They are listed, each as 4 numbers. The result is a `Counted` value: `count()` is the number and `out()` is the table.

**It fails when:** a chance is not finite or is outside 0 to 1, the sum is more than 1.

### generalizedAmplitudeDampingKraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `Qinfo.generalizedAmplitudeDampingKraus(double gamma, double p) -> Counted`

**Inputs:** `gamma`: the damping, without units, from 0 to 1. `p`: the share of the first level in the final state, without units, from 0 to 1.

**Result:** The number of operators (4). They are listed, each as 4 numbers. The result is a `Counted` value: `count()` is the number and `out()` is the table.

**It fails when:** `gamma` or `p` is not finite or is outside 0 to 1.

### applyKraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Call:** `Qinfo.applyKraus(int d, double[] kraus, double[] rho) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. `rho`: the state, `d*d` finite complex numbers.

**Result:** The new table, row-major.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite.

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Call:** `Qinfo.depolarize(int d, double p, double[] rho) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 64. `p`: the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. `rho`: the state, `d*d` finite complex numbers.

**Result:** The new table, row-major.

**It fails when:** `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite.

### processFidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `Qinfo.processFidelity(int d, double[] kraus, double[] target) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators of the channel, `d` times `d` blocks, finite. `target`: the table of the wanted gate, `d*d` finite complex numbers.

**Result:** One real number, without units. 1 means the channel is the gate.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite.

### averageGateFidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `Qinfo.averageGateFidelity(int d, double[] kraus, double[] target) -> double`

**Inputs:** The same as `process_fidelity`: `d`, `kraus` and `target`.

**Result:** One real number, without units. 1 means a perfect gate.

**It fails when:** the same inputs are wrong as for `process_fidelity`.

### Example: Noise and channels

```java
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};
double[] noisy = Qinfo.depolarize(2, 0.5, zero);
System.out.printf("%.4f %.4f%n", noisy[0], noisy[6]);
```

Output:

```
0.7500 0.2500
```

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Call:** `Qinfo.kron(int da, double[] a, int db, double[] b) -> double[]`

**Inputs:** `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. `a`, `b`: the two tables, row-major, finite.

**Result:** The joint table, row-major. The first system is the most significant.

**It fails when:** `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite.

### partialTrace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Call:** `Qinfo.partialTrace(int da, int db, Subsystem keep, double[] rho) -> double[]`

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `keep`: the part to keep (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers.

**Result:** The table of the kept part, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite.

### partialTraceMulti

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `Qinfo.partialTraceMulti(int[] dims, boolean[] keep, double[] rho) -> Counted`

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `keep`: one yes or no for each part. `rho`: the joint table, finite.

**Result:** The size of the kept table, and the table itself, row-major. The result is a `Counted` value: `count()` is the number and `out()` is the table.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite.

### permuteSubsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `Qinfo.permuteSubsystems(int[] dims, int[] perm, double[] rho) -> double[]`

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `perm`: the new order. Output part `s` is input part `perm[s]`. `rho`: the table, finite.

**Result:** The reordered table, row-major.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite.

### Example: Joining and splitting systems

```java
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};
double[] half = {0.5, 0, 0, 0, 0, 0, 0.5, 0};
double[] joint = Qinfo.kron(2, zero, 2, half);   // 4 by 4, so 32 numbers
System.out.printf("%d %.4f %.4f%n", joint.length, joint[0], joint[10]);
```

Output:

```
32 0.5000 0.5000
```

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Call:** `Qinfo.concurrence(double[] rho) -> double`

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units.

**Result:** One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, or the eigenvalue steps do not converge.

### entanglementOfFormation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Call:** `Qinfo.entanglementOfFormation(double[] rho) -> double`

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, or the eigenvalue steps do not converge.

### concurrencePure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `Qinfo.concurrencePure(double[] psi) -> double`

**Inputs:** `psi`: the ket of two qubits, 4 finite complex numbers. They need not be normal.

**Result:** One real number from 0 to 1.

**It fails when:** `psi` does not have 4 entries, has an entry that is not finite, or has length zero.

### iConcurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `Qinfo.iConcurrence(int da, int db, double[] psi) -> double`

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1. `psi`: the ket, `da*db` finite complex numbers.

**Result:** One real number, without units.

**It fails when:** a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero.

### partialTranspose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Call:** `Qinfo.partialTranspose(int da, int db, Subsystem which, double[] rho) -> double[]`

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `which`: the part to flip (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers.

**Result:** The flipped table, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite.

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Call:** `Qinfo.negativity(int da, int db, double[] rho) -> double`

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64. `rho`: the joint density matrix, finite and Hermitian, without units.

**Result:** One real number, 0 or more, without units. 0 means that the test finds no entanglement.

**It fails when:** a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or the eigenvalue steps do not converge.

### logNegativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Call:** `Qinfo.logNegativity(int da, int db, double[] rho) -> double`

**Inputs:** The same as `negativity`: `da`, `db` and `rho`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero.

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `Qinfo.realign(int da, int db, double[] rho) -> double[]`

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. `rho`: the joint table, finite and Hermitian.

**Result:** The new table, row-major.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### ccnrNorm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `Qinfo.ccnrNorm(int da, int db, double[] rho) -> double`

**Inputs:** `da`, `db`, `rho`: as for `realign`.

**Result:** One real number, 0 or more, without units.

**It fails when:** a size or `rho` is not valid, or the eigenvalue steps do not converge.

### Example: Entanglement of two parts

```java
double[] bell = {0.5, 0, 0, 0, 0, 0, 0.5, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0.5, 0, 0, 0, 0, 0, 0.5, 0};   // a Bell state
System.out.printf("%.4f %.4f%n", Qinfo.concurrence(bell), Qinfo.negativity(2, 2, bell));
```

Output:

```
1.0000 0.5000
```

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Call:** `Qinfo.fidelity(int d, double[] rho, double[] sigma) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units.

**Result:** One real number from 0 to 1. 1 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the eigenvalue steps do not converge.

### traceDistance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Call:** `Qinfo.traceDistance(int d, double[] rho, double[] sigma) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units.

**Result:** One real number from 0 to 1 for states. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, or the eigenvalue steps do not converge.

### buresDistance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Call:** `Qinfo.buresDistance(int d, double[] rho, double[] sigma) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units.

**Result:** One real number from 0 to the square root of 2. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the eigenvalue steps do not converge.

### hilbertSchmidtDistance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `Qinfo.hilbertSchmidtDistance(int d, double[] rho, double[] sigma) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units.

**Result:** One real number, 0 or more. 0 means that the tables are equal.

**It fails when:** `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian.

### jensenShannonDivergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `Qinfo.jensenShannonDivergence(int d, double[] rho, double[] sigma) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the eigenvalue steps do not converge.

### Example: Closeness of states

```java
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};
double[] one = {0, 0, 0, 0, 0, 0, 1, 0};   // the state |1>
System.out.printf("%.4f %.4f%n", Qinfo.fidelity(2, zero, zero), Qinfo.traceDistance(2, zero, one));
```

Output:

```
1.0000 1.0000
```

### hermitianEigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Call:** `Qinfo.hermitianEigenvalues(int d, double[] a) -> double[]`

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, row-major.

**Result:** The `d` eigenvalues,, from small to large. They have the same unit as the entries of `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, or the steps do not converge.

### hermitianEigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Call:** `Qinfo.hermitianEigen(int d, double[] a) -> Eigen`

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers.

**Result:** The eigenvalues, from small to large. The eigenvectors are the columns of the result `vectors`. The result is an `Eigen` value: `values()` and `vectors()`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, or the steps do not converge.

### psdSqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Call:** `Qinfo.psdSqrt(int d, double[] a) -> double[]`

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, positive semidefinite.

**Result:** The square root table, row-major. Multiplied by itself, it gives `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge.

### Example: Eigenvalues and matrix roots

```java
double[] quarter = {0.25, 0, 0, 0, 0, 0, 0.25, 0};
double[] root = Qinfo.psdSqrt(2, quarter);
System.out.printf("%.4f%n", root[0]);
```

Output:

```
0.5000
```

### shannonEntropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Call:** `Qinfo.shannonEntropy(double[] p) -> double`

**Inputs:** `p`: a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `p` is empty, has an entry that is not finite, or has a negative entry.

### vonNeumannEntropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Call:** `Qinfo.vonNeumannEntropy(int d, double[] rho) -> double`

**Inputs:** `d`: the size, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge.

### renyiEntropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Call:** `Qinfo.renyiEntropy(int d, double alpha, double[] rho) -> double`

**Inputs:** `d`: the size, from 1 to 64. `alpha`: the setting, finite and more than 0, without units. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian.

**Result:** One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.

**It fails when:** `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge.

### relativeEntropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Call:** `Qinfo.relativeEntropy(int d, double[] rho, double[] sigma) -> double`

**Inputs:** `d`: the size, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units.

**Result:** One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge.

### conditionalEntropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `Qinfo.conditionalEntropy(int da, int db, double[] rho) -> double`

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with a product of at most 64. `rho`: the joint density matrix, finite, Hermitian and positive semidefinite.

**Result:** One real number, in bits.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge.

### mutualInformation

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `Qinfo.mutualInformation(int da, int db, double[] rho) -> double`

**Inputs:** The same as `conditional_entropy`: `da`, `db` and `rho`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `conditional_entropy`.

### Example: Entropy

```java
double[] bell = {0.5, 0, 0, 0, 0, 0, 0.5, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0.5, 0, 0, 0, 0, 0, 0.5, 0};   // a Bell state
System.out.printf("%.4f%n", Qinfo.mutualInformation(2, 2, bell));   // in bits
```

Output:

```
2.0000
```

### haarState

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Call:** `Qinfo.haarState(int d, double[] normals) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units.

**Result:** A ket of length 1.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, or all the numbers are zero.

### haarUnitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Call:** `Qinfo.haarUnitary(int d, double[] normals) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units.

**Result:** A unitary table, row-major.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, or two columns depend on each other, so that one has length zero after the other is removed.

### Example: Random states

```java
double[] normals = {1, 0, 0, 0};   // 2*d numbers for d = 2
double[] ket = Qinfo.haarState(2, normals);
System.out.printf("%.4f%n", ket[0]);
```

Output:

```
1.0000
```

### choiFromKraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Call:** `Qinfo.choiFromKraus(int d, double[] kraus) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major.

**Result:** The Choi matrix, row-major. It is not divided by `d`.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite.

### superoperatorFromKraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Call:** `Qinfo.superoperatorFromKraus(int d, double[] kraus) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major.

**Result:** The table, row-major. It works on a state that is stored column by column.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite.

### ptmFromKraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Call:** `Qinfo.ptmFromKraus(int nQubits, double[] kraus) -> double[]`

**Inputs:** `n_qubits`: the number of qubits, from 1 to 3. `kraus`: the operators, each `2^n` by `2^n` finite complex numbers.

**Result:** The real table, row-major.

**It fails when:** `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite.

### krausFromChoi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Call:** `Qinfo.krausFromChoi(int d, double[] choi) -> Counted`

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `choi`: the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian.

**Result:** The number of operators, and the operators. The operators are not unique. The result is a `Counted` value: `count()` is the number and `out()` is the table.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge.

### superoperatorFromChoi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `Qinfo.superoperatorFromChoi(int d, double[] choi) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: `d` to the fourth power finite complex numbers.

**Result:** The superoperator.

**It fails when:** `d` is not valid, `choi` has the wrong size or an entry that is not finite.

### choiFromSuperoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `Qinfo.choiFromSuperoperator(int d, double[] superop) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 8. `superop`: `d` to the fourth power finite complex numbers.

**Result:** The Choi matrix.

**It fails when:** `d` is not valid, `superop` has the wrong size or an entry that is not finite.

### tracePreservingDefect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `Qinfo.tracePreservingDefect(int d, double[] choi) -> double`

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

### unitalDefect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `Qinfo.unitalDefect(int d, double[] choi) -> double`

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

### stinespringFromKraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `Qinfo.stinespringFromKraus(int d, double[] kraus) -> Counted`

**Inputs:** `d`: the dimension. `kraus`: the operators, each `d*d` finite complex numbers.

**Result:** The number of operators, and the tall table. The result is a `Counted` value: `count()` is the number and `out()` is the table.

**It fails when:** `d` is not valid, `kraus` is empty, incomplete or not finite.

### krausFromStinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `Qinfo.krausFromStinespring(int d, int n, double[] v) -> double[]`

**Inputs:** `d`: the dimension. `n`: the number of operators. `v`: the tall table, `n*d` by `d`, finite.

**Result:** The `n` operators.

**It fails when:** `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite.

### complementaryChannel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `Qinfo.complementaryChannel(int d, double[] kraus, double[] rho) -> Counted`

**Inputs:** `d`: the dimension. `kraus`: the operators, finite. `rho`: the state, `d*d` finite complex numbers.

**Result:** The number of operators `n`, and the `n` by `n` table. The result is a `Counted` value: `count()` is the number and `out()` is the table.

**It fails when:** an input is not valid.

### Example: Channel forms

```java
double[] identity = {1, 0, 0, 0, 0, 0, 1, 0};   // one Kraus operator
double[] choi = Qinfo.choiFromKraus(2, identity);
System.out.printf("%.4f%n", Qinfo.tracePreservingDefect(2, choi));
```

Output:

```
0.0000
```

### densityFromKet

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Call:** `Qinfo.densityFromKet(int d, double[] ket) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 64. `ket`: exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1.

**Result:** The density matrix, row-major.

**It fails when:** `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite.

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Call:** `Qinfo.purity(int d, double[] rho) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units.

**Result:** One real number. For a normal state it is from 1 divided by `d` up to 1.

**It fails when:** `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### Example: States

```java
double[] rho = Qinfo.densityFromKet(2, new double[] {1, 0, 0, 0});
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};
System.out.printf("%.4f %.4f%n", rho[0], Qinfo.purity(2, zero));
```

Output:

```
1.0000 1.0000
```

## Errors

Every error is one `QinfoException` with the kind (`ErrorKind`), the position of the argument, the name of the input at fault, a short reason and, when the library knows them, the expected and found counts. The process goes on after an error. A native library that cannot be found gives the kind `LIBRARY_NOT_FOUND`.

## Threads

Each call uses its own memory and keeps none, so many threads can call at once. The test `ErrorTest` runs 4 threads.

## Maven Central workflow

`.github/workflows/maven.yml` builds native libraries on the five platform runners above,
assembles one jar plus source and javadoc jars, and replays that jar on every runner.
A manual run builds and tests only. A `v<version>` tag may publish after every replay passes,
through the protected `maven-central` environment. The tag must match `Cargo.toml` and `pom.xml`.
A version already present on Maven Central is skipped. No publish was run for this change.

The maker of this library supplies environment secrets `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`
(the Central user token), `MAVEN_GPG_PRIVATE_KEY` (an armored signing key), and
`MAVEN_GPG_PASSPHRASE`. Missing secrets stop publication with a clear message.
Maven runs only in the release workflow.

## Release notes

- Version 0.1 of the Java binding. Not on Maven Central yet.

## Technical notes

- The tests are plain Java programs with a `main` method and no test framework, so the library has no Java dependency.
- Restricted-method warnings of `javac` are off in the gate (`-Xlint:-restricted`) because the binding must call the native linker; the run uses `--enable-native-access`.
- The project gate uses `javac`, `java` and `jar` offline.

### Tests

The gate compiles the Java code with warnings as errors, and runs the tests both with an explicit native path and from a jar with no native path: `CoverageTest` (the C list and the Java list agree), `ReplayTest` (every row of the reference table within its tolerance) and `ErrorTest` (errors and 4 threads). Run them from the root of the repository with `tools/gate.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
