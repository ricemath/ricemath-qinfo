# Methods: bloch

Convention: a qubit state is `rho = (I + x X + y Y + z Z) / 2`. `X`, `Y`, `Z` are the Pauli matrices `[[0,1],[1,0]]`, `[[0,-i],[i,0]]`, `[[1,0],[0,-1]]`. A matrix with a trace other than 1 is not normalized.

## bloch_vector

**Calculates:** the Bloch vector `(x, y, z)` of a 2 by 2 Hermitian matrix `rho`.

**Equation:** `x = 2 Re rho_10`, `y = 2 Im rho_10`, `z = Re rho_00 - Re rho_11`.

**Steps:** the code checks that `rho` is Hermitian with 4 entries, then reads the lower triangle and writes the three numbers above.

**Range and errors:** `Error::InvalidInput` named `rho` for a wrong length, a non-finite entry or a matrix that is not Hermitian.

**Derivation:** every Hermitian 2 by 2 matrix is `(t I + x X + y Y + z Z) / 2` with real `t, x, y, z`, because `I, X, Y, Z` are a basis of the 2 by 2 matrices and the Hermitian ones have real coefficients. The trace of a product is `Tr(S_a S_b) = 2 delta_ab` for these four matrices. So `x = Tr(rho X) = rho_01 + rho_10 = 2 Re rho_10` (as `rho_01 = conj(rho_10)`), `y = Tr(rho Y) = i rho_01 - i rho_10 = 2 Im rho_10`, and `z = Tr(rho Z) = rho_00 - rho_11`. The code writes exactly these three terms.

## density_from_bloch

**Calculates:** the 2 by 2 matrix `rho = (I + x X + y Y + z Z) / 2` for a vector `r = (x, y, z)`.

**Equation:** `rho_00 = (1 + z) / 2`, `rho_01 = (x - i y) / 2`, `rho_10 = (x + i y) / 2`, `rho_11 = (1 - z) / 2`.

**Steps:** the code checks that `r` has three finite values and that `out` holds 4 entries, then writes the four entries in row-major order.

**Range and errors:** `Error::InvalidInput` named `r` for a non-finite value and named `out` for a short slice. The condition `|r| <= 1` is not checked.

**Derivation:** insert the Pauli matrices in `(I + x X + y Y + z Z) / 2` and add the entries. `X` gives `x` at positions 01 and 10, `Y` gives `-i y` at 01 and `i y` at 10, `Z` gives `z` at 00 and `-z` at 11, `I` gives 1 at 00 and 11.

## pauli_expectation

**Calculates:** the expectation value `Tr(rho P)` of a Pauli string `P` on `n` qubits, for `n` from 1 to 6.

**Equation:** `<P> = Re sum_k phi_k rho[k, pi(k)]` where `P|k> = phi_k |pi(k)>`.

**Steps:** qubit `q` (entry `q` of `paulis`) is bit `n - 1 - q` of the index `k`. For `I` the bit stays. `X` flips the bit. `Y` flips the bit, with phase `i` for bit 0 and `-i` for bit 1. `Z` keeps the bit and gives phase `-1` for bit 1. The code multiplies the phases of the `n` qubits to get `phi_k`, and `pi(k)` is `k` with the flipped bits. It adds `phi_k` times `herm_at(rho, k, pi(k))` for `k` from 0 up to `d - 1`, `d = 2^n`, and returns the real part.

**Range and errors:** `Error::InvalidInput` named `paulis` for 0 or more than 6 entries, and named `rho` for a wrong length, a non-finite entry or a matrix that is not Hermitian.

**Derivation:** `Tr(rho P) = sum_k (rho P)_kk = sum_k sum_j rho_kj P_jk`. In the basis `|k>`, `P_jk = <j|P|k> = phi_k` when `j = pi(k)` and 0 otherwise, so `(rho P)_kk = phi_k rho[k, pi(k)]`. The trace of the product of two Hermitian matrices is real, so the code keeps the real part.

## gell_mann_vector

**Calculates:** the generalized Bloch vector `r_a = Tr(rho L_a)` of a `d` by `d` Hermitian matrix, `d` from 2 to `MAX_DIM`, with `d*d - 1` entries.

**Equation:** `L_a` are the generalized Gell-Mann matrices, with `Tr(L_a L_b) = 2 delta_ab`: symmetric `|j><k| + |k><j|`, antisymmetric `-i|j><k| + i|k><j|` for `j < k`, and diagonal `D_l = sqrt(2 / (l (l + 1))) (sum_{m<l} |m><m| - l |l><l|)`.

**Steps:** for each pair `j < k` (j then k ascending) the first `d(d-1)/2` entries are `2 Re rho_jk`, the next `d(d-1)/2` entries are `-2 Im rho_jk`. For `l` from 1 to `d - 1` the entry is `sqrt(2 / (l (l + 1))) (sum_{m<l} Re rho_mm - l Re rho_ll)`. The code reads the lower triangle and the real diagonal.

**Range and errors:** `Error::InvalidInput` for `d` outside 2 to `MAX_DIM`, a wrong length, a non-finite entry or a matrix that is not Hermitian. No check of trace or positivity.

**Source:** not complete. Nielsen and Chuang is the named source in `spec/gell_mann.yaml`; it was not read, and no derivation is written.

## density_from_gell_mann

**Calculates:** the matrix `rho = I/d + sum_a r_a L_a / 2` for a vector `r` of `d*d - 1` real numbers.

**Equation:** as for `gell_mann_vector`, with the same order of the basis matrices.

**Steps:** the code sets `out` to zero and puts `1/d` on the diagonal. For each pair `j < k` it writes `(r_i / 2) - i (r_(pairs+i) / 2)` at `(j, k)` and its conjugate at `(k, j)`. For each `l` from 1 to `d - 1` it adds `c = (r / 2) sqrt(2 / (l (l + 1)))` to the diagonal entries `0 .. l - 1` and `-l c` to the entry `l`.

**Range and errors:** `Error::InvalidInput` named `r` for a wrong length or a non-finite entry, named `d` outside 2 to `MAX_DIM`, named `out` for a short slice.

**Source:** not complete. Nielsen and Chuang was not read; no derivation is written.
