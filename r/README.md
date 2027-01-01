# ricemathqinfo

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems. The library gives you entropies, distances between states, measures of entanglement, quantum channels and random states. You give it a density matrix (a table of complex numbers that describes a quantum state), and it gives back a number or a new table.

`ricemathqinfo` is the R package of this library. It calls the C library of ricemath-qinfo, so the numbers are the same as in the other languages. You need no knowledge of C or Rust to use it.

## Install

You need R 4.0 or later, a C compiler and the C library `libricemath_qinfo_capi` (the folder `capi` of the source). Build the C library once, then install the package from the folder `r` of the source:

```sh
cargo build --release -p ricemath-qinfo-capi
RICEMATH_QINFO_LIBDIR="$PWD/target/release" R CMD INSTALL r
```

`RICEMATH_QINFO_LIBDIR` is the folder that holds the C library. In your program, use this line:

```r
library(ricemathqinfo)
```

## Quick start

This program makes the state `|0>` of one qubit and prints its purity. Then it prints the purity and the entropy of a fully mixed state:

```r
library(ricemathqinfo)

rho <- density_from_ket(c(1, 0))
print(purity(rho))
mixed <- diag(2) / 2
print(purity(mixed))
print(von_neumann_entropy(mixed))
```

The program prints:

```text
[1] 1
[1] 0.5
[1] 1
```

This program shows an error. The entry `-0.5` is not a probability, so the call fails and R goes on:

```r
library(ricemathqinfo)

err <- tryCatch(shannon_entropy(c(0.5, -0.5)), error = function(e) e)
print(err$kind)
print(err$field)
```

The program prints:

```text
[1] "invalid_input"
[1] "p"
```

## Functions

A density matrix is a square R matrix of complex numbers, for example `diag(2) / 2` or `matrix(c(1, 0, 0, 0), 2, 2)`. A real matrix works too. R stores a matrix by column, and the package changes it to the row-major order of the C library for you. Entropies are in bits. The package uses 64-bit numbers (double).

These are the functions:

- [`qinfo_version`](#qinfo_version)
- [`hermitian_eigenvalues`](#hermitian_eigenvalues)
- [`hermitian_eigen`](#hermitian_eigen)
- [`psd_sqrt`](#psd_sqrt)
- [`density_from_ket`](#density_from_ket)
- [`purity`](#purity)
- [`kron`](#kron)
- [`partial_trace`](#partial_trace)
- [`partial_transpose`](#partial_transpose)
- [`negativity`](#negativity)
- [`log_negativity`](#log_negativity)
- [`shannon_entropy`](#shannon_entropy)
- [`von_neumann_entropy`](#von_neumann_entropy)
- [`renyi_entropy`](#renyi_entropy)
- [`relative_entropy`](#relative_entropy)
- [`fidelity`](#fidelity)
- [`trace_distance`](#trace_distance)
- [`bures_distance`](#bures_distance)
- [`concurrence`](#concurrence)
- [`entanglement_of_formation`](#entanglement_of_formation)
- [`bloch_vector`](#bloch_vector)
- [`density_from_bloch`](#density_from_bloch)
- [`pauli_expectation`](#pauli_expectation)
- [`qubit_channel_kraus`](#qubit_channel_kraus)
- [`apply_kraus`](#apply_kraus)
- [`depolarize`](#depolarize)
- [`choi_from_kraus`](#choi_from_kraus)
- [`superoperator_from_kraus`](#superoperator_from_kraus)
- [`ptm_from_kraus`](#ptm_from_kraus)
- [`kraus_from_choi`](#kraus_from_choi)
- [`haar_state`](#haar_state)
- [`haar_unitary`](#haar_unitary)
- [`process_fidelity`](#process_fidelity)
- [`average_gate_fidelity`](#average_gate_fidelity)
- [`ccnr_norm`](#ccnr_norm)
- [`realign`](#realign)
- [`choi_from_superoperator`](#choi_from_superoperator)
- [`superoperator_from_choi`](#superoperator_from_choi)
- [`trace_preserving_defect`](#trace_preserving_defect)
- [`unital_defect`](#unital_defect)
- [`complementary_channel`](#complementary_channel)
- [`stinespring_from_kraus`](#stinespring_from_kraus)
- [`kraus_from_stinespring`](#kraus_from_stinespring)
- [`concurrence_pure`](#concurrence_pure)
- [`i_concurrence`](#i_concurrence)
- [`conditional_entropy`](#conditional_entropy)
- [`mutual_information`](#mutual_information)
- [`density_from_gell_mann`](#density_from_gell_mann)
- [`gell_mann_vector`](#gell_mann_vector)
- [`generalized_amplitude_damping_kraus`](#generalized_amplitude_damping_kraus)
- [`pauli_channel_kraus`](#pauli_channel_kraus)
- [`hilbert_schmidt_distance`](#hilbert_schmidt_distance)
- [`jensen_shannon_divergence`](#jensen_shannon_divergence)
- [`partial_trace_multi`](#partial_trace_multi)
- [`permute_subsystems`](#permute_subsystems)

### qinfo_version

```r
qinfo_version()  # one character string
```

Returns the version of the linked C library. It takes no arguments and cannot fail.
The name keeps it distinct from R's built-in `version` object.

### hermitian_eigenvalues

```r
hermitian_eigenvalues(a)  # numeric vector, d values
```

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, row-major. `values`: room for `d` real numbers. `work`: work space of at least `d*d` entries.

**Result:** The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge.

### hermitian_eigen

```r
hermitian_eigen(a)  # list(values, vectors)
```

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers. `values`: room for `d` real numbers. `vectors`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge.

### psd_sqrt

```r
psd_sqrt(a)  # complex matrix
```

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, positive semidefinite. `out`: room for `d*d` entries. `work`: work space of at least `2*d*d` entries.

**Result:** The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

### density_from_ket

```r
density_from_ket(ket)  # ket: complex vector; result: complex matrix
```

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Inputs:** `d`: the dimension, from 1 to 64. `ket`: exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. `out`: room for `d*d` entries.

**Result:** The density matrix, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short.

### purity

```r
purity(rho)
```

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units.

**Result:** One real number. For a normal state it is from 1 divided by `d` up to 1.

**It fails when:** `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### kron

```r
kron(a, b)  # complex matrix
```

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Inputs:** `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries.

**Result:** The joint table, written into `out`, row-major. The first system is the most significant.

**It fails when:** `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short.

### partial_trace

```r
partial_trace(rho, da, db, keep = "A")  # keep is "A" or "B"
```

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `keep`: the part to keep (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the kept table.

**Result:** The table of the kept part, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

### partial_transpose

```r
partial_transpose(rho, da, db, which = "B")  # which is "A" or "B"
```

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `which`: the part to flip (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the same number of entries.

**Result:** The flipped table, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

### negativity

```r
negativity(rho, da, db)
```

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64. `rho`: the joint density matrix, finite and Hermitian, without units. `work`: work space of at least `2*(da*db)` squared entries.

**Result:** One real number, 0 or more, without units. 0 means that the test finds no entanglement.

**It fails when:** a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

### log_negativity

```r
log_negativity(rho, da, db)
```

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Inputs:** The same as `negativity`: `da`, `db`, `rho` and `work`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero.

### shannon_entropy

```r
shannon_entropy(p)  # p: numeric vector
```

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Inputs:** `p`: a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `p` is empty, has an entry that is not finite, or has a negative entry.

### von_neumann_entropy

```r
von_neumann_entropy(rho)
```

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Inputs:** `d`: the size, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

### renyi_entropy

```r
renyi_entropy(rho, alpha)
```

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Inputs:** `d`: the size, from 1 to 64. `alpha`: the setting, finite and more than 0, without units. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.

**It fails when:** `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

### relative_entropy

```r
relative_entropy(rho, sigma)
```

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Inputs:** `d`: the size, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units. `work`: work space of at least `3*d*d` entries.

**Result:** One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

### fidelity

```r
fidelity(rho, sigma)
```

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to 1. 1 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

### trace_distance

```r
trace_distance(rho, sigma)
```

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. `work`: work space of at least `2*d*d` entries.

**Result:** One real number from 0 to 1 for states. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

### bures_distance

```r
bures_distance(rho, sigma)
```

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to the square root of 2. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

### concurrence

```r
concurrence(rho)
```

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

### entanglement_of_formation

```r
entanglement_of_formation(rho)
```

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

### bloch_vector

```r
bloch_vector(rho)  # numeric vector (x, y, z)
```

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Inputs:** `rho`: the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian.

**Result:** Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.

**It fails when:** `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian.

### density_from_bloch

```r
density_from_bloch(r)  # r: numeric vector of 3; result: 2 x 2 complex matrix
```

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Inputs:** `r`: three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. `out`: room for at least 4 complex numbers.

**Result:** The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.

**It fails when:** a number of `r` is not finite, or `out` has fewer than 4 entries.

### pauli_expectation

```r
pauli_expectation(paulis, rho)  # paulis: for example c("X", "Z")
```

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Inputs:** `paulis`: a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. `rho`: the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units.

**Result:** One real number, without units. For a normal state it is between -1 and 1.

**It fails when:** the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### qubit_channel_kraus

```r
qubit_channel_kraus(channel, p)  # channel: "bit_flip", "phase_flip", "bit_phase_flip", "depolarizing", "amplitude_damping" or "phase_damping"; result: list of 2 x 2 matrices
```

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Inputs:** `channel`: the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). `p`: the strength of the noise, without units, from 0 to 1. `out`: room for at least 16 complex numbers.

**Result:** The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.

**It fails when:** `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries.

### apply_kraus

```r
apply_kraus(kraus, rho)  # kraus: list of d x d matrices
```

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short.

### depolarize

```r
depolarize(rho, p)
```

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Inputs:** `d`: the dimension, from 1 to 64. `p`: the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

### choi_from_kraus

```r
choi_from_kraus(kraus)  # kraus: list of d x d matrices
```

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The Choi matrix, written into `out`, row-major. It is not divided by `d`.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

### superoperator_from_kraus

```r
superoperator_from_kraus(kraus)  # kraus: list of d x d matrices
```

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The table, written into `out`, row-major. It works on a state that is stored column by column.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

### ptm_from_kraus

```r
ptm_from_kraus(kraus, n_qubits)  # real matrix
```

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Inputs:** `n_qubits`: the number of qubits, from 1 to 3. `kraus`: the operators, each `2^n` by `2^n` finite complex numbers. `out`: room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. `work`: work space of `3*d*d` entries.

**Result:** The real table, written into `out`, row-major.

**It fails when:** `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short.

### kraus_from_choi

```r
kraus_from_choi(choi)  # list of d x d matrices
```

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `choi`: the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. `out`: room for `d` to the fourth power entries. `work`: work space of twice that size.

**Result:** The number of operators, and the operators in `out`. The operators are not unique.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

### haar_state

```r
haar_state(normals)  # normals: 2*d standard normal numbers; result: complex vector
```

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d` complex numbers.

**Result:** A ket of length 1, written into `out`.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero.

### haar_unitary

```r
haar_unitary(normals)  # normals: 2*d*d standard normal numbers; result: d x d complex matrix
```

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d*d` complex numbers.

**Result:** A unitary table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed.

### process_fidelity

```r
process_fidelity(kraus, target)
```

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Inputs:** `kraus`: a list of the d x d Kraus operators of the channel. `target`: the d x d matrix of the wanted gate.

**Result:** One number, without units. 1 means the channel is the gate.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
print(process_fidelity(list(diag(2)), diag(2)))
```

The program prints:

```text
[1] 1
```

### average_gate_fidelity

```r
average_gate_fidelity(kraus, target)
```

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Inputs:** `kraus`: a list of the d x d Kraus operators. `target`: the d x d matrix of the wanted gate.

**Result:** One number, without units. 1 means a perfect gate.

**It fails when:** the same inputs are wrong as for `process_fidelity`. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
k <- pauli_channel_kraus(0.25, 0, 0)
print(average_gate_fidelity(k, diag(2)))
```

The program prints:

```text
[1] 0.8333333
```

### ccnr_norm

```r
ccnr_norm(rho, da, db)
```

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Inputs:** `rho`: the joint matrix, (da*db) x (da*db). `da`, `db`: the sizes of the two parts.

**Result:** One number, 0 or more, without units.

**It fails when:** a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
bell <- matrix(c(1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1) / 2, 4L, 4L)
print(ccnr_norm(bell, 2L, 2L))
```

The program prints:

```text
[1] 2
```

### realign

```r
realign(rho, da, db)
```

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Inputs:** `rho`: the joint matrix, (da*db) x (da*db). `da`, `db`: the sizes of the two parts.

**Result:** A complex matrix, (da*da) x (db*db).

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
bell <- matrix(c(1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1) / 2, 4L, 4L)
print(Re(realign(bell, 2L, 2L)))
```

The program prints:

```text
     [,1] [,2] [,3] [,4]
[1,]  0.5  0.0  0.0  0.0
[2,]  0.0  0.5  0.0  0.0
[3,]  0.0  0.0  0.5  0.0
[4,]  0.0  0.0  0.0  0.5
```

### choi_from_superoperator

```r
choi_from_superoperator(superop)
```

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Inputs:** `superop`: the d^2 x d^2 superoperator matrix (d from 1 to 8).

**Result:** The Choi matrix, a d^2 x d^2 complex matrix.

**It fails when:** `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
s <- superoperator_from_kraus(list(diag(2)))
print(Re(diag(choi_from_superoperator(s))))
```

The program prints:

```text
[1] 1 0 0 1
```

### superoperator_from_choi

```r
superoperator_from_choi(choi)
```

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Inputs:** `choi`: the d^2 x d^2 Choi matrix (d from 1 to 8).

**Result:** The superoperator, a d^2 x d^2 complex matrix.

**It fails when:** `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
choi <- choi_from_kraus(list(diag(2)))
print(Re(diag(superoperator_from_choi(choi))))
```

The program prints:

```text
[1] 1 1 1 1
```

### trace_preserving_defect

```r
trace_preserving_defect(choi)
```

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Inputs:** `choi`: the d^2 x d^2 Choi matrix (d from 1 to 8).

**Result:** One number, 0 or more, without units. 0 means trace preserving.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
choi <- choi_from_kraus(list(diag(2)))
print(trace_preserving_defect(choi))
```

The program prints:

```text
[1] 0
```

### unital_defect

```r
unital_defect(choi)
```

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Inputs:** `choi`: the d^2 x d^2 Choi matrix (d from 1 to 8).

**Result:** One number, 0 or more, without units. 0 means unital.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
choi <- choi_from_kraus(list(diag(2)))
print(unital_defect(choi))
```

The program prints:

```text
[1] 0
```

### complementary_channel

```r
complementary_channel(kraus, rho)
```

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Inputs:** `kraus`: a list of the d x d Kraus operators. `rho`: the d x d state.

**Result:** The n x n complex matrix, with n the number of operators.

**It fails when:** an input is not valid, or `out` or `work` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
k <- pauli_channel_kraus(0.25, 0, 0)
zero <- matrix(c(1, 0, 0, 0), 2L, 2L)
print(Re(diag(complementary_channel(k, zero))))
```

The program prints:

```text
[1] 0.75 0.25 0.00 0.00
```

### stinespring_from_kraus

```r
stinespring_from_kraus(kraus)
```

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Inputs:** `kraus`: a list of the d x d Kraus operators.

**Result:** A tall complex matrix with n*d rows and d columns: the operators one above the other.

**It fails when:** `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
k <- pauli_channel_kraus(0.25, 0, 0)
v <- stinespring_from_kraus(k)
print(dim(v))
```

The program prints:

```text
[1] 8 2
```

### kraus_from_stinespring

```r
kraus_from_stinespring(v, d, n = nrow(v) %/% d)
```

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Inputs:** `v`: the tall matrix, (n*d) x d. `d`: the dimension. `n`: the number of operators.

**Result:** A list of n complex d x d matrices.

**It fails when:** `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
k <- pauli_channel_kraus(0.25, 0, 0)
v <- stinespring_from_kraus(k)
back <- kraus_from_stinespring(v, 2L)
print(length(back))
print(Re(back[[1]]))
```

The program prints:

```text
[1] 4
          [,1]      [,2]
[1,] 0.8660254 0.0000000
[2,] 0.0000000 0.8660254
```

### concurrence_pure

```r
concurrence_pure(psi)
```

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Inputs:** `psi`: the ket of two qubits, a vector of 4 complex numbers.

**Result:** One number from 0 to 1.

**It fails when:** `psi` does not have 4 entries, has an entry that is not finite, or has length zero. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
print(concurrence_pure(c(1, 0, 0, 1) / sqrt(2)))
```

The program prints:

```text
[1] 1
```

### i_concurrence

```r
i_concurrence(psi, da, db)
```

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Inputs:** `psi`: the ket, a vector of da*db complex numbers. `da`, `db`: the sizes of the parts.

**Result:** One number, without units.

**It fails when:** a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
print(i_concurrence(c(1, 0, 0, 1) / sqrt(2), 2L, 2L))
```

The program prints:

```text
[1] 1
```

### conditional_entropy

```r
conditional_entropy(rho, da, db)
```

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Inputs:** `rho`: the joint density matrix. `da`, `db`: the sizes of the parts.

**Result:** One number, in bits.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
bell <- matrix(c(1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1) / 2, 4L, 4L)
print(conditional_entropy(bell, 2L, 2L))
```

The program prints:

```text
[1] -1
```

### mutual_information

```r
mutual_information(rho, da, db)
```

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Inputs:** `rho`: the joint density matrix. `da`, `db`: the sizes of the parts.

**Result:** One number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `conditional_entropy`. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
bell <- matrix(c(1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1) / 2, 4L, 4L)
print(mutual_information(bell, 2L, 2L))
```

The program prints:

```text
[1] 2
```

### density_from_gell_mann

```r
density_from_gell_mann(r, d)
```

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Inputs:** `r`: d*d-1 real numbers. `d`: the dimension, 2 to 64.

**Result:** The d x d complex density matrix.

**It fails when:** `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
print(Re(density_from_gell_mann(c(0, 0, 1), 2L)))
```

The program prints:

```text
     [,1] [,2]
[1,]    1    0
[2,]    0    0
```

### gell_mann_vector

```r
gell_mann_vector(rho)
```

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Inputs:** `rho`: the d x d density matrix (d from 2 to 64).

**Result:** A vector of d*d-1 real numbers.

**It fails when:** `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
zero <- matrix(c(1, 0, 0, 0), 2L, 2L)
print(gell_mann_vector(zero))
```

The program prints:

```text
[1] 0 0 1
```

### generalized_amplitude_damping_kraus

```r
generalized_amplitude_damping_kraus(gamma, p)
```

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Inputs:** `gamma`: the damping, 0 to 1. `p`: the share of the first level, 0 to 1.

**Result:** A list of 4 complex 2 x 2 matrices.

**It fails when:** `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
k <- generalized_amplitude_damping_kraus(0.5, 0.5)
print(length(k))
print(Re(k[[1]]))
```

The program prints:

```text
[1] 4
          [,1] [,2]
[1,] 0.7071068  0.0
[2,] 0.0000000  0.5
```

### pauli_channel_kraus

```r
pauli_channel_kraus(px, py, pz)
```

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Inputs:** `px`, `py`, `pz`: the chances of X, Y and Z errors, each 0 to 1, with a sum of at most 1.

**Result:** A list of 4 complex 2 x 2 matrices.

**It fails when:** a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
k <- pauli_channel_kraus(0.25, 0, 0)
print(length(k))
print(Re(k[[2]]))
```

The program prints:

```text
[1] 4
     [,1] [,2]
[1,]  0.0  0.5
[2,]  0.5  0.0
```

### hilbert_schmidt_distance

```r
hilbert_schmidt_distance(rho, sigma)
```

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Inputs:** `rho`, `sigma`: two Hermitian d x d matrices.

**Result:** One number, 0 or more.

**It fails when:** `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
zero <- matrix(c(1, 0, 0, 0), 2L, 2L)
print(hilbert_schmidt_distance(zero, diag(2) / 2))
```

The program prints:

```text
[1] 0.7071068
```

### jensen_shannon_divergence

```r
jensen_shannon_divergence(rho, sigma)
```

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Inputs:** `rho`, `sigma`: two density matrices, d x d.

**Result:** One number from 0 to 1, in bits.

**It fails when:** `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
zero <- matrix(c(1, 0, 0, 0), 2L, 2L)
print(jensen_shannon_divergence(zero, diag(c(0, 1))))
```

The program prints:

```text
[1] 1
```

### partial_trace_multi

```r
partial_trace_multi(rho, dims, keep)
```

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Inputs:** `rho`: the joint matrix. `dims`: the size of each part. `keep`: one number for each part: not 0 keeps the part, 0 traces it out.

**Result:** The kept matrix, a complex square matrix.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
bell <- matrix(c(1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1) / 2, 4L, 4L)
print(Re(partial_trace_multi(bell, c(2, 2), c(1, 0))))
```

The program prints:

```text
     [,1] [,2]
[1,]  0.5  0.0
[2,]  0.0  0.5
```

### permute_subsystems

```r
permute_subsystems(rho, dims, perm)
```

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Inputs:** `rho`: the joint matrix. `dims`: the size of each part. `perm`: the new order, counted from 0: output part s is input part `perm[s]`.

**Result:** The reordered complex matrix.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The R function stops with an error of class `ricemathqinfo_error`. The R function sizes the output and work space by itself.

**Example:**

```r
library(ricemathqinfo)
bell <- matrix(c(1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1) / 2, 4L, 4L)
print(Re(permute_subsystems(bell, c(2, 2), c(1, 0))))
```

The program prints:

```text
     [,1] [,2] [,3] [,4]
[1,]  0.5    0    0  0.5
[2,]  0.0    0    0  0.0
[3,]  0.0    0    0  0.0
[4,]  0.5    0    0  0.5
```

## Errors

When the C library rejects an input, the R function stops with an error of class `ricemathqinfo_error`. R itself goes on: catch the error with `tryCatch`. The error has these fields:

- `message`: the function, the kind, the argument and a short reason.
- `status`: the number of the error from the C library.
- `kind`: the kind as text, `invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown_error`.
- `field`: the name of the argument that is wrong.
- `reason`: a short text that gives the cause.

## Number types

The package works with 64-bit numbers (double). The `_f32` forms of the C library are not in this package.

## Accuracy

The results agree with the values of the C library. The tests of the package replay a large table of cases and compare each result bit for bit.

## Release notes

Newest first. This list shows only what a user of the R package can see.

- **R 0.1.1:** first version of `ricemathqinfo`. It has 31 functions of the Rust crate, for R.

Read the [full change log](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md) for all releases.

## Source

The source of this package is in the folder [r](https://github.com/ricemath/ricemath-qinfo/tree/main/r).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
