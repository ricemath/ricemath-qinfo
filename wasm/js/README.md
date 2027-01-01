# @ricemath/qinfo, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-qinfo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-qinfo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-qinfo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-qinfo/blob/main/vb/README.md)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system needs numbers that say what state it is in, how much noise hurts it, and how strongly its parts are linked. This library gives those numbers. Students, researchers and engineers use it, and so do programmers who write tools for them. For example, you can give the library the description of two atoms and ask how strongly they are linked. The library gives you one number between 0 and 1. The library does not make random numbers and does not use a network. You give it plain lists of numbers, and it gives you plain numbers back.

This package is the JavaScript and TypeScript form of the library. It has type definitions for TypeScript. Every number comes from a packaged WebAssembly file (`qinfo.wasm`). The JavaScript wrapper calculates nothing.

## Install

```sh
npm install @ricemath/qinfo
```

- Version: 0.1.1 is the release on npm today (released on 2026-12-10).
- Node: use Node 22 or later.
- Browser: use any browser that runs WebAssembly and ES modules (`import`). A bundler is optional.
- Platforms: the package has no native part, so it runs on every system that has Node or such a browser.
- The package is an ES module only. Use `import`, not `require`.

The import line is:

```js
import { load, QinfoError, KIND } from "@ricemath/qinfo";
```

## Quick start

### Node

This program uses the Bell state of two qubits (two linked qubits).
A matrix is a flat row-major array: the entries of the first row, then the second row, and so on.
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
console.log(a.join(" "));
console.log(m.f64.vonNeumannEntropy(2, a));
console.log(m.f64.negativity(2, 2, bell));
```

Printed result:

```text
0.5 0 0 0 0 0 0.5 0
1
0.5
```

### Browser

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

### An error

A call with a wrong input throws a `QinfoError`. This program gives `purity` a table that is too short.

```js
import { load, QinfoError } from "@ricemath/qinfo";

const m = await load();
try {
  m.f64.purity(2, [1, 0, 0]);
} catch (error) {
  if (!(error instanceof QinfoError)) throw error;
  console.log(error.kindName);
  console.log(error.field);
  console.log(error.reason);
  console.log(error.code, error.kind, error.position);
}
```

Printed result:

```text
invalid_input
rho
has the wrong length
513 1 1
```

## Words to know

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

## Functions

The package exports `load`, `QinfoError` and `KIND`. `load()` returns an object with the members `version`, `exports`, `functionNames`, `f64` and `f32`.

`m.f64` calculates in double precision. `m.f32` has the same functions in single precision: it rounds each input to single precision, and its results are single-precision values in JavaScript numbers.

`m.f64.call(name, ints, args)` calls a module function by its name. Use the functions below instead.

| Function | What it does |
| --- | --- |
| [`blochVector`](#blochvector) | Tells you where the state of one qubit sits in the Bloch ball. |
| [`densityFromBloch`](#densityfrombloch) | Builds the density matrix of one qubit from its three Bloch numbers. |
| [`pauliExpectation`](#pauliexpectation) | Tells you the average result of a Pauli measurement on a state. |
| [`gellMannVector`](#gellmannvector) | Tells you the coordinates of a state that has more than two levels. |
| [`densityFromGellMann`](#densityfromgellmann) | Builds a density matrix back from the coordinates of `gell_mann_vector`. |
| [`qubitChannelKraus`](#qubitchannelkraus) | Gives you the Kraus operators of a common kind of noise on one qubit. |
| [`pauliChannelKraus`](#paulichannelkraus) | Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. |
| [`generalizedAmplitudeDampingKraus`](#generalizedamplitudedampingkraus) | Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. |
| [`applyKraus`](#applykraus) | Applies a channel to a state and gives you the new state. |
| [`depolarize`](#depolarize) | Mixes a state with pure noise. |
| [`processFidelity`](#processfidelity) | Tells you how close a noisy channel is to the gate that you wanted. |
| [`averageGateFidelity`](#averagegatefidelity) | Tells you how well a channel acts on an average input, compared with the gate that you wanted. |
| [`kron`](#kron) | Joins two systems into one bigger system. |
| [`partialTrace`](#partialtrace) | Cuts one part away from a two-part system and keeps the other. |
| [`partialTraceMulti`](#partialtracemulti) | Cuts away any set of parts from a system that has many parts. |
| [`permuteSubsystems`](#permutesubsystems) | Changes the order of the parts of a system. |
| [`concurrence`](#concurrence) | Tells you how strongly two qubits are linked. |
| [`entanglementOfFormation`](#entanglementofformation) | Tells you how many bits of entanglement two qubits hold. |
| [`concurrencePure`](#concurrencepure) | Tells you how strongly two qubits are linked when you know their pure state exactly. |
| [`iConcurrence`](#iconcurrence) | Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. |
| [`partialTranspose`](#partialtranspose) | Flips one part of a two-part state and keeps the other. |
| [`negativity`](#negativity) | Tells you how entangled two parts are, for parts of any size. |
| [`logNegativity`](#lognegativity) | Tells you the entanglement of two parts as a number of bits. |
| [`realign`](#realign) | Rearranges the entries of a two-part state into a new table. |
| [`ccnrNorm`](#ccnrnorm) | Gives you a number that can show that a state is entangled. |
| [`fidelity`](#fidelity) | Tells you how much two states look alike. |
| [`traceDistance`](#tracedistance) | Tells you how well an observer can tell two states apart. |
| [`buresDistance`](#buresdistance) | Tells you how far apart two states are, as a true distance that comes from the fidelity. |
| [`hilbertSchmidtDistance`](#hilbertschmidtdistance) | Tells you how far apart two tables are, entry by entry. |
| [`jensenShannonDivergence`](#jensenshannondivergence) | Tells you how different two states are, on a scale from 0 to 1 bit. |
| [`hermitianEigenvalues`](#hermitianeigenvalues) | Gives you the eigenvalues of a Hermitian table, from small to large. |
| [`hermitianEigen`](#hermitianeigen) | Gives you the eigenvalues and the eigenvectors of a Hermitian table. |
| [`psdSqrt`](#psdsqrt) | Gives you the square root of a table that has no negative eigenvalue. |
| [`shannonEntropy`](#shannonentropy) | Tells you how uncertain a set of chances is. |
| [`vonNeumannEntropy`](#vonneumannentropy) | Tells you how mixed a quantum state is. |
| [`renyiEntropy`](#renyientropy) | Tells you how mixed a state is, with a setting that you choose. |
| [`relativeEntropy`](#relativeentropy) | Tells you how bad it is to take one state for another. |
| [`conditionalEntropy`](#conditionalentropy) | Tells you how much uncertainty is left in part A when you know part B. |
| [`mutualInformation`](#mutualinformation) | Tells you how much part A and part B know about each other. |
| [`haarState`](#haarstate) | Turns random numbers into a random pure state of a system. |
| [`haarUnitary`](#haarunitary) | Turns random numbers into a random rotation of a system. |
| [`choiFromKraus`](#choifromkraus) | Turns the Kraus operators of a channel into one big table, the Choi matrix. |
| [`superoperatorFromKraus`](#superoperatorfromkraus) | Turns the Kraus operators of a channel into a table that you can multiply by a state. |
| [`ptmFromKraus`](#ptmfromkraus) | Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. |
| [`krausFromChoi`](#krausfromchoi) | Turns the Choi matrix of a channel back into Kraus operators. |
| [`superoperatorFromChoi`](#superoperatorfromchoi) | Changes the Choi matrix of a channel into its superoperator. |
| [`choiFromSuperoperator`](#choifromsuperoperator) | Changes the superoperator of a channel into its Choi matrix. |
| [`tracePreservingDefect`](#tracepreservingdefect) | Tells you how far a channel is from keeping the total chance equal to 1. |
| [`unitalDefect`](#unitaldefect) | Tells you how far a channel is from keeping the fully mixed state unchanged. |
| [`stinespringFromKraus`](#stinespringfromkraus) | Packs the Kraus operators of a channel into one tall table. |
| [`krausFromStinespring`](#krausfromstinespring) | Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. |
| [`complementaryChannel`](#complementarychannel) | Tells you what the surroundings of a system learn when a channel acts on it. |
| [`densityFromKet`](#densityfromket) | Turns the list of numbers of a pure state into its density matrix. |
| [`purity`](#purity) | Tells you how pure a state is. |

### `blochVector`

- **In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

- **Call:** `m.f64.blochVector(rho)`. Signature: `blochVector(rho: Matrix): number[]`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `Matrix` | none | Density matrix of one qubit: flat row-major array of `re, im` pairs. | 8 finite numbers; Hermitian. |

- **Result:** `number[]` with 3 numbers `x, y, z`, no unit. For a normal state each is from -1 to 1.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const zero = [1, 0, 0, 0, 0, 0, 0, 0]; // the state |0>
const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
console.log(m.f64.blochVector(plus).join(" "));
console.log(m.f64.blochVector(zero).join(" "));
```

  Printed result:

```text
1 0 0
0 0 1
```

- **Method:** It reads the Pauli X, Y and Z values straight from the entries of the table.

### `densityFromBloch`

- **In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

- **Call:** `m.f64.densityFromBloch(r)`. Signature: `densityFromBloch(r: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | `Matrix` | none | The Bloch vector `x, y, z`. | 3 finite numbers; the function does not check that the length is at most 1. |

- **Result:** `Float64Array` with 8 numbers: the 2 by 2 density matrix, row-major, as `re, im` pairs.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when a number of `r` is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

console.log(m.f64.densityFromBloch([0, 0, 1]).join(" "));
```

  Printed result:

```text
1 0 0 0 0 0 0 0
```

- **Method:** It adds the identity and x, y and z times the Pauli matrices, and halves the sum.

### `pauliExpectation`

- **In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

- **Call:** `m.f64.pauliExpectation(paulis, rho)`. Signature: `pauliExpectation(paulis: string, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `paulis` | `string` | none | Pauli letters, the first letter for the first qubit. | 1 to 6 letters from `I`, `X`, `Y`, `Z`. |
  | `rho` | `Matrix` | none | Density matrix of the qubits. | `2 * 4^n` finite numbers for `n` letters; Hermitian. |

- **Result:** `number`, no unit. For a normal state it is from -1 to 1.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when the list of Pauli letters is empty or longer than 6, or `rho` has the wrong length, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.pauliExpectation("XX", bell));
console.log(m.f64.pauliExpectation("ZZ", bell));
console.log(m.f64.pauliExpectation("XZ", bell));
```

  Printed result:

```text
1
1
0
```

- **Method:** It sums the matching entries of `rho` with their signs, and it never builds the big Pauli table.

### `gellMannVector`

- **In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

- **Call:** `m.f64.gellMannVector(d, rho)`. Signature: `gellMannVector(d: number, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 2 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `Float64Array` with `d * d - 1` numbers, no unit. For `d` = 2 they are the three Bloch numbers.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 2 to 64, `rho` has the wrong length, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
console.log(m.f64.gellMannVector(2, plus).join(" "));
```

  Printed result:

```text
1 0 0
```

- **Method:** It takes the trace of `rho` times each of the Gell-Mann matrices.

### `densityFromGellMann`

- **In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

- **Call:** `m.f64.densityFromGellMann(d, r)`. Signature: `densityFromGellMann(d: number, r: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 2 to 64. |
  | `r` | `Matrix` | none | The Gell-Mann coordinates. | `d * d - 1` finite numbers. |

- **Result:** `Float64Array` with `2 * d * d` numbers: the density matrix with trace 1, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

console.log(m.f64.densityFromGellMann(2, [1, 0, 0]).join(" "));
```

  Printed result:

```text
0.5 0 0.5 0 0.5 0 0.5 0
```

- **Method:** It adds the identity divided by `d` and each coordinate times its Gell-Mann matrix, halved.

### `qubitChannelKraus`

- **In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

- **Call:** `m.f64.qubitChannelKraus(channel, p)`. Signature: `qubitChannelKraus(channel: Channel, p: number): Kraus`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `channel` | `Channel` | none | The kind of noise. | `"BitFlip"`, `"PhaseFlip"`, `"BitPhaseFlip"`, `"Depolarizing"`, `"AmplitudeDamping"` or `"PhaseDamping"`. |
  | `p` | `number` | none | Strength of the noise. | Finite, 0 to 1. |

- **Result:** `Kraus`: an object with `count` (2 to 4) and `operators` (`Float64Array`, each operator 4 complex entries, row-major).
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `p` is not finite or is outside 0 to 1. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(k.count);
console.log(k.operators.join(" "));
```

  Printed result:

```text
2
0.8660254037844386 0 0 0 0 0 0.8660254037844386 0 0 0 0.5 0 0.5 0 0 0
```

- **Method:** It writes the standard operators of the chosen noise, scaled by the square roots of `p` and 1 - `p`.

### `pauliChannelKraus`

- **In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

- **Call:** `m.f64.pauliChannelKraus(px, py, pz)`. Signature: `pauliChannelKraus(px: number, py: number, pz: number): Kraus`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `px` | `number` | none | Chance of an X error. | Finite, 0 to 1. |
  | `py` | `number` | none | Chance of a Y error. | Finite, 0 to 1. |
  | `pz` | `number` | none | Chance of a Z error. | Finite, 0 to 1; `px + py + pz` at most 1. |

- **Result:** `Kraus`: an object with `count` (4) and `operators` (`Float64Array`, 4 operators of 4 complex entries).
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when a chance is not finite or is outside 0 to 1, the sum is more than 1. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.pauliChannelKraus(0.1, 0.1, 0.1);
console.log(k.count);
console.log(k.operators.join(" "));
```

  Printed result:

```text
4
0.8366600265340756 0 0 0 0 0 0.8366600265340756 0 0 0 0.31622776601683794 0 0.31622776601683794 0 0 0 0 0 0 -0.31622776601683794 0 0.31622776601683794 0 0 0.31622776601683794 0 0 0 0 0 -0.31622776601683794 0
```

- **Method:** It scales the identity and the three Pauli matrices by the square roots of the chances.

### `generalizedAmplitudeDampingKraus`

- **In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

- **Call:** `m.f64.generalizedAmplitudeDampingKraus(gamma, p)`. Signature: `generalizedAmplitudeDampingKraus(gamma: number, p: number): Kraus`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `number` | none | The damping. | Finite, 0 to 1. |
  | `p` | `number` | none | Share of the first level in the final state. | Finite, 0 to 1. |

- **Result:** `Kraus`: an object with `count` (4) and `operators` (`Float64Array`, 4 operators of 4 complex entries).
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `gamma` or `p` is not finite or is outside 0 to 1. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.generalizedAmplitudeDampingKraus(0.5, 0.5);
console.log(k.count);
console.log(k.operators.join(" "));
```

  Printed result:

```text
4
0.7071067811865476 0 0 0 0 0 0.5000000000000001 0 0 0 0.5000000000000001 0 0 0 0 0 0.5000000000000001 0 0 0 0 0 0.7071067811865476 0 0 0 0 0 0.5000000000000001 0 0 0
```

- **Method:** It writes the four standard operators of this noise from `gamma` and `p`.

### `applyKraus`

- **In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

- **Call:** `m.f64.applyKraus(d, kraus, rho)`. Signature: `applyKraus(d: number, kraus: Matrix, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `d * d` complex entries after the other. | At least one whole block; finite numbers. |
  | `rho` | `Matrix` | none | The state: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers. |

- **Result:** `Float64Array` with `2 * d * d` numbers: the new table, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong length or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
const k = m.f64.qubitChannelKraus("PhaseFlip", 0.5);
console.log(m.f64.applyKraus(2, k.operators, plus).join(" "));
```

  Printed result:

```text
0.5000000000000001 0 0 0 0 0 0.5000000000000001 0
```

- **Method:** It sums K times `rho` times the conjugate transpose of K, for each operator K.

### `depolarize`

- **In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

- **Call:** `m.f64.depolarize(d, p, rho)`. Signature: `depolarize(d: number, p: number, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `p` | `number` | none | Share of noise. 0 keeps the state; 1 gives the fully mixed state. | Finite, 0 to 1. |
  | `rho` | `Matrix` | none | The state: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers. |

- **Result:** `Float64Array` with `2 * d * d` numbers: the new table, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong length or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const zero = [1, 0, 0, 0, 0, 0, 0, 0]; // the state |0>
console.log(m.f64.depolarize(2, 0.5, zero).join(" "));
```

  Printed result:

```text
0.75 0 0 0 0 0 0.25 0
```

- **Method:** It computes (1 - `p`) times `rho` plus `p` times the trace of `rho` times the identity divided by `d`.

### `processFidelity`

- **In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

- **Call:** `m.f64.processFidelity(d, kraus, target)`. Signature: `processFidelity(d: number, kraus: Matrix, target: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `d * d` complex entries after the other. | At least one whole block; finite numbers. |
  | `target` | `Matrix` | none | The wanted gate: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers. |

- **Result:** `number`, from 0 to 1, no unit. 1 means that the channel is the gate.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const id2 = [1, 0, 0, 0, 0, 0, 1, 0]; // the identity gate
const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(m.f64.processFidelity(2, k.operators, id2));
```

  Printed result:

```text
0.7499999999999999
```

- **Method:** It sums the squared sizes of the traces of the target times each operator, and divides by `d` squared.

### `averageGateFidelity`

- **In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

- **Call:** `m.f64.averageGateFidelity(d, kraus, target)`. Signature: `averageGateFidelity(d: number, kraus: Matrix, target: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `d * d` complex entries after the other. | At least one whole block; finite numbers. |
  | `target` | `Matrix` | none | The wanted gate: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers. |

- **Result:** `number`, from 0 to 1, no unit. 1 means a perfect gate.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when the same inputs are wrong as for `process_fidelity`. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const id2 = [1, 0, 0, 0, 0, 0, 1, 0]; // the identity gate
const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(m.f64.averageGateFidelity(2, k.operators, id2));
```

  Printed result:

```text
0.8333333333333334
```

- **Method:** It computes (`d` times the process fidelity + 1) divided by (`d` + 1).

### `kron`

- **In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

- **Call:** `m.f64.kron(da, a, db, b)`. Signature: `kron(da: number, a: Matrix, db: number, b: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of table `a`. | Whole number, at least 1; `da * db` at most 64. |
  | `a` | `Matrix` | none | First table, row-major `re, im` pairs. | `2 * da * da` finite numbers. |
  | `db` | `number` | none | Size of table `b`. | Whole number, at least 1; `da * db` at most 64. |
  | `b` | `Matrix` | none | Second table, row-major `re, im` pairs. | `2 * db * db` finite numbers. |

- **Result:** `Float64Array` with `2 * (da * db)^2` numbers: the joint table, row-major. The first system is the most significant.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const x = [0, 0, 1, 0, 1, 0, 0, 0]; // the Pauli matrix X
const z = [1, 0, 0, 0, 0, 0, -1, 0]; // the Pauli matrix Z
console.log(m.f64.kron(2, x, 2, z).join(" "));
```

  Printed result:

```text
0 0 0 0 1 0 0 0 0 0 0 0 0 0 -1 0 1 0 0 0 0 0 0 0 0 0 -1 0 0 0 0 0
```

- **Method:** It multiplies each entry of `a` by the whole table `b`.

### `partialTrace`

- **In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

- **Call:** `m.f64.partialTrace(da, db, keep, rho)`. Signature: `partialTrace(da: number, db: number, keep: Subsystem, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `keep` | `"A"` or `"B"` | none | The part to keep. | `"A"` or `"B"`. |
  | `rho` | `Matrix` | none | Joint table of both parts: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers. |

- **Result:** `Float64Array` with the table of the kept part, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `da` or `db` is outside its range, `rho` has the wrong length or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.partialTrace(2, 2, "A", bell).join(" "));
```

  Printed result:

```text
0.5 0 0 0 0 0 0.5 0
```

- **Method:** It sums the entries that have the same position in the part that you drop.

### `partialTraceMulti`

- **In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

- **Call:** `m.f64.partialTraceMulti(dims, keep, rho)`. Signature: `partialTraceMulti(dims: Matrix, keep: ArrayLike<boolean>, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dims` | `Matrix` | none | The size of each part. | Not empty; each at least 1; product at most 64. |
  | `keep` | `boolean[]` | none | One value for each part: `true` keeps the part. | Same length as `dims`. |
  | `rho` | `Matrix` | none | Joint table of both parts: flat row-major array of `re, im` pairs. | `2 * (product of dims)^2` finite numbers. |

- **Result:** `Float64Array` with the table of the kept parts, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong length or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.partialTraceMulti([2, 2], [true, false], bell).join(" "));
```

  Printed result:

```text
0.5 0 0 0 0 0 0.5 0
```

- **Method:** It sums over the parts that you drop.

### `permuteSubsystems`

- **In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

- **Call:** `m.f64.permuteSubsystems(dims, perm, rho)`. Signature: `permuteSubsystems(dims: Matrix, perm: Matrix, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dims` | `Matrix` | none | The size of each part. | Not empty; each at least 1; product at most 64. |
  | `perm` | `Matrix` | none | The new order. Output part `s` is input part `perm[s]`. | A re-ordering of 0 up to the number of parts. |
  | `rho` | `Matrix` | none | Joint table of both parts: flat row-major array of `re, im` pairs. | `2 * (product of dims)^2` finite numbers. |

- **Result:** `Float64Array` with the reordered table, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong length or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const rho = new Array(32).fill(0);
[0.4, 0.3, 0.2, 0.1].forEach((v, i) => { rho[10 * i] = v; }); // diagonal state
const out = m.f64.permuteSubsystems([2, 2], [1, 0], rho);
console.log([0, 1, 2, 3].map((i) => out[10 * i]).join(" ")); // the diagonal
```

  Printed result:

```text
0.4 0.2 0.3 0.1
```

- **Method:** It moves each entry to the place that the new order gives.

### `concurrence`

- **In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

- **Call:** `m.f64.concurrence(rho)`. Signature: `concurrence(rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `Matrix` | none | Density matrix of two qubits: flat row-major array of `re, im` pairs. | 32 finite numbers; Hermitian. |

- **Result:** `number` from 0 to 1, no unit. 0 means no entanglement; 1 means the strongest link.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `rho` has the wrong length, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.concurrence(bell));
```

  Printed result:

```text
0.9999999999999998
```

- **Method:** It uses the formula of Wootters, which takes the four square roots of the eigenvalues of a product with the flipped state.

### `entanglementOfFormation`

- **In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

- **Call:** `m.f64.entanglementOfFormation(rho)`. Signature: `entanglementOfFormation(rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rho` | `Matrix` | none | Density matrix of two qubits: flat row-major array of `re, im` pairs. | 32 finite numbers; Hermitian. |

- **Result:** `number` from 0 to 1, in bits.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `rho` has the wrong length, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.entanglementOfFormation(bell));
```

  Printed result:

```text
0.9999999999999997
```

- **Method:** It computes the concurrence and puts it into the binary entropy formula of Wootters.

### `concurrencePure`

- **In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

- **Call:** `m.f64.concurrencePure(psi)`. Signature: `concurrencePure(psi: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `psi` | `Matrix` | none | Ket of two qubits: flat array of `re, im` pairs. | 8 finite numbers; need not be normal; length not zero. |

- **Result:** `number` from 0 to 1, no unit.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `psi` does not have 4 entries, has an entry that is not finite, or has length zero. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const psi = [Math.SQRT1_2, 0, 0, 0, 0, 0, Math.SQRT1_2, 0];
console.log(m.f64.concurrencePure(psi));
```

  Printed result:

```text
1
```

- **Method:** It computes twice the size of (first times last minus the two middle entries), divided by the squared length.

### `iConcurrence`

- **In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

- **Call:** `m.f64.iConcurrence(da, db, psi)`. Signature: `iConcurrence(da: number, db: number, psi: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1. |
  | `psi` | `Matrix` | none | Ket: flat array of `re, im` pairs. | `2 * da * db` finite numbers; length not zero. |

- **Result:** `number`, no unit.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const psi = [Math.SQRT1_2, 0, 0, 0, 0, 0, Math.SQRT1_2, 0];
console.log(m.f64.iConcurrence(2, 2, psi));
```

  Printed result:

```text
1
```

- **Method:** It sums the squares of all 2 by 2 minors of the ket written as a table.

### `partialTranspose`

- **In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

- **Call:** `m.f64.partialTranspose(da, db, which, rho)`. Signature: `partialTranspose(da: number, db: number, which: Subsystem, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `which` | `"A"` or `"B"` | none | The part to flip. | `"A"` or `"B"`. |
  | `rho` | `Matrix` | none | Joint table of both parts: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers. |

- **Result:** `Float64Array` with the flipped table, row-major, same size as `rho`.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `da` or `db` is outside its range, `rho` has the wrong length or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.partialTranspose(2, 2, "B", bell).join(" "));
```

  Printed result:

```text
0.5 0 0 0 0 0 0 0 0 0 0 0 0.5 0 0 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0 0 0.5 0
```

- **Method:** It swaps the row and column positions inside the chosen part.

### `negativity`

- **In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

- **Call:** `m.f64.negativity(da, db, rho)`. Signature: `negativity(da: number, db: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `rho` | `Matrix` | none | Joint density matrix: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers; Hermitian. |

- **Result:** `number`, 0 or more, no unit. 0 means that the test finds no entanglement.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when a size is outside its range, `rho` has the wrong length, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.negativity(2, 2, bell));
```

  Printed result:

```text
0.5
```

- **Method:** It sums the sizes of the negative eigenvalues of the partial transpose.

### `logNegativity`

- **In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

- **Call:** `m.f64.logNegativity(da, db, rho)`. Signature: `logNegativity(da: number, db: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `rho` | `Matrix` | none | Joint density matrix: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers; Hermitian. |

- **Result:** `number`, 0 or more, in bits.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.logNegativity(2, 2, bell));
```

  Printed result:

```text
1
```

- **Method:** It takes the base-2 logarithm of the sum of the sizes of the eigenvalues of the partial transpose.

### `realign`

- **In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

- **Call:** `m.f64.realign(da, db, rho)`. Signature: `realign(da: number, db: number, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` and `da * da` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `rho` | `Matrix` | none | Joint density matrix: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers; Hermitian. |

- **Result:** `Float64Array` with `2 * da^2 * db^2` numbers: the realigned table, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when a size is not valid, `rho` has the wrong length, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.realign(2, 2, bell).join(" "));
```

  Printed result:

```text
0.5 0 0 0 0 0 0 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0.5 0 0 0 0 0 0 0 0 0 0.5 0
```

- **Method:** It moves each entry to a new row and column by a fixed rule.

### `ccnrNorm`

- **In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

- **Call:** `m.f64.ccnrNorm(da, db, rho)`. Signature: `ccnrNorm(da: number, db: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` and `da * da` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `rho` | `Matrix` | none | Joint density matrix: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers; Hermitian. |

- **Result:** `number`, 0 or more, no unit.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when a size or `rho` is not valid. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.ccnrNorm(2, 2, bell));
```

  Printed result:

```text
2
```

- **Method:** It sums the square roots of the eigenvalues of the realigned table times its conjugate transpose.

### `fidelity`

- **In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

- **Call:** `m.f64.fidelity(d, rho, sigma)`. Signature: `fidelity(d: number, rho: Matrix, sigma: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; density matrix. |
  | `sigma` | `Matrix` | none | Second density matrix, in the same form as `rho`. | `2 * d * d` finite numbers; density matrix. |

- **Result:** `number` from 0 to 1, no unit. 1 means that the states are equal.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const zero = [1, 0, 0, 0, 0, 0, 0, 0]; // the state |0>
const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
console.log(m.f64.fidelity(2, zero, plus));
```

  Printed result:

```text
0.5000000000000001
```

- **Method:** It uses the formula of Uhlmann: the square of the trace of the square root of the product that has the square root of `rho` on both sides of `sigma`.

### `traceDistance`

- **In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

- **Call:** `m.f64.traceDistance(d, rho, sigma)`. Signature: `traceDistance(d: number, rho: Matrix, sigma: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |
  | `sigma` | `Matrix` | none | Second density matrix, in the same form as `rho`. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `number`, 0 or more, no unit. For states it is from 0 to 1. 0 means that the states are equal.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const zero = [1, 0, 0, 0, 0, 0, 0, 0]; // the state |0>
const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
console.log(m.f64.traceDistance(2, zero, plus));
```

  Printed result:

```text
0.7071067811865476
```

- **Method:** It takes half of the sum of the sizes of the eigenvalues of the difference.

### `buresDistance`

- **In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

- **Call:** `m.f64.buresDistance(d, rho, sigma)`. Signature: `buresDistance(d: number, rho: Matrix, sigma: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; density matrix. |
  | `sigma` | `Matrix` | none | Second density matrix, in the same form as `rho`. | `2 * d * d` finite numbers; density matrix. |

- **Result:** `number` from 0 to the square root of 2, no unit. 0 means that the states are equal.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const zero = [1, 0, 0, 0, 0, 0, 0, 0]; // the state |0>
const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
console.log(m.f64.buresDistance(2, zero, plus));
```

  Printed result:

```text
0.7653668647301795
```

- **Method:** It computes the square root of (trace of `rho` + trace of `sigma` - 2 times the square root of the fidelity).

### `hilbertSchmidtDistance`

- **In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

- **Call:** `m.f64.hilbertSchmidtDistance(d, rho, sigma)`. Signature: `hilbertSchmidtDistance(d: number, rho: Matrix, sigma: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |
  | `sigma` | `Matrix` | none | Second density matrix, in the same form as `rho`. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `number`, 0 or more, no unit. 0 means that the tables are equal.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const zero = [1, 0, 0, 0, 0, 0, 0, 0]; // the state |0>
const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
console.log(m.f64.hilbertSchmidtDistance(2, zero, plus));
```

  Printed result:

```text
1
```

- **Method:** It takes the square root of the sum of the squared sizes of the differences, scaled to avoid overflow.

### `jensenShannonDivergence`

- **In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

- **Call:** `m.f64.jensenShannonDivergence(d, rho, sigma)`. Signature: `jensenShannonDivergence(d: number, rho: Matrix, sigma: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; density matrix. |
  | `sigma` | `Matrix` | none | Second density matrix, in the same form as `rho`. | `2 * d * d` finite numbers; density matrix. |

- **Result:** `number` from 0 to 1, in bits.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const zero = [1, 0, 0, 0, 0, 0, 0, 0]; // the state |0>
const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
console.log(m.f64.jensenShannonDivergence(2, zero, plus));
```

  Printed result:

```text
0.6008760366928562
```

- **Method:** It takes the entropy of the mean of the two states, minus the mean of their two entropies.

### `hermitianEigenvalues`

- **In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

- **Call:** `m.f64.hermitianEigenvalues(d, a)`. Signature: `hermitianEigenvalues(d: number, a: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `a` | `Matrix` | same as the entries | The Hermitian table, row-major `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `Float64Array` with `d` eigenvalues from small to large, in the unit of the entries of `a`.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const mixed = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // a mixed qubit
console.log(m.f64.hermitianEigenvalues(2, mixed).join(" "));
```

  Printed result:

```text
0.25 0.75
```

- **Method:** It uses the Jacobi rotation method on the Hermitian table.

### `hermitianEigen`

- **In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

- **Call:** `m.f64.hermitianEigen(d, a)`. Signature: `hermitianEigen(d: number, a: Matrix): Eigen`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `a` | `Matrix` | same as the entries | The Hermitian table, row-major `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `Eigen`: an object with `values` (`Float64Array`, `d` eigenvalues from small to large) and `vectors` (`Float64Array`, `2 * d * d` numbers; the eigenvectors are the columns).
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const mixed = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // a mixed qubit
const e = m.f64.hermitianEigen(2, mixed);
console.log(e.values.join(" "));
console.log(e.vectors.join(" "));
```

  Printed result:

```text
0.25 0.75
0 0 1 0 1 0 0 0
```

- **Method:** It uses the Jacobi rotation method and keeps the rotations as the eigenvectors.

### `psdSqrt`

- **In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

- **Call:** `m.f64.psdSqrt(d, a)`. Signature: `psdSqrt(d: number, a: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `a` | `Matrix` | none | The positive semidefinite table, row-major `re, im` pairs. | `2 * d * d` finite numbers; Hermitian; no clearly negative eigenvalue. |

- **Result:** `Float64Array` with `2 * d * d` numbers: the square root table, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const a = [4, 0, 0, 0, 0, 0, 9, 0];
console.log(m.f64.psdSqrt(2, a).join(" "));
```

  Printed result:

```text
2 0 0 0 0 0 3 0
```

- **Method:** It finds the eigenvalues and eigenvectors, and rebuilds the table with the square roots of the eigenvalues.

### `shannonEntropy`

- **In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

- **Call:** `m.f64.shannonEntropy(p)`. Signature: `shannonEntropy(p: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `Matrix` | none | A list of chances. | Not empty; finite; not negative. They should add up to 1; the function does not check. |

- **Result:** `number`, 0 or more, in bits.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `p` is empty, has an entry that is not finite, or has a negative entry. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

console.log(m.f64.shannonEntropy([0.5, 0.5]));
console.log(m.f64.shannonEntropy([0.25, 0.25, 0.25, 0.25]));
```

  Printed result:

```text
1
2
```

- **Method:** It sums minus each chance times the base-2 logarithm of the chance, and skips the zeros.

### `vonNeumannEntropy`

- **In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

- **Call:** `m.f64.vonNeumannEntropy(d, rho)`. Signature: `vonNeumannEntropy(d: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `number`, 0 or more, in bits.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `rho` has the wrong length, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const mixed = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // a mixed qubit
console.log(m.f64.vonNeumannEntropy(2, mixed));
```

  Printed result:

```text
0.8112781244591328
```

- **Method:** It finds the eigenvalues and takes their Shannon entropy.

### `renyiEntropy`

- **In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

- **Call:** `m.f64.renyiEntropy(d, alpha, rho)`. Signature: `renyiEntropy(d: number, alpha: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `alpha` | `number` | none | The order of the entropy. | Finite, more than 0. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `number`, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong length, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const mixed = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // a mixed qubit
console.log(m.f64.renyiEntropy(2, 2, mixed));
```

  Printed result:

```text
0.6780719051126377
```

- **Method:** It takes the base-2 logarithm of the sum of the eigenvalues to the power `alpha`, and divides by 1 - `alpha`.

### `relativeEntropy`

- **In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

- **Call:** `m.f64.relativeEntropy(d, rho, sigma)`. Signature: `relativeEntropy(d: number, rho: Matrix, sigma: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; density matrix. |
  | `sigma` | `Matrix` | none | Second density matrix, in the same form as `rho`. | `2 * d * d` finite numbers; density matrix. |

- **Result:** `number`, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const mixed = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // a mixed qubit
const half = [0.5, 0, 0, 0, 0, 0, 0.5, 0]; // the fully mixed qubit
console.log(m.f64.relativeEntropy(2, mixed, half));
```

  Printed result:

```text
0.18872187554086717
```

- **Method:** It finds the eigenvalues and eigenvectors of both tables and sums `rho` times the difference of the logarithms.

### `conditionalEntropy`

- **In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

- **Call:** `m.f64.conditionalEntropy(da, db, rho)`. Signature: `conditionalEntropy(da: number, db: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `rho` | `Matrix` | none | Joint density matrix: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers; density matrix. |

- **Result:** `number`, in bits. It is negative for some entangled states.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when a size is not valid, `rho` has the wrong length, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.conditionalEntropy(2, 2, bell));
```

  Printed result:

```text
-1
```

- **Method:** It takes the entropy of the whole state minus the entropy of part B.

### `mutualInformation`

- **In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

- **Call:** `m.f64.mutualInformation(da, db, rho)`. Signature: `mutualInformation(da: number, db: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `da` | `number` | none | Size of part A. | Whole number, at least 1; `da * db` at most 64. |
  | `db` | `number` | none | Size of part B. | Whole number, at least 1; `da * db` at most 64. |
  | `rho` | `Matrix` | none | Joint density matrix: flat row-major array of `re, im` pairs. | `2 * (da * db)^2` finite numbers; density matrix. |

- **Result:** `number`, 0 or more, in bits.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when the same inputs are wrong as for `conditional_entropy`. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const bell = new Array(32).fill(0);
for (const i of [0, 6, 24, 30]) bell[i] = 0.5; // the Bell state
console.log(m.f64.mutualInformation(2, 2, bell));
```

  Printed result:

```text
2
```

- **Method:** It adds the entropies of the two parts and subtracts the entropy of the whole state.

### `haarState`

- **In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

- **Call:** `m.f64.haarState(d, normals)`. Signature: `haarState(d: number, normals: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `normals` | `Matrix` | none | Random numbers from the standard normal distribution (mean 0, spread 1). You make them. | Exactly `2 * d` finite numbers, not all zero. |

- **Result:** `Float64Array` with `2 * d` numbers: a ket of length 1.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, or all the numbers are zero. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

console.log(m.f64.haarState(2, [1, 0, 0, 1]).join(" "));
```

  Printed result:

```text
0.7071067811865475 0 0 0.7071067811865475
```

- **Method:** It uses pairs of numbers as complex numbers and divides them by their total length.

### `haarUnitary`

- **In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

- **Call:** `m.f64.haarUnitary(d, normals)`. Signature: `haarUnitary(d: number, normals: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `normals` | `Matrix` | none | Random numbers from the standard normal distribution (mean 0, spread 1). You make them. | Exactly `2 * d * d` finite numbers; no two columns may depend on each other. |

- **Result:** `Float64Array` with `2 * d * d` numbers: a unitary table, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, or two columns depend on each other, so that one has length zero after the other is removed. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

console.log(m.f64.haarUnitary(2, [1, 0, 0, 1, 1, 1, 0, 1]).join(" "));
```

  Printed result:

```text
0.5773502691896258 0 -0.5773502691896257 0.5773502691896256 0.5773502691896258 0.5773502691896258 0.5773502691896256 5.949667257334988e-17
```

- **Method:** It makes the columns orthogonal one by one (the Gram-Schmidt method), with a positive real part on the diagonal of R.

### `choiFromKraus`

- **In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

- **Call:** `m.f64.choiFromKraus(d, kraus)`. Signature: `choiFromKraus(d: number, kraus: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the input table of the channel. | Whole number, 1 to 8 (`d * d` at most 64). |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `d * d` complex entries after the other. | At least one whole block; finite numbers. |

- **Result:** `Float64Array` with `2 * d^4` numbers: the Choi matrix, row-major. It is not divided by `d`.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(m.f64.choiFromKraus(2, k.operators).join(" "));
```

  Printed result:

```text
0.7499999999999999 0 0 0 0 0 0.7499999999999999 0 0 0 0.25 0 0.25 0 0 0 0 0 0.25 0 0.25 0 0 0 0.7499999999999999 0 0 0 0 0 0.7499999999999999 0
```

- **Method:** It sums, for each operator, the outer product of the operator with its conjugate.

### `superoperatorFromKraus`

- **In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

- **Call:** `m.f64.superoperatorFromKraus(d, kraus)`. Signature: `superoperatorFromKraus(d: number, kraus: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the input table of the channel. | Whole number, 1 to 8 (`d * d` at most 64). |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `d * d` complex entries after the other. | At least one whole block; finite numbers. |

- **Result:** `Float64Array` with `2 * d^4` numbers: the superoperator, row-major. It works on a state that is stored column by column.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(m.f64.superoperatorFromKraus(2, k.operators).join(" "));
```

  Printed result:

```text
0.7499999999999999 0 0 0 0 0 0.25 0 0 0 0.7499999999999999 0 0.25 0 0 0 0 0 0.25 0 0.7499999999999999 0 0 0 0.25 0 0 0 0 0 0.7499999999999999 0
```

- **Method:** It sums, for each operator, the product of the conjugate of the operator and the operator.

### `ptmFromKraus`

- **In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

- **Call:** `m.f64.ptmFromKraus(nQubits, kraus)`. Signature: `ptmFromKraus(nQubits: number, kraus: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nQubits` | `number` | none | Number of qubits. | Whole number, 1 to 3. |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `2^n * 2^n` complex entries after the other. | At least one whole block; finite numbers. |

- **Result:** `Float64Array` with `d^4` real numbers, `d` = 2 to the power `nQubits`: the Pauli transfer matrix, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(m.f64.ptmFromKraus(1, k.operators).join(" "));
```

  Printed result:

```text
0.9999999999999999 0 0 0 0 0.9999999999999999 0 0 0 0 0.4999999999999999 0 0 0 0 0.4999999999999999
```

- **Method:** It applies the channel to each Pauli string and reads off the part of each Pauli string in the result.

### `krausFromChoi`

- **In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

- **Call:** `m.f64.krausFromChoi(d, choi)`. Signature: `krausFromChoi(d: number, choi: Matrix): Kraus`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the input table of the channel. | Whole number, 1 to 8 (`d * d` at most 64). |
  | `choi` | `Matrix` | none | Choi matrix: flat row-major array of `re, im` pairs. | `2 * d^4` finite numbers; Hermitian. |

- **Result:** `Kraus`: an object with `count` and `operators` (`Float64Array`). The operators are not unique.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue. The `field` property names the bad argument. Correct that argument. It throws `QinfoError` with `kindName` `no_value` when the eigenvalue steps do not converge. Check that the matrix is valid.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
const choi = m.f64.choiFromKraus(2, k.operators);
const back = m.f64.krausFromChoi(2, choi);
console.log(back.count);
```

  Printed result:

```text
2
```

- **Method:** It finds the eigenvalues and eigenvectors of the Choi matrix and scales each eigenvector by the root of its eigenvalue.

### `superoperatorFromChoi`

- **In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

- **Call:** `m.f64.superoperatorFromChoi(d, choi)`. Signature: `superoperatorFromChoi(d: number, choi: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the input table of the channel. | Whole number, 1 to 8 (`d * d` at most 64). |
  | `choi` | `Matrix` | none | Choi matrix: flat row-major array of `re, im` pairs. | `2 * d^4` finite numbers. |

- **Result:** `Float64Array` with `2 * d^4` numbers: the superoperator, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is not valid, `choi` has the wrong size or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
const choi = m.f64.choiFromKraus(2, k.operators);
console.log(m.f64.superoperatorFromChoi(2, choi).join(" "));
```

  Printed result:

```text
0.7499999999999999 0 0 0 0 0 0.25 0 0 0 0.7499999999999999 0 0.25 0 0 0 0 0 0.25 0 0.7499999999999999 0 0 0 0.25 0 0 0 0 0 0.7499999999999999 0
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `choiFromSuperoperator`

- **In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

- **Call:** `m.f64.choiFromSuperoperator(d, superop)`. Signature: `choiFromSuperoperator(d: number, superop: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the input table of the channel. | Whole number, 1 to 8 (`d * d` at most 64). |
  | `superop` | `Matrix` | none | The superoperator: row-major `re, im` pairs. | `2 * d^4` finite numbers. |

- **Result:** `Float64Array` with `2 * d^4` numbers: the Choi matrix, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is not valid, `superop` has the wrong size or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
const superop = m.f64.superoperatorFromKraus(2, k.operators);
console.log(m.f64.choiFromSuperoperator(2, superop).join(" "));
```

  Printed result:

```text
0.7499999999999999 0 0 0 0 0 0.7499999999999999 0 0 0 0.25 0 0.25 0 0 0 0 0 0.25 0 0.25 0 0 0 0.7499999999999999 0 0 0 0 0 0.7499999999999999 0
```

- **Method:** It copies each entry to a new place by a fixed rule.

### `tracePreservingDefect`

- **In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

- **Call:** `m.f64.tracePreservingDefect(d, choi)`. Signature: `tracePreservingDefect(d: number, choi: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the input table of the channel. | Whole number, 1 to 8 (`d * d` at most 64). |
  | `choi` | `Matrix` | none | Choi matrix: flat row-major array of `re, im` pairs. | `2 * d^4` finite numbers. |

- **Result:** `number`, 0 or more, no unit. 0 means that the channel keeps the trace.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
const choi = m.f64.choiFromKraus(2, k.operators);
console.log(m.f64.tracePreservingDefect(2, choi));
```

  Printed result:

```text
1.1102230246251565e-16
```

- **Method:** It takes the output partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `unitalDefect`

- **In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

- **Call:** `m.f64.unitalDefect(d, choi)`. Signature: `unitalDefect(d: number, choi: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the input table of the channel. | Whole number, 1 to 8 (`d * d` at most 64). |
  | `choi` | `Matrix` | none | Choi matrix: flat row-major array of `re, im` pairs. | `2 * d^4` finite numbers. |

- **Result:** `number`, 0 or more, no unit. 0 means that the channel keeps the identity.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is not valid, or `choi` has the wrong size or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("AmplitudeDamping", 0.5);
const choi = m.f64.choiFromKraus(2, k.operators);
console.log(m.f64.unitalDefect(2, choi));
```

  Printed result:

```text
0.5
```

- **Method:** It takes the input partial trace of the Choi matrix, subtracts the identity and reports the largest entry size.

### `stinespringFromKraus`

- **In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

- **Call:** `m.f64.stinespringFromKraus(d, kraus)`. Signature: `stinespringFromKraus(d: number, kraus: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, at least 1. |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `d * d` complex entries after the other. | At least one whole block; finite numbers. |

- **Result:** `Float64Array` with the tall table (the operators one above the other), row-major, `2 * n * d * d` numbers for `n` operators.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is not valid, `kraus` is empty, incomplete or not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(m.f64.stinespringFromKraus(2, k.operators).join(" "));
```

  Printed result:

```text
0.8660254037844386 0 0 0 0 0 0.5 0 0 0 0.8660254037844386 0 0.5 0 0 0
```

- **Method:** It places the operators one above the other in a fixed order.

### `krausFromStinespring`

- **In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

- **Call:** `m.f64.krausFromStinespring(d, n, v)`. Signature: `krausFromStinespring(d: number, n: number, v: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, at least 1. |
  | `n` | `number` | none | Number of operators. | Whole number, at least 1. |
  | `v` | `Matrix` | none | The tall table, `n * d` rows and `d` columns, row-major `re, im` pairs. | `2 * n * d * d` finite numbers. |

- **Result:** `Float64Array` with `2 * n * d * d` numbers: the `n` operators, one block after the other.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
const v = m.f64.stinespringFromKraus(2, k.operators);
console.log(m.f64.krausFromStinespring(2, k.count, v).join(" "));
```

  Printed result:

```text
0.8660254037844386 0 0 0 0 0 0.8660254037844386 0 0 0 0.5 0 0.5 0 0 0
```

- **Method:** It cuts the tall table into blocks of `d` rows.

### `complementaryChannel`

- **In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

- **Call:** `m.f64.complementaryChannel(d, kraus, rho)`. Signature: `complementaryChannel(d: number, kraus: Matrix, rho: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, at least 1. |
  | `kraus` | `Matrix` | none | Kraus operators, one block of `d * d` complex entries after the other. | At least one whole block; finite numbers. |
  | `rho` | `Matrix` | none | The state: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers. |

- **Result:** `Float64Array` with `2 * n * n` numbers for `n` operators: the output table, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when an input is not valid. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const plus = [0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0]; // the state (|0> + |1>) / sqrt 2
const k = m.f64.qubitChannelKraus("BitFlip", 0.25);
console.log(m.f64.complementaryChannel(2, k.operators, plus).join(" "));
```

  Printed result:

```text
0.7499999999999999 0 0.4330127018922193 0 0.4330127018922193 0 0.25 0
```

- **Method:** It computes the trace of K_m times `rho` times the conjugate transpose of K_l for each pair of operators.

### `densityFromKet`

- **In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

- **Call:** `m.f64.densityFromKet(d, ket)`. Signature: `densityFromKet(d: number, ket: Matrix): Float64Array`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `ket` | `Matrix` | none | The ket: flat array of `re, im` pairs. Make its length 1 first if you want trace 1. | Exactly `2 * d` finite numbers. |

- **Result:** `Float64Array` with `2 * d * d` numbers: the density matrix, row-major.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

console.log(m.f64.densityFromKet(2, [Math.SQRT1_2, 0, Math.SQRT1_2, 0]).join(" "));
```

  Printed result:

```text
0.5000000000000001 0 0.5000000000000001 0 0.5000000000000001 0 0.5000000000000001 0
```

- **Method:** It multiplies the ket by its own conjugate, entry by entry.

### `purity`

- **In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

- **Call:** `m.f64.purity(d, rho)`. Signature: `purity(d: number, rho: Matrix): number`. The same call on `m.f32` gives single-precision values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Size of the state table (the dimension). | Whole number, 1 to 64. |
  | `rho` | `Matrix` | none | Density matrix: flat row-major array of `re, im` pairs. | `2 * d * d` finite numbers; Hermitian. |

- **Result:** `number`. For a normal state it is from `1 / d` to 1.
- **Errors:** throws `QinfoError` with `kindName` `invalid_input` when `d` is outside 1 to 64, or `rho` has the wrong length, has an entry that is not finite, or is not Hermitian. The `field` property names the bad argument. Correct that argument.
- **Example:**

```js
import { load } from "@ricemath/qinfo";

const m = await load();

const mixed = [0.75, 0, 0, 0, 0, 0, 0.25, 0]; // a mixed qubit
const half = [0.5, 0, 0, 0, 0, 0, 0.5, 0]; // the fully mixed qubit
console.log(m.f64.purity(2, mixed));
console.log(m.f64.purity(2, half));
```

  Printed result:

```text
0.625
0.5
```

- **Method:** It takes the trace of `rho` times `rho`.

## Errors

A failed call throws a `QinfoError`.
`QinfoError` extends `Error`. It has these properties:

- `code`: the full error code. `kind` is `code & 255`.
- `kind`: the kind of the error, a number from the table below.
- `kindName`: the name of the kind, as text.
- `position`: the position of the bad argument in the C call, or -1 for none.
- `field`: the name of the bad argument. It can be empty.
- `reason`: a short text that tells what is wrong.

| `kind` | `KIND` member | `kindName` | Cause and what to correct |
| ---: | --- | --- | --- |
| 1 | `INVALID_INPUT` | `invalid_input` | An argument is wrong: a size is out of range, an array has the wrong length, a number is not finite, or a matrix is not Hermitian. Correct the argument that `field` names. |
| 2 | `NO_VALUE` | `no_value` | The eigenvalue steps did not converge. Check that the matrix is valid. |
| 3 | `NULL_POINTER` | `null_pointer` | The module got an empty address. The wrapper does not make this error in normal use. |
| 4 | `PANIC` | `panic` | The module stopped on an internal fault. Report it on the issues page. |
| 5 | `UNKNOWN_ERROR` | `unknown_error` | The module gave an error code that it does not name. Report it on the issues page. |
| 100 | `BAD_CALL` | `bad_call` | The call has a wrong type or a wrong name, for example a `keep` value that is not `"A"` or `"B"`. Correct the call. |

A Rust panic stops the module.
JavaScript then gets a `WebAssembly.RuntimeError` and not a `QinfoError`.

## Number types

- A matrix or a vector of complex numbers is a flat array of `re, im` pairs. Matrices are row-major. The type `Matrix` is `ArrayLike<number>`: an array or a typed array.
- Kraus operators are consecutive blocks of `d * d` complex entries.
- Entropies are in bits.
- Dimensions are whole numbers from 1 through 64. Bipartite dimensions obey `da * db <= 64`.
- Choi and superoperator dimensions obey `d * d <= 64`.
- The `f32` object rounds each float input to single precision. Its results are single precision values in JavaScript numbers.
- Arrays that the functions return are `Float64Array` in both precisions. `blochVector` returns a plain array of three numbers.
- The types `Subsystem` (`"A"` or `"B"`), `Channel`, `Eigen` and `Kraus` are in the type definitions. `Eigen` is `{ values, vectors }`. `Kraus` is `{ count, operators }`.
- Use one module instance for one thread. Call `load()` in each worker.

The plain form uses JavaScript `number` values (double precision). Add `F32` to a
function name to round real inputs with `Math.fround` and return single precision
values. For example, `m.f64.shannonEntropyF32([0.5, 0.5])` gives `1`.
The same suffix works under `m.f32`. A finite input or result outside single
precision raises `QinfoError`.

Add `Ratio` for integer or fraction inputs. A whole number is a `bigint`; a
fraction is `{ num, den }` with two `bigint` parts. You can mix them in one call.
For example, `m.f64.shannonEntropyRatio([1n, 0n])` gives `0`, and
`m.f64.shannonEntropyRatio([{ num: 1n, den: 2n }, { num: 1n, den: 2n }])`
gives `1`. Dimensions, channel names and complex arrays keep their existing types.
Real probability and sample lists take lists of these exact inputs. The wrapper
converts them before the call; the numerical library needs no new allocation.

Each bigint part must fit a signed 64-bit integer. Zero denominators are errors.
An integer that double precision cannot represent, including `9007199254740993n`,
is an error. Nonintegral fractions round once to double precision. All current
ratio forms have rounded results: they return numbers, arrays, or the same
structures as the plain form. No current form returns an exact ratio result.
`Ratio`, `RatioInput` and `RatioList` describe these types in TypeScript.

<!-- number forms: begin -->
Ratio and integer inputs are unavailable for the following functions. Their real values are inside complex arrays or fixed structures which the shared index does not convert:

`hilbertSchmidtDistance`, `jensenShannonDivergence`, `realign`, `ccnrNorm`, `superoperatorFromChoi`, `choiFromSuperoperator`, `tracePreservingDefect`, `unitalDefect`, `stinespringFromKraus`, `krausFromStinespring`, `complementaryChannel`, `processFidelity`, `averageGateFidelity`, `partialTraceMulti`, `permuteSubsystems`, `concurrencePure`, `iConcurrence`, `conditionalEntropy`, `mutualInformation`, `hermitianEigenvalues`, `hermitianEigen`, `psdSqrt`, `densityFromKet`, `purity`, `kron`, `partialTrace`, `partialTranspose`, `negativity`, `logNegativity`, `vonNeumannEntropy`, `relativeEntropy`, `fidelity`, `traceDistance`, `buresDistance`, `concurrence`, `entanglementOfFormation`, `blochVector`, `densityFromBloch`, `pauliExpectation`, `applyKraus`, `choiFromKraus`, `superoperatorFromKraus`, `ptmFromKraus`, `krausFromChoi`, `gellMannVector`.
<!-- number forms: end -->

## Accuracy

The library was compared with two other sources: values that mpmath calculates with 60 digits, and values that numpy and scipy calculate in double precision.
The comparison covers 505 test rows for each precision, over all functions of the Rust library.
The JavaScript package gives the same bits as the Rust build on all of these rows. The repository tests replay them through the module.
Errors are in units of `epsilon x scale`. `epsilon` is the smallest relative step of the number type (about 2.2e-16 for `f64` and 1.2e-7 for `f32`). `scale` is the size of the input numbers.

- Largest error for `f64`: 498203.962 units, for `buresDistance` on states that are nearly equal. This function loses accuracy there.
- Without `buresDistance`, the largest error for `f64` is 9.0 units, for `relativeEntropy`.
- Largest error for `f32`: 7.771 units, for `buresDistance`.
- These numbers describe the tested rows. They are not a promise for all inputs.

## Release notes

Newest first. This list shows what a user of JavaScript and TypeScript can see.
The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-qinfo/blob/main/CHANGELOG.md).

### Unreleased

This part is in this repository.

- The WebAssembly module and its JavaScript wrapper are built from the C library. Build them from a checkout: run `wasm/build-npm.sh`.

### JavaScript 0.1.1 (2026-12-10)

First release of `@ricemath/qinfo` on npm.

- All 31 functions of the Rust crate, for JavaScript and TypeScript, with type definitions.
- The results are bit-for-bit the same as the Rust results.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-qinfo/issues).

## Technical notes

This part is for people who build the package.

- The WebAssembly module is built from the C library of this repository. Its interface and the build from source are in [docs/wasm.md](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/wasm.md).
- The package files are `qinfo.js`, `qinfo.d.ts`, `qinfo.wasm`, the licence files and `NOTICE`.
- The repository tests compare the module results with the native build, bit for bit, on all test rows, and they run each example of this page and compare its printed result with the text after it.
- The functions on `m.f64` and `m.f32` are wrappers. `m.f64.call(name, ints, args)` calls a module function by its name.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
