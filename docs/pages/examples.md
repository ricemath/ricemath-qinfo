# Worked examples

These examples show how common quantum information tasks map to library functions.

## Check whether a qubit is pure

A qubit is in the state `|0⟩` with probability 1. The density matrix has no physical unit.

```rust
use ricemath_qinfo::{Complex, density_from_ket, purity};
let ket = [Complex::real(1.0_f64), Complex::zero()];
let mut rho = [Complex::zero(); 4];
density_from_ket(2, &ket, &mut rho).unwrap();
let p = purity(2, &rho).unwrap();
println!("{p}");
```

```python
import ricemath_qinfo as q
ket = [1.0 + 0.0j, 0.0 + 0.0j]
rho = q.density_from_ket(2, ket)
print(q.purity(2, rho))
```

Printed result:

```text
1
```

A purity of 1 means the qubit is in a pure state.

## Measure uncertainty in a balanced qubit

The two basis states each have probability 0.5. Shannon entropy is measured in bits.

```rust
use ricemath_qinfo::shannon_entropy;
let h = shannon_entropy(&[0.5_f64, 0.5]).unwrap();
println!("{h}");
```

```python
import ricemath_qinfo as q
print(q.shannon_entropy([0.5, 0.5]))
```

Printed result:

```text
1
```

One bit means the two outcomes are equally uncertain.

## Compare two possible qubit states

The first state is `|0⟩`; the second is `|1⟩`. Trace distance is unitless.

```rust
use ricemath_qinfo::{Complex, trace_distance};
let zero = [Complex::real(1.0_f64), Complex::zero(), Complex::zero(), Complex::zero()];
let one = [Complex::zero(), Complex::zero(), Complex::zero(), Complex::real(1.0)];
let d = trace_distance(2, &zero, &one).unwrap();
println!("{d}");
```

```python
import ricemath_qinfo as q
zero = [1.0 + 0.0j, 0.0j, 0.0j, 0.0j]
one = [0.0j, 0.0j, 0.0j, 1.0 + 0.0j]
print(q.trace_distance(2, zero, one))
```

Printed result:

```text
1
```

A distance of 1 means these states can be distinguished perfectly.
