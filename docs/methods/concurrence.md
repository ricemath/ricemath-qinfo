# Methods: concurrence

## concurrence_pure

**Calculates:** the concurrence of a pure two-qubit ket `psi` (4 entries, not necessarily normalized).

**Equation:** `C = 2 |psi_00 psi_11 - psi_01 psi_10| / N`, `N = sum |psi_k|^2`.

**Steps:** the code adds `norm_sqr` of the entries, then forms the determinant of the 2 by 2 matrix of the ket and returns `2 |det| / N`.

**Range and errors:** `psi` finite with 4 entries and `N > 0` (else `InvalidInput`).

**Source:** not complete. The formula has no source that was read and no derivation yet; mpmath only checks values.

## i_concurrence

**Calculates:** the I-concurrence of a pure ket of a `da` by `db` system.

**Equation:** `C = 2 sqrt(sum_{i<j, k<l} |psi_ik psi_jl - psi_il psi_jk|^2) / N`.

**Steps:** the code adds `norm_sqr` of the entries to get `N`, adds the squared moduli of all 2 by 2 minors (`i < j`, `k < l`, with the index `i db + k`), and returns `2 sqrt(sum) / N`.

**Range and errors:** `da`, `db` in `1..=MAX_DIM` and `da db <= MAX_DIM`; `psi` finite with `da db` entries and `N > 0`.

**Source:** not complete. No source that was read and no derivation yet.

## concurrence

**Calculates:** the concurrence of a two-qubit state `rho` (4 by 4).

**Equation:** `C = max(0, l1 - l2 - l3 - l4)`, `l` the square roots of the eigenvalues of `S tilde S` in descending order, `S = sqrt(rho)`, `tilde = (Y x Y) conj(rho) (Y x Y)`.

**Steps:** `S = psd_sqrt(4, rho)` (an error `InvalidInput` named `a` becomes `rho`). `tilde_ij = s_i s_j conj(herm_at(rho, 3-i, 3-j))` with `s = (-1, 1, 1, -1)`. `M = (S tilde) S`. The eigenvalues `mu` of `M` come from `eigen_lower`. The cutoff is `c = cutoff(4, max|mu|)`; `l_k = sqrt(mu_k)` for `mu_k > c`, else 0 (no error). The `l` are sorted in descending order and `C = max(0, ((l1 - l2) - l3) - l4)`.

**Range and errors:** `rho` finite and Hermitian with 16 entries; `work` at least 64 entries; `NoValue` when the eigen steps do not converge.

**Source:** not complete. Wootters (1998) is named in `spec/concurrence.yaml` and was not read (read none).

## entanglement_of_formation

**Calculates:** the entanglement of formation of a two-qubit state, in bits.

**Equation:** `E = h((1 + sqrt(1 - C^2)) / 2)` with the binary entropy `h`.

**Steps:** `C` comes from `concurrence`. `C = 0` gives 0. Else `r = sqrt((1 - C)(1 + C))`, `x = (1 + r) / 2`, `y = C^2 / ((1 + r) 2)` (this is `1 - x` without cancellation), `E = (0 - x log2 x) - y log2 y`; a term with a value of 0 is left out.

**Range and errors:** as for `concurrence`.

**Source:** not complete. Wootters (1998) was not read (read none).
