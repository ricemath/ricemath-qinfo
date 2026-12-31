# Worked examples

These examples show common quantum information calculations with small matrices.

## Check whether a qubit is pure

A qubit is in the state |0⟩, represented by the unitless ket `[1, 0]`. Its purity is unitless and equals 1 for a pure state.

```rust
use ricemath_qinfo::{Complex, density_from_ket, purity};
let ket = [Complex::real(1.0_f64), Complex::zero()];
let mut rho = [Complex::zero(); 4];
density_from_ket(2, &ket, &mut rho).unwrap();
let p = purity(2, &rho).unwrap();
println!("{p}");
```

```python
import pyrmathqinfo as q
rho = q.density_from_ket(2, (1.0, 0.0))
print(q.purity(2, rho))
```

Printed result:

```text
1
```

The value 1 tells you that the state has no mixture.

## Measure uncertainty across three outcomes

A measurement has probabilities 0.5, 0.25 and 0.25. Shannon entropy reports uncertainty in bits.

```rust
use ricemath_qinfo::shannon_entropy;
let h = shannon_entropy(&[0.5_f64, 0.25, 0.25]).unwrap();
println!("{h} bits");
```

```python
import pyrmathqinfo as q
print(f"{q.shannon_entropy([0.5, 0.25, 0.25])} bits")
```

Printed result:

```text
1.5 bits
```

The result is the average information needed to identify the outcome.

## Compare two possible qubit states

The states `|0⟩` and `|1⟩` are orthogonal unitless density matrices. Their trace distance is unitless and ranges from 0 to 1.

```rust
use ricemath_qinfo::{Complex, trace_distance};
let zero = [Complex::real(1.0_f64), Complex::zero(), Complex::zero(), Complex::zero()];
let one = [Complex::zero(), Complex::zero(), Complex::zero(), Complex::real(1.0)];
let mut work = [Complex::zero(); 64];
let distance = trace_distance(2, &zero, &one, &mut work).unwrap();
println!("{distance}");
```

```python
import pyrmathqinfo as q
zero = (1.0, 0.0, 0.0, 0.0)
one = (0.0, 0.0, 0.0, 1.0)
print(q.trace_distance(2, zero, one))
```

Printed result:

```text
1
```

A distance of 1 means these states can be distinguished perfectly.
