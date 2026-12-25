# Methods: channel

A set of `n` Kraus operators of dimension `d` is one slice of `n d^2` entries, operator `m` at `m d^2`, each row-major. Products are `(XY)_ij = sum_k X_ik Y_kj` with `k` ascending.

## pauli_channel_kraus

**Calculates:** the 4 Kraus operators of the general Pauli channel and returns 4.

**Equation:** `sqrt(1 - px - py - pz) I`, `sqrt(px) X`, `sqrt(py) Y`, `sqrt(pz) Z`.

**Range and errors:** `px, py, pz` finite in `[0, 1]` (`Error::InvalidInput` with that name); `((1 - px) - py) - pz` not below 0 (else `InvalidInput` named `pz`); `out` at least 16 entries.

**Source:** not complete. Nielsen and Chuang is named in `spec/pauli_channels.yaml` and was not read; no derivation is written.

## generalized_amplitude_damping_kraus

**Calculates:** the 4 Kraus operators of generalized amplitude damping with the parameters `gamma` and `p`, and returns 4.

**Equation:** the four operators of the module comment in `src/channel.rs`.

**Range and errors:** `gamma` and `p` finite in `[0, 1]`; `out` at least 16 entries.

**Source:** not complete. Nielsen and Chuang was not read; no derivation is written.

## qubit_channel_kraus

**Calculates:** the Kraus operators of a named qubit channel with the parameter `p`, and returns their number (2, or 4 for `Depolarizing`).

**Equation:** `BitFlip`, `PhaseFlip`, `BitPhaseFlip`: `sqrt(1 - p) I` and `sqrt(p) X` (`Z`, `Y`). `Depolarizing`: `sqrt(1 - 0.75 p) I` and `q X, q Y, q Z` with `q = sqrt(0.25 p)`. `AmplitudeDamping`: `[[1,0],[0,sqrt(1-p)]]` and `[[0,sqrt(p)],[0,0]]`. `PhaseDamping`: `[[1,0],[0,sqrt(1-p)]]` and `[[0,0],[0,sqrt(p)]]`.

**Range and errors:** `p` finite in `[0, 1]` (`InvalidInput` named `p`); `out` at least 16 entries.

**Source:** not complete. Nielsen and Chuang was not read; no derivation is written.

## apply_kraus

**Calculates:** the output `sum_m K_m rho K_m^dagger` of a channel in Kraus form.

**Equation:** `out_ij = sum_m sum_l (K_m rho)_il conj(K_m,jl)`.

**Steps:** the code sets `out` to 0. For each operator `K` in order it writes `work = K rho`, then adds `sum_l work_il conj(K_jl)` (l ascending) to `out_ij`.

**Range and errors:** `d` in `1..=MAX_DIM`; `kraus` not empty, a multiple of `d*d` entries, each finite; `rho` has `d*d` finite entries (it need not be Hermitian); `out` and `work` at least `d*d` entries. The completeness of the operators is not checked.

**Definition:** the action of a channel in Kraus form is `rho -> sum_m K_m rho K_m^dagger`. The code evaluates this sum.

## depolarize

**Calculates:** the depolarizing channel of any dimension `d`: `rho -> (1 - p) rho + p Tr(rho) I / d`.

**Equation:** `out_ij = (1 - p) rho_ij + delta_ij p Tr(rho) / d`.

**Steps:** `t = sum_i rho_ii` (complex, ascending); `f = t (p / d)`; `out_ij = rho_ij (1 - p)`, plus `f` on the diagonal.

**Range and errors:** `p` finite in `[0, 1]`; `d` in `1..=MAX_DIM`; `rho` has `d*d` finite entries; `out` at least `d*d` entries.

**Definition:** the depolarizing channel replaces the state with the fully mixed state `I/d` with probability `p`. The code evaluates the formula above.

## process_fidelity

**Calculates:** the process (entanglement) fidelity of a channel in Kraus form against a target unitary.

**Equation:** `t_m = sum_ij conj(target_ij) K_m,ij`; `F_pro = sum_m |t_m|^2 / d^2`.

**Steps:** for each Kraus operator `m` the code adds `conj(target_ij) K_m,ij` over `i` then `j`, and adds `|t_m|^2` to a sum. It divides the sum by `d*d`.

**Range and errors:** `kraus` a nonempty multiple of `d*d` entries; `target` exactly `d*d` entries; unitarity and completeness are not checked.

**Source:** not complete. Nielsen and Chuang was not read; no derivation is written.

## average_gate_fidelity

**Calculates:** the average gate fidelity from the process fidelity.

**Equation:** `F_avg = (d F_pro + 1) / (d + 1)`.

**Steps:** the code calls `process_fidelity` and applies the formula.

**Range and errors:** as for `process_fidelity`.

**Source:** not complete. Nielsen and Chuang was not read; no derivation is written.
