# Compute partial transposes, negativity, and concurrence

Compute the Peres partial transpose, Vidal–Werner negativity (unitless), logarithmic negativity (bits), and Wootters two-qubit concurrence (unitless) to study entanglement.
`entanglement_of_formation` converts two-qubit concurrence to an entanglement value in bits.

## Measure a Bell state's entanglement

```rust
use ricemath_qinfo::{Complex, Subsystem, concurrence, entanglement_of_formation};
use ricemath_qinfo::{log_negativity, negativity, partial_transpose};
let z = Complex::zero();
let h = Complex::real(0.5_f64);
let rho = [h, z, z, h, z, z, z, z, z, z, z, z, h, z, z, h]; // Unitless Bell state.
let mut pt = [z; 16];
partial_transpose(2, 2, Subsystem::B, &rho, &mut pt).unwrap();
let mut work = [z; 64];
let n = negativity(2, 2, &rho, &mut work).unwrap();
let log_n = log_negativity(2, 2, &rho, &mut work).unwrap();
let c = concurrence(&rho, &mut work).unwrap();
let e = entanglement_of_formation(&rho, &mut work).unwrap();
println!("partial transpose={pt:?}, N={n}, log N={log_n} bits, C={c}, E={e} bits");
for (actual, expected) in [(n, 0.5), (log_n, 1.0), (c, 1.0), (e, 1.0)] {
    assert!((actual - expected).abs() <= 32.0 * f64::EPSILON);
}
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `da`, `db` | unitless | Positive; `n = da*db <= 64` | `InvalidInput` |
| `rho` | unitless state | Exactly `n*n` finite entries; Hermitian for negativities; PSD with 16 entries for concurrence/formation | `InvalidInput` |
| `which` | none | `Subsystem::A` or `Subsystem::B`; factor to transpose | Enum selects factor |
| `out` | same as `rho` | At least `n*n` complex entries for partial transpose | `InvalidInput` |
| `work` | scratch | At least `2*n*n` complex entries for negativities; 64 for concurrence/formation | `InvalidInput` |

Matrices are row-major; basis index `i*db + k` puts A first. Partial transpose accepts non-Hermitian matrices too.

## Errors

Correct the named argument for `Error::InvalidInput { name, reason }`, including short buffers.
`Error::NoValue` means eigen nonconvergence, or zero partial-transpose trace norm for logarithmic negativity.
Propagate these errors with `?`; the zero matrix has no finite logarithmic negativity here.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k (both) |
|---|---:|---:|---:|
| `partial_transpose` | 0.000 | 0.000 | 32.000 |
| `negativity` | 0.500 | 0.551 | 32.000 |
| `log_negativity` | 1.443 | 0.223 | 32.000 |
| `concurrence` | 3.000 | 1.000 | 32.000 |
| `entanglement_of_formation` | 3.250 | 0.831 | 32.000 |

Each fixture has its own bound `k × epsilon × scale`; these measurements are not global guarantees. Scale follows [PLAN C9](../../PLAN.md#design-points); rounded zero does not imply exactness.

## Pitfalls

Concurrence and formation accept only two qubits; negativities accept general bipartite dimensions.
Trace and positivity are unchecked for negativities. Supply a physical state before interpreting entanglement.
Negativity sums all negative eigenvalues without a cutoff, so rounding can matter near separability.
Concurrence uses the PSD cutoff `8*d*epsilon*max(abs(lambda))`; `f32` can discard smaller eigenvalues.
Logarithmic negativity is `log2` of the partial-transpose trace norm; it is measured in bits, unlike negativity.

## Related

[Reduce states](kronecker-products-and-partial-traces.md) or [compute entropy](shannon-von-neumann-renyi-relative-entropy.md).
See the [PPT spec](../../spec/ppt.yaml) and [concurrence spec](../../spec/concurrence.yaml) for formulas and citations.
