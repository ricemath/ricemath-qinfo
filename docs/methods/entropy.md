# Methods: entropy

All entropies are in bits. Eigenvalues come from `eigen_lower`; the cutoff is `c = cutoff(d, max|lambda|)`. An eigenvalue below `-c` gives `InvalidInput` named `rho` (or `sigma`). An eigenvalue of at most `c` counts as 0. Sums run in ascending order of the eigenvalues.

## shannon_entropy

**Calculates:** `H(p) = -sum p_i log2 p_i`.

**Steps:** the code adds `-p_i log2(p_i)` in index order and leaves out the entries that are 0.

**Range and errors:** `p` not empty, finite and not negative (`InvalidInput` named `p`). The sum of `p` is not checked.

**Definition:** `H(p) = -sum p_i log2 p_i` with `0 log 0 = 0`.

## von_neumann_entropy

**Calculates:** `S(rho) = -sum lambda_k log2 lambda_k` for the eigenvalues of `rho`.

**Steps:** eigenvalues by `eigen_lower` into a stack array; the sum runs over `lambda_k > c`.

**Range and errors:** `d` in `1..=MAX_DIM`; `rho` Hermitian with `d*d` entries; `work` at least `d*d` entries; `NoValue` for non-convergence.

**Definition:** `S(rho) = -Tr rho log2 rho`, which is the Shannon entropy of the eigenvalues.

## renyi_entropy

**Calculates:** `S_alpha = log2(sum lambda_k^alpha) / (1 - alpha)`.

**Steps:** `alpha = 1` calls `von_neumann_entropy`. Else the code adds `powf(lambda_k, alpha)` over `lambda_k > c` and returns `log2(sum) / (1 - alpha)`. Near `alpha = 1` the rounding error grows by about `1 / |1 - alpha|`.

**Range and errors:** `alpha` finite and above 0 (`InvalidInput` named `alpha`); the rest as for `von_neumann_entropy`.

**Definition:** `S_alpha(rho) = log2(Tr rho^alpha) / (1 - alpha)`.

## relative_entropy

**Calculates:** `S(rho||sigma) = Tr rho (log2 rho - log2 sigma)`.

**Steps:** `lambda, V` of `rho` and `mu, W` of `sigma` from `eigen_lower` with vectors (work: copy, V, W), each with its own cutoff and check. `m_j = sum_i lambda_i |<v_i|w_j>|^2`, `<v_i|w_j> = sum_r conj(v_ri) w_rj`. `S = (sum over lambda_i > 0 of lambda_i log2 lambda_i) - sum over j with mu_j > 0 of m_j log2(mu_j)`. A `mu_j = 0` with `m_j > 8 d eps max(lambda)` gives `Error::NoValue` (the value is infinite).

**Range and errors:** `d` in `1..=MAX_DIM`; Hermitian inputs; `work` at least `3 d*d` entries.

**Definition:** `S(rho||sigma) = Tr rho log2 rho - Tr rho log2 sigma`; in the eigenbasis of `sigma` the second trace is `sum_j m_j log2 mu_j`.

## conditional_entropy

**Calculates:** `S(A|B) = S(AB) - S(B)`.

**Steps:** the code copies `rho` with `herm_at`, takes `S(AB)`, traces out `A` by `partial_trace` to get `S(B)` (and `S(A)`, not used here), and returns `S(AB) - S(B)`.

**Range and errors:** `da`, `db` in `1..=MAX_DIM`, `da db <= MAX_DIM`; `rho` Hermitian with `(da db)^2` entries; `work` at least `3 (da db)^2` entries. No trace normalization and no clamping.

**Definition:** `S(A|B) = S(AB) - S(B)`.

## mutual_information

**Calculates:** `I(A:B) = (S(A) + S(B)) - S(AB)`.

**Steps:** the same three entropies as in `conditional_entropy`; the result is `(S(A) + S(B)) - S(AB)`.

**Range and errors:** as for `conditional_entropy`.

**Definition:** `I(A:B) = S(A) + S(B) - S(AB)`.
