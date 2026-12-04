# Excel Office.js add-in

The add-in provides worksheet functions in the `QINFO` namespace over the local
[WebAssembly wrapper](wasm.md). All calculations use double precision (`f64`);
there is no single-precision worksheet mode.

## Status

Nothing is published: no AppSource listing or npm package. The private add-in is
for owner builds and sideloading. The Excel XLL chain follows; its separate native
binding is described in [excel-xll.md](excel-xll.md).

| Part | Content | Status |
| --- | --- | --- |
| 1–3 | Engine, error mapping, and 54 worksheet bindings | implemented |
| 4 | Generated metadata, manifest, shared runtime, build | implemented |
| 5 | Document and checked Node example | implemented |

## Functions

Enter `=QINFO.<ID>(...)` in a cell. Arguments appear in order in the table.
All inputs and outputs are dimensionless except entropies and logarithmic
negativity, whose outputs are in bits. Probabilities are fractions, not percentages.
All numeric entries must be finite. Integer arguments reject fractional values.

Ranges flatten row by row. A complex entry is two consecutive numbers, real then
imaginary, including a zero imaginary part for a real entry. A `d` by `d` matrix
therefore needs `2*d*d` cells. Kets need `2*d` cells. Kraus operators are consecutive
blocks of `2*d*d` cells. The first subsystem is most significant. A state is not
normalized automatically unless the function says so; prepare unit-trace density
matrices for quantum-state interpretations. PSD means positive semidefinite.
Hermitian inputs use the core tolerance and read the lower triangle and real diagonal.

Array results spill as a single column, with complex matrices in row-major
real/imaginary order. Exceptions: `HERMITIAN_EIGEN` returns a single row of eigenvalues
followed by eigenvector entries (eigenvectors are columns of the reconstructed matrix).
`QUBIT_CHANNEL_KRAUS`, `PAULI_CHANNEL_KRAUS`,
`GENERALIZED_AMPLITUDE_DAMPING_KRAUS`, and `KRAUS_FROM_CHOI` return a single row
containing the operator count followed by the operator blocks.
`PTM_FROM_KRAUS` returns real entries; `BLOCH_VECTOR` and `GELL_MANN_VECTOR` return
real coordinates. Leave enough empty cells for each spill.

In addition to individual ranges below, dimension products must fit the core
limit 64. Choi and superoperator functions have `d <= 8`; Pauli transfer matrices
have `1 <= n_qubits <= 3`. Enum codes: subsystem A=0, B=1;
Paulis I=0, X=1, Y=2, Z=3; channels BitFlip=0, PhaseFlip=1,
BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `QINFO.BLOCH_VECTOR` | `rho`: Dimensionless finite Hermitian 2 by 2 matrix, interleaved real/imaginary entries. | `bloch_vector` |
| `QINFO.DENSITY_FROM_BLOCH` | `r`: Three finite dimensionless coordinates (x, y, z); norm is not restricted. | `density_from_bloch` |
| `QINFO.PAULI_EXPECTATION` | `paulis`: One to six dimensionless enum codes: I=0, X=1, Y=2, Z=3; `rho`: Dimensionless finite Hermitian 2^n by 2^n matrix, interleaved real/imaginary entries. | `pauli_expectation` |
| `QINFO.GELL_MANN_VECTOR` | `d`: Dimensionless integer dimension, 2 through 64 inclusive; `rho`: Dimensionless finite Hermitian d by d matrix, interleaved real/imaginary entries. | `gell_mann_vector` |
| `QINFO.DENSITY_FROM_GELL_MANN` | `d`: Dimensionless integer 2 through 64; dimension products at most 64; `r`: Exactly d*d-1 finite dimensionless coordinates; norm unrestricted. | `density_from_gell_mann` |
| `QINFO.PAULI_CHANNEL_KRAUS` | `px`: Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1; `py`: Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1; `pz`: Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1. | `pauli_channel_kraus` |
| `QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS` | `gamma`: Dimensionless finite probability in [0,1]; `p`: Dimensionless finite probability in [0,1]. | `generalized_amplitude_damping_kraus` |
| `QINFO.QUBIT_CHANNEL_KRAUS` | `channel`: Dimensionless code: BitFlip=0, PhaseFlip=1, BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5; `p`: Dimensionless finite probability in [0,1]. | `qubit_channel_kraus` |
| `QINFO.APPLY_KRAUS` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `kraus`: Dimensionless finite row-major interleaved real/imaginary entries; `rho`: Dimensionless finite row-major interleaved real/imaginary entries. | `apply_kraus` |
| `QINFO.DEPOLARIZE` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `p`: Dimensionless finite probability in [0,1]; `rho`: Dimensionless finite row-major interleaved real/imaginary entries. | `depolarize` |
| `QINFO.PROCESS_FIDELITY` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `kraus`: Dimensionless finite row-major interleaved real/imaginary entries; `target`: Dimensionless finite row-major interleaved real/imaginary entries. | `process_fidelity` |
| `QINFO.AVERAGE_GATE_FIDELITY` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `kraus`: Dimensionless finite row-major interleaved real/imaginary entries; `target`: Dimensionless finite row-major interleaved real/imaginary entries. | `average_gate_fidelity` |
| `QINFO.KRON` | `da`: Dimensionless integer 1 through 64; dimension products at most 64; `a`: Dimensionless finite row-major interleaved real/imaginary entries; `db`: Dimensionless integer 1 through 64; dimension products at most 64; `b`: Dimensionless finite row-major interleaved real/imaginary entries. | `kron` |
| `QINFO.PARTIAL_TRACE` | `da`: Dimensionless integer 1 through 64; dimension products at most 64; `db`: Dimensionless integer 1 through 64; dimension products at most 64; `keep`: Dimensionless subsystem code A=0, B=1; `rho`: Dimensionless finite row-major interleaved real/imaginary entries. | `partial_trace` |
| `QINFO.PARTIAL_TRACE_MULTI` | `dims`: Dimensionless positive integer dimensions, product at most 64; `keep`: Dimensionless flags 0=trace out, 1=keep; `rho`: Dimensionless finite row-major interleaved real/imaginary entries. | `partial_trace_multi` |
| `QINFO.PERMUTE_SUBSYSTEMS` | `dims`: Dimensionless positive integer dimensions, product at most 64; `perm`: Dimensionless permutation of 0 through dims.length-1; `rho`: Dimensionless finite row-major interleaved real/imaginary entries. | `permute_subsystems` |
| `QINFO.HERMITIAN_EIGENVALUES` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `a`: Dimensionless finite Hermitian d by d matrix; trace unchecked. | `hermitian_eigenvalues` |
| `QINFO.HERMITIAN_EIGEN` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `a`: Dimensionless finite Hermitian d by d matrix; trace unchecked. | `hermitian_eigen` |
| `QINFO.PSD_SQRT` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `a`: Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | `psd_sqrt` |
| `QINFO.CONCURRENCE_PURE` | `psi`: Finite dimensionless ket with positive norm; four complex entries for two qubits. | `concurrence_pure` |
| `QINFO.I_CONCURRENCE` | `da`: Dimensionless integer 1 through 64; dimension products at most 64; `db`: Dimensionless integer 1 through 64; dimension products at most 64; `psi`: Exactly da*db finite dimensionless complex amplitudes with positive norm. | `i_concurrence` |
| `QINFO.CONCURRENCE` | `rho`: Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked. | `concurrence` |
| `QINFO.ENTANGLEMENT_OF_FORMATION` | `rho`: Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked. | `entanglement_of_formation` |
| `QINFO.SHANNON_ENTROPY` | `p`: Nonempty finite nonnegative dimensionless probabilities; sum unchecked. | `shannon_entropy` |
| `QINFO.VON_NEUMANN_ENTROPY` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `rho`: Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | `von_neumann_entropy` |
| `QINFO.RENYI_ENTROPY` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `alpha`: Dimensionless finite positive order; 1 selects von Neumann entropy; `rho`: Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | `renyi_entropy` |
| `QINFO.RELATIVE_ENTROPY` | `d`: Dimensionless integer 1 through 64; dimension products at most 64; `rho`: Dimensionless finite Hermitian PSD d by d matrix; trace unchecked; `sigma`: Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | `relative_entropy` |
| `QINFO.CONDITIONAL_ENTROPY` | `da`: Dimensionless integer 1 through 64; dimension products at most 64; `db`: Dimensionless integer 1 through 64; dimension products at most 64; `rho`: Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked. | `conditional_entropy` |
| `QINFO.MUTUAL_INFORMATION` | `da`: Dimensionless integer 1 through 64; dimension products at most 64; `db`: Dimensionless integer 1 through 64; dimension products at most 64; `rho`: Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked. | `mutual_information` |
| `QINFO.FIDELITY` | `d`: Integer 1..64; `rho`: Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts; `sigma`: Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `fidelity` |
| `QINFO.TRACE_DISTANCE` | `d`: Integer 1..64; `rho`: Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts; `sigma`: Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `trace_distance` |
| `QINFO.BURES_DISTANCE` | `d`: Integer 1..64; `rho`: Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts; `sigma`: Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `bures_distance` |
| `QINFO.HILBERT_SCHMIDT_DISTANCE` | `d`: Integer 1..64; `rho`: Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts; `sigma`: Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `hilbert_schmidt_distance` |
| `QINFO.JENSEN_SHANNON_DIVERGENCE` | `d`: Integer 1..64; `rho`: Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts; `sigma`: Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `jensen_shannon_divergence` |
| `QINFO.HAAR_STATE` | `d`: Integer 1..64; `normals`: Exactly 2*d finite independent standard normals with nonzero norm. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `haar_state` |
| `QINFO.HAAR_UNITARY` | `d`: Integer 1..64; `normals`: Exactly 2*d*d finite independent standard normals; columns independent. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `haar_unitary` |
| `QINFO.PARTIAL_TRANSPOSE` | `da`: Positive integer dimensions with da*db<=64; `db`: Positive integer dimensions with da*db<=64; `which`: Enum A=0, B=1; `rho`: Finite (da*db) squared complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `partial_transpose` |
| `QINFO.NEGATIVITY` | `da`: Positive integer dimensions with da*db<=64; `db`: Positive integer dimensions with da*db<=64; `rho`: Finite Hermitian bipartite matrix; trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `negativity` |
| `QINFO.LOG_NEGATIVITY` | `da`: Positive integer dimensions with da*db<=64; `db`: Positive integer dimensions with da*db<=64; `rho`: Finite Hermitian bipartite matrix with nonzero trace norm. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `log_negativity` |
| `QINFO.REALIGN` | `da`: Positive integers with da*db<=64 and da*da<=64; `db`: Positive integers with da*db<=64 and da*da<=64; `rho`: Finite Hermitian bipartite matrix. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `realign` |
| `QINFO.CCNR_NORM` | `da`: Positive integers with da*db<=64 and da*da<=64; `db`: Positive integers with da*db<=64 and da*da<=64; `rho`: Finite Hermitian bipartite matrix; positivity and trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `ccnr_norm` |
| `QINFO.SUPEROPERATOR_FROM_CHOI` | `d`: Integer 1..8; `choi`: Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `superoperator_from_choi` |
| `QINFO.CHOI_FROM_SUPEROPERATOR` | `d`: Integer 1..8; `superop`: Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `choi_from_superoperator` |
| `QINFO.TRACE_PRESERVING_DEFECT` | `d`: Integer 1..8; `choi`: Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `trace_preserving_defect` |
| `QINFO.UNITAL_DEFECT` | `d`: Integer 1..8; `choi`: Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `unital_defect` |
| `QINFO.CHOI_FROM_KRAUS` | `d`: Integer 1..8; `kraus`: Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `choi_from_kraus` |
| `QINFO.SUPEROPERATOR_FROM_KRAUS` | `d`: Integer 1..8; `kraus`: Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `superoperator_from_kraus` |
| `QINFO.PTM_FROM_KRAUS` | `n_qubits`: Integer 1..3; `kraus`: Nonempty finite complex (2^n_qubits) squared blocks. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `ptm_from_kraus` |
| `QINFO.KRAUS_FROM_CHOI` | `d`: Integer 1..8; `choi`: Exactly d^4 finite Hermitian PSD complex entries; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `kraus_from_choi` |
| `QINFO.STINESPRING_FROM_KRAUS` | `d`: Integer 1..64; `kraus`: n nonempty finite d*d blocks with d*n<=64; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `stinespring_from_kraus` |
| `QINFO.KRAUS_FROM_STINESPRING` | `d`: Positive integers with d*n<=64; `n`: Positive integers with d*n<=64; `v`: Exactly n*d*d finite complex entries; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `kraus_from_stinespring` |
| `QINFO.COMPLEMENTARY_CHANNEL` | `d`: Integer 1..64; `kraus`: n nonempty finite d*d blocks with d*n<=64; `rho`: Exactly d*d finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `complementary_channel` |
| `QINFO.DENSITY_FROM_KET` | `d`: Integer 1..64; `ket`: Exactly d finite complex amplitudes; zero is accepted. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `density_from_ket` |
| `QINFO.PURITY` | `d`: Integer 1..64; `rho`: Exactly d*d finite Hermitian complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | `purity` |

## Errors

| Source | Excel cell | Hover message |
| --- | --- | --- |
| `invalid_input` (including invalid dimensions or enum codes) | `#NUM!` | `field: reason` |
| `no_value` (for example unsupported relative entropy or failure to converge) | `#NUM!` | `field: reason` |
| Other `QinfoError` kinds, including dispatcher `bad_call` | `#VALUE!` | `field: reason` |

Hover over the error cell to read the input field and reason. An empty field leaves
a leading colon. The shared runtime creates a `CustomFunctions.Error` with that
message. The standalone Node example prints the cell code and hover message together.
The error-code type also includes `#N/A`, but no current `QinfoError` maps to it.
Other JavaScript errors are rethrown; they are not converted by this mapper. A Rust
panic traps as a WebAssembly runtime error.

## How it works

`excel/manifest.xml` declares namespace `QINFO` and a shared runtime. Its page,
`excel/src/functions.html`, loads Office.js and the compiled `register.js` module.
After Office is ready, the registration module fetches the wasm module, calls
`setEngine`, installs the Office error factory, and associates every id with its binding.

`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts`
by `excel/tools/addin.mjs`; it supplies names, descriptions and parameter shapes to Excel.
Do not edit the generated file by hand. The bindings flatten ranges and shape spilled
results; the wrapper calls the Rust wasm dispatcher, C library and core. The Rust bits
perform the mathematics, with `libm` for transcendental functions. There is no runtime
npm dependency; Office.js comes from the host page's script URL.

## Build and sideload

These are **owner steps**, not gate actions. Use an Excel installation that supports
custom functions and the shared runtime. No sideload or online validation is performed
by the gate.

From the repository root, prepare Node 22 with TypeScript stripping support and the
host tools below. The owner installs the Rust target once if needed:

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-qinfo-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_qinfo_wasm.wasm target/wasm/ricemath_qinfo_wasm.wasm
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

The build compiles TypeScript to JavaScript and copies the manifest, runtime page,
metadata, wrapper, and module into `target/excel/dist`. Build the module first:
a missing wasm file produces a skip message and a distribution without the engine.

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a locally trusted
   certificate and the correct WebAssembly MIME type (`application/wasm`).
2. The manifest URLs are placeholders for owner use. With the local server, the page
   is `https://localhost:3000/excel/src/functions.html`, metadata is
   `https://localhost:3000/excel/generated/functions.json`, and the page loads the wasm
   file beside `register.js`. Preserve this directory layout. For another origin,
   the owner must adapt the manifest URLs and deployment checks.
3. In Excel choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/manifest.xml`. This route depends on the client's sideload support
   and tenant policy. Wait for the runtime to load before entering a `QINFO` formula.
4. Online `office-addin-manifest validate target/excel/dist/manifest.xml` is an owner
   check using a separately installed validation tool. It is not run by the gate.

## Lint and tests

Install host development tools once, outside the checkout (owner step):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. The gate never runs `npm install`.
Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps are:

- `functions-json --check`: compare generated metadata with JSDoc.
- `tsc --strict --noEmit`: check source and, when Node types are installed, test types.
- ESLint with typescript-eslint strict rules over `excel/src` and `excel/tests`;
  Prettier checks every file in `excel/`. The local exception syntax is
  `// eslint-disable-next-line <rule> -- <reason>`.
- `check-manifest`: check XML, version, namespace and resource paths offline.
- Node custom-function tests over the wasm module: dispatch, error mapping,
  fixture replay against native bits, build checks, and this checked document.
- Add-in build to `target/excel/dist`.

The gate reports skipped checks when tools or the wasm target are absent. No Excel
installation is needed for the Node tests. With the built module, run the focused test:

```sh
RICEMATH_QINFO_WASM="$PWD/target/wasm/ricemath_qinfo_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` compares output line by line (a mismatch names its line), checks the
source block exactly, and requires every generated id and each document section.
Its negative check changes one output line in memory and requires the diagnostic.

## Example

Run the example from the repository root after the module build above:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_qinfo_wasm.wasm
```

The five formulas use a maximally mixed qubit and different function modules. Excel
array constants here use English-locale commas; localized Excel may use other separators.
Numbers print with 12 significant digits. Semicolons separate spilled rows in this
console table. The invalid dimension produces `#NUM!`. The final row deliberately
calls an unknown dispatcher function to demonstrate `#VALUE!` through the same mapper;
it is an engine fault demonstration, not a worksheet formula to enter.
The output below is captured from the module, not a reference fixture.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Cell result (spilled rows separated by semicolons)
=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0}) | 0.500000000000
=QINFO.SHANNON_ENTROPY({0.5,0.5}) | 1.00000000000
=QINFO.BLOCH_VECTOR({0.5,0,0,0,0,0,0.5,0}) | 0.00000000000; 0.00000000000; 0.00000000000
=QINFO.FIDELITY(2,{0.5,0,0,0,0,0,0.5,0},{0.5,0,0,0,0,0,0.5,0}) | 1.00000000000
=QINFO.DEPOLARIZE(2,0.25,{0.5,0,0,0,0,0,0.5,0}) | 0.500000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
=QINFO.PURITY(0,{0.5,0,0,0,0,0,0.5,0}) | #NUM!: dimension: must be an integer in 1..64
Engine bad-call mapping (not a worksheet formula) | #VALUE!: : unknown function
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/qinfo.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { bloch_vector, depolarize, fidelity, purity, shannon_entropy } from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));
const rho = [[0.5, 0, 0, 0, 0, 0, 0.5, 0]];
function cell(formula: string, calculate: () => number | number[][]): void {
  try {
    const value = calculate();
    const rows = typeof value === "number" ? [[value]] : value;
    const text = rows
      .map((row: number[]): string => row.map((n: number): string => n.toPrecision(12)).join(", "))
      .join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
console.log("Formula | Cell result (spilled rows separated by semicolons)");
cell("=QINFO.PURITY(2,{0.5,0,0,0,0,0,0.5,0})", (): number => purity(2, rho));
cell("=QINFO.SHANNON_ENTROPY({0.5,0.5})", (): number => shannon_entropy([[0.5, 0.5]]));
cell("=QINFO.BLOCH_VECTOR({0.5,0,0,0,0,0,0.5,0})", (): number[][] => bloch_vector(rho));
cell("=QINFO.FIDELITY(2,{0.5,0,0,0,0,0,0.5,0},{0.5,0,0,0,0,0,0.5,0})", (): number =>
  fidelity(2, rho, rho),
);
cell("=QINFO.DEPOLARIZE(2,0.25,{0.5,0,0,0,0,0,0.5,0})", (): number[][] => depolarize(2, 0.25, rho));
cell("=QINFO.PURITY(0,{0.5,0,0,0,0,0,0.5,0})", (): number => purity(0, rho));
// Exercise the error mapper with an unknown dispatcher function.
cell("Engine bad-call mapping (not a worksheet formula)", (): number[][] =>
  call((): number[][] => [Array.from(engine().f64.call("unknown", [], []))]),
);
```
