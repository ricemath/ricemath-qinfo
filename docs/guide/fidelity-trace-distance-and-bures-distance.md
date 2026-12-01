# Compare states with fidelity, trace distance, and Bures distance

Compute squared Uhlmann fidelity, trace distance, and Bures distance between density matrices; all three quantities are unitless.

```rust
use ricemath_qinfo::{Complex, bures_distance, fidelity, trace_distance};
let z = Complex::zero();
let one = Complex::real(1.0_f64);
let rho = [one, z, z, z]; // Unitless |0><0|.
let sigma = [z, z, z, one]; // Unitless |1><1|.
let mut work = [z; 16];
let f = fidelity(2, &rho, &sigma, &mut work).unwrap();
let t = trace_distance(2, &rho, &sigma, &mut work).unwrap();
let b = bures_distance(2, &rho, &sigma, &mut work).unwrap();
println!("squared Uhlmann fidelity={f}, trace distance={t}, Bures distance={b}");
assert!((b * b - 2.0).abs() <= 32.0 * f64::EPSILON);
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `d` | unitless | `1..=64` | `InvalidInput` |
| `rho`, `sigma` | unitless states | Exactly `d*d` finite Hermitian entries; PSD for fidelity/Bures | `InvalidInput` for bad shape, entries, Hermiticity; spectral checks below |
| `work` | scratch | At least `4*d*d` complex entries for fidelity/Bures; `2*d*d` for trace distance | `InvalidInput` |

Matrices are row-major. The fidelity is `F = (Tr sqrt(sqrt(rho)*sigma*sqrt(rho)))²`.
Trace distance is `Tr|rho-sigma|/2`; Bures distance is `sqrt(Tr(rho)+Tr(sigma)-2*sqrt(F))`.

## Errors

Correct the named argument for `Error::InvalidInput { name, reason }`; propagate eigen nonconvergence (`Error::NoValue`) with `?`.
Fidelity/Bures reject eigenvalues below cutoff in `rho` or `sqrt(rho)*sigma*sqrt(rho)` (named `sigma`).
Supply physical states: positivity of `sigma` outside `rho`'s support is not checked.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k, f64 / f32 |
|---|---:|---:|---:|
| `fidelity` | 8.500 | 4.119 | 64.000 / 32.000 |
| `trace_distance` | 0.427 | 0.293 | 32.000 / 32.000 |
| `bures_distance` | 498203.962 | 7.771 | 4194304.000 / 64.000 |

Fixture bounds are `k × epsilon × scale`, with scale from [PLAN C9](../../PLAN.md#design-points); measurements are not global guarantees.

## Pitfalls

Fidelity is squared; normalized states give `F` in `[0, 1]`. Trace normalization is unchecked; trace distance does not test PSD.
Bures distance loses digits through subtraction near identical states; inspect the measured bounds above.
PSD calculations discard eigenvalues within `±8*d*epsilon*max(abs(lambda))`; the larger `f32` cutoff can hide small components.

## Related

[Build density matrices](density-matrices-and-hermitian-eigenvalues.md) or [compute quantum relative entropy](shannon-von-neumann-renyi-relative-entropy.md).
The [distance spec](../../spec/distance.yaml) gives formulas and the Uhlmann citation.
