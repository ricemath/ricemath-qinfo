# Compute Kronecker products and partial traces

Compute a Kronecker product (tensor product) with `kron`, or a reduced density matrix with `partial_trace`; density matrices are unitless.
Choose the subsystem to keep when reducing a bipartite state.

## Combine two qubits and keep the first

```rust
use ricemath_qinfo::{Complex, Subsystem, kron, partial_trace};
let zero = Complex::zero();
let a = [Complex::real(1.0_f64), zero, zero, zero]; // Unitless |0><0|.
let b = [Complex::real(0.5), zero, zero, Complex::real(0.5)]; // I/2.
let mut joint = [zero; 16];
kron(2, &a, 2, &b, &mut joint).unwrap();
let mut reduced = [zero; 4];
partial_trace(2, 2, Subsystem::A, &joint, &mut reduced).unwrap();
println!("joint={joint:?}, reduced A={reduced:?}");
for (actual, expected) in reduced.iter().zip(a) {
    assert_eq!(actual.re.to_bits(), expected.re.to_bits());
    assert!(actual.im.abs() <= f64::EPSILON);
}
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `da`, `db` | unitless | Positive; `n = da*db <= 64` | `InvalidInput` |
| `a`, `b` | operator units, or unitless states | Exactly `da*da`, `db*db` finite entries | `InvalidInput` |
| `rho` | operator units, or unitless state | Exactly `n*n` finite entries | `InvalidInput` |
| `keep` | none | `Subsystem::A` or `Subsystem::B` | Enum selects retained factor |
| `out` | output units | At least `n*n` for `kron`; `da*da` keeping A, `db*db` keeping B | `InvalidInput` |

Matrices are row-major. The basis index is `i*db + k`: subsystem A is most significant.
The Kronecker product has the product of input units; a partial trace keeps the input units.
Neither function needs a work slice or requires Hermitian input.

## Errors

`Error::InvalidInput { name, reason }` identifies a bad dimension, nonfinite input, wrong input length, or short output.
Correct the named argument before retrying; applications can propagate errors with `?`.
These operations do not use an iterative solver and do not return convergence errors.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k (both) |
|---|---:|---:|---:|
| `kron` | 0.000 | 0.252 | 32.000 |
| `partial_trace` | 0.000 | 0.250 | 32.000 |

Each fixture has its own bound `k × epsilon × scale`; these measurements are not global guarantees.
Scale follows [PLAN C9](../../PLAN.md#design-points); rounded zero does not imply exactness.

## Pitfalls

`keep` names what remains, not what is traced out. Keeping A traces B.
No normalization is performed: `Tr_B(a ⊗ b) = Tr(b)*a`, so recovering `a` requires `Tr(b) = 1`.
Only two subsystems are accepted; group factors explicitly for larger systems.
All slices in a call use the same `f32` or `f64` type. `f32` sums round with its larger epsilon.
Unused output tails stay unchanged; allocate for the retained dimension, not the removed one.

## Related

[Build density matrices](density-matrices-and-hermitian-eigenvalues.md), [measure entanglement](partial-transpose-negativity-and-concurrence.md), or [compute reduced-state entropy](shannon-von-neumann-renyi-relative-entropy.md).
See the [composite spec](../../spec/composite.yaml) for formulas and citations.
