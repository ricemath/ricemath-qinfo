# Compute Kronecker products and partial traces

Compute a Kronecker product (tensor product) with `kron`, or a reduced density matrix with `partial_trace`; density matrices are unitless.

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
assert_eq!(reduced.map(|v| v.re.to_bits()), a.map(|v| v.re.to_bits()));
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `da`, `db` | unitless | Positive; `n = da*db <= 64` | `InvalidInput` |
| `a`, `b` | operator units, or unitless states | Exactly `da*da`, `db*db` finite entries | `InvalidInput` |
| `rho` | operator units, or unitless state | Exactly `n*n` finite entries | `InvalidInput` |
| `keep` | none | `Subsystem::A` or `Subsystem::B` | Enum selects retained factor |
| `out` | output units | At least `n*n` for `kron`; `da*da` keeping A, `db*db` keeping B | `InvalidInput` |

Matrices are row-major; index `i*db + k` puts A first. No work slice or Hermitian check is needed.
Kronecker products multiply input units; partial traces retain input units.

## Errors

`Error::InvalidInput { name, reason }` identifies bad dimensions, entries, or buffer lengths.
Correct the named argument or propagate with `?`. There are no convergence errors.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k (both) |
|---|---:|---:|---:|
| `kron` | 0.000 | 0.252 | 32.000 |
| `partial_trace` | 0.000 | 0.250 | 32.000 |

Fixture bounds are `k × epsilon × scale`, with scale from [PLAN C9](../../PLAN.md#design-points); measurements are not global guarantees or exact zeros.

## Pitfalls

`keep` names what remains: keeping A traces B. Allocate for the retained dimension.
No normalization is performed: `Tr_B(a ⊗ b) = Tr(b)*a`. Group factors explicitly for more than two subsystems.
All slices use the same float type; `f32` sums round with its larger epsilon.

## Related

[Build density matrices](density-matrices-and-hermitian-eigenvalues.md), [measure entanglement](partial-transpose-negativity-and-concurrence.md), or [compute reduced-state entropy](shannon-von-neumann-renyi-relative-entropy.md).
See the [composite spec](../../spec/composite.yaml) for formulas and citations.
