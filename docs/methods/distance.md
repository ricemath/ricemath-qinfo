# Methods: distance

Products are `(XY)_ij = sum_k X_ik Y_kj` with `k` ascending. Sums over eigenvalues run in ascending order. `herm_at` reads the lower triangle and the real diagonal.

## fidelity

**Calculates:** `F = (Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2`. This is the squared form.

**Steps:** `S = psd_sqrt(d, rho)` (an error `InvalidInput` named `a` becomes `rho`). `T1 = S sigma_h`, `M = T1 S`. The eigenvalues `mu` of `M` come from `eigen_lower`. The cutoff is `c = cutoff(d, max|mu|)`. A `mu` below `-c` gives `invalid("sigma", "has a negative eigenvalue")`. `sF = sum of sqrt(mu_k)` over `mu_k > c`. The result is `sF * sF`.

**Range and errors:** `d` in `1..=MAX_DIM`; `rho`, `sigma` Hermitian with `d*d` entries; `work` at least `4 d*d` entries; `NoValue` for non-convergence.

**Source:** not complete. Uhlmann (1976) is named in `spec/distance.yaml` and was not read (read none).

## trace_distance

**Calculates:** `(1/2) Tr|rho - sigma|`.

**Steps:** the code forms `D = herm_at(rho) - herm_at(sigma)`, finds its eigenvalues `lambda` with `eigen_lower`, and returns `(1/2) sum_k |lambda_k|`.

**Range and errors:** as for `fidelity`; `work` at least `2 d*d` entries.

**Definition:** the trace distance of two Hermitian matrices is half the sum of the absolute eigenvalues of their difference.

## bures_distance

**Calculates:** `sqrt(Tr rho + Tr sigma - 2 sqrt(F))`.

**Steps:** `sF` as in `fidelity`. `B2 = (sum_i Re rho_ii + sum_i Re sigma_ii) - (sF + sF)`. The result is `sqrt(max(B2, 0))`. For two nearly equal states the result is ill-conditioned (a square root of a difference near 0).

**Range and errors:** as for `fidelity`.

**Source:** not complete. Uhlmann (1976) was not read (read none).

## hilbert_schmidt_distance

**Calculates:** `sqrt(sum_ij |rho_ij - sigma_ij|^2)`.

**Steps:** the code finds the largest `|v_ij|` of `v = rho - sigma` (`herm_at`) as `scale`. If `scale` is 0 or not finite, it returns `scale`. Else it adds `|v_ij / scale|^2` over `i` then `j` and returns `scale sqrt(sum)`. The scaling avoids overflow and underflow.

**Range and errors:** `d` in `1..=MAX_DIM`; `rho`, `sigma` finite and Hermitian; no work slice.

**Definition:** the Hilbert-Schmidt distance is the Frobenius norm of the difference. The scaled sum gives the same value.

## jensen_shannon_divergence

**Calculates:** `max(0, S((rho + sigma)/2) - (S(rho) + S(sigma))/2)` in bits.

**Steps:** `a = von_neumann_entropy(rho)`, `b = von_neumann_entropy(sigma)` (an error named `rho` becomes `sigma`). The code writes the mean `(rho + sigma)/2` into `work` (from `herm_at`), takes its entropy, and returns the difference clamped at 0.

**Range and errors:** `d` in `1..=MAX_DIM`; Hermitian inputs; `work` at least `2 d*d` entries; the errors of `von_neumann_entropy`. Unit traces are not checked.

**Definition:** the quantum Jensen-Shannon divergence is the entropy of the mean minus the mean of the entropies; the code evaluates it.
