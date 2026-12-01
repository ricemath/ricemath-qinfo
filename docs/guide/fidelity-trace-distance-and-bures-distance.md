# Compare states with fidelity, trace distance, and Bures distance

Compute squared Uhlmann fidelity, trace distance, and Bures distance between density matrices; all three quantities are unitless.
Use `fidelity` for overlap and `trace_distance` or `bures_distance` for distance.

## Compare orthogonal pure qubit states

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
assert!(f.abs() <= f64::EPSILON);
assert!((t - 1.0).abs() <= f64::EPSILON);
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

Correct the named argument for `Error::InvalidInput { name, reason }`, including insufficient work space.
Fidelity/Bures reject a negative eigenvalue below cutoff in `rho`, or in `sqrt(rho)*sigma*sqrt(rho)` (named `sigma`).
This does not certify positivity of `sigma` outside `rho`'s support; callers must supply physical states.
`Error::NoValue` means eigen nonconvergence; propagate the error with `?`.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k, f64 / f32 |
|---|---:|---:|---:|
| `fidelity` | 8.500 | 4.119 | 64.000 / 32.000 |
| `trace_distance` | 0.427 | 0.293 | 32.000 / 32.000 |
| `bures_distance` | 498203.962 | 7.771 | 4194304.000 / 64.000 |

Each fixture has its own bound `k × epsilon × scale`; these measurements are not global guarantees.
Scale follows [PLAN C9](../../PLAN.md#design-points). Bures distance loses digits for nearly equal states.

## Pitfalls

Fidelity is squared: do not confuse `F` with `sqrt(F)`. For normalized states `F` is in `[0, 1]`.
Trace normalization is unchecked; trace distance accepts Hermitian matrices without testing PSD.
Bures distance subtracts nearly equal quantities near identical states; trace distance is better conditioned there.
PSD calculations discard eigenvalues within `±8*d*epsilon*max(abs(lambda))`; `f32` has a larger cutoff.
Choose `f64` when small spectral components matter, and inspect the fixture limits before relying on near-zero distances.

## Related

[Build density matrices](density-matrices-and-hermitian-eigenvalues.md) or [compute quantum relative entropy](shannon-von-neumann-renyi-relative-entropy.md).
See the [distance spec](../../spec/distance.yaml) for formulas and the Uhlmann citation.
