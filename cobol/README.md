# qinfo, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. The library gives you numbers that say what state a system is in, how much noise hurts it, and how strongly its parts are linked. The library does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

The COBOL binding calls the C library of this repository with `CALL`, and two copybooks. It needs GnuCOBOL 3 or later.

## Install

Build the C library, then compile your program with GnuCOBOL 3 or later (`cobc`):

```text
cargo build --release -p ricemath-qinfo-capi
cobc -x -free -I cobol/copy -o myprog myprog.cob -Ltarget/release -lricemath_qinfo_capi -fstatic-call
```

Copy the two files in `cobol/copy` (`RMQCONST.cpy`, `RMQSTRUCT.cpy`) into your program with `COPY`. Set `LD_LIBRARY_PATH` to `target/release` when you run it.

## Example

```cobol
      *> Purity of the maximally mixed qubit, and one rejected input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMQCONST.
       COPY RMQSTRUCT.
       01  RHO                       USAGE COMP-2 OCCURS 8 TIMES.
       01  D                         USAGE BINARY-C-LONG UNSIGNED.
       01  LEN                       USAGE BINARY-C-LONG UNSIGNED.
       01  PURITY                    USAGE COMP-2.
       01  STATUS-CODE               USAGE BINARY-LONG.
       01  SHOWN                     PIC 9.9999.
       PROCEDURE DIVISION.
           MOVE 2 TO D
           MOVE 4 TO LEN
           MOVE 0.5 TO RHO(1)
           MOVE 0 TO RHO(2) RHO(3) RHO(4) RHO(5) RHO(6)
           MOVE 0.5 TO RHO(7)
           MOVE 0 TO RHO(8)
           CALL "rm_qinfo_purity" USING BY VALUE D
               BY REFERENCE RHO(1) BY VALUE LEN
               BY REFERENCE PURITY
               BY REFERENCE RM-QINFO-ERROR-DETAIL
               RETURNING STATUS-CODE
           END-CALL
           MOVE PURITY TO SHOWN
           DISPLAY "status " STATUS-CODE " purity " SHOWN
           MOVE 3 TO LEN
           CALL "rm_qinfo_purity" USING BY VALUE D
               BY REFERENCE RHO(1) BY VALUE LEN
               BY REFERENCE PURITY
               BY REFERENCE RM-QINFO-ERROR-DETAIL
               RETURNING STATUS-CODE
           END-CALL
           INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
           DISPLAY "status " STATUS-CODE " field "
               FUNCTION TRIM(RM-DETAIL-FIELD)
           STOP RUN.
```

The program prints:

```text
status +0000000000 purity 0.5000
status +0000000513 field rho
```

## Errors

Each function returns a status code. The code 0 means success. A code that is not 0 means an error, and the output is not valid. The low byte of the code is the kind: 1 is invalid input, 2 is no value, 3 is a null pointer, 4 is a panic that the library caught, 5 is an unknown error. An error never crosses the call: the process goes on.

The last argument of each function is an error detail record, or a null pointer when you do not want it. The record names the input at fault, the expected and found sizes, and a short reason.

In COBOL, take the low byte of the status with `FUNCTION MOD(STATUS-CODE, 256)`. Pass `RM-QINFO-ERROR-DETAIL` (from `RMQSTRUCT.cpy`) by reference as the last argument to read `RM-DETAIL-FIELD` and `RM-DETAIL-REASON`. The example above shows a rejected input: the status is 513 and the field is `rho`. The texts of the error record end with NUL bytes (low-value bytes), so the example changes them to spaces before it displays the field, with `INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE`, and `FUNCTION TRIM` removes the spaces at the end.

## Functions

Every function of the C library has the same name here, with the prefix `rm_qinfo_`. A complex matrix is a table of complex numbers, row by row, with the side `d`. Numbers have no units. Angles and probabilities are plain numbers. Each function also has a single precision form with the ending `_f32`. Each function takes the length of each table, so the library can check it.

- `rm_qinfo_apply_kraus`: Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state. Inputs: d, kraus, rho. Result: written to the output argument.
- `rm_qinfo_average_gate_fidelity`: Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`. Inputs: d, kraus, target. Result: written to the output argument.
- `rm_qinfo_bloch_vector`: Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers. Inputs: rho. Result: written to the output argument.
- `rm_qinfo_bures_distance`: Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike. Inputs: d, rho, sigma. Result: written to the output argument.
- `rm_qinfo_ccnr_norm`: Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`. Inputs: da, db, rho. Result: written to the output argument.
- `rm_qinfo_choi_from_kraus`: Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table. Inputs: d, kraus. Result: written to the output argument.
- `rm_qinfo_choi_from_superoperator`: Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`. Inputs: d, superop. Result: written to the output argument.
- `rm_qinfo_complementary_channel`: Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`. Inputs: d, kraus, rho. Result: written to the output argument.
- `rm_qinfo_concurrence`: Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled. Inputs: rho. Result: written to the output argument.
- `rm_qinfo_concurrence_pure`: Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`. Inputs: psi. Result: written to the output argument.
- `rm_qinfo_conditional_entropy`: Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`. Inputs: da, db, rho. Result: written to the output argument.
- `rm_qinfo_density_from_bloch`: Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball. Inputs: r. Result: written to the output argument.
- `rm_qinfo_density_from_gell_mann`: Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`. Inputs: d, r. Result: written to the output argument.
- `rm_qinfo_density_from_ket`: Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket. Inputs: d, ket. Result: written to the output argument.
- `rm_qinfo_depolarize`: Mixes a state with pure noise. You need it to model white noise on a system of any size. Inputs: d, p, rho. Result: written to the output argument.
- `rm_qinfo_entanglement_of_formation`: Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits. Inputs: rho. Result: written to the output argument.
- `rm_qinfo_error_kind`: See the function list of the C page. Inputs: code. Result: written to the output argument.
- `rm_qinfo_fidelity`: Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted. Inputs: d, rho, sigma. Result: written to the output argument.
- `rm_qinfo_gell_mann_vector`: Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`. Inputs: d, rho. Result: written to the output argument.
- `rm_qinfo_generalized_amplitude_damping_kraus`: Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`. Inputs: gamma, p. Result: written to the output argument.
- `rm_qinfo_haar_state`: Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them. Inputs: d, normals. Result: written to the output argument.
- `rm_qinfo_haar_unitary`: Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way. Inputs: d, normals. Result: written to the output argument.
- `rm_qinfo_hermitian_eigen`: Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions. Inputs: d, a, values, vectors. Result: written to the output argument.
- `rm_qinfo_hermitian_eigenvalues`: Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions. Inputs: d, a, values. Result: written to the output argument.
- `rm_qinfo_hilbert_schmidt_distance`: Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`. Inputs: d, rho, sigma. Result: written to the output argument.
- `rm_qinfo_i_concurrence`: Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`. Inputs: da, db, psi. Result: written to the output argument.
- `rm_qinfo_jensen_shannon_divergence`: Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`. Inputs: d, rho, sigma. Result: written to the output argument.
- `rm_qinfo_kraus_from_choi`: Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators. Inputs: d, choi. Result: written to the output argument.
- `rm_qinfo_kraus_from_stinespring`: Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`. Inputs: d, n, v. Result: written to the output argument.
- `rm_qinfo_kron`: Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone. Inputs: da, a, db, b. Result: written to the output argument.
- `rm_qinfo_log_negativity`: Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs. Inputs: da, db, rho. Result: written to the output argument.
- `rm_qinfo_mutual_information`: Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`. Inputs: da, db, rho. Result: written to the output argument.
- `rm_qinfo_negativity`: Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit. Inputs: da, db, rho. Result: written to the output argument.
- `rm_qinfo_partial_trace`: Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other. Inputs: da, db, keep, rho. Result: written to the output argument.
- `rm_qinfo_partial_trace_multi`: Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`. Inputs: dims, keep, rho. Result: written to the output argument.
- `rm_qinfo_partial_transpose`: Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement. Inputs: da, db, which, rho. Result: written to the output argument.
- `rm_qinfo_pauli_channel_kraus`: Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`. Inputs: px, py, pz. Result: written to the output argument.
- `rm_qinfo_pauli_expectation`: Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value. Inputs: paulis, rho. Result: written to the output argument.
- `rm_qinfo_permute_subsystems`: Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`. Inputs: dims, perm, rho. Result: written to the output argument.
- `rm_qinfo_process_fidelity`: Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`. Inputs: d, kraus, target. Result: written to the output argument.
- `rm_qinfo_psd_sqrt`: Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state. Inputs: d, a. Result: written to the output argument.
- `rm_qinfo_ptm_from_kraus`: Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z. Inputs: n_qubits, kraus. Result: written to the output argument.
- `rm_qinfo_purity`: Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has. Inputs: d, rho. Result: written to the output argument.
- `rm_qinfo_qubit_channel_kraus`: Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state. Inputs: channel, p. Result: written to the output argument.
- `rm_qinfo_realign`: Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`. Inputs: da, db, rho. Result: written to the output argument.
- `rm_qinfo_relative_entropy`: Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters. Inputs: d, rho, sigma. Result: written to the output argument.
- `rm_qinfo_renyi_entropy`: Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough. Inputs: d, alpha, rho. Result: written to the output argument.
- `rm_qinfo_shannon_entropy`: Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement. Inputs: p. Result: written to the output argument.
- `rm_qinfo_stinespring_from_kraus`: Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`. Inputs: d, kraus. Result: written to the output argument.
- `rm_qinfo_superoperator_from_choi`: Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`. Inputs: d, choi. Result: written to the output argument.
- `rm_qinfo_superoperator_from_kraus`: Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication. Inputs: d, kraus. Result: written to the output argument.
- `rm_qinfo_trace_distance`: Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference. Inputs: d, rho, sigma. Result: written to the output argument.
- `rm_qinfo_trace_preserving_defect`: Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`. Inputs: d, choi. Result: written to the output argument.
- `rm_qinfo_unital_defect`: Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`. Inputs: d, choi. Result: written to the output argument.
- `rm_qinfo_von_neumann_entropy`: Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks. Inputs: d, rho. Result: written to the output argument.

Helper functions: the error kind of a code, the name of that kind, and the version of the library. You call the C names with `CALL`. Give `BY VALUE` for sizes and `BY REFERENCE` for tables and results. A table is `USAGE COMP-2`, two numbers (real part, imaginary part) for each complex entry. A COBOL program has no 'out' type, so a result with several values is a table that you pass in.

## Release notes

- Version 0.1 of this binding. It calls all functions of the C library.

## Technical notes

- The tests replay the reference tables of the repository against the C library. The gate runs them and stops when the tool is missing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
