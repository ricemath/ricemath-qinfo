# Compute density matrices, purity, and Hermitian eigenvalues

Compute a density matrix from a ket, its unitless purity, and its spectrum with the cyclic complex Jacobi method.
Use `hermitian_eigen` for eigenvectors and `psd_sqrt` for a positive semidefinite (PSD) square root.

## Compute a pure qubit and its spectrum

```rust
use ricemath_qinfo::{Complex, density_from_ket, hermitian_eigen, psd_sqrt, purity};
let ket = [Complex::real(1.0_f64), Complex::zero()]; // Unitless |0>.
let mut rho = [Complex::zero(); 4];
density_from_ket(2, &ket, &mut rho).unwrap();
let p = purity(2, &rho).unwrap();
let mut values = [0.0; 2];
let mut vectors = [Complex::zero(); 4];
let mut work = [Complex::zero(); 8];
hermitian_eigen(2, &rho, &mut values, &mut vectors, &mut work).unwrap();
let mut root = [Complex::zero(); 4];
psd_sqrt(2, &rho, &mut root, &mut work).unwrap();
println!("rho={rho:?}, purity={p}, eigenvalues={values:?}, sqrt={root:?}");
assert_eq!(p.to_bits(), 1.0_f64.to_bits());
let expected = [0.0_f64.to_bits(), 1.0_f64.to_bits()];
assert_eq!(values.map(f64::to_bits), expected);
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `d` | unitless | `1..=64` | `InvalidInput` |
| `ket` | unitless | Exactly `d` finite entries; caller normalizes | Nonfinite or wrong length: `InvalidInput` |
| `rho` / `a` | unitless state / operator units | Exactly `d*d` finite Hermitian entries; `psd_sqrt` requires PSD | `InvalidInput` |
| `out`, `vectors`, `values` | output units | At least `d*d`, `d*d`, `d` entries respectively | `InvalidInput` |
| `work` | scratch | At least `d*d` complex entries for eigen routines; `2*d*d` for `psd_sqrt` | `InvalidInput` |

`density_from_ket` writes `ket * ket†`; `purity` computes `Tr(rho²)`.
Eigenvalues have the input matrix's units; eigenvectors are unitless and stored in columns.
The square root has the square root of the matrix's units. Outputs are row-major.

## Errors

Handle `Error::InvalidInput { name, reason }` by correcting the named argument, including buffer lengths.
`Error::NoValue` means the Jacobi iteration did not converge within 64 sweeps; propagate the error.
The examples unwrap known valid inputs; applications can propagate errors with `?`.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k (both) |
|---|---:|---:|---:|
| `density_from_ket` | 0.000 | 0.346 | 32.000 |
| `purity` | 0.250 | 0.276 | 32.000 |
| `hermitian_eigenvalues` | 1.509 | 1.981 | 32.000 |
| `hermitian_eigen` | 1.101 | 0.849 | 32.000 |
| `psd_sqrt` | 3.000 | 2.626 | 32.000 |

Each fixture has its own bound `k × epsilon × scale`; these measurements are not global guarantees. Scale follows [PLAN C9](../../PLAN.md#design-points); rounded zero does not imply exactness.

## Pitfalls

Ket normalization and unit trace are unchecked. A finite Hermitian matrix can have unphysical purity.
Eigenvalues are ascending; eigenvector phases and bases within degenerate eigenspaces are not fixed.
Hermitian checks use `64*epsilon*m`, then read the lower triangle and real diagonal.
For PSD square roots, eigenvalues within `±8*d*epsilon*max(abs(lambda))` count as zero.
This cutoff is larger for `f32`; small positive eigenvalues can disappear. Values below the negative cutoff are invalid.

## Related

[Reduce composite states](kronecker-products-and-partial-traces.md), [compute entropy](shannon-von-neumann-renyi-relative-entropy.md), or [compare states](fidelity-trace-distance-and-bures-distance.md). See the [state spec](../../spec/state.yaml) and [eigen spec](../../spec/eigen.yaml) for formulas and citations.
