# Apply qubit channels and convert Kraus, Choi, and Pauli representations

Apply quantum noise with Kraus operators, or convert channels to Choi matrices, superoperators, and Pauli transfer matrices (PTMs); all entries are unitless.

```rust
use ricemath_qinfo::{Complex, QubitChannel, apply_kraus, choi_from_kraus, depolarize};
use ricemath_qinfo::{kraus_from_choi, ptm_from_kraus};
use ricemath_qinfo::{qubit_channel_kraus, superoperator_from_kraus};
let z = Complex::zero();
let rho = [Complex::real(1.0_f64), z, z, z]; // |0><0|.
let mut kraus = [z; 16];
let n = qubit_channel_kraus(QubitChannel::Depolarizing, 0.5, &mut kraus).unwrap();
let mut out = [z; 4];
let mut work = [z; 32];
apply_kraus(2, &kraus[..4 * n], &rho, &mut out, &mut work).unwrap();
let mut direct = [z; 4];
depolarize(2, 0.5, &rho, &mut direct).unwrap();
let bound = 32.0 * f64::EPSILON;
assert!(out.iter().zip(direct).all(|(a, b)| (*a - b).abs() <= bound));
let mut choi = [z; 16];
choi_from_kraus(2, &kraus[..4 * n], &mut choi).unwrap();
let mut superoperator = [z; 16];
superoperator_from_kraus(2, &kraus[..4 * n], &mut superoperator).unwrap();
let mut ptm = [0.0; 16];
ptm_from_kraus(1, &kraus[..4 * n], &mut ptm, &mut work).unwrap();
let mut recovered = [z; 16];
let count = kraus_from_choi(2, &choi, &mut recovered, &mut work).unwrap();
println!("output={out:?}, PTM={ptm:?}, recovered Kraus count={count}");
```

## Inputs

| Name | Unit | Valid range or storage | Outside it |
|---|---|---|---|
| `channel`, `p` | none; unitless | BitFlip, PhaseFlip, BitPhaseFlip, Depolarizing, AmplitudeDamping, PhaseDamping; finite `0 <= p <= 1` | `InvalidInput` for bad `p` |
| `d`, `n_qubits` | unitless | Action: `1..=64`; Choi/superoperator: `d*d <= 64`; PTM: 1 to 3 qubits, `d = 2^n_qubits` | `InvalidInput` |
| `kraus`, `rho`, `choi` | unitless | Nonempty finite row-major `d*d` blocks; exactly `d*d` finite state entries; exactly `d^4` finite Hermitian PSD Choi entries | `InvalidInput` |
| `out` | unitless | Qubit Kraus: 16 complex entries; action: `d*d`; conversions/recovery: `d^4` (real for PTM) | `InvalidInput` if short |
| `work` | scratch | Action: `d*d`; PTM: `3*d*d`; Kraus recovery: `2*d^4` complex entries; none for other calls | `InvalidInput` if short |

## Errors

Correct the named argument for `Error::InvalidInput { name, reason }` or propagate with `?`. Choi recovery rejects eigenvalues below `-c`, where `c = 8*d*d*epsilon*max(abs(lambda))`; `Error::NoValue` means eigen nonconvergence.

## Accuracy

[Report](../validation-report.json): largest measured errors in `epsilon × scale` units:

| Function | f64 | f32 | Largest fixture k (both) |
|---|---:|---:|---:|
| `qubit_channel_kraus` | 0.000 | 0.354 | 32.000 |
| `apply_kraus` | 0.810 | 0.711 | 32.000 |
| `depolarize` | 0.132 | 0.154 | 32.000 |
| `choi_from_kraus` | 0.333 | 0.541 | 32.000 |
| `superoperator_from_kraus` | 0.000 | 0.469 | 32.000 |
| `ptm_from_kraus` | 0.794 | 0.450 | 32.000 |
| `kraus_from_choi` | 0.789 | 0.789 | 32.000 |

Each fixture has its own bound `k × epsilon × scale`; scale follows [PLAN C9](../../PLAN.md#design-points). Measurements are not global guarantees; rounded zero does not imply exactness. Qubit Kraus fixtures use route S instead of X.

## Pitfalls

Use only the returned number of Kraus blocks. Recovery discards eigenvalues at most `c`; zero Choi returns no operators. Kraus sets are not unique.
Depolarizing means `(1-p)rho + p Tr(rho)I/d`, not probability `p` for each Pauli error. Trace and Kraus completeness are unchecked.
Choi uses the input factor first and is unnormalized (trace `d` for a trace-preserving channel). Superoperators act on column-stacked matrices.
PTMs use `R_ab = Re Tr(P_a E(P_b))/d`, with base-4 I/X/Y/Z order, first qubit most significant. The larger `f32` cutoff can reduce recovered rank.

## Related

[Compute Pauli expectations](bloch-vectors-and-pauli-expectations.md) or [compare channel outputs](fidelity-trace-distance-and-bures-distance.md). See the [channel spec](../../spec/channel.yaml), [representation spec](../../spec/represent.yaml), or [guide index](index.md).
