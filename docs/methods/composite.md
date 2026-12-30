# Methods: composite

Matrices are row-major in a slice. The basis state `|i>|k>` of `A x B` has the index `i db + k`. Sums run in ascending order and start at 0. `n = da db`.

## kron

**Calculates:** the Kronecker product of a `da` by `da` matrix `a` and a `db` by `db` matrix `b`.

**Equation:** `out[(i db + k) n + (j db + l)] = a[i da + j] b[k db + l]`.

**Steps:** the code checks the sizes, then writes one product for each index `(i, j, k, l)`.

**Range and errors:** `da`, `db` in `1..=MAX_DIM` and `da db <= MAX_DIM` (`InvalidInput` named `da` or `db`); `a`, `b` finite with the exact size; `out` at least `n*n` entries. The matrices need not be Hermitian.

**Definition:** the Kronecker product is `(A x B)_(i k),(j l) = A_ij B_kl` with the row index `i db + k`. The code writes this entry for each index.

## partial_trace

**Calculates:** the partial trace of a bipartite matrix over one subsystem.

**Equation:** keep `A`: `out[i da + j] = sum_{k < db} rho[(i db + k) n + (j db + k)]`. Keep `B`: `out[k db + l] = sum_{i < da} rho[(i db + k) n + (i db + l)]`.

**Steps:** the code checks the sizes, then forms each output entry as the sum above, starting from 0.

**Range and errors:** as for `kron`; `rho` has `n*n` finite entries; `out` at least `da*da` (keep `A`) or `db*db` (keep `B`) entries.

**Definition:** the partial trace over `B` is `(Tr_B rho)_ij = sum_k rho_(i k),(j k)`, and over `A` likewise. The code evaluates the sums.

## partial_trace_multi

**Calculates:** the partial trace over any set of subsystems of `dims`; returns the dimension of the kept part.

**Equation:** `out[a, b] = sum_c rho[(a, c), (b, c)]`, with `a, b` over the kept subsystems and `c` over the traced ones.

**Steps:** `n` is the product of `dims`; `kept` is the product of the kept dimensions. For each pair `(a, b)` the code maps `(a, c)` to a full index by `merge_index`, and adds the entries for `c` from 0 to `n / kept - 1`. When all subsystems are kept it copies each entry, so the sign of a zero stays.

**Range and errors:** `dims` not empty, each at least 1, product at most `MAX_DIM` (`InvalidInput` named `dims`); `keep` as long as `dims` (`keep`); `rho` has `n*n` finite entries; `out` has room for `kept*kept` entries.

**Definition:** the partial trace over several subsystems sums the diagonal blocks over the traced indices, as in the formula above.

## permute_subsystems

**Calculates:** the matrix with the subsystems in a new order.

**Equation:** `out = P rho P^T`; output subsystem `s` is input subsystem `perm[s]`.

**Steps:** for each output row and column index the code finds the input index (`source`): it takes the digits of the output index in the dimensions `dims[perm[s]]`, and puts each digit at the place of subsystem `perm[s]` in the input index. It copies `rho[source(row), source(col)]`.

**Range and errors:** `dims` as for `partial_trace_multi`; `perm` as long as `dims` and a permutation (`InvalidInput` named `perm`); `rho` has `n*n` finite entries; `out` at least `n*n` entries.

**Definition:** a permutation of the subsystems is a relabelling of the basis indices; the entry moves with its indices.
