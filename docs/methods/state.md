# Methods: state

## density_from_ket

**Calculates:** the density matrix `|psi><psi|` of a ket of dimension `d`.

**Equation:** `out_ij = psi_i conj(psi_j)`.

**Steps:** the code checks `d` (`1..=MAX_DIM`), `ket` (`d` finite entries) and `out` (at least `d * d`). Each entry `(i, j)` is the product of `psi_i` and the conjugate of `psi_j`, row-major.

**Range and errors:** `Error::InvalidInput` `d`, `ket` or `out`. The ket is not normalized: the trace of the result is `|psi|^2`. A zero ket gives a zero matrix.

**Definition:** the outer product of the ket with its conjugate transpose.

## purity

**Calculates:** the purity `Tr(rho^2)` of a Hermitian matrix.

**Equation:** `sum_ij |rho_ij|^2`.

**Steps:** the code checks `d` and that `rho` is Hermitian with `d * d` finite entries. The squared magnitudes of the entries (read from the lower triangle through `herm_at`) are added in row-major order.

**Range and errors:** `Error::InvalidInput` `d` or `rho`. Trace and positivity are not checked. A normalized state gives a value in `[1/d, 1]`.

**Definition:** for a Hermitian matrix `rho_ji = conj(rho_ij)`, so `Tr(rho^2) = sum_ij rho_ij rho_ji = sum_ij |rho_ij|^2`.
