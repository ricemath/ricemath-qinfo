# Methods: haar

The caller gives independent standard normal numbers in `normals`. The complex number `k` is `z_k = normals[2k] + i normals[2k + 1]`.

## haar_state

**Calculates:** a Haar-random state vector of dimension `d` from `2d` normal numbers.

**Steps:** `s = sum_k |z_k|^2` (ascending). `s = 0` gives `Error::NoValue`. `r = sqrt(s)` and `out_k = (z_k.re / r, z_k.im / r)`.

**Range and errors:** `d` in `1..=MAX_DIM`; `normals` has `2d` finite entries; `out` has `d` entries.

**Source:** not complete. Mezzadri (2007) is named in `spec/haar.yaml` and was not read (read none).

## haar_unitary

**Calculates:** a Haar-random unitary of dimension `d` from `2 d^2` normal numbers.

**Steps:** `Z_ij = z_(i d + j)` is written into `out`. For each column `j` (ascending): `v` is column `j`; two passes of: for each `k < j` (ascending) `h = sum_i conj(q_ik) v_i` and `v_i = v_i - h q_ik`; then `r = sqrt(sum_i |v_i|^2)`; `r = 0` gives `NoValue`; `q_ij = v_i / r`. This is the modified Gram-Schmidt method with one more pass. The diagonal of `R` is positive.

**Range and errors:** as for `haar_state`, with `2 d^2` normal numbers and `d^2` outputs.

**Source:** not complete. Mezzadri (2007) was not read (read none).
