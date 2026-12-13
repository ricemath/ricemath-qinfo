# ricemath-qinfo, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

This page covers the Excel add-in. It gives you 54 worksheet functions in the `QINFO` namespace. You type them in a cell like any other formula.

## Install

The add-in is in this repository. It is in no add-in store and in no package registry. You build it from a checkout. There are two routes. Choose one. Do not load both in one Excel session, because they use the same names.

- **Office add-in (Office.js).** It works in Excel on the web, on Mac and on Windows, where Excel supports custom functions. It runs the library as a WebAssembly module in a small local web page. It needs Node 22 and the Rust `wasm32-unknown-unknown` target to build. Steps: see [Build and sideload](#build-and-sideload) in the technical notes.
- **XLL add-in.** It works in 64-bit Excel for Windows only. It is a native file that Excel loads. It needs no web server. Steps: see the [XLL page](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel-xll.md).

Supported: all calculations use double precision (`f64`). Excel has no single-precision mode. After you load the add-in, you type the formulas below. You do not need an import line.

## Quick start

A formula that gets a result. The maximally mixed qubit (a qubit with no information) has purity 0.5. The second line of the block is the cell result:

```excel
=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0})
0.500000000000
```

A formula that shows an error. Dimension 0 is not allowed, so the cell shows `#NUM!`. Hover over the cell to read the reason:

```excel
=QINFO.PURITY(0,{0.5,0,0,0,0,0,0.5,0})
#NUM!: dimension: must be an integer in 1..64
```

## Functions

Type `=QINFO.<ID>(...)` in a cell. All inputs and outputs have no unit, except entropies and logarithmic negativity, which are in bits. Probabilities are fractions, not percentages. All numbers must be finite. Integer arguments reject fractions.

Ranges flatten row by row. A complex number is two consecutive cells: the real part, then the imaginary part. Write the imaginary part 0 for a real number. A `d` by `d` matrix needs `2*d*d` cells. A ket (a state vector) with `d` entries needs `2*d` cells. Kraus operators (small tables that describe a channel) are consecutive blocks of `2*d*d` cells. The first subsystem is the most significant. A state is not normalized for you. Use density matrices with trace 1. PSD means positive semidefinite (no negative eigenvalue). Hermitian inputs read the lower triangle and the real diagonal.

An array result spills as one column, with complex entries in the order real, imaginary. Some functions return one row: `HERMITIAN_EIGEN` (eigenvalues, then eigenvector entries), `QUBIT_CHANNEL_KRAUS`, `PAULI_CHANNEL_KRAUS`, `GENERALIZED_AMPLITUDE_DAMPING_KRAUS` and `KRAUS_FROM_CHOI` (the number of operators, then the operator blocks). Leave enough empty cells for the spill.

The product of dimensions must be at most 64. Choi and superoperator functions need `d <= 8`. Pauli transfer matrices need 1 to 3 qubits. Codes: subsystem A=0, B=1; Paulis I=0, X=1, Y=2, Z=3; channels BitFlip=0, PhaseFlip=1, BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5.

Each example shows the formula, then its printed result (12 significant digits; semicolons separate rows). A test runs each formula through the add-in code and compares.

| Excel formula | What it does |
| --- | --- |
| [`QINFO.BLOCH_VECTOR`](#bloch_vector) | Return the three Bloch coordinates of a qubit matrix. |
| [`QINFO.DENSITY_FROM_BLOCH`](#density_from_bloch) | Build a qubit matrix from Cartesian Bloch coordinates. |
| [`QINFO.PAULI_EXPECTATION`](#pauli_expectation) | Return the expectation of a Pauli string, first entry most significant. |
| [`QINFO.GELL_MANN_VECTOR`](#gell_mann_vector) | Return generalized Bloch coordinates in symmetric, antisymmetric, then diagonal order. |
| [`QINFO.DENSITY_FROM_GELL_MANN`](#density_from_gell_mann) | Build a matrix from generalized Bloch coordinates. |
| [`QINFO.PAULI_CHANNEL_KRAUS`](#pauli_channel_kraus) | Build the four Pauli channel operators. |
| [`QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS`](#generalized_amplitude_damping_kraus) | Build the four generalized amplitude damping operators. |
| [`QINFO.QUBIT_CHANNEL_KRAUS`](#qubit_channel_kraus) | Build the operators of a qubit channel. |
| [`QINFO.APPLY_KRAUS`](#apply_kraus) | Apply consecutive Kraus operator blocks. |
| [`QINFO.DEPOLARIZE`](#depolarize) | Mix a matrix with its trace times the identity. |
| [`QINFO.PROCESS_FIDELITY`](#process_fidelity) | Return process fidelity against a target gate. |
| [`QINFO.AVERAGE_GATE_FIDELITY`](#average_gate_fidelity) | Return average gate fidelity against a target gate. |
| [`QINFO.KRON`](#kron) | Return the Kronecker product. |
| [`QINFO.PARTIAL_TRACE`](#partial_trace) | Trace out one bipartite subsystem. |
| [`QINFO.PARTIAL_TRACE_MULTI`](#partial_trace_multi) | Trace out the subsystems whose keep flags are zero. |
| [`QINFO.PERMUTE_SUBSYSTEMS`](#permute_subsystems) | Reorder subsystems with output s taken from input perm[s]. |
| [`QINFO.HERMITIAN_EIGENVALUES`](#hermitian_eigenvalues) | Return ascending Hermitian eigenvalues. |
| [`QINFO.HERMITIAN_EIGEN`](#hermitian_eigen) | Return ascending eigenvalues followed by column eigenvectors. |
| [`QINFO.PSD_SQRT`](#psd_sqrt) | Return the positive semidefinite matrix square root. |
| [`QINFO.CONCURRENCE_PURE`](#concurrence_pure) | Return pure two-qubit concurrence with automatic normalization. |
| [`QINFO.I_CONCURRENCE`](#i_concurrence) | Return pure bipartite I-concurrence with automatic normalization. |
| [`QINFO.CONCURRENCE`](#concurrence) | Return mixed two-qubit concurrence. |
| [`QINFO.ENTANGLEMENT_OF_FORMATION`](#entanglement_of_formation) | Return two-qubit entanglement of formation. |
| [`QINFO.SHANNON_ENTROPY`](#shannon_entropy) | Return Shannon entropy without checking normalization. |
| [`QINFO.VON_NEUMANN_ENTROPY`](#von_neumann_entropy) | Return von Neumann entropy with the eigenvalue cutoff. |
| [`QINFO.RENYI_ENTROPY`](#renyi_entropy) | Return Renyi entropy with the eigenvalue cutoff. |
| [`QINFO.RELATIVE_ENTROPY`](#relative_entropy) | Return directed relative entropy in bits. |
| [`QINFO.CONDITIONAL_ENTROPY`](#conditional_entropy) | Return S(AB) minus S(B). |
| [`QINFO.MUTUAL_INFORMATION`](#mutual_information) | Return S(A) plus S(B) minus S(AB). |
| [`QINFO.FIDELITY`](#fidelity) | Return squared quantum fidelity. |
| [`QINFO.TRACE_DISTANCE`](#trace_distance) | Return half the trace norm of the difference. |
| [`QINFO.BURES_DISTANCE`](#bures_distance) | Return the Bures distance. |
| [`QINFO.HILBERT_SCHMIDT_DISTANCE`](#hilbert_schmidt_distance) | Return the Hilbert-Schmidt distance. |
| [`QINFO.JENSEN_SHANNON_DIVERGENCE`](#jensen_shannon_divergence) | Return quantum Jensen-Shannon divergence. |
| [`QINFO.HAAR_STATE`](#haar_state) | Normalize caller-supplied standard normal samples into a ket. |
| [`QINFO.HAAR_UNITARY`](#haar_unitary) | Build a Haar unitary from caller-supplied standard normals. |
| [`QINFO.PARTIAL_TRANSPOSE`](#partial_transpose) | Transpose one bipartite subsystem. |
| [`QINFO.NEGATIVITY`](#negativity) | Return the sum of negative partial-transpose eigenvalue magnitudes. |
| [`QINFO.LOG_NEGATIVITY`](#log_negativity) | Return the base-two logarithm of the partial-transpose trace norm. |
| [`QINFO.REALIGN`](#realign) | Realign a bipartite Hermitian matrix. |
| [`QINFO.CCNR_NORM`](#ccnr_norm) | Return the trace norm of the realigned matrix. |
| [`QINFO.SUPEROPERATOR_FROM_CHOI`](#superoperator_from_choi) | Reshuffle Choi into a column-stacking superoperator. |
| [`QINFO.CHOI_FROM_SUPEROPERATOR`](#choi_from_superoperator) | Reshuffle a column-stacking superoperator into Choi. |
| [`QINFO.TRACE_PRESERVING_DEFECT`](#trace_preserving_defect) | Return the maximum entry magnitude of output partial trace minus identity. |
| [`QINFO.UNITAL_DEFECT`](#unital_defect) | Return the maximum entry magnitude of input partial trace minus identity. |
| [`QINFO.CHOI_FROM_KRAUS`](#choi_from_kraus) | Build the unnormalized Choi matrix. |
| [`QINFO.SUPEROPERATOR_FROM_KRAUS`](#superoperator_from_kraus) | Build the column-stacking superoperator. |
| [`QINFO.PTM_FROM_KRAUS`](#ptm_from_kraus) | Build the Pauli transfer matrix in I, X, Y, Z order. |
| [`QINFO.KRAUS_FROM_CHOI`](#kraus_from_choi) | Recover Kraus blocks from a Hermitian PSD Choi matrix. |
| [`QINFO.STINESPRING_FROM_KRAUS`](#stinespring_from_kraus) | Pack Kraus blocks into a system-major dilation matrix. |
| [`QINFO.KRAUS_FROM_STINESPRING`](#kraus_from_stinespring) | Extract Kraus blocks from a system-major dilation. |
| [`QINFO.COMPLEMENTARY_CHANNEL`](#complementary_channel) | Compute the environment output for supplied Kraus blocks. |
| [`QINFO.DENSITY_FROM_KET`](#density_from_ket) | Form the outer product of a ket without normalization. |
| [`QINFO.PURITY`](#purity) | Return Tr(rho squared) without checking trace or positivity. |

### `BLOCH_VECTOR`

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `=QINFO.BLOCH_VECTOR(rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | range of numbers | none | the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian. | Dimensionless finite Hermitian 2 by 2 matrix, interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless coordinates (x, y, z) as a column; trace is not normalized.
- **Errors:** `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.BLOCH_VECTOR({0.5,0,0.5,0,0.5,0,0.5,0})
1.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `DENSITY_FROM_BLOCH`

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `=QINFO.DENSITY_FROM_BLOCH(r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | range of numbers | none | three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. | Three finite dimensionless coordinates (x, y, z); norm is not restricted. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless row-major matrix as a column of interleaved real/imaginary entries.
- **Errors:** a number of `r` is not finite, or `out` has fewer than 4 entries. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.DENSITY_FROM_BLOCH({0,0,1})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `PAULI_EXPECTATION`

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `=QINFO.PAULI_EXPECTATION(paulis, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `paulis` | range of numbers | none | a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. | One to six dimensionless enum codes: I=0, X=1, Y=2, Z=3 |
| `rho` | range of numbers | none | the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units. | Dimensionless finite Hermitian 2^n by 2^n matrix, interleaved real/imaginary entries. |

- **Result:** number; unit: none (dimensionless). Dimensionless real expectation; positivity and unit trace are not checked.
- **Errors:** the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PAULI_EXPECTATION({3},{1,0,0,0,0,0,0,0})
1.00000000000
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `GELL_MANN_VECTOR`

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `=QINFO.GELL_MANN_VECTOR(d, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 2 to 64. | Dimensionless integer dimension, 2 through 64 inclusive |
| `rho` | range of numbers | none | the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. | Dimensionless finite Hermitian d by d matrix, interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless d*d-1 coordinates as a column; at d=2 the order is (X, Y, Z).
- **Errors:** `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.GELL_MANN_VECTOR(2,{0.5,0,0.5,0,0.5,0,0.5,0})
1.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `DENSITY_FROM_GELL_MANN`

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `=QINFO.DENSITY_FROM_GELL_MANN(d, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 2 to 64. | Dimensionless integer 2 through 64; dimension products at most 64 |
| `r` | range of numbers | none | `d*d-1` finite real numbers, without units. | Exactly d*d-1 finite dimensionless coordinates; norm unrestricted. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.DENSITY_FROM_GELL_MANN(2,{0,0,1})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `PAULI_CHANNEL_KRAUS`

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `=QINFO.PAULI_CHANNEL_KRAUS(px, py, pz)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `px` | number | none | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1 | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1 |
| `py` | number | none | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1 | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1 |
| `pz` | number | none | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1. | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators.
- **Errors:** a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PAULI_CHANNEL_KRAUS(0.1,0.1,0.1)
4.00000000000, 0.836660026534, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.836660026534, 0.00000000000, 0.00000000000, 0.00000000000, 0.316227766017, 0.00000000000, 0.316227766017, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.316227766017, 0.00000000000, 0.316227766017, 0.00000000000, 0.00000000000, 0.316227766017, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.316227766017, 0.00000000000
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `GENERALIZED_AMPLITUDE_DAMPING_KRAUS`

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `=QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS(gamma, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | number | none | the damping, without units, from 0 to 1. | Dimensionless finite probability in [0,1] |
| `p` | number | none | the share of the first level in the final state, without units, from 0 to 1. | Dimensionless finite probability in [0,1]. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators.
- **Errors:** `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS(0.2,0.5)
4.00000000000, 0.707106781187, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.632455532034, 0.00000000000, 0.00000000000, 0.00000000000, 0.316227766017, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.632455532034, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.707106781187, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.316227766017, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `QUBIT_CHANNEL_KRAUS`

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `=QINFO.QUBIT_CHANNEL_KRAUS(channel, p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `channel` | number | none | the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). | Dimensionless code: BitFlip=0, PhaseFlip=1, BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5 |
| `p` | number | none | the strength of the noise, without units, from 0 to 1. | Dimensionless finite probability in [0,1]. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless row: count, then consecutive row-major interleaved real/imaginary operators.
- **Errors:** `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.QUBIT_CHANNEL_KRAUS(3,0.1)
4.00000000000, 0.961769203084, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.961769203084, 0.00000000000, 0.00000000000, 0.00000000000, 0.158113883008, 0.00000000000, 0.158113883008, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.158113883008, 0.00000000000, 0.158113883008, 0.00000000000, 0.00000000000, 0.158113883008, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.158113883008, 0.00000000000
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `APPLY_KRAUS`

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `=QINFO.APPLY_KRAUS(d, kraus, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `kraus` | range of numbers | none | the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. | Dimensionless finite row-major interleaved real/imaginary entries |
| `rho` | range of numbers | none | the state, `d*d` finite complex numbers. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.APPLY_KRAUS(2,{0,0,1,0,1,0,0,0},{1,0,0,0,0,0,0,0})
0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `DEPOLARIZE`

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `=QINFO.DEPOLARIZE(d, p, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `p` | number | none | the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. | Dimensionless finite probability in [0,1] |
| `rho` | range of numbers | none | the state, `d*d` finite complex numbers. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.DEPOLARIZE(2,0.25,{0.5,0,0,0,0,0,0.5,0})
0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `PROCESS_FIDELITY`

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `=QINFO.PROCESS_FIDELITY(d, kraus, target)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `kraus` | range of numbers | none | the operators of the channel, `d` times `d` blocks, finite. | Dimensionless finite row-major interleaved real/imaginary entries |
| `target` | range of numbers | none | the table of the wanted gate, `d*d` finite complex numbers. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PROCESS_FIDELITY(2,{1,0,0,0,0,0,1,0},{0,0,1,0,1,0,0,0})
0.00000000000
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `AVERAGE_GATE_FIDELITY`

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `=QINFO.AVERAGE_GATE_FIDELITY(d, kraus, target)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `kraus` | range of numbers | none | Dimensionless finite row-major interleaved real/imaginary entries | Dimensionless finite row-major interleaved real/imaginary entries |
| `target` | range of numbers | none | Dimensionless finite row-major interleaved real/imaginary entries. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** the same inputs are wrong as for `process_fidelity`. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.AVERAGE_GATE_FIDELITY(2,{1,0,0,0,0,0,1,0},{0,0,1,0,1,0,0,0})
0.333333333333
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `KRON`

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `=QINFO.KRON(da, a, db, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `a` | range of numbers | none | Dimensionless finite row-major interleaved real/imaginary entries | Dimensionless finite row-major interleaved real/imaginary entries |
| `db` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `b` | range of numbers | none | Dimensionless finite row-major interleaved real/imaginary entries. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.KRON(1,{2,0},2,{0.5,0,0,0,0,0,0.5,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `PARTIAL_TRACE`

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `=QINFO.PARTIAL_TRACE(da, db, keep, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `db` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `keep` | number | none | the part to keep (A or B). | Dimensionless subsystem code A=0, B=1 |
| `rho` | range of numbers | none | the joint table, `(da*db)` squared finite complex numbers. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PARTIAL_TRACE(2,2,0,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `PARTIAL_TRACE_MULTI`

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `=QINFO.PARTIAL_TRACE_MULTI(dims, keep, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dims` | range of numbers | none | the size of each part, each at least 1, with a product of at most 64. | Dimensionless positive integer dimensions, product at most 64 |
| `keep` | range of numbers | none | one yes or no for each part. | Dimensionless flags 0=trace out, 1=keep |
| `rho` | range of numbers | none | the joint table, finite. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PARTIAL_TRACE_MULTI({2,2},{1,0},{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

- **Method:** It sums over the parts that you drop.

### `PERMUTE_SUBSYSTEMS`

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `=QINFO.PERMUTE_SUBSYSTEMS(dims, perm, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dims` | range of numbers | none | the size of each part, each at least 1, with a product of at most 64. | Dimensionless positive integer dimensions, product at most 64 |
| `perm` | range of numbers | none | the new order. Output part `s` is input part `perm[s]`. | Dimensionless permutation of 0 through dims.length-1 |
| `rho` | range of numbers | none | the table, finite. | Dimensionless finite row-major interleaved real/imaginary entries. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PERMUTE_SUBSYSTEMS({2,2},{1,0},{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

- **Method:** It moves each entry to the place that the new order gives.

### `HERMITIAN_EIGENVALUES`

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `=QINFO.HERMITIAN_EIGENVALUES(d, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the size, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `a` | range of numbers | none | the Hermitian table, `d*d` finite complex numbers, row-major. | Dimensionless finite Hermitian d by d matrix; trace unchecked. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Ascending dimensionless eigenvalues as a column.
- **Errors:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.HERMITIAN_EIGENVALUES(2,{0.5,0,0.5,0,0.5,0,0.5,0})
0.00000000000; 1.00000000000
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `HERMITIAN_EIGEN`

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `=QINFO.HERMITIAN_EIGEN(d, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the size, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `a` | range of numbers | none | the Hermitian table, `d*d` finite complex numbers. | Dimensionless finite Hermitian d by d matrix; trace unchecked. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless row: eigenvalues, then row-major interleaved real/imaginary eigenvectors (columns).
- **Errors:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.HERMITIAN_EIGEN(2,{0.5,0,0.5,0,0.5,0,0.5,0})
0.00000000000, 1.00000000000, 0.707106781187, 0.00000000000, 0.707106781187, 0.00000000000, -0.707106781187, 0.00000000000, 0.707106781187, 0.00000000000
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `PSD_SQRT`

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `=QINFO.PSD_SQRT(d, a)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the size, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `a` | range of numbers | none | the Hermitian table, `d*d` finite complex numbers, positive semidefinite. | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless entries as a column, row-major interleaved real/imaginary for complex results.
- **Errors:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PSD_SQRT(2,{0.5,0,0.5,0,0.5,0,0.5,0})
0.500000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `CONCURRENCE_PURE`

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `=QINFO.CONCURRENCE_PURE(psi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `psi` | range of numbers | none | the ket of two qubits, 4 finite complex numbers. They need not be normal. | Finite dimensionless ket with positive norm; four complex entries for two qubits. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `psi` does not have 4 entries, has an entry that is not finite, or has length zero. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.CONCURRENCE_PURE({0.707106781186548,0,0,0,0,0,0.707106781186548,0})
1.00000000000
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `I_CONCURRENCE`

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `=QINFO.I_CONCURRENCE(da, db, psi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `db` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `psi` | range of numbers | none | the ket, `da*db` finite complex numbers. | Exactly da*db finite dimensionless complex amplitudes with positive norm. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.I_CONCURRENCE(2,2,{0.707106781186548,0,0,0,0,0,0.707106781186548,0})
1.00000000000
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `CONCURRENCE`

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `=QINFO.CONCURRENCE(rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | range of numbers | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.CONCURRENCE({0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
1.00000000000
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `ENTANGLEMENT_OF_FORMATION`

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `=QINFO.ENTANGLEMENT_OF_FORMATION(rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | range of numbers | none | the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. | Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked. |

- **Result:** number; unit: none (dimensionless). Bits.
- **Errors:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.ENTANGLEMENT_OF_FORMATION({0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
1.00000000000
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `SHANNON_ENTROPY`

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `=QINFO.SHANNON_ENTROPY(p)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | range of numbers | none | a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this. | Nonempty finite nonnegative dimensionless probabilities; sum unchecked. |

- **Result:** number; unit: bits. Bits.
- **Errors:** `p` is empty, has an entry that is not finite, or has a negative entry. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.SHANNON_ENTROPY({0.5,0.5})
1.00000000000
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `VON_NEUMANN_ENTROPY`

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `=QINFO.VON_NEUMANN_ENTROPY(d, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the size, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `rho` | range of numbers | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. |

- **Result:** number; unit: bits. Bits.
- **Errors:** `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.VON_NEUMANN_ENTROPY(2,{0.5,0,0,0,0,0,0.5,0})
1.00000000000
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `RENYI_ENTROPY`

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `=QINFO.RENYI_ENTROPY(d, alpha, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the size, from 1 to 64. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `alpha` | number | none | the setting, finite and more than 0, without units. | Dimensionless finite positive order; 1 selects von Neumann entropy |
| `rho` | range of numbers | none | the density matrix, `d*d` finite complex numbers, Hermitian. | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. |

- **Result:** number; unit: bits. Bits.
- **Errors:** `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.RENYI_ENTROPY(2,2,{0.5,0,0,0,0,0,0.5,0})
1.00000000000
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `RELATIVE_ENTROPY`

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `=QINFO.RELATIVE_ENTROPY(d, rho, sigma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the size, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units. | Dimensionless integer 1 through 64; dimension products at most 64 |
| `rho` | range of numbers | none | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked |
| `sigma` | range of numbers | none | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. |

- **Result:** number; unit: bits. Bits.
- **Errors:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.RELATIVE_ENTROPY(2,{0.75,0,0,0,0,0,0.25,0},{0.5,0,0,0,0,0,0.5,0})
0.188721875541
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `CONDITIONAL_ENTROPY`

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `=QINFO.CONDITIONAL_ENTROPY(da, db, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `db` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `rho` | range of numbers | none | the joint density matrix, finite, Hermitian and positive semidefinite. | Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked. |

- **Result:** number; unit: bits. Bits.
- **Errors:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.CONDITIONAL_ENTROPY(2,2,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
-1.00000000000
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `MUTUAL_INFORMATION`

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `=QINFO.MUTUAL_INFORMATION(da, db, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `db` | number | none | Dimensionless integer 1 through 64; dimension products at most 64 | Dimensionless integer 1 through 64; dimension products at most 64 |
| `rho` | range of numbers | none | Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked. | Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked. |

- **Result:** number; unit: bits. Bits.
- **Errors:** the same inputs are wrong as for `conditional_entropy`. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.MUTUAL_INFORMATION(2,2,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
2.00000000000
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `FIDELITY`

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `=QINFO.FIDELITY(d, rho, sigma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. | Integer 1..64 |
| `rho` | range of numbers | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts |
| `sigma` | range of numbers | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.FIDELITY(2,{0.5,0,0,0,0,0,0.5,0},{0.5,0,0,0,0,0,0.5,0})
1.00000000000
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `TRACE_DISTANCE`

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `=QINFO.TRACE_DISTANCE(d, rho, sigma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. | Integer 1..64 |
| `rho` | range of numbers | none | Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts |
| `sigma` | range of numbers | none | Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.TRACE_DISTANCE(2,{1,0,0,0,0,0,0,0},{0.5,0,0,0,0,0,0.5,0})
0.500000000000
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `BURES_DISTANCE`

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `=QINFO.BURES_DISTANCE(d, rho, sigma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. | Integer 1..64 |
| `rho` | range of numbers | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts |
| `sigma` | range of numbers | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.BURES_DISTANCE(2,{1,0,0,0,0,0,0,0},{0.5,0,0,0,0,0,0.5,0})
0.765366864730
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `HILBERT_SCHMIDT_DISTANCE`

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `=QINFO.HILBERT_SCHMIDT_DISTANCE(d, rho, sigma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. | Integer 1..64 |
| `rho` | range of numbers | none | Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts |
| `sigma` | range of numbers | none | Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.HILBERT_SCHMIDT_DISTANCE(2,{1,0,0,0,0,0,0,0},{0.5,0,0,0,0,0,0.5,0})
0.707106781187
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `JENSEN_SHANNON_DIVERGENCE`

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `=QINFO.JENSEN_SHANNON_DIVERGENCE(d, rho, sigma)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. | Integer 1..64 |
| `rho` | range of numbers | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts |
| `sigma` | range of numbers | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: bits. Bits.
- **Errors:** `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.JENSEN_SHANNON_DIVERGENCE(2,{1,0,0,0,0,0,0,0},{0.5,0,0,0,0,0,0.5,0})
0.311278124459
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `HAAR_STATE`

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `=QINFO.HAAR_STATE(d, normals)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. | Integer 1..64 |
| `normals` | range of numbers | none | exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | Exactly 2*d finite independent standard normals with nonzero norm. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex ket column.
- **Errors:** `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.HAAR_STATE(2,{1,0,0,1})
0.707106781187; 0.00000000000; 0.00000000000; 0.707106781187
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `HAAR_UNITARY`

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `=QINFO.HAAR_UNITARY(d, normals)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. | Integer 1..64 |
| `normals` | range of numbers | none | exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. | Exactly 2*d*d finite independent standard normals; columns independent. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex matrix column.
- **Errors:** `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.HAAR_UNITARY(2,{1,0,0,1,1,0,0,2})
0.707106781187; 0.00000000000; 0.00000000000; -0.707106781187; 0.707106781187; 0.00000000000; 0.00000000000; 0.707106781187
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `PARTIAL_TRANSPOSE`

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `=QINFO.PARTIAL_TRANSPOSE(da, db, which, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Positive integer dimensions with da*db<=64 | Positive integer dimensions with da*db<=64 |
| `db` | number | none | Positive integer dimensions with da*db<=64 | Positive integer dimensions with da*db<=64 |
| `which` | number | none | the part to flip (A or B). | Enum A=0, B=1 |
| `rho` | range of numbers | none | the joint table, `(da*db)` squared finite complex numbers. | Finite (da*db) squared complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex matrix column.
- **Errors:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PARTIAL_TRANSPOSE(2,2,1,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `NEGATIVITY`

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `=QINFO.NEGATIVITY(da, db, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Positive integer dimensions with da*db<=64 | Positive integer dimensions with da*db<=64 |
| `db` | number | none | Positive integer dimensions with da*db<=64 | Positive integer dimensions with da*db<=64 |
| `rho` | range of numbers | none | the joint density matrix, finite and Hermitian, without units. | Finite Hermitian bipartite matrix; trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.NEGATIVITY(2,2,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
0.500000000000
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `LOG_NEGATIVITY`

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `=QINFO.LOG_NEGATIVITY(da, db, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Positive integer dimensions with da*db<=64 | Positive integer dimensions with da*db<=64 |
| `db` | number | none | Positive integer dimensions with da*db<=64 | Positive integer dimensions with da*db<=64 |
| `rho` | range of numbers | none | Finite Hermitian bipartite matrix with nonzero trace norm. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian bipartite matrix with nonzero trace norm. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: bits. Bits.
- **Errors:** the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.LOG_NEGATIVITY(2,2,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
1.00000000000
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `REALIGN`

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `=QINFO.REALIGN(da, db, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Positive integers with da*db<=64 and da*da<=64 | Positive integers with da*db<=64 and da*da<=64 |
| `db` | number | none | Positive integers with da*db<=64 and da*da<=64 | Positive integers with da*db<=64 and da*da<=64 |
| `rho` | range of numbers | none | the joint table, finite and Hermitian. | Finite Hermitian bipartite matrix. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex matrix column, da*da by db*db.
- **Errors:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.REALIGN(2,2,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `CCNR_NORM`

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `=QINFO.CCNR_NORM(da, db, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number | none | Positive integers with da*db<=64 and da*da<=64 | Positive integers with da*db<=64 and da*da<=64 |
| `db` | number | none | Positive integers with da*db<=64 and da*da<=64 | Positive integers with da*db<=64 and da*da<=64 |
| `rho` | range of numbers | none | Finite Hermitian bipartite matrix; positivity and trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Finite Hermitian bipartite matrix; positivity and trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.CCNR_NORM(2,2,{0.5,0,0,0,0,0,0.5,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0.5,0,0,0,0,0,0.5,0})
2.00000000000
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `SUPEROPERATOR_FROM_CHOI`

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `=QINFO.SUPEROPERATOR_FROM_CHOI(d, choi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 8. | Integer 1..8 |
| `choi` | range of numbers | none | `d` to the fourth power finite complex numbers. | Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex matrix column.
- **Errors:** `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.SUPEROPERATOR_FROM_CHOI(2,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `CHOI_FROM_SUPEROPERATOR`

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `=QINFO.CHOI_FROM_SUPEROPERATOR(d, superop)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 8. | Integer 1..8 |
| `superop` | range of numbers | none | `d` to the fourth power finite complex numbers. | Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex matrix column.
- **Errors:** `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.CHOI_FROM_SUPEROPERATOR(2,{1,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,1,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `TRACE_PRESERVING_DEFECT`

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `=QINFO.TRACE_PRESERVING_DEFECT(d, choi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 8. | Integer 1..8 |
| `choi` | range of numbers | none | the Choi matrix, `d` to the fourth power finite complex numbers. | Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.TRACE_PRESERVING_DEFECT(2,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
0.00000000000
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `UNITAL_DEFECT`

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `=QINFO.UNITAL_DEFECT(d, choi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 8. | Integer 1..8 |
| `choi` | range of numbers | none | the Choi matrix, `d` to the fourth power finite complex numbers. | Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.UNITAL_DEFECT(2,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
0.00000000000
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `CHOI_FROM_KRAUS`

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `=QINFO.CHOI_FROM_KRAUS(d, kraus)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 8 (`d*d` at most 64). | Integer 1..8 |
| `kraus` | range of numbers | none | the operators, each `d*d` finite complex numbers, row-major. | Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex matrix column.
- **Errors:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.CHOI_FROM_KRAUS(2,{1,0,0,0,0,0,1,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `SUPEROPERATOR_FROM_KRAUS`

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `=QINFO.SUPEROPERATOR_FROM_KRAUS(d, kraus)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 8 (`d*d` at most 64). | Integer 1..8 |
| `kraus` | range of numbers | none | the operators, each `d*d` finite complex numbers, row-major. | Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex matrix column.
- **Errors:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.SUPEROPERATOR_FROM_KRAUS(2,{1,0,0,0,0,0,1,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `PTM_FROM_KRAUS`

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `=QINFO.PTM_FROM_KRAUS(n_qubits, kraus)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_qubits` | number | none | the number of qubits, from 1 to 3. | Integer 1..3 |
| `kraus` | range of numbers | none | the operators, each `2^n` by `2^n` finite complex numbers. | Nonempty finite complex (2^n_qubits) squared blocks. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless real matrix column.
- **Errors:** `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PTM_FROM_KRAUS(1,{1,0,0,0,0,0,1,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `KRAUS_FROM_CHOI`

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `=QINFO.KRAUS_FROM_CHOI(d, choi)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 8 (`d*d` at most 64). | Integer 1..8 |
| `choi` | range of numbers | none | the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. | Exactly d^4 finite Hermitian PSD complex entries; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless row: count, operators in consecutive row-major complex blocks.
- **Errors:** `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.KRAUS_FROM_CHOI(2,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
1.00000000000, 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 1.00000000000, 0.00000000000
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `STINESPRING_FROM_KRAUS`

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `=QINFO.STINESPRING_FROM_KRAUS(d, kraus)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension. | Integer 1..64 |
| `kraus` | range of numbers | none | the operators, each `d*d` finite complex numbers. | n nonempty finite d*d blocks with d*n<=64; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex dilation column, (d*n) by d.
- **Errors:** `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.STINESPRING_FROM_KRAUS(2,{1,0,0,0,0,0,1,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It places the operators one above the other in a fixed order.

### `KRAUS_FROM_STINESPRING`

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `=QINFO.KRAUS_FROM_STINESPRING(d, n, v)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension. | Positive integers with d*n<=64 |
| `n` | number | none | the number of operators. | Positive integers with d*n<=64 |
| `v` | range of numbers | none | the tall table, `n*d` by `d`, finite. | Exactly n*d*d finite complex entries; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless column of consecutive complex Kraus blocks.
- **Errors:** `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.KRAUS_FROM_STINESPRING(2,1,{1,0,0,0,0,0,1,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `COMPLEMENTARY_CHANNEL`

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `=QINFO.COMPLEMENTARY_CHANNEL(d, kraus, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension. | Integer 1..64 |
| `kraus` | range of numbers | none | the operators, finite. | n nonempty finite d*d blocks with d*n<=64 |
| `rho` | range of numbers | none | the state, `d*d` finite complex numbers. | Exactly d*d finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex environment matrix column, n by n.
- **Errors:** an input is not valid, or `out` or `work` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.COMPLEMENTARY_CHANNEL(2,{1,0,0,0,0,0,1,0},{0.5,0,0,0,0,0,0.5,0})
1.00000000000; 0.00000000000
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `DENSITY_FROM_KET`

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `=QINFO.DENSITY_FROM_KET(d, ket)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. | Integer 1..64 |
| `ket` | range of numbers | none | exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. | Exactly d finite complex amplitudes; zero is accepted. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** range of numbers (spills into the cells below or beside the formula); unit: none (dimensionless). Dimensionless complex density matrix column.
- **Errors:** `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.DENSITY_FROM_KET(2,{1,0,0,0})
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `PURITY`

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `=QINFO.PURITY(d, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | the dimension, from 1 to 64. | Integer 1..64 |
| `rho` | range of numbers | none | the density matrix, `d*d` finite complex numbers, Hermitian, without units. | Exactly d*d finite Hermitian complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. |

- **Result:** number; unit: none (dimensionless). Dimensionless value.
- **Errors:** `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. The cell shows `#NUM!` and the hover text names the input and the reason. Correct the input that the text names.
- **Example:**

```excel
=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0})
0.500000000000
```

- **Method:** It takes the trace of `rho` times `rho`.

## Errors

| Cause | Excel cell | Hover message |
| --- | --- | --- |
| Invalid input, such as a wrong size, a code outside its range or a value that is not finite | `#NUM!` | `field: reason` |
| No result exists, such as an unsupported relative entropy or a calculation that does not converge | `#NUM!` | `field: reason` |
| Any other library failure | `#VALUE!` | `field: reason` |

Hover over the error cell to read the input name and the reason. If the name is empty, the message starts with a colon. Correct the input that the message names.

## Number types

Every worksheet function uses double precision (`f64`). There is no single-precision mode in Excel. Whole-number inputs must have no fractional part. Complex numbers use two cells.

## Accuracy

The library was compared with independent calculations for each function. The results are bit-for-bit the same as the Rust results, because the add-in calls the same code. The comparisons describe the tested cases. They are not a guarantee for every input. Bures distance between nearly equal states can have a larger error. Rényi orders near 1, but not equal to 1, were not measured. The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json).

## Release notes

Newest first. There is no numbered Excel release yet.

- **Unreleased:** the Excel add-ins are in this repository, in no package registry. They give the same functions as the Rust crate, and more (54 worksheet functions). Build them from a checkout. The Office add-in is described here. The XLL add-in is on its [own page](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel-xll.md).

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for people who build or maintain the add-in.

### Status

Nothing is published: no AppSource listing or npm package. The private add-in is
for owner builds and sideloading. The Excel XLL chain follows; its separate native
binding is described in [excel-xll.md](excel-xll.md).

| Part | Content | Status |
| --- | --- | --- |
| 1–3 | Engine, error mapping, and 54 worksheet bindings | implemented |
| 4 | Generated metadata, manifest, shared runtime, build | implemented |
| 5 | Document and checked Node example | implemented |

### How it works

`excel/manifest.xml` declares namespace `QINFO` and a shared runtime. Its page,
`excel/src/functions.html`, loads Office.js and the compiled `register.js` module.
After Office is ready, the registration module fetches the wasm module, calls
`setEngine`, installs the Office error factory, and associates every id with its binding.

`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts`
by `excel/tools/addin.mjs`; it supplies names, descriptions and parameter shapes to Excel.
Do not edit the generated file by hand. The bindings flatten ranges and shape spilled
results; the wrapper calls the Rust wasm dispatcher, C library and core. The Rust bits
perform the mathematics, with `libm` for transcendental functions. There is no runtime
npm dependency; Office.js comes from the host page's script URL.

### Build and sideload

These are **owner steps**, not gate actions. Use an Excel installation that supports
custom functions and the shared runtime. No sideload or online validation is performed
by the gate.

From the repository root, prepare Node 22 with TypeScript stripping support and the
host tools below. The owner installs the Rust target once if needed:

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-qinfo-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm target/wasm/ricemath_qinfo_wasm.wasm
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

The build compiles TypeScript to JavaScript and copies the manifest, runtime page,
metadata, wrapper, and module into `target/excel/dist`. Build the module first:
a missing wasm file produces a skip message and a distribution without the engine.

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a locally trusted
   certificate and the correct WebAssembly MIME type (`application/wasm`).
2. The manifest URLs are placeholders for owner use. With the local server, the page
   is `https://localhost:3000/excel/src/functions.html`, metadata is
   `https://localhost:3000/excel/generated/functions.json`, and the page loads the wasm
   file beside `register.js`. Preserve this directory layout. For another origin,
   the owner must adapt the manifest URLs and deployment checks.
3. In Excel choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/manifest.xml`. This route depends on the client's sideload support
   and tenant policy. Wait for the runtime to load before entering a `QINFO` formula.
4. Online `office-addin-manifest validate target/excel/dist/manifest.xml` is an owner
   check using a separately installed validation tool. It is not run by the gate.

### Lint and tests

Install host development tools once, outside the checkout (owner step):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. The gate never runs `npm install`.
Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps are:

- `functions-json --check`: compare generated metadata with JSDoc.
- `tsc --strict --noEmit`: check source and, when Node types are installed, test types.
- ESLint with typescript-eslint strict rules over `excel/src` and `excel/tests`;
  Prettier checks every file in `excel/`. The local exception syntax is
  `// eslint-disable-next-line <rule> -- <reason>`.
- `check-manifest`: check XML, version, namespace and resource paths offline.
- Node custom-function tests over the wasm module: dispatch, error mapping,
  fixture replay against native bits, build checks, and this checked document.
- Add-in build to `target/excel/dist`.

The gate reports skipped checks when tools or the wasm target are absent. No Excel
installation is needed for the Node tests. With the built module, run the focused test:

```sh
RICEMATH_QINFO_WASM="$PWD/target/wasm/ricemath_qinfo_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` compares output line by line (a mismatch names its line), checks the
source block exactly, and requires every generated id and each document section.
Its negative check changes one output line in memory and requires the diagnostic.

### Example

Run the example from the repository root after the module build above:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_qinfo_wasm.wasm
```

The five formulas use a maximally mixed qubit and different function modules. Excel
array constants here use English-locale commas; localized Excel may use other separators.
Numbers print with 12 significant digits. Semicolons separate spilled rows in this
console table. The invalid dimension produces `#NUM!`. The final row deliberately
calls an unknown dispatcher function to demonstrate `#VALUE!` through the same mapper;
it is an engine fault demonstration, not a worksheet formula to enter.
The output below is captured from the module, not a reference fixture.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Cell result (spilled rows separated by semicolons)
=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0}) | 0.500000000000
=QINFO.SHANNON_ENTROPY({0.5,0.5}) | 1.00000000000
=QINFO.BLOCH_VECTOR({0.5,0,0,0,0,0,0.5,0}) | 0.00000000000; 0.00000000000; 0.00000000000
=QINFO.FIDELITY(2,{0.5,0,0,0,0,0,0.5,0},{0.5,0,0,0,0,0,0.5,0}) | 1.00000000000
=QINFO.DEPOLARIZE(2,0.25,{0.5,0,0,0,0,0,0.5,0}) | 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
=QINFO.PURITY(0,{0.5,0,0,0,0,0,0.5,0}) | #NUM!: dimension: must be an integer in 1..64
Engine bad-call mapping (not a worksheet formula) | #VALUE!: : unknown function
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/qinfo.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { bloch_vector, depolarize, fidelity, purity, shannon_entropy } from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));
const rho = [[0.5, 0, 0, 0, 0, 0, 0.5, 0]];
function cell(formula: string, calculate: () => number | number[][]): void {
  try {
    const value = calculate();
    const rows = typeof value === "number" ? [[value]] : value;
    const text = rows
      .map((row: number[]): string => row.map((n: number): string => n.toPrecision(12)).join(", "))
      .join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
console.log("Formula | Cell result (spilled rows separated by semicolons)");
cell("=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0})", (): number => purity(2, rho));
cell("=QINFO.SHANNON_ENTROPY({0.5,0.5})", (): number => shannon_entropy([[0.5, 0.5]]));
cell("=QINFO.BLOCH_VECTOR({0.5,0,0,0,0,0,0.5,0})", (): number[][] => bloch_vector(rho));
cell("=QINFO.FIDELITY(2,{0.5,0,0,0,0,0,0.5,0},{0.5,0,0,0,0,0,0.5,0})", (): number =>
  fidelity(2, rho, rho),
);
cell("=QINFO.DEPOLARIZE(2,0.25,{0.5,0,0,0,0,0,0.5,0})", (): number[][] => depolarize(2, 0.25, rho));
cell("=QINFO.PURITY(0,{0.5,0,0,0,0,0,0.5,0})", (): number => purity(0, rho));
// Exercise the error mapper with an unknown dispatcher function.
cell("Engine bad-call mapping (not a worksheet formula)", (): number[][] =>
  call((): number[][] => [Array.from(engine().f64.call("unknown", [], []))]),
);
```
