# ricemath-qinfo

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

## In plain words

ricemath-qinfo is a library of ready-made calculations about <a href="https://en.wikipedia.org/wiki/Quantum_information">quantum information</a>. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. You give the library plain lists of numbers, and it gives you plain numbers back.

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

## Qubit pictures and Pauli values

### bloch_vector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Inputs:** `rho`: the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian.

**Result:** Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.

**It fails when:** `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian.

**Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### density_from_bloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Inputs:** `r`: three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. `out`: room for at least 4 complex numbers.

**Result:** The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.

**It fails when:** a number of `r` is not finite, or `out` has fewer than 4 entries.

**Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### pauli_expectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Inputs:** `paulis`: a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. `rho`: the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units.

**Result:** One real number, without units. For a normal state it is between -1 and 1.

**It fails when:** the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

**Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### gell_mann_vector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Inputs:** `d`: the dimension, from 2 to 64. `rho`: the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units. `out`: room for `d*d-1` real numbers.

**Result:** `d*d-1` real numbers, written into `out`. For `d` = 2 they are the three Bloch numbers.

**It fails when:** `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short.

**Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### density_from_gell_mann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Inputs:** `d`: the dimension, from 2 to 64. `r`: `d*d-1` finite real numbers, without units. `out`: room for `d*d` complex numbers.

**Result:** The density matrix with trace 1, written into `out`, row-major.

**It fails when:** `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite, or `out` is too short.

**Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

## Noise and channels

### qubit_channel_kraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Inputs:** `channel`: the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). `p`: the strength of the noise, without units, from 0 to 1. `out`: room for at least 16 complex numbers.

**Result:** The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.

**It fails when:** `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries.

**Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### pauli_channel_kraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Inputs:** `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1. `out`: room for 16 complex numbers.

**Result:** The number of operators (4). They are written into `out`, each as 4 numbers.

**It fails when:** a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries.

**Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### generalized_amplitude_damping_kraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Inputs:** `gamma`: the damping, without units, from 0 to 1. `p`: the share of the first level in the final state, without units, from 0 to 1. `out`: room for 16 complex numbers.

**Result:** The number of operators (4). They are written into `out`, each as 4 numbers.

**It fails when:** `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries.

**Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### apply_kraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short.

**Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Inputs:** `d`: the dimension, from 1 to 64. `p`: the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### process_fidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators of the channel, `d` times `d` blocks, finite. `target`: the table of the wanted gate, `d*d` finite complex numbers.

**Result:** One real number, without units. 1 means the channel is the gate.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite.

**Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### average_gate_fidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Inputs:** The same as `process_fidelity`: `d`, `kraus` and `target`.

**Result:** One real number, without units. 1 means a perfect gate.

**It fails when:** the same inputs are wrong as for `process_fidelity`.

**Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

## Joining and splitting systems

### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Inputs:** `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries.

**Result:** The joint table, written into `out`, row-major. The first system is the most significant.

**It fails when:** `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It multiplies each entry of `a` by the whole table `b`.

### partial_trace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `keep`: the part to keep (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the kept table.

**Result:** The table of the kept part, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It sums the entries that have the same position in the part that you drop.

### partial_trace_multi

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `keep`: one yes or no for each part. `rho`: the joint table, finite. `out`: room for the kept table.

**Result:** The size of the kept table, and the table itself in `out`, row-major.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It sums over the parts that you drop.

### permute_subsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `perm`: the new order. Output part `s` is input part `perm[s]`. `rho`: the table, finite. `out`: room for the table.

**Result:** The reordered table, written into `out`, row-major.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It moves each entry to the place that the new order gives.

## Entanglement of two parts

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### entanglement_of_formation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### concurrence_pure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Inputs:** `psi`: the ket of two qubits, 4 finite complex numbers. They need not be normal.

**Result:** One real number from 0 to 1.

**It fails when:** `psi` does not have 4 entries, has an entry that is not finite, or has length zero.

**Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### i_concurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1. `psi`: the ket, `da*db` finite complex numbers.

**Result:** One real number, without units.

**It fails when:** a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero.

**Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### partial_transpose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `which`: the part to flip (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the same number of entries.

**Result:** The flipped table, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It swaps the row and column positions inside the chosen part.

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64. `rho`: the joint density matrix, finite and Hermitian, without units. `work`: work space of at least `2*(da*db)` squared entries.

**Result:** One real number, 0 or more, without units. 0 means that the test finds no entanglement.

**It fails when:** a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### log_negativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Inputs:** The same as `negativity`: `da`, `db`, `rho` and `work`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero.

**Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. `rho`: the joint table, finite and Hermitian. `out`: room for `da*da*db*db` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or `out` is too short.

**Method:** It moves each entry to a new row and column by a fixed rule.

### ccnr_norm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Inputs:** `da`, `db`, `rho`: as for `realign`. `work`: work space of at least `da*da*db*db + 2*da` to the fourth power entries.

**Result:** One real number, 0 or more, without units.

**It fails when:** a size or `rho` is not valid, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

## Closeness of states

### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to 1. 1 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### trace_distance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. `work`: work space of at least `2*d*d` entries.

**Result:** One real number from 0 to 1 for states. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### bures_distance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to the square root of 2. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### hilbert_schmidt_distance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units.

**Result:** One real number, 0 or more. 0 means that the tables are equal.

**It fails when:** `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian.

**Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### jensen_shannon_divergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `2*d*d` entries.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

**Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

## Eigenvalues and matrix roots

### hermitian_eigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, row-major. `values`: room for `d` real numbers. `work`: work space of at least `d*d` entries.

**Result:** The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge.

**Method:** It uses the Jacobi rotation method on the Hermitian table.

### hermitian_eigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers. `values`: room for `d` real numbers. `vectors`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge.

**Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### psd_sqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, positive semidefinite. `out`: room for `d*d` entries. `work`: work space of at least `2*d*d` entries.

**Result:** The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

## Entropy

### shannon_entropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Inputs:** `p`: a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `p` is empty, has an entry that is not finite, or has a negative entry.

**Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### von_neumann_entropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Inputs:** `d`: the size, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and takes their Shannon entropy.

### renyi_entropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Inputs:** `d`: the size, from 1 to 64. `alpha`: the setting, finite and more than 0, without units. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.

**It fails when:** `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### relative_entropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Inputs:** `d`: the size, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units. `work`: work space of at least `3*d*d` entries.

**Result:** One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### conditional_entropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with a product of at most 64. `rho`: the joint density matrix, finite, Hermitian and positive semidefinite. `work`: work space for three full tables.

**Result:** One real number, in bits.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

**Method:** It takes the entropy of the whole state minus the entropy of part B.

### mutual_information

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Inputs:** The same as `conditional_entropy`: `da`, `db`, `rho` and `work`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `conditional_entropy`.

**Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

## Random states

### haar_state

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d` complex numbers.

**Result:** A ket of length 1, written into `out`.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero.

**Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### haar_unitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d*d` complex numbers.

**Result:** A unitary table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed.

**Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

## Channel forms

### choi_from_kraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The Choi matrix, written into `out`, row-major. It is not divided by `d`.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

**Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### superoperator_from_kraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The table, written into `out`, row-major. It works on a state that is stored column by column.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

**Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### ptm_from_kraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Inputs:** `n_qubits`: the number of qubits, from 1 to 3. `kraus`: the operators, each `2^n` by `2^n` finite complex numbers. `out`: room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. `work`: work space of `3*d*d` entries.

**Result:** The real table, written into `out`, row-major.

**It fails when:** `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short.

**Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### kraus_from_choi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `choi`: the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. `out`: room for `d` to the fourth power entries. `work`: work space of twice that size.

**Result:** The number of operators, and the operators in `out`. The operators are not unique.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

**Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### superoperator_from_choi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

**Result:** The superoperator, written into `out`.

**It fails when:** `d` is not valid, `choi` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It copies each entry to a new place by a fixed rule.

### choi_from_superoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Inputs:** `d`: the dimension, from 1 to 8. `superop`: `d` to the fourth power finite complex numbers. `out`: room for the same number of entries.

**Result:** The Choi matrix, written into `out`.

**It fails when:** `d` is not valid, `superop` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It copies each entry to a new place by a fixed rule.

### trace_preserving_defect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

**Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### unital_defect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

**Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### stinespring_from_kraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Inputs:** `d`: the dimension. `kraus`: the operators, each `d*d` finite complex numbers. `out`: room for one entry for each entry of `kraus`.

**Result:** The number of operators, and the tall table in `out`.

**It fails when:** `d` is not valid, `kraus` is empty, incomplete or not finite, or `out` is too short.

**Method:** It places the operators one above the other in a fixed order.

### kraus_from_stinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Inputs:** `d`: the dimension. `n`: the number of operators. `v`: the tall table, `n*d` by `d`, finite. `out`: room for `n*d*d` entries.

**Result:** The `n` operators, written into `out`.

**It fails when:** `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite, or `out` is too short.

**Method:** It cuts the tall table into blocks of `d` rows.

### complementary_channel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Inputs:** `d`: the dimension. `kraus`: the operators, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `n*n` entries, with `n` the number of operators. `work`: work space of `n*d*d` entries.

**Result:** The number of operators `n`, and the `n` by `n` table in `out`.

**It fails when:** an input is not valid, or `out` or `work` is too short.

**Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

## States

### density_from_ket

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Inputs:** `d`: the dimension, from 1 to 64. `ket`: exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. `out`: room for `d*d` entries.

**Result:** The density matrix, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short.

**Method:** It multiplies the ket by its own conjugate, entry by entry.

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units.

**Result:** One real number. For a normal state it is from 1 divided by `d` up to 1.

**It fails when:** `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

**Method:** It takes the trace of `rho` times `rho`.

## Release notes

For the list of changes in each release, read [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
