# Convert Bloch vectors and compute Pauli expectations

Compute a qubit's Cartesian Bloch vector, reconstruct its density matrix, or compute a Pauli-string expectation value; all are unitless.

```rust
use ricemath_qinfo::{Complex, Pauli, bloch_vector, density_from_bloch, pauli_expectation};
let r = [0.0_f64, 1.0, 0.0]; // The +Y qubit state, not spherical angles.
let mut rho = [Complex::zero(); 4];
density_from_bloch(r, &mut rho).unwrap();
let recovered = bloch_vector(&rho).unwrap();
let y = pauli_expectation(&[Pauli::Y], &rho).unwrap();
assert_eq!(recovered.map(f64::to_bits), r.map(f64::to_bits));
assert_eq!(y.to_bits(), 1.0_f64.to_bits());
println!("rho={rho:?}, Bloch vector={recovered:?}, Y expectation={y}");
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `r` | unitless | Three finite Cartesian coordinates `[x, y, z]` | `InvalidInput` |
| `rho` | unitless state | Exactly 4 finite Hermitian entries for `bloch_vector`; `d*d` for a Pauli string | `InvalidInput` |
| `paulis` | none | 1 to 6 entries from `Pauli::{I, X, Y, Z}`; `d = 2^len` | `InvalidInput` for invalid length |
| `out` | unitless state | At least 4 complex entries for `density_from_bloch` | `InvalidInput` |

Matrices are row-major. No work slice is needed.
The convention is `rho = (I + xX + yY + zZ)/2`; `y = 2 Im(rho_10)`.
`pauli_expectation` computes `Tr(P rho)`; the first Pauli acts on the most significant qubit.

## Errors

`Error::InvalidInput { name, reason }` identifies invalid entries, Hermiticity, or slice lengths.
Correct the named argument or propagate with `?`. There are no convergence errors.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k (both) |
|---|---:|---:|---:|
| `bloch_vector` | 0.000 | 0.000 | 32.000 |
| `density_from_bloch` | 0.000 | 0.250 | 32.000 |
| `pauli_expectation` | 0.000 | 0.125 | 32.000 |

Each fixture has its own bound `k × epsilon × scale`; scale follows [PLAN C9](../../PLAN.md#design-points).
Measurements are not global guarantees; rounded zero does not imply exactness.

## Pitfalls

Bloch coordinates are not angles. The radius is unchecked: a vector outside the unit ball gives a nonphysical matrix.
Unit trace and positivity are unchecked; `bloch_vector` and Pauli expectations do not normalize their input.
An all-identity Pauli string returns the trace. Use the same float type throughout; `f32` has larger rounding errors.

## Related

[Build states from kets](density-matrices-and-hermitian-eigenvalues.md) or [map Pauli components through a channel](qubit-channels-and-kraus-choi-representations.md).
See the [Bloch spec](../../spec/bloch.yaml) for formulas and citations, or the [guide index](index.md).
