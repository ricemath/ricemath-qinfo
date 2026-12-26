# Methods: represent

`D = d^2`. All matrices are row-major. A set of `n` Kraus operators is one slice of `n d^2` entries, operator `m` at `m d^2`. Sums over `m` run in the order of the operators. The conventions are the ones of the module comment in `src/represent.rs`:

- Choi: `J[(i d + k) D + (j d + l)] = sum_m K_m[k][i] conj(K_m[l][j])`, that is `J = sum_ij |i><j| x E(|i><j|)`, with no division by `d`.
- Superoperator (column stacking, `vec(X)[j d + i] = X[i][j]`, `vec(E(X)) = S vec(X)`): `S[(j d + i) D + (l d + k)] = sum_m conj(K_m[j][l]) K_m[i][k]`.

## superoperator_from_choi

**Calculates:** the column-stacking superoperator `S` of a channel from its Choi matrix `J`.

**Equation:** `S[(j d + i) D + (l d + k)] = J[(k d + i) D + (l d + j)]`.

**Steps:** the code checks `d`, then `choi` (`d^4` finite entries), then `out` (at least `d^4`). Each entry of `S` is copied from `J` at the index above. No arithmetic is done, so the copy is exact. Entries of `out` after `d^4` are not touched.

**Range and errors:** `d >= 1` and `d * d <= MAX_DIM`; `Error::InvalidInput` for `d`, `choi` or `out`, in that order. No Hermitian or positivity check.

**Derivation:** put the Choi formula with `(i, k, j, l)` replaced by `(k, i, l, j)`: `J[(k d + i) D + (l d + j)] = sum_m K_m[i][k] conj(K_m[j][l])`. This is the term of `S[(j d + i) D + (l d + k)]` above for each `m`. So `S` is `J` with its indices reordered, and no source is needed.

## choi_from_superoperator

**Calculates:** the Choi matrix of a channel from its column-stacking superoperator.

**Equation:** `J[(k d + i) D + (l d + j)] = S[(j d + i) D + (l d + k)]`.

**Steps:** the code checks `d` and `superop` (`d^4` finite entries, named `superop`), then calls the same index copy as `superoperator_from_choi`.

**Range and errors:** as for `superoperator_from_choi`, with the name `superop` for the input.

**Derivation:** the map `(j, i, l, k) -> (k, i, l, j)` of `superoperator_from_choi` swaps the first and the last index. Doing it twice gives the start, so the same copy is the inverse.

## trace_preserving_defect

**Calculates:** how far the channel of a Choi matrix is from trace preserving.

**Equation:** `max_ij | sum_k J[(i d + k) D + (j d + k)] - delta_ij |`.

**Steps:** for each `i`, `j` the sum over `k` (ascending) of the entries is made; `1` is subtracted when `i = j`; the largest absolute value is kept (`Complex::abs`). The result is `0` for an empty maximum start value.

**Range and errors:** `d >= 1`, `d * d <= MAX_DIM`; `choi` has `d^4` finite entries. No Hermitian or positivity check. `Error::InvalidInput` for `d` or `choi`.

**Definition:** the defect is the largest entry of the output partial trace of `J` minus the identity. For a Kraus form the sum is `sum_m sum_k K_m[k][i] conj(K_m[k][j])`, the transpose of `sum_m K_m^dagger K_m`, so the defect is 0 exactly when that sum is the identity.

## unital_defect

**Calculates:** how far the channel of a Choi matrix is from unital (it fixes the identity).

**Equation:** `max_kl | sum_i J[(i d + k) D + (i d + l)] - delta_kl |`.

**Steps:** as for `trace_preserving_defect`, with the sum over the first block index `i` (ascending).

**Range and errors:** as for `trace_preserving_defect`.

**Definition:** for a Kraus form the sum is `sum_m sum_i K_m[k][i] conj(K_m[l][i])`, that is `sum_m K_m K_m^dagger`. The defect is 0 exactly when that sum is the identity.

## choi_from_kraus

**Calculates:** the Choi matrix of the channel with the given Kraus operators.

**Equation:** `J[(i d + k) D + (j d + l)] = sum_m K_m[k][i] conj(K_m[l][j])`.

**Steps:** `out[..d^4]` is set to 0. For each operator `m` (in order) the product is added to each entry. The code checks `d`, `kraus` (nonempty, a multiple of `d * d`, finite) and `out` (at least `d^4`).

**Range and errors:** `d >= 1`, `d * d <= MAX_DIM`; `Error::InvalidInput` named `d`, `kraus` or `out`. Trace preservation is not checked. The trace of `J` is `d` for a trace-preserving channel.

**Definition:** the equation is the definition of the Choi matrix `sum_ij |i><j| x E(|i><j|)` with `E(X) = sum_m K_m X K_m^dagger`.

## superoperator_from_kraus

**Calculates:** the column-stacking superoperator of the channel with the given Kraus operators.

**Equation:** `S[(j d + i) D + (l d + k)] = sum_m conj(K_m[j][l]) K_m[i][k]`.

**Steps:** `out[..d^4]` is set to 0, then for each operator `m` (in order) the product is added to each entry. Input checks as for `choi_from_kraus`.

**Range and errors:** as for `choi_from_kraus`.

**Definition:** with `vec(X)[j d + i] = X[i][j]`, `vec(K X K^dagger) = (conj(K) x K) vec(X)`, and `S = sum_m conj(K_m) x K_m` is the equation above.

## ptm_from_kraus

**Calculates:** the Pauli transfer matrix of the channel for `n` qubits, `d = 2^n`.

**Equation:** `R[a][b] = (1/d) re Tr(P_a E(P_b))`. The digits of `a` and `b` in base 4 (first qubit most significant) are 0, 1, 2, 3 for I, X, Y, Z.

**Steps:** for each `b`: `P_b` is the Kronecker product of the digit matrices (in `work`); `E(P_b) = sum_m K_m P_b K_m^dagger` is made as in `crate::channel::apply_kraus`; for each `a`, `R[a][b]` is the real part of the trace of `P_a E(P_b)` divided by `d`, using that `P_a` maps basis state `k` to `phi_k` times a basis state `pi(k)`. The sum over `k` is ascending.

**Range and errors:** `n_qubits` in `1..=3` (`Error::InvalidInput` `n_qubits`); `kraus` nonempty, a multiple of `d * d`, finite; `out` at least `d^4` reals; `work` at least `3 d^2` complex entries.

**Definition:** the equation is the definition of the matrix. Its entries are real because the Pauli matrices are Hermitian and `E` keeps Hermiticity.

## kraus_from_choi

**Calculates:** Kraus operators of a completely positive map from its Choi matrix, and returns their number.

**Equation:** `J = sum_k lambda_k v_k v_k^dagger`; `K_n[r][i] = sqrt(lambda_k) v_k[i d + r]`.

**Steps:** the code checks `d`, `choi` (Hermitian), `out` and `work`. The eigenvalues (ascending) and vectors of `J` come from `crate::eigen::eigen_lower`. `c = cutoff(D, max |lambda|)`. An eigenvalue below `-c` gives `InvalidInput` `choi`. For `k` from `D - 1` down to 0 with `lambda_k > c`, the next operator is written by the equation. The count is returned.

**Range and errors:** `d >= 1`, `d * d <= MAX_DIM`; `Error::InvalidInput` for `d`, `choi` (also not Hermitian or not positive), `out`, `work`; `Error::NoValue` when the eigen iteration does not converge. The Kraus operators are not unique. A zero `J` gives 0 operators.

**Derivation:** the spectral theorem for a Hermitian matrix gives `J[(i d + r) D + (j d + s)] = sum_k lambda_k v_k[i d + r] conj(v_k[j d + s])`. With `K_n[r][i] = sqrt(lambda_k) v_k[i d + r]` this is `sum_n K_n[r][i] conj(K_n[s][j])`, the Choi formula of `choi_from_kraus`. The eigen solver is described under `hermitian_eigen`, which is in the gap list.

## stinespring_from_kraus

**Calculates:** the system-major dilation matrix `V` of size `(d n) x d` from `n` Kraus operators, and returns `n`.

**Equation:** `V[(i n + m) d + j] = K_m[i d + j]`.

**Steps:** the code checks `d` and `kraus` and that `d n <= MAX_DIM`, then `out` (at least `n d^2`). Each input entry is moved to its place. No arithmetic is done.

**Range and errors:** `Error::InvalidInput` for `d`, `kraus` or `out`, in that order. The isometry condition `V^dagger V = I` is not checked.

**Definition:** the rows of `V` are the pairs (system output `i`, environment index `m`); the equation is the packing in that order, so `V |psi> = sum_m (K_m |psi>) x |m>`.

## kraus_from_stinespring

**Calculates:** the `n` Kraus operators from a system-major dilation matrix `v`.

**Equation:** `K_m[i d + j] = v[(i n + m) d + j]`.

**Steps:** the code checks `d`, `d n <= MAX_DIM`, `v` (`n d^2` finite entries) and `out`, then each entry is moved back by the inverse index map of `stinespring_from_kraus`.

**Range and errors:** `Error::InvalidInput` for `d`, `n`, `v` or `out`. The isometry condition is not checked.

**Definition:** the index map of `stinespring_from_kraus` is a bijection, and this function is its inverse.

## complementary_channel

**Calculates:** the output of the environment for the input `rho`: the `n x n` matrix `Tr(K_m rho K_l^dagger)`, and returns `n`.

**Equation:** `out[m n + l] = Tr(K_m rho K_l^dagger) = sum_ij (K_m rho)[i][j] conj(K_l[i][j])`.

**Steps:** for each `m`: `work` holds `K_m rho` (sum over `k` ascending); then for each `l` the sum over `i j` of `(K_m rho)_ij conj(K_l_ij)` is written. The code checks `d`, `kraus` and the dimension of the dilation, `rho` (`d^2` finite entries), `out` (`n^2`) and `work` (`n d^2`).

**Range and errors:** `Error::InvalidInput` in the order of the arguments. `rho` is not checked to be a state.

**Definition:** the equation is the definition of the environment state of the dilation of `stinespring_from_kraus`. The trace is `sum_i (X Y^dagger)[i][i] = sum_ij X[i][j] conj(Y[i][j])`.
