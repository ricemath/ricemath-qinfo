# Methods: eigen

Cyclic complex Jacobi method for a Hermitian matrix. The code reads the lower triangle and the real diagonal.

## hermitian_eigenvalues

**Calculates:** the eigenvalues of a `d` by `d` Hermitian matrix in ascending order.

**Steps:** (1) `m` is the largest `|re|` or `|im|`; for `m = 0` all eigenvalues are 0. (2) `e = m.exponent()`; the work copy is the matrix times `2^-e` (exact). (3) Sweeps over `p < q` in row order stop when `sum_{i!=j} |w_ij|^2 <= eps^2 sum_ij |w_ij|^2` (at most 64 sweeps, else `Error::NoValue`). The rotation of the plane `(p, q)` with `g = |w_pq|` (skipped for `g = 0`): `tau = (w_qq - w_pp) / (2 g)`, `t = sign(tau) / (|tau| + sqrt(1 + tau^2))` (`t = 1` for `tau = 0`), `c = 1 / sqrt(1 + t^2)`, `s = t c`, `h = conj(w_pq) / g`; `w_pp -= t g`, `w_qq += t g`, `w_pq = w_qp = 0`; for each other row `r`: `x = w_rp`, `y = h w_rq`, `w_rp = c x - s y`, `w_rq = s x + c y`, with the conjugates in rows `p` and `q`. (4) The eigenvalues are the diagonal times `2^e`, sorted in ascending order by a stable insertion sort.

**Range and errors:** `d` in `1..=MAX_DIM` (`InvalidInput` named `d`); `a` Hermitian with `d*d` finite entries (`a`); `values` and `work` long enough; `NoValue` after 64 sweeps.

**Source:** not complete. Golub and Van Loan is named in `spec/eigen.yaml` and was not read (read none); the method is not derived here.

## hermitian_eigen

**Calculates:** the eigenvalues as above and the eigenvectors, `A = V diag(lambda) V^dagger`.

**Steps:** the same sweeps; the vector matrix starts as the identity and gets the same column update as the work matrix. In step 4 the vector columns move with the sorted eigenvalues.

**Range and errors:** as for `hermitian_eigenvalues`, with room for `vectors`.

**Source:** not complete. Golub and Van Loan was not read (read none).

## psd_sqrt

**Calculates:** the square root of a positive semidefinite matrix, `V diag(sqrt(lambda_k) for lambda_k > c, else 0) V^dagger`, `c = 8 d eps max|lambda|`.

**Steps:** the code calls `eigen_lower` with vectors (work: a copy and the vectors, `2 d*d` entries). The cutoff is `c = 8 d eps max|lambda|`. An eigenvalue below `-c` gives `InvalidInput` named `a`; the other eigenvalues become `sqrt(lambda)` for `lambda > c` and 0 otherwise. Then `out_ij = sum_k scale(v_ik conj(v_jk), sqrt(lambda_k))` with `k` ascending.

**Range and errors:** `d` in `1..=MAX_DIM`; `a` Hermitian with `d*d` finite entries; `out` at least `d*d` and `work` at least `2 d*d` entries; `NoValue` for non-convergence.

**Source:** not complete. Golub and Van Loan was not read (read none).
