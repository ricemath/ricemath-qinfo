# Compute Shannon, von Neumann, Rényi, and relative entropy

Compute classical Shannon entropy, quantum von Neumann entropy, Rényi entropy, and quantum relative entropy in bits with base-2 logarithms.
Use `shannon_entropy` for probability weights; the other functions take density matrices.

## Compute entropies of a maximally mixed qubit

```rust
use ricemath_qinfo::{Complex, relative_entropy, renyi_entropy};
use ricemath_qinfo::{shannon_entropy, von_neumann_entropy};
let weights = [0.5_f64, 0.5]; // Unitless probabilities.
let z = Complex::zero();
let h = Complex::real(0.5);
let rho = [h, z, z, h]; // Unitless I/2, row-major.
let mut work = [z; 12];
let classical = shannon_entropy(&weights).unwrap();
let quantum = von_neumann_entropy(2, &rho, &mut work).unwrap();
let renyi = renyi_entropy(2, 2.0, &rho, &mut work).unwrap();
let relative = relative_entropy(2, &rho, &rho, &mut work).unwrap();
println!("Shannon={classical}, von Neumann={quantum}, Renyi={renyi}, relative={relative} bits");
for (actual, expected) in [(classical, 1.0), (quantum, 1.0), (renyi, 1.0), (relative, 0.0)] {
assert!((actual - expected).abs() <= 32.0 * f64::EPSILON);
}
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `p` | unitless | Nonempty finite nonnegative weights; caller ensures sum is 1 | `InvalidInput` for empty, negative, nonfinite |
| `d` | unitless | `1..=64` | `InvalidInput` |
| `alpha` | unitless | Finite, greater than 0; exactly 1 uses von Neumann entropy | `InvalidInput` |
| `rho`, `sigma` | unitless states | Exactly `d*d` finite Hermitian entries, PSD within cutoff | `InvalidInput` |
| `work` | scratch | At least `d*d` complex entries; `3*d*d` for relative entropy | `InvalidInput` |

All matrices are row-major. All results are in bits, not natural-log units (nats).

## Errors

Correct the named argument for `Error::InvalidInput { name, reason }`; allocate sufficient work storage.
`Error::NoValue` means eigen nonconvergence or relative entropy outside `sigma`'s support.
For support failure the mathematical relative entropy is infinite; handle that case explicitly or propagate `?`.
The function returns an error rather than a floating-point infinity.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k, f64 / f32 |
|---|---:|---:|---:|
| `shannon_entropy` | 0.000 | 0.098 | 32.000 / 32.000 |
| `von_neumann_entropy` | 0.869 | 0.537 | 32.000 / 32.000 |
| `renyi_entropy` | 3.095 | 1.153 | 32.000 / 32.000 |
| `relative_entropy` | 9.000 | 6.250 | 128.000 / 64.000 |

Each fixture has its own bound `k × epsilon × scale`; these measurements are not global guarantees.
Scale follows [PLAN C9](../../PLAN.md#design-points); rounded zero does not imply exactness.

## Pitfalls

Weight sums and state traces are unchecked; normalize before interpreting an entropy.
Zero weights contribute zero. Eigenvalues within `±8*d*epsilon*max(abs(lambda))` count as zero;
values below the negative cutoff are invalid. With `f32`, this can change the effective support.
Rényi orders from 0.25 to 10 and exactly 1 are covered by fixtures; orders near 1 other than exactly 1 are not measured.
Relative entropy is ordered: `relative_entropy(rho, sigma)` depends on which state is second.

## Related

[Build states and inspect spectra](density-matrices-and-hermitian-eigenvalues.md), [reduce states](kronecker-products-and-partial-traces.md), or [compare state distances](fidelity-trace-distance-and-bures-distance.md).
See the [entropy spec](../../spec/entropy.yaml) for formulas and citations.
