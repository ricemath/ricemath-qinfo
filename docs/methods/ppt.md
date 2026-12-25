# Methods: ppt

`n = da db`. The index of `|i>|k>` is `i db + k`.

## partial_transpose

**Calculates:** the partial transpose of a bipartite matrix on `A` or on `B`.

**Equation:** on `A`: `out[(i db + k) n + (j db + l)] = rho[(j db + k) n + (i db + l)]`. On `B`: `out[(i db + k) n + (j db + l)] = rho[(i db + l) n + (j db + k)]`.

**Steps:** the code writes the entry above for each index `(i, j, k, l)`.

**Range and errors:** `da`, `db` in `1..=MAX_DIM`, `da db <= MAX_DIM`; `rho` finite with `n*n` entries; `out` at least `n*n` entries.

**Definition:** the partial transpose transposes the indices of one subsystem and keeps the other. The code swaps those indices.

## negativity

**Calculates:** the sum of the absolute values of the negative eigenvalues of the partial transpose.

**Steps:** the code writes into `work[..n*n]` the transpose on `B` of the Hermitian matrix of the lower triangle of `rho` (`herm_at`). Its eigenvalues `lambda` come from `eigen_lower` in ascending order. The result is `0 - sum of lambda_k` over `lambda_k < 0`. There is no cutoff.

**Range and errors:** `da`, `db` as above; `rho` Hermitian; `work` long enough; `NoValue` for non-convergence.

**Source:** not complete. Vidal and Werner (2002) and Peres (1996) are named in `spec/ppt.yaml` and were not read (read none).

## log_negativity

**Calculates:** `log2` of the sum of the absolute eigenvalues of the partial transpose.

**Steps:** the same eigenvalues; `log2(sum of |lambda_k|)` in ascending order. A sum of 0 gives `Error::NoValue`.

**Range and errors:** as for `negativity`.

**Source:** not complete. Vidal and Werner (2002) was not read (read none).

## realign

**Calculates:** the realigned matrix `R` of a bipartite matrix, with `da^2` rows and `db^2` columns.

**Equation:** `R[(i da + k), (j db + l)] = rho[(i db + j), (k db + l)]`.

**Steps:** the code writes `herm_at(rho, n, i db + j, k db + l)` to `out[(i da + k) db^2 + j db + l]` for `i, k < da` and `j, l < db`.

**Range and errors:** `da`, `db` positive; `da db` and `da^2` at most `MAX_DIM`; `rho` finite and Hermitian (lower triangle); `out` at least `da^2 db^2` entries.

**Definition:** the realignment is a fixed rearrangement of the entries of `rho`. The code writes the index map above.

## ccnr_norm

**Calculates:** the trace norm of the realigned matrix.

**Equation:** `sum sqrt(mu)` over the eigenvalues `mu > c` of `R R^dagger`, `c = cutoff(da^2, max|mu|)`.

**Steps:** `R = realign(rho)` into `work`. The code forms the lower triangle of the Gram matrix `R R^dagger` (`da^2` by `da^2`), finds its eigenvalues with `eigen_lower`, and adds `sqrt(mu)` for `mu > c`. A `mu < -c` gives `InvalidInput` named `rho`. The norm is at most 1 for separable states; this is not checked.

**Range and errors:** as for `realign`; `work` at least `da^2 db^2 + 2 da^4` entries; `NoValue` for non-convergence.

**Definition:** the trace norm is the sum of the singular values, which are the square roots of the eigenvalues of `R R^dagger`.
