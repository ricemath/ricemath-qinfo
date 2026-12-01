# Sample Haar random states and unitaries

Sample Haar random pure states or unitary matrices from independent standard normal samples using normalization or Mezzadri's QR convention; inputs and outputs are unitless.

```rust
use ricemath_qinfo::{Complex, density_from_ket, haar_state, haar_unitary};
// Fixed samples demonstrate storage, not a source of randomness.
let state_samples = [1.0_f64, 0.0, 0.0, 1.0];
let mut ket = [Complex::zero(); 2];
haar_state(2, &state_samples, &mut ket).unwrap();
let mut rho = [Complex::zero(); 4];
density_from_ket(2, &ket, &mut rho).unwrap();
let matrix_samples = [1.0_f64, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
let mut unitary = [Complex::zero(); 4];
haar_unitary(2, &matrix_samples, &mut unitary).unwrap();
let norm_squared: f64 = ket.iter().map(|z| z.norm_sqr()).sum();
assert!((norm_squared - 1.0).abs() <= 32.0 * f64::EPSILON);
println!("ket={ket:?}, density={rho:?}, unitary={unitary:?}");
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `d` | unitless | `1..=64` | `InvalidInput` |
| `normals` | unitless | Exactly `2*d` finite real samples for a state; `2*d*d` for a unitary | `InvalidInput` |
| `out` | unitless | At least `d` complex entries for a state; `d*d` for a unitary | `InvalidInput` |

Each complex sample is `normals[2*k] + i*normals[2*k+1]`.
Unitary input and output matrices are row-major. No caller work slice is needed.
Supply independent normal samples with mean 0 and variance 1 for Haar randomness; the crate has no random number generator.

## Errors

`Error::InvalidInput { name, reason }` identifies bad dimensions, sample counts, nonfinite values, or short output slices.
`Error::NoValue` means zero state norm or a unitary column with zero norm after projection.
Correct invalid arguments; for degenerate random samples, obtain fresh samples or propagate with `?`.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k (both) |
|---|---:|---:|---:|
| `haar_state` | 0.500 | 0.324 | 32.000 |
| `haar_unitary` | 1.000 | 0.818 | 32.000 |

Each fixture has its own bound `k × epsilon × scale`; scale follows [PLAN C9](../../PLAN.md#design-points).
Measurements are not global accuracy or statistical randomness guarantees.

## Pitfalls

Uniform samples do not give Haar randomness. Fixed samples above make a reproducible example, not a random ensemble.
`haar_state` normalizes a complex vector; `haar_unitary` uses two-pass modified Gram-Schmidt with positive diagonal R in `Z = QR`.
Do not supply all-zero state samples or dependent matrix columns. Normalization and orthogonality are subject to rounding; `f32` has larger epsilon.

## Related

[Build density matrices and measure purity](density-matrices-and-hermitian-eigenvalues.md) or [compare sampled states](fidelity-trace-distance-and-bures-distance.md).
See the [Haar spec](../../spec/haar.yaml) for the Mezzadri citation, or the [guide index](index.md).
