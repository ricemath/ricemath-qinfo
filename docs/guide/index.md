# Quantum information how-to guides

Choose a Rust quantum information function for density matrices, entanglement, entropy in bits, state distances, quantum channels, or Haar random sampling.

## What you can compute

These pages follow the task order in the [README](../../README.md#what-you-can-compute).
Each page includes a runnable public-API example, input units and ranges, errors, measured fixture accuracy, and pitfalls.

- [Compute density matrices, purity, and Hermitian eigenvalues](density-matrices-and-hermitian-eigenvalues.md): Build a state from a ket, measure purity, or compute a spectrum and PSD square root.
- [Compute Kronecker products and partial traces](kronecker-products-and-partial-traces.md): Combine two systems or retain one subsystem's reduced density matrix.
- [Compute partial transposes, negativity, and concurrence](partial-transpose-negativity-and-concurrence.md): Measure bipartite entanglement with partial transpose or two-qubit concurrence and entanglement of formation.
- [Compute Shannon, von Neumann, Rényi, and relative entropy](shannon-von-neumann-renyi-relative-entropy.md): Compute classical and quantum information quantities in bits.
- [Compare states with fidelity, trace distance, and Bures distance](fidelity-trace-distance-and-bures-distance.md): Compare density matrices using squared Uhlmann fidelity or a state distance.
- [Convert Bloch vectors and compute Pauli expectations](bloch-vectors-and-pauli-expectations.md): Convert Cartesian qubit coordinates and evaluate Pauli strings.
- [Apply qubit channels and convert Kraus, Choi, and Pauli representations](qubit-channels-and-kraus-choi-representations.md): Apply noise or change a channel's matrix representation.
- [Sample Haar random states and unitaries](haar-random-states-and-unitaries.md): Normalize caller-supplied normal samples into a state or orthonormal basis.

## Which function do I need?

| Question or search synonym | Public functions | Guide |
|---|---|---|
| How do I turn a ket or state vector into a density operator, or measure mixedness? | `density_from_ket`, `purity` | [Density matrices and purity](density-matrices-and-hermitian-eigenvalues.md) |
| How do I find a Hermitian spectrum, eigenvectors, or a positive semidefinite square root? | `hermitian_eigenvalues`, `hermitian_eigen`, `psd_sqrt` | [Jacobi eigen decomposition](density-matrices-and-hermitian-eigenvalues.md) |
| How do I form a tensor product or trace out an environment to get a reduced state? | `kron`, `partial_trace` | [Composite systems](kronecker-products-and-partial-traces.md) |
| How do I compute the Peres partial transpose, Vidal–Werner negativity, or logarithmic negativity? | `partial_transpose`, `negativity`, `log_negativity` | [Bipartite entanglement](partial-transpose-negativity-and-concurrence.md) |
| How do I compute Wootters concurrence or entanglement of formation for two qubits? | `concurrence`, `entanglement_of_formation` | [Two-qubit entanglement](partial-transpose-negativity-and-concurrence.md) |
| How much classical or quantum uncertainty is there, in bits? How do I compare supports? | `shannon_entropy`, `von_neumann_entropy`, `renyi_entropy`, `relative_entropy` | [Shannon, von Neumann, Rényi, and quantum relative entropy](shannon-von-neumann-renyi-relative-entropy.md) |
| How similar are two states? Do I need squared Uhlmann fidelity, trace norm distance, or Bures distance? | `fidelity`, `trace_distance`, `bures_distance` | [State comparison](fidelity-trace-distance-and-bures-distance.md) |
| How do I convert a qubit to Bloch sphere coordinates or measure a Pauli observable? | `bloch_vector`, `density_from_bloch`, `pauli_expectation` | [Bloch vectors and Pauli strings](bloch-vectors-and-pauli-expectations.md) |
| How do I apply bit flip, phase flip, damping, or depolarizing white noise? | `qubit_channel_kraus`, `apply_kraus`, `depolarize` | [Quantum channels](qubit-channels-and-kraus-choi-representations.md) |
| How do I convert Kraus operators to a Choi matrix, Liouville superoperator, or Pauli transfer matrix (PTM), or recover Kraus operators? | `choi_from_kraus`, `superoperator_from_kraus`, `ptm_from_kraus`, `kraus_from_choi` | [Channel representations](qubit-channels-and-kraus-choi-representations.md) |
| How do I sample a random pure state or unitary with Haar measure and the Mezzadri QR convention? | `haar_state`, `haar_unitary` | [Haar sampling](haar-random-states-and-unitaries.md) |

All README task groups have pages. For per-function fixture measurements, see the [validation report](../validation-report.json).
