# ricemath-qinfo

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

## In plain words

ricemath-qinfo is a library of ready-made calculations about <a href="https://en.wikipedia.org/wiki/Quantum_information">quantum information</a>. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. You give the library plain lists of numbers, and it gives you plain numbers back.

**New in the Python and R pages:** the 23 functions [process_fidelity](#process_fidelity), [average_gate_fidelity](#average_gate_fidelity), [ccnr_norm](#ccnr_norm), [realign](#realign), [choi_from_superoperator](#choi_from_superoperator), [superoperator_from_choi](#superoperator_from_choi), [trace_preserving_defect](#trace_preserving_defect), [unital_defect](#unital_defect), [complementary_channel](#complementary_channel), [stinespring_from_kraus](#stinespring_from_kraus), [kraus_from_stinespring](#kraus_from_stinespring), [concurrence_pure](#concurrence_pure), [i_concurrence](#i_concurrence), [conditional_entropy](#conditional_entropy), [mutual_information](#mutual_information), [density_from_gell_mann](#density_from_gell_mann), [gell_mann_vector](#gell_mann_vector), [generalized_amplitude_damping_kraus](#generalized_amplitude_damping_kraus), [pauli_channel_kraus](#pauli_channel_kraus), [hilbert_schmidt_distance](#hilbert_schmidt_distance), [jensen_shannon_divergence](#jensen_shannon_divergence), [partial_trace_multi](#partial_trace_multi) and [permute_subsystems](#permute_subsystems). Each of them has a section with its inputs, units, errors and an example with its real output on the Python page and on the R page. The R package has no `_f32` forms.

**What you can do with it:**

- Check how strongly two qubits are linked with [concurrence](#concurrence).
- Measure that link in bits with [entanglement_of_formation](#entanglement_of_formation).
- See how pure a state is with [purity](#purity).
- Compare two states with [fidelity](#fidelity) or [trace_distance](#trace_distance).
- Apply a noise process to a state with [apply_kraus](#apply_kraus).
- Measure how mixed a state is with [von_neumann_entropy](#von_neumann_entropy).
- Turn a list of numbers for a pure state into a table with [density_from_ket](#density_from_ket).

**Who uses it:**

- Students check their homework on entanglement and entropy.
- Researchers test how noise changes a quantum state.
- Hardware engineers compare a state they made with the state they wanted.
- Programmers build tools for these people and need trusted numbers.

**Main topics:**

- [Quantum states](https://en.wikipedia.org/wiki/Density_matrix): the description of a system at one moment, as a table of complex numbers.
- [Entanglement](https://en.wikipedia.org/wiki/Quantum_entanglement): a link between two parts of a system, measured by [concurrence](#concurrence) and [negativity](#negativity).
- [Quantum noise](https://en.wikipedia.org/wiki/Quantum_channel): a process that changes a state, written as a list of small tables.
- [Entropy](https://en.wikipedia.org/wiki/Von_Neumann_entropy): a number for how mixed or uncertain a state is.
- [Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states): a number for how much two states look alike.

**A short worked example:** Take two <abbr title="A qubit is the smallest quantum system. It has two basic states.">qubits</abbr> in the Bell state. Its <abbr title="A ket is a list of complex numbers that describes a pure state.">ket</abbr> is (1, 0, 0, 1) divided by the square root of 2. Its <abbr title="A density matrix is a square table that describes any state.">density matrix</abbr> has the number 0.5 in four places: the four corners of the 4 by 4 table. All other entries are 0. Give this table to [concurrence](#concurrence). The result is 1, the strongest link. [entanglement_of_formation](#entanglement_of_formation) gives 1 bit for the same table. Both results match the test `partial_transpose_negativity_and_concurrence_block_1` in `tests/doc_examples.rs`.

The library does not make random numbers and does not use a network. You give it the random numbers when a function needs them.

## Words to know

- **[Quantum system](https://en.wikipedia.org/wiki/Quantum_system):** a very small object, such as an atom, that follows the rules of quantum physics.
- **[Qubit](https://en.wikipedia.org/wiki/Qubit):** the smallest quantum system. It is the quantum form of a bit and has two basic states.
- **[State](https://en.wikipedia.org/wiki/Quantum_state):** the full description of a system at one moment.
- **Ket:** a list of complex numbers that describes a pure state.
- **[Pure state](https://en.wikipedia.org/wiki/Quantum_state#Pure_states):** a state that you know exactly. A state that you know only in part is a mixed state.
- **[Density matrix](https://en.wikipedia.org/wiki/Density_matrix):** a square table of complex numbers that describes any state, pure or mixed.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** a number with two parts, a real part and an imaginary part.
- **[Row-major](https://en.wikipedia.org/wiki/Row-_and_column-major_order):** a way to store a table in one list. The list holds the first row, then the second row, and so on.
- **[Dimension](https://en.wikipedia.org/wiki/Dimension_(vector_space)):** the size of one side of a state table. One qubit has dimension 2. Two qubits have dimension 4.
- **MAX_DIM:** the largest dimension that the library accepts. It is 64.
- **[Hermitian](https://en.wikipedia.org/wiki/Hermitian_matrix):** a table that is equal to its own conjugate transpose. All density matrices are Hermitian.
- **[Positive semidefinite](https://en.wikipedia.org/wiki/Definite_matrix):** a Hermitian table with no negative eigenvalue. All density matrices have this property.
- **[Trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)):** the sum of the numbers on the main diagonal of a table. A density matrix has trace 1.
- **[Eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors):** a number that a table gives when it acts on one of its special directions. The special direction is the eigenvector.
- **Cutoff:** a very small limit. An eigenvalue that is smaller than the cutoff counts as zero. This hides rounding errors.
- **[Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices):** the four basic 2 by 2 tables I, X, Y and Z. A Pauli string is a list of them, one for each qubit.
- **[Bloch vector](https://en.wikipedia.org/wiki/Bloch_sphere):** three real numbers that show the state of one qubit as a point in a ball.
- **Subsystem:** one part of a system that has two or more parts. The parts are called A and B.
- **[Channel](https://en.wikipedia.org/wiki/Quantum_channel):** a process that changes a state. Noise is one kind of channel.
- **[Kraus operators](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators):** a list of small tables that together describe a channel.
- **[Choi matrix](https://en.wikipedia.org/wiki/Choi%E2%80%93Jamio%C5%82kowski_isomorphism):** one big table that holds a whole channel.
- **Superoperator:** a table that turns the density matrix of the input into the density matrix of the output.
- **Pauli transfer matrix:** a table of real numbers that shows what a channel does to the Pauli matrices.
- **[Entanglement](https://en.wikipedia.org/wiki/Quantum_entanglement):** a link between two parts of a system. It is stronger than any link that ordinary physics can make.
- **[Entropy](https://en.wikipedia.org/wiki/Von_Neumann_entropy):** a number that measures how mixed or how uncertain a state is. Here it is counted in bits.
- **[Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states):** a number that says how much two states look alike. 1 means they are equal.
- **[Haar random](https://en.wikipedia.org/wiki/Haar_measure):** random in the fairest way. No state or basis is more likely than another.
- **Work space:** an empty list that you give to a function. The function uses it for its own steps.
- **[f32 and f64](https://en.wikipedia.org/wiki/Single-precision_floating-point_format):** two sizes of decimal number. f64 is more exact than f32.

## How the parts fit together

![Call map: a ket becomes a density matrix, and the measuring functions turn it into one number. A noise function gives Kraus operators, and apply_kraus uses them to make a new density matrix. Illustration, not to scale.](../images/qinfo-call-map.svg)

*Illustration, not to scale.* The list below says the same in words.

- **Start with a state.** Build a density matrix with [density_from_ket](#density_from_ket), [density_from_bloch](#density_from_bloch) or [haar_state](#haar_state). You can also bring your own table.
- **Join or split parts.** [kron](#kron) joins two systems. [partial_trace](#partial_trace) keeps one part. Both give a new density matrix.
- **Add noise.** [qubit_channel_kraus](#qubit_channel_kraus) gives Kraus operators. Pass them with the density matrix to [apply_kraus](#apply_kraus). The result is a new density matrix.
- **Measure the state.** Pass the density matrix to [purity](#purity), [concurrence](#concurrence), [negativity](#negativity) or [von_neumann_entropy](#von_neumann_entropy). Each gives one number.
- **Compare two states.** Pass two density matrices to [fidelity](#fidelity) or [trace_distance](#trace_distance).
- **Change the form of a channel.** [choi_from_kraus](#choi_from_kraus) and [kraus_from_choi](#kraus_from_choi) go from one form to the other.
- **Alternatives.** For two qubits, [concurrence](#concurrence) and [negativity](#negativity) both measure entanglement. Use [negativity](#negativity) when the parts have other dimensions. Use [density_from_ket](#density_from_ket) for a pure state, and [haar_state](#haar_state) for a random one.

**Number types.** Each function `name` takes `f64`. `name_f32` takes `f32` and rounds one time. `name_u` takes measured numbers, that is, values with their error; no function of this release has one yet. `name_ratio` takes integers and exact ratios such as `(1, 2)`. The result of `name_ratio` is exact only where the list gives a formula; then it is a `Fraction`. Otherwise it is the `f64` of the plain function, rounded one time. A 64-bit integer that `f64` cannot hold, such as `9007199254740993`, is an error, not a rounded value. The list of all the forms is in `docs/number-forms.tsv`. Examples: `shannon_entropy(&[0.5, 0.5])` gives `1.0` (in bits); `shannon_entropy_ratio(&[(1, 2), (1, 2)], &mut [0.0; 2])` gives `1.0`; for a function with a native `f32` form, `shannon_entropy::<f32>(&[0.5, 0.5])` gives `1.0`.

## Qubit pictures and Pauli values

### bloch_vector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**More detail:** The three numbers are the average results of measuring the [Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices) X, Y and Z. A pure state lies on the surface of the [Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere), and a mixed state lies inside it. The function reads the numbers straight from the table entries, so it does no repeated steps and has no accuracy loss beyond ordinary rounding.

**How it fits:** Build the density matrix with [density_from_ket](#density_from_ket) first, then call this function. [density_from_bloch](#density_from_bloch) goes the other way. For more than one qubit use [pauli_expectation](#pauli_expectation).

**Inputs:** `rho`: the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian.

**Result:** Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.

**It fails when:** `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian.

**Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/bloch.md#bloch_vector). Complete.

### density_from_bloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**More detail:** The function writes the table (identity + x X + y Y + z Z) / 2, which is the standard [Bloch sphere](https://en.wikipedia.org/wiki/Bloch_sphere) form of a [density matrix](https://en.wikipedia.org/wiki/Density_matrix) of one qubit. A point inside the ball gives a mixed state, and a point on the surface gives a pure state. A point outside the ball gives a table that is not a valid state, and the function does not check for this.

**How it fits:** It undoes [bloch_vector](#bloch_vector). Pass the result to [purity](#purity) or [apply_kraus](#apply_kraus). For a larger system use [density_from_gell_mann](#density_from_gell_mann).

**Inputs:** `r`: three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. `out`: room for at least 4 complex numbers.

**Result:** The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.

**It fails when:** a number of `r` is not finite, or `out` has fewer than 4 entries.

**Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/bloch.md#density_from_bloch). Complete.

### pauli_expectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**More detail:** The result is the mean value that you would see when you measure one [Pauli matrix](https://en.wikipedia.org/wiki/Pauli_matrices) on each qubit and multiply the results. The formula is the trace of `rho` times the Pauli string. The function adds up only the entries that the string touches, so it stays cheap for the allowed list length of 1 to 6.

**How it fits:** It is the building block behind [bloch_vector](#bloch_vector) for one qubit. For the coordinates of larger systems see [gell_mann_vector](#gell_mann_vector).

**Inputs:** `paulis`: a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. `rho`: the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units.

**Result:** One real number, without units. For a normal state it is between -1 and 1.

**It fails when:** the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

**Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/bloch.md#pauli_expectation). Complete.

### gell_mann_vector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**More detail:** The [Gell-Mann matrices](https://en.wikipedia.org/wiki/Gell-Mann_matrices) are the larger relatives of the Pauli matrices. Each coordinate is the trace of `rho` times one such matrix. The function accepts dimensions 2 to 64, and for dimension 2 the result equals the Bloch numbers.

**How it fits:** For one qubit use [bloch_vector](#bloch_vector). [density_from_gell_mann](#density_from_gell_mann) turns the coordinates back into a table.

**Inputs:** `d`: the dimension, from 2 to 64. `rho`: the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. `out`: room for `d*d-1` real numbers.

**Result:** `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers.

**It fails when:** `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short.

**Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

**Sources:** Nielsen and Chuang (formula; not read). [How the function works](../methods/bloch.md#gell_mann_vector). Not complete: Nielsen and Chuang not read (read none); the completeness of the Gell-Mann basis is not derived.

### density_from_gell_mann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**More detail:** The function adds the identity divided by `d` and each coordinate times its [Gell-Mann matrix](https://en.wikipedia.org/wiki/Gell-Mann_matrices), halved. The result always has trace 1. It does not check that the table is a valid state, so a long coordinate list can give a table with a negative eigenvalue.

**How it fits:** It undoes [gell_mann_vector](#gell_mann_vector). For one qubit use [density_from_bloch](#density_from_bloch). Pass the result to [purity](#purity) or [von_neumann_entropy](#von_neumann_entropy).

**Inputs:** `d`: the dimension, from 2 to 64. `r`: `d*d-1` finite real numbers, without units. `out`: room for `d*d` complex numbers.

**Result:** The density matrix with trace 1, written into `out`, row-major.

**It fails when:** `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short.

**Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

**Sources:** Nielsen and Chuang (formula; not read). [How the function works](../methods/bloch.md#density_from_gell_mann). Not complete: Nielsen and Chuang not read (read none); the completeness of the Gell-Mann basis is not derived.

## Noise and channels

### qubit_channel_kraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**More detail:** A [Kraus operator](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators) list is a standard way to write noise. This function gives the lists for six common kinds of one-qubit noise, and the strength `p` runs from 0 (no noise) to 1. The operators are scaled by the square roots of `p` and 1 - `p`, so that the total chance stays 1.

**How it fits:** Pass the operators with a state to [apply_kraus](#apply_kraus). For three separate chances use [pauli_channel_kraus](#pauli_channel_kraus), and for a warm surrounding use [generalized_amplitude_damping_kraus](#generalized_amplitude_damping_kraus).

**Inputs:** `channel`: the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). `p`: the strength of the noise, without units, from 0 to 1. `out`: room for at least 16 complex numbers.

**Result:** The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.

**It fails when:** `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries.

**Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

**Sources:** Nielsen and Chuang (formula; not read). [How the function works](../methods/channel.md#qubit_channel_kraus). Not complete: Nielsen and Chuang not read (read none); the Kraus forms of the named channels are not derived.

### pauli_channel_kraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**More detail:** The noise flips a qubit by X, Y or Z with its own chance each, and does nothing with the rest of the chance. This is a [Pauli channel](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators) in the Kraus form. The four operators are the identity and the three Pauli matrices, each scaled by a square root.

**How it fits:** Use it instead of [qubit_channel_kraus](#qubit_channel_kraus) when the three chances differ. Pass the result to [apply_kraus](#apply_kraus).

**Inputs:** `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. `out`: room for 16 complex numbers.

**Result:** The number of operators (4). They are written into `out`, each as 4 numbers.

**It fails when:** a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries.

**Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

**Sources:** Nielsen and Chuang (formula; not read). [How the function works](../methods/channel.md#pauli_channel_kraus). Not complete: Nielsen and Chuang not read (read none); the Kraus forms of the named channels are not derived.

### generalized_amplitude_damping_kraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**More detail:** A qubit in a warm surrounding loses energy and also gains some, so it relaxes toward a mixed state and not toward the ground state. The input `gamma` sets how fast it relaxes, and `p` sets which level wins in the end. With `p` = 1 the noise is the plain [amplitude damping](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators) of the cold case.

**How it fits:** Pass the four operators to [apply_kraus](#apply_kraus). For the cold case you can also use [qubit_channel_kraus](#qubit_channel_kraus).

**Inputs:** `gamma`: the damping, without units, from 0 to 1. `p`: the share of the first level in the final state, without units, from 0 to 1. `out`: room for 16 complex numbers.

**Result:** The number of operators (4). They are written into `out`, each as 4 numbers.

**It fails when:** `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries.

**Method:** It writes the four standard operators of this noise from `gamma` and `p`.

**Sources:** Nielsen and Chuang (formula; not read). [How the function works](../methods/channel.md#generalized_amplitude_damping_kraus). Not complete: Nielsen and Chuang not read (read none); the Kraus forms of the named channels are not derived.

### apply_kraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**More detail:** The new state is the sum, over all operators K, of K times `rho` times the conjugate transpose of K. This is the [Kraus form](https://en.wikipedia.org/wiki/Quantum_operation#Kraus_operators) of a [quantum channel](https://en.wikipedia.org/wiki/Quantum_channel). The dimension runs from 1 to 64, and the function needs the work space only for one product at a time.

**How it fits:** Get the operators from [qubit_channel_kraus](#qubit_channel_kraus) or [pauli_channel_kraus](#pauli_channel_kraus), and check the result with [purity](#purity) or [fidelity](#fidelity). For one simple kind of noise on any size use [depolarize](#depolarize).

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short.

**Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/channel.md#apply_kraus). Complete.

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**More detail:** The new state is a mix of the old state and the fully mixed state. The mixing share is `p`, so 0 keeps the state and 1 gives the identity divided by `d`. This is the [depolarizing channel](https://en.wikipedia.org/wiki/Quantum_channel), and it works for any dimension from 1 to 64 without Kraus operators.

**How it fits:** For a qubit with the same noise, [qubit_channel_kraus](#qubit_channel_kraus) with [apply_kraus](#apply_kraus) gives the same result. Check the effect with [purity](#purity).

**Inputs:** `d`: the dimension, from 1 to 64. `p`: the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/channel.md#depolarize). Complete.

### process_fidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**More detail:** The score compares a channel with a wanted gate. It is the sum of the squared sizes of the traces of (target times each operator), divided by `d` squared. The score is 1 when the channel is exactly the gate. It is described in [fidelity of quantum states](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states) terms, but it works on channels.

**How it fits:** [average_gate_fidelity](#average_gate_fidelity) turns this score into the usual average figure. For states and not channels use [fidelity](#fidelity).

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators of the channel, `d` times `d` blocks, finite. `target`: the table of the wanted gate, `d*d` finite complex numbers.

**Result:** One real number, without units. 1 means the channel is the gate.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite.

**Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

**Sources:** Nielsen and Chuang (formula; not read). [How the function works](../methods/channel.md#process_fidelity). Not complete: Nielsen and Chuang not read (read none); the fidelity relations are not derived.

### average_gate_fidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**More detail:** The result is how well the channel works on an average input, when the inputs are chosen in the fairest way. It follows from the process fidelity by the formula (`d` times F + 1) / (`d` + 1). So it is always a little higher than the process fidelity, except at 1.

**How it fits:** Call [process_fidelity](#process_fidelity) when you want the stricter score. For two states use [fidelity](#fidelity).

**Inputs:** The same as `process_fidelity`: `d`, `kraus` and `target`.

**Result:** One real number, without units. 1 means a perfect gate.

**It fails when:** the same inputs are wrong as for `process_fidelity`.

**Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

**Sources:** Nielsen and Chuang (formula; not read). [How the function works](../methods/channel.md#average_gate_fidelity). Not complete: Nielsen and Chuang not read (read none); the fidelity relations are not derived.

## Joining and splitting systems

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**More detail:** The [Kronecker product](https://en.wikipedia.org/wiki/Kronecker_product) is the standard way to join two independent systems. If part A has size `da` and part B has size `db`, the joint table has size `da*db`, at most 64. The first system is the most significant, so the order of the arguments matters.

**How it fits:** Use it to build a joint state from two single states, then measure it with [concurrence](#concurrence) or [negativity](#negativity). [partial_trace](#partial_trace) undoes the join for a product state.

**Inputs:** `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries.

**Result:** The joint table, written into `out`, row-major. The first system is the most significant.

**It fails when:** `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It multiplies each entry of `a` by the whole table `b`.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/composite.md#kron). Complete.

### partial_trace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**More detail:** The [partial trace](https://en.wikipedia.org/wiki/Partial_trace) gives the state of one part when you ignore the other. It sums the entries that agree in the part that you drop. The sizes `da` and `db` must multiply to at most 64.

**How it fits:** Use it after [kron](#kron) or after a joint noise step. For three or more parts use [partial_trace_multi](#partial_trace_multi). A part of an entangled state is mixed, so [von_neumann_entropy](#von_neumann_entropy) of it measures the link.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `keep`: the part to keep (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the kept table.

**Result:** The table of the kept part, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It sums the entries that have the same position in the part that you drop.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/composite.md#partial_trace). Complete.

### partial_trace_multi

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**More detail:** This is the [partial trace](https://en.wikipedia.org/wiki/Partial_trace) for any number of parts. A yes or no for each part tells which parts you keep. The product of all sizes must be at most 64.

**How it fits:** For two parts, [partial_trace](#partial_trace) is simpler. Use [permute_subsystems](#permute_subsystems) first when the kept parts must be in another order.

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `keep`: one yes or no for each part. `rho`: the joint table, finite. `out`: room for the kept table.

**Result:** The size of the kept table, and the table itself in `out`, row-major.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It sums over the parts that you drop.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/composite.md#partial_trace_multi). Complete.

### permute_subsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**More detail:** The function only moves entries, so it does no arithmetic and adds no rounding error. Output part `s` is input part `perm[s]`. It works like swapping the labels of the parts.

**How it fits:** Call it before [partial_trace](#partial_trace), [kron](#kron) or [negativity](#negativity) when the parts are in the wrong order. [partial_trace_multi](#partial_trace_multi) keeps parts in their old order.

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `perm`: the new order. Output part `s` is input part `perm[s]`. `rho`: the table, finite. `out`: room for the table.

**Result:** The reordered table, written into `out`, row-major.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It moves each entry to the place that the new order gives.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/composite.md#permute_subsystems). Complete.

## Entanglement of two parts

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**More detail:** The result is the [concurrence](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)) of [Wootters](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)). It compares the state with a flipped copy of itself. The flipped copy is the state turned by the Pauli Y matrix on both qubits. It needs eigenvalues, so rounding can move the result a little, and the function rejects a clearly negative eigenvalue.

**How it fits:** [entanglement_of_formation](#entanglement_of_formation) turns this number into bits. For a pure state [concurrence_pure](#concurrence_pure) is faster, and for larger parts use [negativity](#negativity).

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

**Sources:** Wootters (1998) (formula; not read). [How the function works](../methods/concurrence.md#concurrence). Not complete: Wootters (1998) not read (read none).

### entanglement_of_formation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**More detail:** The result is the least number of bits of entanglement that you need to make the state, counted by the [entanglement of formation](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)). It is a function of the concurrence by the [binary entropy](https://en.wikipedia.org/wiki/Binary_entropy_function) formula. It is 0 for a product state and 1 bit for a Bell state.

**How it fits:** It calls [concurrence](#concurrence) first, so both have the same limits. For parts larger than a qubit use [log_negativity](#log_negativity).

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

**Sources:** Wootters (1998) (formula; not read). [How the function works](../methods/concurrence.md#entanglement_of_formation). Not complete: Wootters (1998) not read (read none).

### concurrence_pure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**More detail:** For a pure two-qubit state the [concurrence](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)) has a closed form, so no eigenvalue step is needed. The function divides by the squared length, so the ket need not have length 1. Only a ket of length zero is rejected.

**How it fits:** Use it when you have a ket. For a mixed state use [concurrence](#concurrence). For larger parts use [i_concurrence](#i_concurrence).

**Inputs:** `psi`: the ket of two qubits, 4 finite complex numbers. They need not be normal.

**Result:** One real number from 0 to 1.

**It fails when:** `psi` does not have 4 entries, has an entry that is not finite, or has length zero.

**Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

**Sources:** a definition. [How the function works](../methods/concurrence.md#concurrence_pure). Not complete: the formula has no named source that was read and no derivation yet; mpmath only checks values.

### i_concurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**More detail:** The [I-concurrence](https://en.wikipedia.org/wiki/Concurrence_(quantum_computing)) extends the concurrence to a pure state of two parts of any size. It writes the ket as a table with `da` rows and `db` columns and sums the squares of all 2 by 2 minors. A product state gives 0.

**How it fits:** For two qubits it matches [concurrence_pure](#concurrence_pure). For mixed states use [negativity](#negativity).

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1. `psi`: the ket, `da*db` finite complex numbers.

**Result:** One real number, without units.

**It fails when:** a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero.

**Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

**Sources:** a definition. [How the function works](../methods/concurrence.md#i_concurrence). Not complete: the formula has no named source that was read and no derivation yet; mpmath only checks values.

### partial_transpose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**More detail:** The [partial transpose](https://en.wikipedia.org/wiki/Peres%E2%80%93Horodecki_criterion) turns one part of the table as if you read it in a mirror. A separable state stays a valid state after this step, so a negative eigenvalue shows entanglement. This is the test of Peres and Horodecki. The step moves entries only, so it adds no rounding error.

**How it fits:** Pass the result to [hermitian_eigenvalues](#hermitian_eigenvalues) to look for a negative value. [negativity](#negativity) and [log_negativity](#log_negativity) do both steps for you.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `which`: the part to flip (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the same number of entries.

**Result:** The flipped table, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It swaps the row and column positions inside the chosen part.

**Sources:** Peres (1996) (see-also; not read). [How the function works](../methods/ppt.md#partial_transpose). Complete.

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**More detail:** The [negativity](https://en.wikipedia.org/wiki/Negativity_(quantum_mechanics)) adds the sizes of the negative eigenvalues of the partial transpose. It is 0 when the test sees no entanglement, but some entangled states also give 0. It works for any sizes with `da*db` at most 64.

**How it fits:** It calls [partial_transpose](#partial_transpose) and an eigenvalue step. [log_negativity](#log_negativity) gives it in bits. For two qubits compare it with [concurrence](#concurrence).

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64. `rho`: the joint density matrix, finite and Hermitian, without units. `work`: work space of at least `2*(da*db)` squared entries.

**Result:** One real number, 0 or more, without units. 0 means that the test finds no entanglement.

**It fails when:** a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

**Sources:** Vidal and Werner (2002) (formula; not read). [How the function works](../methods/ppt.md#negativity). Not complete: Vidal and Werner (2002) not read (read none).

### log_negativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**More detail:** The [logarithmic negativity](https://en.wikipedia.org/wiki/Negativity_(quantum_mechanics)) is the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose. Because of the logarithm, the values of independent pairs add up. It fails when that sum is zero.

**How it fits:** It comes from the same steps as [negativity](#negativity). For two qubits you can also use [entanglement_of_formation](#entanglement_of_formation).

**Inputs:** The same as `negativity`: `da`, `db`, `rho` and `work`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero.

**Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

**Sources:** Vidal and Werner (2002) (formula; not read). [How the function works](../methods/ppt.md#log_negativity). Not complete: Vidal and Werner (2002) not read (read none).

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**More detail:** The realignment moves entries so that each block of the state becomes one row. This is the step of the [realignment criterion](https://en.wikipedia.org/wiki/Quantum_entanglement) for entanglement. It moves entries only, so it adds no rounding error. It needs both `da*db` and `da*da` at most 64.

**How it fits:** [ccnr_norm](#ccnr_norm) does this step and the size test. Compare with [partial_transpose](#partial_transpose), which is a different test.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. `rho`: the joint table, finite and Hermitian. `out`: room for `da*da*db*db` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short.

**Method:** It moves each entry to a new row and column by a fixed rule.

**Sources:** Watrous (see-also; not read). [How the function works](../methods/ppt.md#realign). Complete.

### ccnr_norm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**More detail:** This is the test of [computable cross norm or realignment](https://en.wikipedia.org/wiki/Quantum_entanglement). It adds the square roots of the eigenvalues of the realigned table times its conjugate transpose. A value above 1 for a state with trace 1 shows entanglement, but a value of 1 or less shows nothing.

**How it fits:** It builds on [realign](#realign). It can find entanglement that [negativity](#negativity) misses, so use both.

**Inputs:** `da`, `db`, `rho`: as for `realign`. `work`: work space of at least `da*da*db*db + 2*da` to the fourth power entries.

**Result:** One real number, 0 or more, without units.

**It fails when:** a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

**Sources:** Watrous (see-also; not read). [How the function works](../methods/ppt.md#ccnr_norm). Complete.

## Closeness of states

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**More detail:** The [fidelity of quantum states](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states) is the square of the trace of the square root of the product. This is the form of Uhlmann. The function takes square roots of tables with [psd_sqrt](#psd_sqrt) steps, so it rejects clearly negative eigenvalues. The dimension runs from 1 to 64.

**How it fits:** [bures_distance](#bures_distance) turns it into a distance. For a quick distance use [trace_distance](#trace_distance). For channels use [process_fidelity](#process_fidelity).

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to 1. 1 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

**Sources:** Uhlmann (1976) (formula; not read); Nielsen and Chuang (see-also; not read). [How the function works](../methods/distance.md#fidelity). Not complete: Uhlmann (1976) not read (read none).

### trace_distance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**More detail:** The [trace distance](https://en.wikipedia.org/wiki/Trace_distance) is half of the sum of the sizes of the eigenvalues of the difference of the two tables. It equals the largest chance that a best test can tell the states apart, minus the chance of a wrong guess. It does not need either table to be positive semidefinite.

**How it fits:** It is a cheaper alternative to [fidelity](#fidelity). The two are linked by bounds. [hilbert_schmidt_distance](#hilbert_schmidt_distance) is the cheapest.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. `work`: work space of at least `2*d*d` entries.

**Result:** One real number from 0 to 1 for states. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/distance.md#trace_distance). Complete.

### bures_distance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**More detail:** The [Bures distance](https://en.wikipedia.org/wiki/Bures_metric) follows from the fidelity. It is the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity). It is a true distance, so it obeys the triangle rule.

**How it fits:** It calls [fidelity](#fidelity). For a distance that needs less work see [trace_distance](#trace_distance).

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to the square root of 2. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

**Sources:** Uhlmann (1976) (formula; not read); Nielsen and Chuang (see-also; not read). [How the function works](../methods/distance.md#bures_distance). Not complete: Uhlmann (1976) not read (read none).

### hilbert_schmidt_distance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**More detail:** The [Hilbert-Schmidt distance](https://en.wikipedia.org/wiki/Hilbert%E2%80%93Schmidt_operator) treats the two tables as long lists of numbers and takes the usual length of their difference. It needs no eigenvalues and no work space. The sum is scaled so that it cannot overflow.

**How it fits:** It is the quickest of the distances. For a distance that tells how well you can tell states apart use [trace_distance](#trace_distance).

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units.

**Result:** One real number, 0 or more. 0 means that the tables are equal.

**It fails when:** `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian.

**Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/distance.md#hilbert_schmidt_distance). Complete.

### jensen_shannon_divergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**More detail:** The [Jensen-Shannon divergence](https://en.wikipedia.org/wiki/Jensen%E2%80%93Shannon_divergence) takes the entropy of the mean of the two states and subtracts the mean of their two entropies. It is the same in both directions and lies between 0 and 1 bit. It uses the entropy step of [von_neumann_entropy](#von_neumann_entropy).

**How it fits:** Unlike [relative_entropy](#relative_entropy), it never becomes infinite and does not depend on the order. For other distances see [trace_distance](#trace_distance).

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `2*d*d` entries.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/distance.md#jensen_shannon_divergence). Complete.

## Eigenvalues and matrix roots

### hermitian_eigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**More detail:** The function uses the [Jacobi eigenvalue method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm). It turns the table with many small rotations until the off-diagonal part is negligible. The results are sorted from small to large, and they have the same unit as the entries. The function fails when the rotations do not converge.

**How it fits:** Other functions call this step for you. When you also need the eigenvectors use [hermitian_eigen](#hermitian_eigen).

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, row-major. `values`: room for `d` real numbers. `work`: work space of at least `d*d` entries.

**Result:** The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge.

**Method:** It uses the Jacobi rotation method on the Hermitian table.

**Sources:** Golub and Van Loan (algorithm; not read). [How the function works](../methods/eigen.md#hermitian_eigenvalues). Not complete: Golub and Van Loan not read (read none); the Jacobi method is not derived.

### hermitian_eigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**More detail:** The function uses the [Jacobi eigenvalue method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm) and multiplies the rotations to get the eigenvectors. The vectors are the columns of the result, in the same order as the eigenvalues. It needs more room than [hermitian_eigenvalues](#hermitian_eigenvalues).

**How it fits:** Use it when you want the special directions. [psd_sqrt](#psd_sqrt) and [kraus_from_choi](#kraus_from_choi) use the same idea.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers. `values`: room for `d` real numbers. `vectors`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge.

**Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

**Sources:** Golub and Van Loan (algorithm; not read). [How the function works](../methods/eigen.md#hermitian_eigen). Not complete: Golub and Van Loan not read (read none); the Jacobi method is not derived.

### psd_sqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**More detail:** The [matrix square root](https://en.wikipedia.org/wiki/Square_root_of_a_matrix) is the unique positive semidefinite table that gives `a` when it is multiplied by itself. The function builds it from the eigenvalues and eigenvectors, and it rejects a clearly negative eigenvalue. Tiny negative eigenvalues from rounding are treated as zero.

**How it fits:** It is a step inside [fidelity](#fidelity). Use [hermitian_eigen](#hermitian_eigen) when you need the pieces.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, positive semidefinite. `out`: room for `d*d` entries. `work`: work space of at least `2*d*d` entries.

**Result:** The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

**Sources:** Golub and Van Loan (algorithm; not read). [How the function works](../methods/eigen.md#psd_sqrt). Not complete: Golub and Van Loan not read (read none); the Jacobi method is not derived.

## Entropy

### shannon_entropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**More detail:** The [Shannon entropy](https://en.wikipedia.org/wiki/Entropy_(information_theory)) of a list of chances is minus the sum of each chance times its base-2 logarithm. The result is in bits. A list of one chance 1 gives 0, and `n` equal chances give the base-2 logarithm of `n`. Zero chances are skipped, and the function does not check that the sum is 1.

**How it fits:** [von_neumann_entropy](#von_neumann_entropy) applies it to the eigenvalues of a state. For a family of entropies with a setting see [renyi_entropy](#renyi_entropy).

**Inputs:** `p`: a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `p` is empty, has an entry that is not finite, or has a negative entry.

**Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/entropy.md#shannon_entropy). Complete.

### von_neumann_entropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**More detail:** The [von Neumann entropy](https://en.wikipedia.org/wiki/Von_Neumann_entropy) is the Shannon entropy of the eigenvalues of the density matrix. It is 0 for a pure state and the base-2 logarithm of `d` for the fully mixed state. The result is in bits.

**How it fits:** It calls [hermitian_eigenvalues](#hermitian_eigenvalues) and [shannon_entropy](#shannon_entropy). [purity](#purity) is a cheaper hint. For two parts see [conditional_entropy](#conditional_entropy) and [mutual_information](#mutual_information).

**Inputs:** `d`: the size, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and takes their Shannon entropy.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/entropy.md#von_neumann_entropy). Complete.

### renyi_entropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**More detail:** The [Rényi entropy](https://en.wikipedia.org/wiki/R%C3%A9nyi_entropy) is a family of entropies with one setting `alpha`. The function takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, divided by 1 - `alpha`. The setting `alpha` = 1 is the limit, and it gives the von Neumann entropy, so the function handles it as a special case.

**How it fits:** For the standard entropy use [von_neumann_entropy](#von_neumann_entropy). With `alpha` = 2 the result is linked to [purity](#purity).

**Inputs:** `d`: the size, from 1 to 64. `alpha`: the setting, finite and more than 0, without units. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.

**It fails when:** `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/entropy.md#renyi_entropy). Complete.

### relative_entropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**More detail:** The [quantum relative entropy](https://en.wikipedia.org/wiki/Quantum_relative_entropy) tells how much you lose when you describe `rho` by `sigma`. The order matters, and the result is 0 only when the two states are equal. It is infinite when `rho` has weight where `sigma` has none.

**How it fits:** For a version that is the same in both directions and never infinite, use [jensen_shannon_divergence](#jensen_shannon_divergence). [mutual_information](#mutual_information) is a relative entropy too.

**Inputs:** `d`: the size, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units. `work`: work space of at least `3*d*d` entries.

**Result:** One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/entropy.md#relative_entropy). Complete.

### conditional_entropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**More detail:** The [conditional quantum entropy](https://en.wikipedia.org/wiki/Conditional_quantum_entropy) is the entropy of the whole state minus the entropy of part B. For an entangled state it can be negative, which a plain chance list never gives. The sizes must multiply to at most 64.

**How it fits:** It uses [von_neumann_entropy](#von_neumann_entropy) and [partial_trace](#partial_trace). [mutual_information](#mutual_information) is the related symmetric number.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with a product of at most 64. `rho`: the joint density matrix, finite, Hermitian and positive semidefinite. `work`: work space for three full tables.

**Result:** One real number, in bits.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It takes the entropy of the whole state minus the entropy of part B.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/entropy.md#conditional_entropy). Complete.

### mutual_information

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**More detail:** The [quantum mutual information](https://en.wikipedia.org/wiki/Quantum_mutual_information) adds the entropies of the two parts and subtracts the entropy of the whole state. It counts all links, classical and quantum, so for a pure entangled state it is twice the entropy of one part. The result is in bits.

**How it fits:** It is built from [von_neumann_entropy](#von_neumann_entropy). Compare with [conditional_entropy](#conditional_entropy) and [negativity](#negativity).

**Inputs:** The same as `conditional_entropy`: `da`, `db`, `rho` and `work`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `conditional_entropy`.

**Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

**Sources:** Nielsen and Chuang (see-also; not read). [How the function works](../methods/entropy.md#mutual_information). Complete.

## Random states

### haar_state

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**More detail:** The function builds a ket from pairs of normal random numbers and divides it by its length. This gives a state that is uniform on the sphere of all kets, which is the [Haar measure](https://en.wikipedia.org/wiki/Haar_measure) for kets. The library makes no random numbers, so the same input numbers always give the same state.

**How it fits:** Pass the ket to [density_from_ket](#density_from_ket). For a random rotation use [haar_unitary](#haar_unitary).

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d` complex numbers.

**Result:** A ket of length 1, written into `out`.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero.

**Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

**Sources:** Mezzadri (2007) (algorithm; not read). [How the function works](../methods/haar.md#haar_state). Not complete: Mezzadri (2007) not read (read none).

### haar_unitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**More detail:** The function builds a table of random complex numbers and makes its columns orthogonal one by one with the [Gram-Schmidt process](https://en.wikipedia.org/wiki/Gram%E2%80%93Schmidt_process). Then it fixes the phase so that the diagonal of R is real and positive, and this makes the result uniform under the [Haar measure](https://en.wikipedia.org/wiki/Haar_measure). The library makes no random numbers, so you give them.

**How it fits:** Use it to build random gates for tests of [apply_kraus](#apply_kraus) or [process_fidelity](#process_fidelity). For a random ket use [haar_state](#haar_state).

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d*d` complex numbers.

**Result:** A unitary table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed.

**Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

**Sources:** Mezzadri (2007) (algorithm; not read). [How the function works](../methods/haar.md#haar_unitary). Not complete: Mezzadri (2007) not read (read none).

## Channel forms

### choi_from_kraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**More detail:** The [Choi matrix](https://en.wikipedia.org/wiki/Choi%E2%80%93Jamio%C5%82kowski_isomorphism) holds a whole channel in one table. A channel is a valid state change when this table is positive semidefinite. This function does not divide by `d`, so its trace is `d`. The dimension runs from 1 to 8.

**How it fits:** [kraus_from_choi](#kraus_from_choi) goes back. [superoperator_from_choi](#superoperator_from_choi) and [trace_preserving_defect](#trace_preserving_defect) work on the same table.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The Choi matrix, written into `out`, row-major. It is not divided by `d`.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

**Method:** It sums, for each operator, the outer product of the operator with its conjugate.

**Sources:** a definition. [How the function works](../methods/represent.md#choi_from_kraus). Complete.

### superoperator_from_kraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**More detail:** A [superoperator](https://en.wikipedia.org/wiki/Quantum_operation) is one table that acts on the state when it is stored column by column. Applying a channel then becomes one multiplication. The dimension runs from 1 to 8.

**How it fits:** [apply_kraus](#apply_kraus) gives the same result without this table. [superoperator_from_choi](#superoperator_from_choi) gets the same table from the Choi matrix.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The table, written into `out`, row-major. It works on a state that is stored column by column.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

**Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

**Sources:** a definition. [How the function works](../methods/represent.md#superoperator_from_kraus). Complete.

### ptm_from_kraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**More detail:** The [Pauli transfer matrix](https://en.wikipedia.org/wiki/Quantum_process_tomography) shows how a channel changes each Pauli string. All of its entries are real numbers. The function works for 1 to 3 qubits.

**How it fits:** Get the operators from [qubit_channel_kraus](#qubit_channel_kraus). For another view of the same channel use [choi_from_kraus](#choi_from_kraus).

**Inputs:** `n_qubits`: the number of qubits, from 1 to 3. `kraus`: the operators, each `2^n` by `2^n` finite complex numbers. `out`: room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. `work`: work space of `3*d*d` entries.

**Result:** The real table, written into `out`, row-major.

**It fails when:** `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short.

**Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

**Sources:** a definition. [How the function works](../methods/represent.md#ptm_from_kraus). Complete.

### kraus_from_choi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**More detail:** The [Choi matrix](https://en.wikipedia.org/wiki/Choi%E2%80%93Jamio%C5%82kowski_isomorphism) is split into its eigenvectors, and each one is scaled by the square root of its eigenvalue. A set of Kraus operators is not unique, so the result may differ from the operators that made the table. It rejects a clearly negative eigenvalue.

**How it fits:** It undoes [choi_from_kraus](#choi_from_kraus). Pass the operators to [apply_kraus](#apply_kraus). It uses [hermitian_eigen](#hermitian_eigen).

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `choi`: the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. `out`: room for `d` to the fourth power entries. `work`: work space of twice that size.

**Result:** The number of operators, and the operators in `out`. The operators are not unique.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

**Sources:** a definition. [How the function works](../methods/represent.md#kraus_from_choi). Complete.

### superoperator_from_choi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**More detail:** The two forms hold the same numbers in a different order, so this change is a copy with a fixed rule. It adds no rounding error. The dimension runs from 1 to 8.

**How it fits:** [choi_from_superoperator](#choi_from_superoperator) goes back. The start can be [choi_from_kraus](#choi_from_kraus).

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

**Result:** The superoperator, written into `out`.

**It fails when:** `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It copies each entry to a new place by a fixed rule.

**Sources:** a definition. [How the function works](../methods/represent.md#superoperator_from_choi). Complete.

### choi_from_superoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**More detail:** This is the inverse of [superoperator_from_choi](#superoperator_from_choi). The two forms hold the same numbers in a different order, so no rounding error enters. The dimension runs from 1 to 8.

**How it fits:** Use it with [superoperator_from_kraus](#superoperator_from_kraus) to get the Choi form. Then you can use [kraus_from_choi](#kraus_from_choi).

**Inputs:** `d`: the dimension, from 1 to 8. `superop`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

**Result:** The Choi matrix, written into `out`.

**It fails when:** `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It copies each entry to a new place by a fixed rule.

**Sources:** a definition. [How the function works](../methods/represent.md#choi_from_superoperator). Complete.

### trace_preserving_defect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**More detail:** A channel that keeps the total chance equal to 1 is called [trace preserving](https://en.wikipedia.org/wiki/Quantum_operation). The function takes the output partial trace of the Choi matrix, subtracts the identity, and reports the largest entry size. A value near 0 means a valid channel.

**How it fits:** Check it after [choi_from_kraus](#choi_from_kraus). [unital_defect](#unital_defect) checks the other property.

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

**Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

**Sources:** a definition. [How the function works](../methods/represent.md#trace_preserving_defect). Complete.

### unital_defect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**More detail:** A channel is [unital](https://en.wikipedia.org/wiki/Quantum_operation) when it keeps the fully mixed state unchanged. The function takes the input partial trace of the Choi matrix, subtracts the identity, and reports the largest entry size.

**How it fits:** Use it with [trace_preserving_defect](#trace_preserving_defect). A [depolarize](#depolarize) channel is unital, and amplitude damping is not.

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

**Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

**Sources:** a definition. [How the function works](../methods/represent.md#unital_defect). Complete.

### stinespring_from_kraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**More detail:** The [Stinespring dilation](https://en.wikipedia.org/wiki/Stinespring_dilation_theorem) shows a channel as a rotation of a larger system, where part of it is dropped. The function stacks the Kraus operators one above the other. It moves entries only, so no rounding error enters.

**How it fits:** [kraus_from_stinespring](#kraus_from_stinespring) takes them out again. [complementary_channel](#complementary_channel) tells what the dropped part learns.

**Inputs:** `d`: the dimension. `kraus`: the operators, each `d*d` finite complex numbers. `out`: room for one entry for each entry of `kraus`.

**Result:** The number of operators, and the tall table in `out`.

**It fails when:** `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short.

**Method:** It places the operators one above the other in a fixed order.

**Sources:** a definition. [How the function works](../methods/represent.md#stinespring_from_kraus). Complete.

### kraus_from_stinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**More detail:** The function cuts the tall table into blocks of `d` rows. Each block is one Kraus operator. It adds no rounding error.

**How it fits:** It undoes [stinespring_from_kraus](#stinespring_from_kraus). Pass the result to [apply_kraus](#apply_kraus).

**Inputs:** `d`: the dimension. `n`: the number of operators. `v`: the tall table, `n*d` by `d`, finite. `out`: room for `n*d*d` entries.

**Result:** The `n` operators, written into `out`.

**It fails when:** `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It cuts the tall table into blocks of `d` rows.

**Sources:** a definition. [How the function works](../methods/represent.md#kraus_from_stinespring). Complete.

### complementary_channel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**More detail:** The [complementary channel](https://en.wikipedia.org/wiki/Quantum_channel) gives the state of the surroundings after the channel acts. Entry (m, l) is the trace of K_m times `rho` times the conjugate transpose of K_l. The result is an `n` by `n` table, with `n` the number of operators.

**How it fits:** It uses the same operators as [apply_kraus](#apply_kraus). See [stinespring_from_kraus](#stinespring_from_kraus) for the larger-system picture.

**Inputs:** `d`: the dimension. `kraus`: the operators, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `n*n` entries, with `n` the number of operators. `work`: work space of `n*d*d` entries.

**Result:** The number of operators `n`, and the `n` by `n` table in `out`.

**It fails when:** an input is not valid, or `out` or `work` is too short.

**Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

**Sources:** a definition. [How the function works](../methods/represent.md#complementary_channel). Complete.

## States

### density_from_ket

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**More detail:** A ket describes a pure state. Its [density matrix](https://en.wikipedia.org/wiki/Density_matrix) is the [outer product](https://en.wikipedia.org/wiki/Outer_product) of the ket with its own conjugate. The function does not make the length 1, so do that first if you want trace 1.

**How it fits:** It is the usual first step. Pass the result to [purity](#purity), [concurrence](#concurrence), [apply_kraus](#apply_kraus) or [von_neumann_entropy](#von_neumann_entropy). [haar_state](#haar_state) gives a random ket.

**Inputs:** `d`: the dimension, from 1 to 64. `ket`: exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. `out`: room for `d*d` entries.

**Result:** The density matrix, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short.

**Method:** It multiplies the ket by its own conjugate, entry by entry.

**Sources:** a definition. [How the function works](../methods/state.md#density_from_ket). Complete.

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**More detail:** The [purity](https://en.wikipedia.org/wiki/Purity_(quantum_mechanics)) is the trace of `rho` times `rho`. It is 1 for a pure state and 1 divided by `d` for the fully mixed state. It needs no eigenvalues, so it is a cheap check.

**How it fits:** Use it after [apply_kraus](#apply_kraus) or [depolarize](#depolarize) to see the loss. [von_neumann_entropy](#von_neumann_entropy) gives a finer measure.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units.

**Result:** One real number. For a normal state it is from 1 divided by `d` up to 1.

**It fails when:** `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

**Method:** It takes the trace of `rho` times `rho`.

**Sources:** a definition. [How the function works](../methods/state.md#purity). Complete.

## Release notes

For the list of changes in each release, read [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
