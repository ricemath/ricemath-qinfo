# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X values: `scipy.linalg.sqrtm`, `scipy.linalg.logm` |
| Nielsen, M. A. and Chuang, I. L., Quantum Computation and Quantum Information | as published | book (cite) | text | the definitions; not read for the seed (`read: none`) |
| Watrous, J., The Theory of Quantum Information | as published | book, free online (cite) | text | channel representations, entropies; not read for the seed (`read: none`) |
| Peres (1996), Vidal and Werner (2002), Uhlmann (1976), Wootters (1998), Mezzadri (2007) | as published | papers (cite) | text | partial transpose, negativity, fidelity, concurrence, Haar sampling; not read for the seed (`read: none`) |
| Golub, G. H. and Van Loan, C. F., Matrix Computations | as published | book (cite) | text | the Jacobi method; not read for the seed (`read: none`) |
| toqito | not installed | MIT | documentation | named by the plan as a reference; not installed, not read, not called |
<!-- parts -->

The Rust code is written new from the mathematical definitions. The method details (the scaling by a
power of two before the Jacobi sweeps, the complex rotation, the stop rule, the eigenvalue cutoff
`8 d eps max |lambda|`, the forms through Hermitian eigen decompositions only) were written in the seed
session and checked against the oracle and the float mirror.

The packages mpmath, numpy and scipy were called for values in the oracle environment
(`ricemath-oracles`). Their source was not read to write the Rust code or the mirror.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL, LAPACK
translations under GPL and any other GPL or LGPL code. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, of toqito, of Qiskit or of QuTiP while writing this repository. Nothing was
downloaded.

## Citations

Each row is a citation in a spec file. `read: none` means that no source text was read and that no
locator was written (`locator: missing`).

| Source | Used for | Read |
|---|---|---|
| Nielsen and Chuang, *Quantum Computation and Quantum Information* | state and quantum-information definitions | none |
| Watrous, *The Theory of Quantum Information* | entropies and channel representations | none |
| Golub and Van Loan, *Matrix Computations* | Jacobi eigen decomposition | none |
| Peres (1996), *Separability criterion for density matrices* | partial transpose | none |
| Vidal and Werner (2002), *Computable measure of entanglement* | negativity | none |
| Uhlmann (1976), *The transition probability in the state space of a \*-algebra* | fidelity | none |
| Wootters (1998), *Entanglement of formation of an arbitrary state of two qubits* | concurrence | none |
| Mezzadri (2007), *How to generate random matrices from the classical compact groups* | Haar sampling | none |
| mpmath 1.4.1 (BSD-3-Clause) | generator routes O and S (documentation only) | none |
| numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause) | route X values; called for values, source not read | none |
| toqito (MIT) | named as a reference; not installed, not read, not called | none |
