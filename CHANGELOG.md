# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Complex`, `Error` with the input checks, and
  the types `Subsystem`, `Pauli`, `QubitChannel` and the constant `MAX_DIM`.
- `eigen`: the Hermitian eigenvalues and eigenvectors (cyclic complex Jacobi method) and the square root
  of a positive semidefinite matrix; `state`: the density matrix of a ket and the purity. Unit tests and
  the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 26 functions; fixtures for all 31 functions with an mpmath
  oracle, an independent mpmath route and numpy and scipy values; fixture, spec and lint checks in the
  gate.
