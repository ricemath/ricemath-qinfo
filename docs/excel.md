# ricemath-qinfo, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

Choose one of these two add-ins. Load only one in each Excel session.

- **Office add-in:** uses a web page and WebAssembly. Use it with Excel on the web, Mac or Windows when custom functions and the shared runtime are available.
- **XLL:** a native add-in for 64-bit Windows Excel. It needs no web server. Follow the [XLL install guide](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel-xll.md). No speed comparison is available.

## Install

Build from a checkout. There is no Excel package in a registry. Use an Excel installation that supports
custom functions and the shared runtime. No sideload or online validation is performed
by the gate.

From the repository root, prepare Node 22 with TypeScript stripping support and the
host tools below. Install the Rust target once if needed:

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
   adapt the manifest URLs and deployment checks.
3. In Excel choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/manifest.xml`. This route depends on the client's sideload support
   and tenant policy. Wait for the runtime to load before entering a `QINFO` formula.
4. Online `office-addin-manifest validate target/excel/dist/manifest.xml` is an owner
   check using a separately installed validation tool. It is not run by the gate.

No import statement is needed in Excel. After the runtime loads, type `=QINFO.PURITY(...)` in a cell.
No minimum Excel build number has been verified. Your Excel client must support custom functions and the shared runtime.

## Quick start

In an English-locale worksheet, enter the formulas in this table. The first formula gets a result. The formula with dimension 0 shows an error.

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
The output below is captured from the module, not an independent reference value.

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


- **Quantum system:** a very small object, such as an atom, that follows the rules of quantum physics.
- **Qubit:** the smallest quantum system. It is the quantum form of a bit and has two basic states.
- **State:** the full description of a system at one moment.
- **Ket:** a list of complex numbers that describes a pure state.
- **Pure state:** a state that you know exactly. A state that you know only in part is a mixed state.
- **Density matrix:** a square table of complex numbers that describes any state, pure or mixed.
- **Complex number:** a number with two parts, a real part and an imaginary part.
- **Row-major:** a way to store a table in one list. The list holds the first row, then the second row, and so on.
- **Dimension:** the size of one side of a state table. One qubit has dimension 2. Two qubits have dimension 4.
- **MAX_DIM:** the largest dimension that the library accepts. It is 64.
- **Hermitian:** a table that is equal to its own conjugate transpose. All density matrices are Hermitian.
- **Positive semidefinite:** a Hermitian table with no negative eigenvalue. All density matrices have this property.
- **Trace:** the sum of the numbers on the main diagonal of a table. A density matrix has trace 1.
- **Eigenvalue:** a number that a table gives when it acts on one of its special directions. The special direction is the eigenvector.
- **Cutoff:** a very small limit. An eigenvalue that is smaller than the cutoff counts as zero. This hides rounding errors.
- **Pauli matrices:** the four basic 2 by 2 tables I, X, Y and Z. A Pauli string is a list of them, one for each qubit.
- **Bloch vector:** three real numbers that show the state of one qubit as a point in a ball.
- **Subsystem:** one part of a system that has two or more parts. The parts are called A and B.
- **Channel:** a process that changes a state. Noise is one kind of channel.
- **Kraus operators:** a list of small tables that together describe a channel.
- **Choi matrix:** one big table that holds a whole channel.
- **Superoperator:** a table that turns the density matrix of the input into the density matrix of the output.
- **Pauli transfer matrix:** a table of real numbers that shows what a channel does to the Pauli matrices.
- **Entanglement:** a link between two parts of a system. It is stronger than any link that ordinary physics can make.
- **Entropy:** a number that measures how mixed or how uncertain a state is. Here it is counted in bits.
- **Fidelity:** a number that says how much two states look alike. 1 means they are equal.
- **Haar random:** random in the fairest way. No state or basis is more likely than another.
- **Work space:** an empty list that you give to a function. The function uses it for its own steps.
- **f32 and f64:** two sizes of decimal number. f64 is more exact than f32.

The sections below describe the Office add-in. In the XLL, arrays spill across one row. The XLL adds a leading dimension or count for three more functions, as stated below.

| Excel function | Purpose |
| --- | --- |
| [QINFO.BLOCH_VECTOR](#bloch_vector) | Return the three Bloch coordinates of a qubit matrix. |
| [QINFO.DENSITY_FROM_BLOCH](#density_from_bloch) | Build a qubit matrix from Cartesian Bloch coordinates. |
| [QINFO.PAULI_EXPECTATION](#pauli_expectation) | Return the expectation of a Pauli string, first entry most significant. |
| [QINFO.GELL_MANN_VECTOR](#gell_mann_vector) | Return generalized Bloch coordinates in symmetric, antisymmetric, then diagonal order. |
| [QINFO.DENSITY_FROM_GELL_MANN](#density_from_gell_mann) | Build a matrix from generalized Bloch coordinates. |
| [QINFO.PAULI_CHANNEL_KRAUS](#pauli_channel_kraus) | Build the four Pauli channel operators. |
| [QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS](#generalized_amplitude_damping_kraus) | Build the four generalized amplitude damping operators. |
| [QINFO.QUBIT_CHANNEL_KRAUS](#qubit_channel_kraus) | Build the operators of a qubit channel. |
| [QINFO.APPLY_KRAUS](#apply_kraus) | Apply consecutive Kraus operator blocks. |
| [QINFO.DEPOLARIZE](#depolarize) | Mix a matrix with its trace times the identity. |
| [QINFO.PROCESS_FIDELITY](#process_fidelity) | Return process fidelity against a target gate. |
| [QINFO.AVERAGE_GATE_FIDELITY](#average_gate_fidelity) | Return average gate fidelity against a target gate. |
| [QINFO.KRON](#kron) | Return the Kronecker product. |
| [QINFO.PARTIAL_TRACE](#partial_trace) | Trace out one bipartite subsystem. |
| [QINFO.PARTIAL_TRACE_MULTI](#partial_trace_multi) | Trace out the subsystems whose keep flags are zero. |
| [QINFO.PERMUTE_SUBSYSTEMS](#permute_subsystems) | Reorder subsystems with output s taken from input perm[s]. |
| [QINFO.HERMITIAN_EIGENVALUES](#hermitian_eigenvalues) | Return ascending Hermitian eigenvalues. |
| [QINFO.HERMITIAN_EIGEN](#hermitian_eigen) | Return ascending eigenvalues followed by column eigenvectors. |
| [QINFO.PSD_SQRT](#psd_sqrt) | Return the positive semidefinite matrix square root. |
| [QINFO.CONCURRENCE_PURE](#concurrence_pure) | Return pure two-qubit concurrence with automatic normalization. |
| [QINFO.I_CONCURRENCE](#i_concurrence) | Return pure bipartite I-concurrence with automatic normalization. |
| [QINFO.CONCURRENCE](#concurrence) | Return mixed two-qubit concurrence. |
| [QINFO.ENTANGLEMENT_OF_FORMATION](#entanglement_of_formation) | Return two-qubit entanglement of formation. |
| [QINFO.SHANNON_ENTROPY](#shannon_entropy) | Return Shannon entropy without checking normalization. |
| [QINFO.VON_NEUMANN_ENTROPY](#von_neumann_entropy) | Return von Neumann entropy with the eigenvalue cutoff. |
| [QINFO.RENYI_ENTROPY](#renyi_entropy) | Return Renyi entropy with the eigenvalue cutoff. |
| [QINFO.RELATIVE_ENTROPY](#relative_entropy) | Return directed relative entropy in bits. |
| [QINFO.CONDITIONAL_ENTROPY](#conditional_entropy) | Return S(AB) minus S(B). |
| [QINFO.MUTUAL_INFORMATION](#mutual_information) | Return S(A) plus S(B) minus S(AB). |
| [QINFO.FIDELITY](#fidelity) | Return squared quantum fidelity. |
| [QINFO.TRACE_DISTANCE](#trace_distance) | Return half the trace norm of the difference. |
| [QINFO.BURES_DISTANCE](#bures_distance) | Return the Bures distance. |
| [QINFO.HILBERT_SCHMIDT_DISTANCE](#hilbert_schmidt_distance) | Return the Hilbert-Schmidt distance. |
| [QINFO.JENSEN_SHANNON_DIVERGENCE](#jensen_shannon_divergence) | Return quantum Jensen-Shannon divergence. |
| [QINFO.HAAR_STATE](#haar_state) | Normalize caller-supplied standard normal samples into a ket. |
| [QINFO.HAAR_UNITARY](#haar_unitary) | Build a Haar unitary from caller-supplied standard normals. |
| [QINFO.PARTIAL_TRANSPOSE](#partial_transpose) | Transpose one bipartite subsystem. |
| [QINFO.NEGATIVITY](#negativity) | Return the sum of negative partial-transpose eigenvalue magnitudes. |
| [QINFO.LOG_NEGATIVITY](#log_negativity) | Return the base-two logarithm of the partial-transpose trace norm. |
| [QINFO.REALIGN](#realign) | Realign a bipartite Hermitian matrix. |
| [QINFO.CCNR_NORM](#ccnr_norm) | Return the trace norm of the realigned matrix. |
| [QINFO.SUPEROPERATOR_FROM_CHOI](#superoperator_from_choi) | Reshuffle Choi into a column-stacking superoperator. |
| [QINFO.CHOI_FROM_SUPEROPERATOR](#choi_from_superoperator) | Reshuffle a column-stacking superoperator into Choi. |
| [QINFO.TRACE_PRESERVING_DEFECT](#trace_preserving_defect) | Return the maximum entry magnitude of output partial trace minus identity. |
| [QINFO.UNITAL_DEFECT](#unital_defect) | Return the maximum entry magnitude of input partial trace minus identity. |
| [QINFO.CHOI_FROM_KRAUS](#choi_from_kraus) | Build the unnormalized Choi matrix. |
| [QINFO.SUPEROPERATOR_FROM_KRAUS](#superoperator_from_kraus) | Build the column-stacking superoperator. |
| [QINFO.PTM_FROM_KRAUS](#ptm_from_kraus) | Build the Pauli transfer matrix in I, X, Y, Z order. |
| [QINFO.KRAUS_FROM_CHOI](#kraus_from_choi) | Recover Kraus blocks from a Hermitian PSD Choi matrix. |
| [QINFO.STINESPRING_FROM_KRAUS](#stinespring_from_kraus) | Pack Kraus blocks into a system-major dilation matrix. |
| [QINFO.KRAUS_FROM_STINESPRING](#kraus_from_stinespring) | Extract Kraus blocks from a system-major dilation. |
| [QINFO.COMPLEMENTARY_CHANNEL](#complementary_channel) | Compute the environment output for supplied Kraus blocks. |
| [QINFO.DENSITY_FROM_KET](#density_from_ket) | Form the outer product of a ket without normalization. |
| [QINFO.PURITY](#purity) | Return Tr(rho squared) without checking trace or positivity. |

### bloch_vector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Call:** `=QINFO.BLOCH_VECTOR(rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | number range | none | Dimensionless finite Hermitian 2 by 2 matrix, interleaved real/imaginary entries. | Exactly `2*2*2` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.BLOCH_VECTOR({0.75,0,0,0,0,0,0.25,0})
```

```text
0.00000000000; 0.00000000000; 0.500000000000
```

**Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### density_from_bloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Call:** `=QINFO.DENSITY_FROM_BLOCH(r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number range | none | Three finite dimensionless coordinates (x, y, z); norm is not restricted. | Use the stated range and length. All numeric cells must be finite. |

**Result:** A numeric spill range. The 4 entries of the 2 by 2 density matrix, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if a number of `r` is not finite, or `out` has fewer than 4 entries. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.DENSITY_FROM_BLOCH({0.25,0,0.5})
```

```text
0.750000000000; 0.00000000000; 0.125000000000; 0.00000000000; 0.125000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### pauli_expectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Call:** `=QINFO.PAULI_EXPECTATION(paulis, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `paulis` | number range | none | One to six dimensionless enum codes: I=0, X=1, Y=2, Z=3. | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite Hermitian 2^n by 2^n matrix, interleaved real/imaginary entries. | Exactly `2*2*2` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, without units. For a normal state it is between -1 and 1. Unit: none.

**Errors:** `#NUM!` if the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Each Pauli code must be an integer from 0 to 3. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PAULI_EXPECTATION({3},{0.75,0,0,0,0,0,0.25,0})
```

```text
0.500000000000
```

**Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### gell_mann_vector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `=QINFO.GELL_MANN_VECTOR(d, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer dimension, 2 through 64 inclusive. | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite Hermitian d by d matrix, interleaved real/imaginary entries. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. `d*d-1` real numbers. For `d` = 2 they are the three Bloch numbers. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.GELL_MANN_VECTOR(2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.00000000000; 0.00000000000; 0.500000000000
```

**Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### density_from_gell_mann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `=QINFO.DENSITY_FROM_GELL_MANN(d, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 2 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `r` | number range | none | Exactly d*d-1 finite dimensionless coordinates; norm unrestricted. | Use the stated range and length. All numeric cells must be finite. |

**Result:** A numeric spill range. The density matrix with trace 1, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.DENSITY_FROM_GELL_MANN(2,{0.25,0,0.5})
```

```text
0.750000000000; 0.00000000000; 0.125000000000; 0.00000000000; 0.125000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.


### pauli_channel_kraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `=QINFO.PAULI_CHANNEL_KRAUS(px, py, pz)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `px` | number cell | none | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1 | Use the stated range and length. All numeric cells must be finite. |
| `py` | number cell | none | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1 | Use the stated range and length. All numeric cells must be finite. |
| `pz` | number cell | none | Dimensionless finite probabilities in [0,1]; Pauli probabilities sum to at most 1. | Use the stated range and length. All numeric cells must be finite. |

**Result:** A numeric spill range. The number of operators (4). They are, each as 4 numbers. Unit: none. One row: operator count, then consecutive interleaved complex blocks. Remove the count before using the operators as input.

**Errors:** `#NUM!` if a chance is not finite or is outside 0 to 1, the sum is more than 1, or `out` has fewer than 16 entries. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PAULI_CHANNEL_KRAUS(0.125,0.125,0.25)
```

```text
4.00000000000, 0.707106781187, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.707106781187, 0.00000000000, 0.00000000000, 0.00000000000, 0.353553390593, 0.00000000000, 0.353553390593, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.353553390593, 0.00000000000, 0.353553390593, 0.00000000000, 0.00000000000, 0.500000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.500000000000, 0.00000000000
```

**Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### generalized_amplitude_damping_kraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `=QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS(gamma, p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `gamma` | number cell | none | Dimensionless finite probability in [0,1] | Use the stated range and length. All numeric cells must be finite. |
| `p` | number cell | none | Dimensionless finite probability in [0,1]. | Use the stated range and length. All numeric cells must be finite. |

**Result:** A numeric spill range. The number of operators (4). They are, each as 4 numbers. Unit: none. One row: operator count, then consecutive interleaved complex blocks. Remove the count before using the operators as input.

**Errors:** `#NUM!` if `gamma` or `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.GENERALIZED_AMPLITUDE_DAMPING_KRAUS(0.25,0.25)
```

```text
4.00000000000, 0.500000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.433012701892, 0.00000000000, 0.00000000000, 0.00000000000, 0.250000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.750000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.866025403784, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.433012701892, 0.00000000000, 0.00000000000, 0.00000000000
```

**Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### qubit_channel_kraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Call:** `=QINFO.QUBIT_CHANNEL_KRAUS(channel, p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `channel` | number cell | none | Dimensionless code: BitFlip=0, PhaseFlip=1, BitPhaseFlip=2, Depolarizing=3, AmplitudeDamping=4, PhaseDamping=5 | Use the stated range and length. All numeric cells must be finite. |
| `p` | number cell | none | Dimensionless finite probability in [0,1]. | Use the stated range and length. All numeric cells must be finite. |

**Result:** A numeric spill range. The number of operators (2 to 4). The operators are, each as 4 numbers, row-major. Unit: none. One row: operator count, then consecutive interleaved complex blocks. Remove the count before using the operators as input.

**Errors:** `#NUM!` if `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.QUBIT_CHANNEL_KRAUS(4,0.25)
```

```text
2.00000000000, 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.866025403784, 0.00000000000, 0.00000000000, 0.00000000000, 0.500000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

**Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### apply_kraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Call:** `=QINFO.APPLY_KRAUS(d, kraus, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The new table, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.APPLY_KRAUS(2,{1,0,0,0,0,0,1,0},{0.75,0,0,0,0,0,0.25,0})
```

```text
0.750000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Call:** `=QINFO.DEPOLARIZE(d, p, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `p` | number cell | none | Dimensionless finite probability in [0,1] | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The new table, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.DEPOLARIZE(2,0.25,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.687500000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.312500000000; 0.00000000000
```

**Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### process_fidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `=QINFO.PROCESS_FIDELITY(d, kraus, target)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |
| `target` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, without units. 1 means the channel is the gate. Unit: none.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PROCESS_FIDELITY(2,{1,0,0,0,0,0,1,0},{1,0,0,0,0,0,1,0})
```

```text
1.00000000000
```

**Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### average_gate_fidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `=QINFO.AVERAGE_GATE_FIDELITY(d, kraus, target)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |
| `target` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, without units. 1 means a perfect gate. Unit: none.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.AVERAGE_GATE_FIDELITY(2,{1,0,0,0,0,0,1,0},{1,0,0,0,0,0,1,0})
```

```text
1.00000000000
```

**Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).


### kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Call:** `=QINFO.KRON(da, a, db, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `a` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries | Exactly `2*da*da` cells. All numeric cells must be finite. |
| `db` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `b` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*db*db` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The joint table, row-major. The first system is the most significant. Unit: none. Office results form one column. The XLL returns one row. For general matrices, eigenvalues keep the input unit, square roots use its square root, and Kronecker products multiply the input units, respectively.

**Errors:** `#NUM!` if `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.KRON(1,{1,0},2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.750000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It multiplies each entry of `a` by the whole table `b`.

### partial_trace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Call:** `=QINFO.PARTIAL_TRACE(da, db, keep, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `keep` | number cell | none | Dimensionless subsystem code A=0, B=1 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The table of the kept part, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite. The subsystem code must be 0 or 1. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PARTIAL_TRACE(1,2,1,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.750000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It sums the entries that have the same position in the part that you drop.

### partial_trace_multi

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `=QINFO.PARTIAL_TRACE_MULTI(dims, keep, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dims` | number range | none | Dimensionless positive integer dimensions, product at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `keep` | number range | none | Dimensionless flags 0=trace out, 1=keep | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*product(dims)*product(dims)` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The size of the kept table, and the table itself in the result, row-major. Unit: none. Office results form one column. The XLL returns one row. The Office result starts with the reduced dimension, followed by interleaved complex entries. The XLL uses the same leading cell. Remove it before using the entries as input.

**Errors:** `#NUM!` if `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PARTIAL_TRACE_MULTI({2,1},{1,0},{0.75,0,0,0,0,0,0.25,0})
```

```text
0.750000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It sums over the parts that you drop.

### permute_subsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `=QINFO.PERMUTE_SUBSYSTEMS(dims, perm, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dims` | number range | none | Dimensionless positive integer dimensions, product at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `perm` | number range | none | Dimensionless permutation of 0 through dims.length-1 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite row-major interleaved real/imaginary entries. | Exactly `2*product(dims)*product(dims)` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The reordered table, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PERMUTE_SUBSYSTEMS({2,1},{1,0},{0.75,0,0,0,0,0,0.25,0})
```

```text
0.750000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It moves each entry to the place that the new order gives.


### hermitian_eigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Call:** `=QINFO.HERMITIAN_EIGENVALUES(d, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `a` | number range | none | Dimensionless finite Hermitian d by d matrix; trace unchecked. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The `d` eigenvalues, first, from small to large. They have the same unit as the entries of `a`. Unit: none. Office results form one column. The XLL returns one row. For general matrices, eigenvalues keep the input unit, square roots use its square root, and Kronecker products multiply the input units, respectively.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, or the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.HERMITIAN_EIGENVALUES(2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.250000000000; 0.750000000000
```

**Method:** It uses the Jacobi rotation method on the Hermitian table.

### hermitian_eigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Call:** `=QINFO.HERMITIAN_EIGEN(d, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `a` | number range | none | Dimensionless finite Hermitian d by d matrix; trace unchecked. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The eigenvalues first, from small to large. The eigenvectors are the columns of the returned matrix. Unit: none. One row: `d` ascending eigenvalues, then `2*d*d` real/imaginary cells. Rebuild the matrix row by row; its columns are eigenvectors. Eigenvalues have the input unit; eigenvectors have no unit.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.HERMITIAN_EIGEN(2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.250000000000, 0.750000000000, 0.00000000000, 0.00000000000, 1.00000000000, 0.00000000000, 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

**Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### psd_sqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Call:** `=QINFO.PSD_SQRT(d, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `a` | number range | none | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The square root table, row-major. Multiplied by itself, it gives `a`. Unit: none. Office results form one column. The XLL returns one row. For general matrices, eigenvalues keep the input unit, square roots use its square root, and Kronecker products multiply the input units, respectively.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PSD_SQRT(2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.866025403784; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.500000000000; 0.00000000000
```

**Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.


### concurrence_pure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `=QINFO.CONCURRENCE_PURE(psi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `psi` | number range | none | Finite dimensionless ket with positive norm; four complex entries for two qubits. | Use the stated range and length. All numeric cells must be finite. |

**Result:** One number cell. One real number from 0 to 1. Unit: none.

**Errors:** `#NUM!` if `psi` does not have 4 entries, has an entry that is not finite, or has length zero. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.CONCURRENCE_PURE({1,0,0,0,0,0,1,0})
```

```text
1.00000000000
```

**Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### i_concurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `=QINFO.I_CONCURRENCE(da, db, psi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `psi` | number range | none | Exactly da*db finite dimensionless complex amplitudes with positive norm. | Use the stated range and length. All numeric cells must be finite. |

**Result:** One number cell. One real number, without units. Unit: none.

**Errors:** `#NUM!` if a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.I_CONCURRENCE(1,2,{1,0,0,0})
```

```text
0.00000000000
```

**Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Call:** `=QINFO.CONCURRENCE(rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | number range | none | Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked. | Exactly `2*4*4` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link. Unit: none.

**Errors:** `#NUM!` if `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.CONCURRENCE({1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0})
```

```text
0.00000000000
```

**Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### entanglement_of_formation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Call:** `=QINFO.ENTANGLEMENT_OF_FORMATION(rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | number range | none | Dimensionless finite Hermitian PSD 4 by 4 state; trace unchecked. | Exactly `2*4*4` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number from 0 to 1, in bits. Unit: bits.

**Errors:** `#NUM!` if `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.ENTANGLEMENT_OF_FORMATION({1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0})
```

```text
0.00000000000
```

**Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### shannon_entropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Call:** `=QINFO.SHANNON_ENTROPY(p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | number range | none | Nonempty finite nonnegative dimensionless probabilities; sum unchecked. | Use the stated range and length. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `#NUM!` if `p` is empty, has an entry that is not finite, or has a negative entry. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.SHANNON_ENTROPY({0.25,0.75})
```

```text
0.811278124459
```

**Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### von_neumann_entropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Call:** `=QINFO.VON_NEUMANN_ENTROPY(d, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.VON_NEUMANN_ENTROPY(2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.811278124459
```

**Method:** It finds the eigenvalues and takes their Shannon entropy.

### renyi_entropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Call:** `=QINFO.RENYI_ENTROPY(d, alpha, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `alpha` | number cell | none | Dimensionless finite positive order; 1 selects von Neumann entropy | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy. Unit: bits.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.RENYI_ENTROPY(2,2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.678071905113
```

**Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### relative_entropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Call:** `=QINFO.RELATIVE_ENTROPY(d, rho, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked | Exactly `2*d*d` cells. All numeric cells must be finite. |
| `sigma` | number range | none | Dimensionless finite Hermitian PSD d by d matrix; trace unchecked. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none. Unit: bits.

**Errors:** `#NUM!` if `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

`#NUM!` also occurs when `rho` has weight outside the nonzero directions of `sigma`. Use a model state that includes those directions. Excel does not return infinity for this case.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.RELATIVE_ENTROPY(2,{0.75,0,0,0,0,0,0.25,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.188721875541
```

**Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### conditional_entropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `=QINFO.CONDITIONAL_ENTROPY(da, db, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, in bits. Unit: bits.

**Errors:** `#NUM!` if a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.CONDITIONAL_ENTROPY(1,2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.00000000000
```

**Method:** It takes the entropy of the whole state minus the entropy of part B.

### mutual_information

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `=QINFO.MUTUAL_INFORMATION(da, db, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Dimensionless integer 1 through 64; dimension products at most 64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Dimensionless finite Hermitian PSD (da*db) by (da*db) matrix; trace unchecked. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `#NUM!` if a dimension is invalid, the joint matrix has the wrong size, is not finite, Hermitian or positive semidefinite, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.MUTUAL_INFORMATION(1,2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.00000000000
```

**Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.


### fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Call:** `=QINFO.FIDELITY(d, rho, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |
| `sigma` | number range | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number from 0 to 1. 1 means that the states are equal. Unit: none.

**Errors:** `#NUM!` if `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.FIDELITY(2,{0.75,0,0,0,0,0,0.25,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.933012701892
```

**Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### trace_distance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Call:** `=QINFO.TRACE_DISTANCE(d, rho, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |
| `sigma` | number range | none | Finite Hermitian d by d matrices; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number from 0 to 1 for states. 0 means that the states are equal. Unit: none.

**Errors:** `#NUM!` if `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.TRACE_DISTANCE(2,{0.75,0,0,0,0,0,0.25,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.250000000000
```

**Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### bures_distance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Call:** `=QINFO.BURES_DISTANCE(d, rho, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |
| `sigma` | number range | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number from 0 to the square root of 2. 0 means that the states are equal. Unit: none.

**Errors:** `#NUM!` if `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.BURES_DISTANCE(2,{0.75,0,0,0,0,0,0.25,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.261052384440
```

**Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### hilbert_schmidt_distance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `=QINFO.HILBERT_SCHMIDT_DISTANCE(d, rho, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |
| `sigma` | number range | none | Finite Hermitian d by d matrices; positivity and traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more. 0 means that the tables are equal. Unit: none.

**Errors:** `#NUM!` if `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.HILBERT_SCHMIDT_DISTANCE(2,{0.75,0,0,0,0,0,0.25,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.353553390593
```

**Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### jensen_shannon_divergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `=QINFO.JENSEN_SHANNON_DIVERGENCE(d, rho, sigma)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |
| `sigma` | number range | none | Finite Hermitian PSD d by d states; traces unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number from 0 to 1, in bits. Unit: bits.

**Errors:** `#NUM!` if `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.JENSEN_SHANNON_DIVERGENCE(2,{0.75,0,0,0,0,0,0.25,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.0487949406954
```

**Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.


### haar_state

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Call:** `=QINFO.HAAR_STATE(d, normals)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `normals` | number range | none | Exactly 2*d finite independent standard normals with nonzero norm. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. A ket of length 1. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, or all the numbers are zero. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.HAAR_STATE(2,{0.4,-0.3,0.2,0.7})
```

```text
0.452910813658; -0.339683110243; 0.226455406829; 0.792593923901
```

**Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### haar_unitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Call:** `=QINFO.HAAR_UNITARY(d, normals)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `normals` | number range | none | Exactly 2*d*d finite independent standard normals; columns independent. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. A unitary table, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, or two columns depend on each other, so that one has length zero after the other is removed. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.HAAR_UNITARY(2,{0.4,-0.3,0.2,0.7,0.1,0.5,-0.6,0.2})
```

```text
0.560112033611; -0.420084025208; -0.480292106428; 0.528321317071; 0.140028008403; 0.700140042014; 0.264160658535; 0.648394343678
```

**Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.


### partial_transpose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Call:** `=QINFO.PARTIAL_TRANSPOSE(da, db, which, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Positive integer dimensions with da*db<=64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Positive integer dimensions with da*db<=64 | Use the stated range and length. All numeric cells must be finite. |
| `which` | number cell | none | Enum A=0, B=1 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite (da*db) squared complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The flipped table, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite. The subsystem code must be 0 or 1. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PARTIAL_TRANSPOSE(1,2,1,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.750000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It swaps the row and column positions inside the chosen part.

### negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Call:** `=QINFO.NEGATIVITY(da, db, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Positive integer dimensions with da*db<=64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Positive integer dimensions with da*db<=64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian bipartite matrix; trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, without units. 0 means that the test finds no entanglement. Unit: none.

**Errors:** `#NUM!` if a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.NEGATIVITY(1,2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.00000000000
```

**Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### log_negativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Call:** `=QINFO.LOG_NEGATIVITY(da, db, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Positive integer dimensions with da*db<=64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Positive integer dimensions with da*db<=64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian bipartite matrix with nonzero trace norm. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, in bits. Unit: bits.

**Errors:** `#NUM!` if the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.LOG_NEGATIVITY(1,2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.00000000000
```

**Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `=QINFO.REALIGN(da, db, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Positive integers with da*db<=64 and da*da<=64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Positive integers with da*db<=64 and da*da<=64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian bipartite matrix. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The new table, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.REALIGN(1,2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.750000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.250000000000; 0.00000000000
```

**Method:** It moves each entry to a new row and column by a fixed rule.

### ccnr_norm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `=QINFO.CCNR_NORM(da, db, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `da` | number cell | none | Positive integers with da*db<=64 and da*da<=64 | Use the stated range and length. All numeric cells must be finite. |
| `db` | number cell | none | Positive integers with da*db<=64 and da*da<=64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Finite Hermitian bipartite matrix; positivity and trace unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*(da*db)*(da*db)` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, without units. Unit: none.

**Errors:** `#NUM!` if a size or `rho` is not valid, or the eigenvalue steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.CCNR_NORM(1,2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.790569415042
```

**Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.


### superoperator_from_choi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `=QINFO.SUPEROPERATOR_FROM_CHOI(d, choi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..8 | Use the stated range and length. All numeric cells must be finite. |
| `choi` | number range | none | Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d^4` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The superoperator. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is not valid, `choi` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.SUPEROPERATOR_FROM_CHOI(1,{1,0})
```

```text
1.00000000000; 0.00000000000
```

**Method:** It copies each entry to a new place by a fixed rule.

### choi_from_superoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `=QINFO.CHOI_FROM_SUPEROPERATOR(d, superop)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..8 | Use the stated range and length. All numeric cells must be finite. |
| `superop` | number range | none | Exactly d^4 finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d^4` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The Choi matrix. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is not valid, `superop` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.CHOI_FROM_SUPEROPERATOR(1,{1,0})
```

```text
1.00000000000; 0.00000000000
```

**Method:** It copies each entry to a new place by a fixed rule.

### trace_preserving_defect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `=QINFO.TRACE_PRESERVING_DEFECT(d, choi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..8 | Use the stated range and length. All numeric cells must be finite. |
| `choi` | number range | none | Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d^4` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, without units. Unit: none.

**Errors:** `#NUM!` if `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.TRACE_PRESERVING_DEFECT(1,{1,0})
```

```text
0.00000000000
```

**Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### unital_defect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `=QINFO.UNITAL_DEFECT(d, choi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..8 | Use the stated range and length. All numeric cells must be finite. |
| `choi` | number range | none | Exactly d^4 finite complex entries; positivity unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d^4` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number, 0 or more, without units. Unit: none.

**Errors:** `#NUM!` if `d` is not valid, or `choi` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.UNITAL_DEFECT(1,{1,0})
```

```text
0.00000000000
```

**Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### choi_from_kraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Call:** `=QINFO.CHOI_FROM_KRAUS(d, kraus)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..8 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |

**Result:** A numeric spill range. The Choi matrix, row-major. It is not divided by `d`. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.CHOI_FROM_KRAUS(1,{1,0})
```

```text
1.00000000000; 0.00000000000
```

**Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### superoperator_from_kraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Call:** `=QINFO.SUPEROPERATOR_FROM_KRAUS(d, kraus)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..8 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | Nonempty finite complex d*d blocks; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |

**Result:** A numeric spill range. The table, row-major. It works on a state that is stored column by column. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.SUPEROPERATOR_FROM_KRAUS(1,{1,0})
```

```text
1.00000000000; 0.00000000000
```

**Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### ptm_from_kraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Call:** `=QINFO.PTM_FROM_KRAUS(n_qubits, kraus)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n_qubits` | number cell | none | Integer 1..3 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | Nonempty finite complex (2^n_qubits) squared blocks. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |

**Result:** A numeric spill range. The real table, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PTM_FROM_KRAUS(1,{1,0,0,0,0,0,1,0})
```

```text
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000
```

**Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### kraus_from_choi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Call:** `=QINFO.KRAUS_FROM_CHOI(d, choi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..8 | Use the stated range and length. All numeric cells must be finite. |
| `choi` | number range | none | Exactly d^4 finite Hermitian PSD complex entries; trace preservation unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d^4` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The number of operators, and the operators in the result. The operators are not unique. Unit: none. One row: operator count, then consecutive interleaved complex blocks. Remove the count before using the operators as input.

**Errors:** `#NUM!` if `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.KRAUS_FROM_CHOI(1,{1,0})
```

```text
1.00000000000, 1.00000000000, 0.00000000000
```

**Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### stinespring_from_kraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `=QINFO.STINESPRING_FROM_KRAUS(d, kraus)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | n nonempty finite d*d blocks with d*n<=64; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |

**Result:** A numeric spill range. The number of operators, and the tall table in the result. Unit: none. Office results form one column. The XLL returns one row. The Office result starts with the operator count, followed by interleaved complex entries. The XLL uses the same leading cell. Remove it before using the entries as input.

**Errors:** `#NUM!` if `d` is not valid, `kraus` is empty, incomplete or not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.STINESPRING_FROM_KRAUS(1,{1,0})
```

```text
1.00000000000; 0.00000000000
```

**Method:** It places the operators one above the other in a fixed order.

### kraus_from_stinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `=QINFO.KRAUS_FROM_STINESPRING(d, n, v)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Positive integers with d*n<=64 | Use the stated range and length. All numeric cells must be finite. |
| `n` | number cell | none | Positive integers with d*n<=64 | Use the stated range and length. All numeric cells must be finite. |
| `v` | number range | none | Exactly n*d*d finite complex entries; isometry unchecked. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*n*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The `n` operators. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.KRAUS_FROM_STINESPRING(1,1,{1,0})
```

```text
1.00000000000; 0.00000000000
```

**Method:** It cuts the tall table into blocks of `d` rows.

### complementary_channel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `=QINFO.COMPLEMENTARY_CHANNEL(d, kraus, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `kraus` | number range | none | n nonempty finite d*d blocks with d*n<=64 | Nonempty complete blocks of `2*d*d` cells; for PTM, `d=2^n_qubits`. All numeric cells must be finite. |
| `rho` | number range | none | Exactly d*d finite complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** A numeric spill range. The number of operators `n`, and the `n` by `n` table in the result. Unit: none. Office results form one column. The XLL returns one row. The Office result starts with the operator count, followed by interleaved complex entries. The XLL uses the same leading cell. Remove it before using the entries as input.

**Errors:** `#NUM!` if `d` is outside 1 to 64, the operators are empty, incomplete or not finite, `d*n` is above 64, or `rho` has the wrong size or is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.COMPLEMENTARY_CHANNEL(1,{1,0},{1,0})
```

```text
1.00000000000; 0.00000000000
```

**Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.


### density_from_ket

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Call:** `=QINFO.DENSITY_FROM_KET(d, ket)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `ket` | number range | none | Exactly d finite complex amplitudes; zero is accepted. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Use the stated range and length. All numeric cells must be finite. |

**Result:** A numeric spill range. The density matrix, row-major. Unit: none. Office results form one column. The XLL returns one row.

**Errors:** `#NUM!` if `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.DENSITY_FROM_KET(2,{1,0,0,0})
```

```text
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000
```

**Method:** It multiplies the ket by its own conjugate, entry by entry.

### purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Call:** `=QINFO.PURITY(d, rho)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number cell | none | Integer 1..64 | Use the stated range and length. All numeric cells must be finite. |
| `rho` | number range | none | Exactly d*d finite Hermitian complex entries. Ranges flatten row by row; complex entries interleave real/imaginary parts. | Exactly `2*d*d` cells. All numeric cells must be finite. |

**Result:** One number cell. One real number. For a normal state it is from 1 divided by `d` up to 1. Unit: none.

**Errors:** `#NUM!` if `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian. Correct the named input. If the eigenvalue steps do not converge, check the matrix and try a better-scaled input. `#VALUE!` means another binding failure; reload the add-in and report the call if it continues.

**Example:** Enter this formula in an empty area. Results below use 12 significant digits. Commas separate columns; semicolons separate rows.

```excel
=QINFO.PURITY(2,{0.75,0,0,0,0,0,0.25,0})
```

```text
0.625000000000
```

**Method:** It takes the trace of `rho` times `rho`.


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

Leave the spill area empty. Excel shows `#SPILL!` if other cells block an array result. Check the spill area before you change a valid input.

## Number types

Both add-ins use double precision (`f64`), about 15 to 16 decimal digits. There is no single-precision worksheet mode. Integer inputs must have no fractional part. Probabilities are fractions, not percentages. Use trace-1 density matrices for state results. Functions do not normalize them unless stated.

## Accuracy

The core calculations were compared with independent 60-digit calculations in mpmath. Most were also compared with NumPy and SciPy in double precision. The original 31-function report measures error divided by the number spacing and an input/output scale. Its largest double-precision value is 498203.962 for Bures distance, about `1.11e-10` times that scale. This is a measured result, not a bound for all inputs. Bures distance can lose about half the digits near equal states.

The Office binding and XLL are also checked against native results bit for bit. The [validation report](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/validation-report.json) gives the original measurements.

## Release notes

### Unreleased

The Excel add-ins are in this repository. Build them from a checkout. There is no registry package. They provide the quantum-information functions described above.

See the full [release notes](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues). Include the formula, input values and add-in type.

## Technical notes

### Status

Nothing is published: no AppSource listing or npm package. The private add-in is
for owner builds and sideloading. The Excel XLL chain follows; its separate native
binding is described in [excel-xll.md](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel-xll.md).

| Part | Content | Status |
| --- | --- | --- |
| 1–3 | Engine, error mapping, and 54 worksheet bindings | implemented |
| 4 | Generated metadata, manifest, shared runtime, build | implemented |
| 5 | Document and checked Node example | implemented |

### How it works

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

### Lint and tests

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
