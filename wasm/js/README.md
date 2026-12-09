# @ricemath/qinfo

This package calculates quantum information quantities: density matrices, entropies, fidelity, entanglement measures, quantum channels and Haar samples.
Every number comes from the packaged `.wasm` file (`qinfo.wasm`).
The JavaScript wrapper calculates nothing.

## Install

```sh
npm install @ricemath/qinfo
```

Use Node 22 or later.
The package is an ES module only.
Use `import`.

## Example (Node)

This program uses the Bell state of two qubits.
A matrix is a flat row-major array.
Each entry is two numbers: the real part and the imaginary part.
Save the program as `example.mjs` and run it with `node example.mjs`.

```js
import { load } from "@ricemath/qinfo";

const m = await load();
const bell = [
  0.5, 0, 0, 0, 0, 0, 0.5, 0,
  0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0,
  0.5, 0, 0, 0, 0, 0, 0.5, 0,
];
const a = m.f64.partialTrace(2, 2, "A", bell); // keep qubit A
console.log(a.join(" ")); // 0.5 0 0 0 0 0 0.5 0
console.log(m.f64.vonNeumannEntropy(2, a)); // 1
console.log(m.f64.negativity(2, 2, bell)); // 0.5
```

## Example (browser)

With no argument, `load()` fetches `qinfo.wasm` from the folder of `qinfo.js`.

```js
import { load } from "@ricemath/qinfo";

const m = await load();
```

A bundler can move the `.wasm` file.
Then give `load()` the bytes of the file.
Set `wasmUrl` to the address that your bundler gives to `qinfo.wasm`.

```js
const response = await fetch(wasmUrl);
const m = await load(await response.arrayBuffer());
```

You can also give `load()` a compiled `WebAssembly.Module`.

```js
const module = await WebAssembly.compileStreaming(fetch(wasmUrl));
const m = await load(module);
```

## Functions

The package exports `load`, `QinfoError` and `KIND`.
`load(source)` returns `{ version, exports, functionNames, f64, f32 }`.
`f64` calculates in double precision and `f32` in single precision.
Each of the two objects has the members below.

| Member | Result |
| --- | --- |
| `call(name, ints, args)` | Calls a module function by its name |
| `hermitianEigenvalues(d, a)` | Eigenvalues of a Hermitian matrix, ascending |
| `hermitianEigen(d, a)` | `{ values, vectors }`, with the eigenvectors in columns |
| `psdSqrt(d, a)` | Square root of a positive semidefinite matrix |
| `densityFromKet(d, ket)` | Density matrix of a ket |
| `purity(d, rho)` | Purity of a state |
| `kron(da, a, db, b)` | Kronecker product |
| `partialTrace(da, db, keep, rho)` | Partial trace that keeps `"A"` or `"B"` |
| `partialTraceMulti(dims, keep, rho)` | Partial trace over many subsystems, with one boolean for each |
| `permuteSubsystems(dims, perm, rho)` | Matrix with the subsystems in a new order |
| `partialTranspose(da, db, which, rho)` | Partial transpose on `"A"` or `"B"` |
| `realign(da, db, rho)` | Realigned matrix |
| `ccnrNorm(da, db, rho)` | Trace norm of the realigned matrix |
| `negativity(da, db, rho)` | Negativity |
| `logNegativity(da, db, rho)` | Logarithmic negativity |
| `concurrence(rho)` | Concurrence of two qubits |
| `concurrencePure(psi)` | Concurrence of a pure two-qubit ket |
| `iConcurrence(da, db, psi)` | I-concurrence of a pure bipartite ket |
| `entanglementOfFormation(rho)` | Entanglement of formation of two qubits |
| `shannonEntropy(p)` | Shannon entropy |
| `vonNeumannEntropy(d, rho)` | Von Neumann entropy |
| `renyiEntropy(d, alpha, rho)` | Rényi entropy |
| `relativeEntropy(d, rho, sigma)` | Quantum relative entropy |
| `conditionalEntropy(da, db, rho)` | Conditional entropy `S(AB) - S(B)` |
| `mutualInformation(da, db, rho)` | Quantum mutual information |
| `jensenShannonDivergence(d, rho, sigma)` | Quantum Jensen-Shannon divergence |
| `fidelity(d, rho, sigma)` | Squared Uhlmann fidelity |
| `traceDistance(d, rho, sigma)` | Trace distance |
| `buresDistance(d, rho, sigma)` | Bures distance |
| `hilbertSchmidtDistance(d, rho, sigma)` | Hilbert-Schmidt distance |
| `blochVector(rho)` | Bloch vector of a qubit |
| `densityFromBloch(r)` | Qubit density matrix of a Bloch vector |
| `gellMannVector(d, rho)` | Generalized Bloch (Gell-Mann) coordinates |
| `densityFromGellMann(d, r)` | Matrix from Gell-Mann coordinates |
| `pauliExpectation(paulis, rho)` | Expectation value of a Pauli string such as `"XZ"` |
| `qubitChannelKraus(channel, p)` | `{ count, operators }` of a named qubit channel |
| `pauliChannelKraus(px, py, pz)` | `{ count, operators }` of a Pauli channel |
| `generalizedAmplitudeDampingKraus(gamma, p)` | `{ count, operators }` of generalized amplitude damping |
| `applyKraus(d, kraus, rho)` | Output of a channel |
| `depolarize(d, p, rho)` | Output of the depolarizing channel |
| `complementaryChannel(d, kraus, rho)` | Output of the complementary channel |
| `processFidelity(d, kraus, target)` | Process fidelity of a channel and a target gate |
| `averageGateFidelity(d, kraus, target)` | Average gate fidelity of a channel and a target gate |
| `choiFromKraus(d, kraus)` | Choi matrix from Kraus operators |
| `krausFromChoi(d, choi)` | `{ count, operators }` from a Choi matrix |
| `superoperatorFromKraus(d, kraus)` | Superoperator from Kraus operators |
| `superoperatorFromChoi(d, choi)` | Superoperator from a Choi matrix |
| `choiFromSuperoperator(d, superop)` | Choi matrix from a superoperator |
| `ptmFromKraus(nQubits, kraus)` | Pauli transfer matrix |
| `stinespringFromKraus(d, kraus)` | Stinespring matrix from Kraus operators |
| `krausFromStinespring(d, n, v)` | Kraus operators from a Stinespring matrix |
| `tracePreservingDefect(d, choi)` | Largest deviation from trace preservation |
| `unitalDefect(d, choi)` | Largest deviation from unitality |
| `haarState(d, normals)` | Haar random ket from your normal samples |
| `haarUnitary(d, normals)` | Haar random unitary from your normal samples |

`channel` is `"BitFlip"`, `"PhaseFlip"`, `"BitPhaseFlip"`, `"Depolarizing"`, `"AmplitudeDamping"` or `"PhaseDamping"`.

## Errors

A failed call throws a `QinfoError`.
It has the properties `code`, `kind`, `kindName`, `position`, `field` and `reason`.
`kind` is `code & 255`.
`position` is the position of the bad C argument, or -1 for none.
`field` is the name of the bad argument, and it can be empty.

| `kind` | `KIND` member | `kindName` |
| ---: | --- | --- |
| 1 | `INVALID_INPUT` | `invalid_input` |
| 2 | `NO_VALUE` | `no_value` |
| 3 | `NULL_POINTER` | `null_pointer` |
| 4 | `PANIC` | `panic` |
| 5 | `UNKNOWN_ERROR` | `unknown_error` |
| 100 | `BAD_CALL` | `bad_call` |

A Rust panic stops the module.
JavaScript then gets a `WebAssembly.RuntimeError`.

## Numbers and accuracy

- A matrix or a vector of complex numbers is a flat array of `re, im` pairs. Matrices are row-major.
- Kraus operators are consecutive blocks of `d * d` complex entries.
- Entropies are in bits.
- Dimensions are from 1 through 64. Bipartite dimensions obey `da * db <= 64`.
- Choi and superoperator dimensions obey `d * d <= 64`.
- The `f32` object rounds each float input to single precision. Its results are single precision values in JavaScript numbers.
- Arrays that the functions return use `Float64Array` storage in the two precisions.
- The repository tests compare the module results with the native build, bit for bit, on its fixture rows.
- Use one module instance for one thread. Call `load()` in each worker.

## Documentation

Read [docs/wasm.md](https://github.com/ricemath/ricemath-qinfo/blob/HEAD/docs/wasm.md) for the module interface and the build from source.

## Licence

`MIT OR Apache-2.0`, at your option.
The package holds `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
