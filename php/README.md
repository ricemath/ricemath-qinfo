# qinfo, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. The library does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

The package `ricemath/qinfo` is the PHP binding. It calls the C library of this repository with the FFI extension of PHP. It needs PHP 8.2 or later with `ext-ffi`, and no other package. The namespace is `RiceMath\Qinfo`. It is not on Packagist: you install it from a copy of this repository.

## Install

1. Copy the folder `php/` of this repository to your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-qinfo-capi`. This makes `target/release/libricemath_qinfo_capi.so` (`.dylib` on macOS, `.dll` on Windows).
3. Tell the package where the library is. It looks in this order: the variable `RICEMATH_QINFO_LIB` (a file path), then the folder `php/lib/`, then the system search path of your operating system. When none works, the exception names each place it tried.
4. Add the folder as a Composer path repository in the `composer.json` of your project, then run `composer require ricemath/qinfo:@dev`:

```json
{
    "repositories": [{"type": "path", "url": "php"}]
}
```

Without Composer, use `require 'php/src/autoload.php';`.

### The setting ffi.enable

PHP allows FFI on the command line by default. For a web server (PHP-FPM or Apache) the setting `ffi.enable` is `preload` by default, and then only a preload script can use FFI. There are two ways:

- Set `ffi.enable=1` in `php.ini`. Then every script may use FFI. Use this only when all PHP code on the server is yours.
- Keep `ffi.enable=preload` and load the package in a preload script: set `opcache.preload` to a file that does `require '/path/to/php/src/autoload.php';` and loads the classes of `php/src/`. The classes of the package are then ready in every request.

The command line test needs `php -d ffi.enable=1`.

## Quick start

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Qinfo\Qinfo;

$mixed = [0.5, 0, 0, 0, 0, 0, 0.5, 0];   // one qubit, half and half
echo Qinfo::purity(2, $mixed), "\n";
echo Qinfo::vonNeumannEntropy(2, $mixed), "\n";
```

Output:

```
0.5
1
```

## Functions

Every function of the C library is a static method of the class `Qinfo`. The name is the C name without `rm_qinfo_`, in camel case: `rm_qinfo_von_neumann_entropy` is `vonNeumannEntropy`. Each method has a double form and a float form: the float form has the suffix `F32` (the C name with `_f32`), for example `vonNeumannEntropyF32`. It uses single precision numbers inside the library. A complex matrix or vector is a list of interleaved pairs (real part, imaginary part), row-major. The dimension `d` is the side of the matrix. You need not give work buffers: the package makes them, and makes them larger when the library asks. Entropies are in bits. The method `Qinfo::version()` gives the version of the native library.

A function that gives one number returns a `float`. A function that gives a table returns a list of floats. A function that also gives a count returns a `Counted` object with the fields `count` and `out`. `hermitianEigen` returns an `Eigen` object with `values` and `vectors`. The choices are enums: `Subsystem` (A or B), `Pauli` (I, X, Y, Z) and `QubitChannel`.

Two C functions have no PHP method, because the exception carries what they give (they are in `php/not-in-this-package.tsv`):

- `rm_qinfo_error_kind` (the kind of an error code): the exception has `kind`.
- `rm_qinfo_error_kind_name` (the name of that kind): the enum `ErrorKind` has the names.

The library has no call that returns a standard deviation, no `bulk` call and no `batch` call now. When it gets such a call, the table below shows it, and the result has the value, the standard deviation and its note.

### Table of functions

<!-- table:begin (made by tools/gen_php.py) -->
| Method (and `F32` form) | Inputs | Result |
| --- | --- | --- |
| `hermitianEigenvalues` | `$d`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `hermitianEigen` | `$d`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit | `Eigen`: `values` and `vectors`, no unit |
| `psdSqrt` | `$d`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `densityFromKet` | `$d`: a size, whole number; `$ket`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `purity` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | float, no unit |
| `kron` | `$da`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit; `$db`: a size, whole number; `$b`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `partialTrace` | `$da`: a size, whole number; `$db`: a size, whole number; `$keep`: a choice or a whole number; `$rho`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `partialTranspose` | `$da`: a size, whole number; `$db`: a size, whole number; `$which`: a choice or a whole number; `$rho`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `negativity` | `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | float, no unit |
| `logNegativity` | `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | float, bits |
| `shannonEntropy` | `$p`: real numbers, no unit | float, bits |
| `vonNeumannEntropy` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | float, bits |
| `renyiEntropy` | `$d`: a size, whole number; `$alpha`: real number, no unit; `$rho`: complex numbers as re, im pairs, no unit | float, bits |
| `relativeEntropy` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit | float, bits |
| `fidelity` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit | float, no unit |
| `traceDistance` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit | float, no unit |
| `buresDistance` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit | float, no unit |
| `concurrence` | `$rho`: complex numbers as re, im pairs, no unit | float, no unit |
| `entanglementOfFormation` | `$rho`: complex numbers as re, im pairs, no unit | float, bits |
| `blochVector` | `$rho`: complex numbers as re, im pairs, no unit | list of 3 floats, no unit |
| `densityFromBloch` | `$r`: real numbers, no unit | list of floats, no unit |
| `pauliExpectation` | `$paulis`: list of choices; `$rho`: complex numbers as re, im pairs, no unit | float, no unit |
| `qubitChannelKraus` | `$channel`: a choice or a whole number; `$p`: real number, no unit | `Counted`: `count` and `out` (complex pairs), no unit |
| `applyKraus` | `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$rho`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `depolarize` | `$d`: a size, whole number; `$p`: real number, no unit; `$rho`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `choiFromKraus` | `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `superoperatorFromKraus` | `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `ptmFromKraus` | `$n_qubits`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `krausFromChoi` | `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit | `Counted`: `count` and `out` (complex pairs), no unit |
| `haarState` | `$d`: a size, whole number; `$normals`: real numbers, no unit | list of floats, no unit |
| `haarUnitary` | `$d`: a size, whole number; `$normals`: real numbers, no unit | list of floats, no unit |
| `gellMannVector` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `densityFromGellMann` | `$d`: a size, whole number; `$r`: real numbers, no unit | list of floats, no unit |
| `pauliChannelKraus` | `$px`: real number, no unit; `$py`: real number, no unit; `$pz`: real number, no unit | `Counted`: `count` and `out` (complex pairs), no unit |
| `generalizedAmplitudeDampingKraus` | `$gamma`: real number, no unit; `$p`: real number, no unit | `Counted`: `count` and `out` (complex pairs), no unit |
| `processFidelity` | `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$target`: complex numbers as re, im pairs, no unit | float, no unit |
| `averageGateFidelity` | `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$target`: complex numbers as re, im pairs, no unit | float, no unit |
| `partialTraceMulti` | `$dims`: list of sizes, whole numbers; `$keep`: list of choices; `$rho`: complex numbers as re, im pairs, no unit | `Counted`: `count` and `out` (complex pairs), no unit |
| `permuteSubsystems` | `$dims`: list of sizes, whole numbers; `$perm`: list of sizes, whole numbers; `$rho`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `concurrencePure` | `$psi`: complex numbers as re, im pairs, no unit | float, no unit |
| `iConcurrence` | `$da`: a size, whole number; `$db`: a size, whole number; `$psi`: complex numbers as re, im pairs, no unit | float, no unit |
| `conditionalEntropy` | `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | float, bits |
| `mutualInformation` | `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | float, bits |
| `hilbertSchmidtDistance` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit | float, no unit |
| `jensenShannonDivergence` | `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit | float, bits |
| `realign` | `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `ccnrNorm` | `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit | float, no unit |
| `superoperatorFromChoi` | `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `choiFromSuperoperator` | `$d`: a size, whole number; `$superop`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `tracePreservingDefect` | `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit | float, no unit |
| `unitalDefect` | `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit | float, no unit |
| `stinespringFromKraus` | `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit | `Counted`: `count` and `out` (complex pairs), no unit |
| `krausFromStinespring` | `$d`: a size, whole number; `$n`: a size, whole number; `$v`: complex numbers as re, im pairs, no unit | list of floats, no unit |
| `complementaryChannel` | `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$rho`: complex numbers as re, im pairs, no unit | `Counted`: `count` and `out` (complex pairs), no unit |
<!-- table:end -->

### Function sections

<!-- sections:begin (made by tools/gen_php.py) -->
### hermitianEigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Call:** `Qinfo::hermitianEigenvalues(int $d, array $a): array` and `Qinfo::hermitianEigenvaluesF32`

**Inputs:** `$d`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### hermitianEigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Call:** `Qinfo::hermitianEigen(int $d, array $a): Eigen` and `Qinfo::hermitianEigenF32`

**Inputs:** `$d`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit.

**Result:** `Eigen`: `values` and `vectors`, no unit.

### psdSqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Call:** `Qinfo::psdSqrt(int $d, array $a): array` and `Qinfo::psdSqrtF32`

**Inputs:** `$d`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### densityFromKet

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Call:** `Qinfo::densityFromKet(int $d, array $ket): array` and `Qinfo::densityFromKetF32`

**Inputs:** `$d`: a size, whole number; `$ket`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Call:** `Qinfo::purity(int $d, array $rho): float` and `Qinfo::purityF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Call:** `Qinfo::kron(int $da, array $a, int $db, array $b): array` and `Qinfo::kronF32`

**Inputs:** `$da`: a size, whole number; `$a`: complex numbers as re, im pairs, no unit; `$db`: a size, whole number; `$b`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### partialTrace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Call:** `Qinfo::partialTrace(int $da, int $db, Subsystem $keep, array $rho): array` and `Qinfo::partialTraceF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$keep`: a choice or a whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### partialTranspose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Call:** `Qinfo::partialTranspose(int $da, int $db, Subsystem $which, array $rho): array` and `Qinfo::partialTransposeF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$which`: a choice or a whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Call:** `Qinfo::negativity(int $da, int $db, array $rho): float` and `Qinfo::negativityF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### logNegativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Call:** `Qinfo::logNegativity(int $da, int $db, array $rho): float` and `Qinfo::logNegativityF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### shannonEntropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Call:** `Qinfo::shannonEntropy(array $p): float` and `Qinfo::shannonEntropyF32`

**Inputs:** `$p`: real numbers, no unit.

**Result:** float, bits.

### vonNeumannEntropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Call:** `Qinfo::vonNeumannEntropy(int $d, array $rho): float` and `Qinfo::vonNeumannEntropyF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### renyiEntropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Call:** `Qinfo::renyiEntropy(int $d, float $alpha, array $rho): float` and `Qinfo::renyiEntropyF32`

**Inputs:** `$d`: a size, whole number; `$alpha`: real number, no unit; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### relativeEntropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Call:** `Qinfo::relativeEntropy(int $d, array $rho, array $sigma): float` and `Qinfo::relativeEntropyF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Call:** `Qinfo::fidelity(int $d, array $rho, array $sigma): float` and `Qinfo::fidelityF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### traceDistance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Call:** `Qinfo::traceDistance(int $d, array $rho, array $sigma): float` and `Qinfo::traceDistanceF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### buresDistance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Call:** `Qinfo::buresDistance(int $d, array $rho, array $sigma): float` and `Qinfo::buresDistanceF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Call:** `Qinfo::concurrence(array $rho): float` and `Qinfo::concurrenceF32`

**Inputs:** `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### entanglementOfFormation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Call:** `Qinfo::entanglementOfFormation(array $rho): float` and `Qinfo::entanglementOfFormationF32`

**Inputs:** `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### blochVector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Call:** `Qinfo::blochVector(array $rho): array` and `Qinfo::blochVectorF32`

**Inputs:** `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of 3 floats, no unit.

### densityFromBloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Call:** `Qinfo::densityFromBloch(array $r): array` and `Qinfo::densityFromBlochF32`

**Inputs:** `$r`: real numbers, no unit.

**Result:** list of floats, no unit.

### pauliExpectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Call:** `Qinfo::pauliExpectation(array $paulis, array $rho): float` and `Qinfo::pauliExpectationF32`

**Inputs:** `$paulis`: list of choices; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### qubitChannelKraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Call:** `Qinfo::qubitChannelKraus(QubitChannel $channel, float $p): Counted` and `Qinfo::qubitChannelKrausF32`

**Inputs:** `$channel`: a choice or a whole number; `$p`: real number, no unit.

**Result:** `Counted`: `count` and `out` (complex pairs), no unit.

### applyKraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Call:** `Qinfo::applyKraus(int $d, array $kraus, array $rho): array` and `Qinfo::applyKrausF32`

**Inputs:** `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Call:** `Qinfo::depolarize(int $d, float $p, array $rho): array` and `Qinfo::depolarizeF32`

**Inputs:** `$d`: a size, whole number; `$p`: real number, no unit; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### choiFromKraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Call:** `Qinfo::choiFromKraus(int $d, array $kraus): array` and `Qinfo::choiFromKrausF32`

**Inputs:** `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### superoperatorFromKraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Call:** `Qinfo::superoperatorFromKraus(int $d, array $kraus): array` and `Qinfo::superoperatorFromKrausF32`

**Inputs:** `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### ptmFromKraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Call:** `Qinfo::ptmFromKraus(int $n_qubits, array $kraus): array` and `Qinfo::ptmFromKrausF32`

**Inputs:** `$n_qubits`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### krausFromChoi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Call:** `Qinfo::krausFromChoi(int $d, array $choi): Counted` and `Qinfo::krausFromChoiF32`

**Inputs:** `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit.

**Result:** `Counted`: `count` and `out` (complex pairs), no unit.

### haarState

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Call:** `Qinfo::haarState(int $d, array $normals): array` and `Qinfo::haarStateF32`

**Inputs:** `$d`: a size, whole number; `$normals`: real numbers, no unit.

**Result:** list of floats, no unit.

### haarUnitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Call:** `Qinfo::haarUnitary(int $d, array $normals): array` and `Qinfo::haarUnitaryF32`

**Inputs:** `$d`: a size, whole number; `$normals`: real numbers, no unit.

**Result:** list of floats, no unit.

### gellMannVector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `Qinfo::gellMannVector(int $d, array $rho): array` and `Qinfo::gellMannVectorF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### densityFromGellMann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `Qinfo::densityFromGellMann(int $d, array $r): array` and `Qinfo::densityFromGellMannF32`

**Inputs:** `$d`: a size, whole number; `$r`: real numbers, no unit.

**Result:** list of floats, no unit.

### pauliChannelKraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `Qinfo::pauliChannelKraus(float $px, float $py, float $pz): Counted` and `Qinfo::pauliChannelKrausF32`

**Inputs:** `$px`: real number, no unit; `$py`: real number, no unit; `$pz`: real number, no unit.

**Result:** `Counted`: `count` and `out` (complex pairs), no unit.

### generalizedAmplitudeDampingKraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `Qinfo::generalizedAmplitudeDampingKraus(float $gamma, float $p): Counted` and `Qinfo::generalizedAmplitudeDampingKrausF32`

**Inputs:** `$gamma`: real number, no unit; `$p`: real number, no unit.

**Result:** `Counted`: `count` and `out` (complex pairs), no unit.

### processFidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `Qinfo::processFidelity(int $d, array $kraus, array $target): float` and `Qinfo::processFidelityF32`

**Inputs:** `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$target`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### averageGateFidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `Qinfo::averageGateFidelity(int $d, array $kraus, array $target): float` and `Qinfo::averageGateFidelityF32`

**Inputs:** `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$target`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### partialTraceMulti

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `Qinfo::partialTraceMulti(array $dims, array $keep, array $rho): Counted` and `Qinfo::partialTraceMultiF32`

**Inputs:** `$dims`: list of sizes, whole numbers; `$keep`: list of choices; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** `Counted`: `count` and `out` (complex pairs), no unit.

### permuteSubsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `Qinfo::permuteSubsystems(array $dims, array $perm, array $rho): array` and `Qinfo::permuteSubsystemsF32`

**Inputs:** `$dims`: list of sizes, whole numbers; `$perm`: list of sizes, whole numbers; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### concurrencePure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `Qinfo::concurrencePure(array $psi): float` and `Qinfo::concurrencePureF32`

**Inputs:** `$psi`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### iConcurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `Qinfo::iConcurrence(int $da, int $db, array $psi): float` and `Qinfo::iConcurrenceF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$psi`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### conditionalEntropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `Qinfo::conditionalEntropy(int $da, int $db, array $rho): float` and `Qinfo::conditionalEntropyF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### mutualInformation

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `Qinfo::mutualInformation(int $da, int $db, array $rho): float` and `Qinfo::mutualInformationF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### hilbertSchmidtDistance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `Qinfo::hilbertSchmidtDistance(int $d, array $rho, array $sigma): float` and `Qinfo::hilbertSchmidtDistanceF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### jensenShannonDivergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `Qinfo::jensenShannonDivergence(int $d, array $rho, array $sigma): float` and `Qinfo::jensenShannonDivergenceF32`

**Inputs:** `$d`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit; `$sigma`: complex numbers as re, im pairs, no unit.

**Result:** float, bits.

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `Qinfo::realign(int $da, int $db, array $rho): array` and `Qinfo::realignF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### ccnrNorm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `Qinfo::ccnrNorm(int $da, int $db, array $rho): float` and `Qinfo::ccnrNormF32`

**Inputs:** `$da`: a size, whole number; `$db`: a size, whole number; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### superoperatorFromChoi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `Qinfo::superoperatorFromChoi(int $d, array $choi): array` and `Qinfo::superoperatorFromChoiF32`

**Inputs:** `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### choiFromSuperoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `Qinfo::choiFromSuperoperator(int $d, array $superop): array` and `Qinfo::choiFromSuperoperatorF32`

**Inputs:** `$d`: a size, whole number; `$superop`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### tracePreservingDefect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `Qinfo::tracePreservingDefect(int $d, array $choi): float` and `Qinfo::tracePreservingDefectF32`

**Inputs:** `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### unitalDefect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `Qinfo::unitalDefect(int $d, array $choi): float` and `Qinfo::unitalDefectF32`

**Inputs:** `$d`: a size, whole number; `$choi`: complex numbers as re, im pairs, no unit.

**Result:** float, no unit.

### stinespringFromKraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `Qinfo::stinespringFromKraus(int $d, array $kraus): Counted` and `Qinfo::stinespringFromKrausF32`

**Inputs:** `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit.

**Result:** `Counted`: `count` and `out` (complex pairs), no unit.

### krausFromStinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `Qinfo::krausFromStinespring(int $d, int $n, array $v): array` and `Qinfo::krausFromStinespringF32`

**Inputs:** `$d`: a size, whole number; `$n`: a size, whole number; `$v`: complex numbers as re, im pairs, no unit.

**Result:** list of floats, no unit.

### complementaryChannel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `Qinfo::complementaryChannel(int $d, array $kraus, array $rho): Counted` and `Qinfo::complementaryChannelF32`

**Inputs:** `$d`: a size, whole number; `$kraus`: complex numbers as re, im pairs, no unit; `$rho`: complex numbers as re, im pairs, no unit.

**Result:** `Counted`: `count` and `out` (complex pairs), no unit.
<!-- sections:end -->

## Errors

Every error is one `QinfoException`. It has the fields `kind` (an `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`), `field` (the name of the input at fault), `reason` (a short text), `position` (the place of the argument, or -1), and, when the library knows them, `expected`, `found`, `index`, `expectedValue` and `foundValue`. A count that the library did not set is -1, and a value that it did not set is NAN. Read it like this:

```php
try {
    Qinfo::purity(2, [0.5, 0]);
} catch (QinfoException $e) {
    echo $e->kind->name, ' ', $e->field, "\n";
}
```

The script goes on after an error. A native library that cannot be found gives the kind `LibraryNotFound`.

## Results with a standard deviation

No function of this library gives a standard deviation now, so no result has a standard deviation and a note.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
