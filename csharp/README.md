# qinfo, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-qinfo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-qinfo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-qinfo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-qinfo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-qinfo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-qinfo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-qinfo/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-qinfo/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-qinfo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-qinfo/blob/main/docs/pages/under-construction.md#vb)

ricemath-qinfo is a library of ready-made calculations about quantum information. Quantum information is the science of storing and moving data in very small physical systems, such as a single atom or a particle of light. A person who builds or tests such a system can use this library to measure how pure a state is, how strongly two parts are linked, how far two states are apart, and how a noise process changes a state. The same functions are on every page of the library, and they give the same results.

The assembly `RiceMath.Qinfo` is the C# binding. It calls the C library of this project through source-generated P/Invoke (`LibraryImport`). It needs .NET 10 or later, and no other package. F# and Visual Basic programs can call the same assembly.

## Install

The package is `RiceMath.Qinfo`, version 0.1.2. It has the C library inside, so there is no library to install and no other package to add:

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.Qinfo
```

Until then, build it from the source. Run these steps from the root of the repository:

```
cargo build --release -p ricemath-qinfo-capi
dotnet build csharp/src/RiceMath.Qinfo.csproj -c Release
dotnet add reference csharp/src/RiceMath.Qinfo.csproj
```

Run `dotnet add reference` in the folder of your own project. Set the environment variable `RICEMATH_QINFO_LIB` to the full path of the C library file in `target/release/`.

The package has the C library in `runtimes/<rid>/native/` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`. There is no library for `win-arm64`, because the release workflows do not build that platform yet; on it, build the C library yourself and set `RICEMATH_QINFO_LIB`. The package is built and tested on real runners by `.github/workflows/nuget.yml`, and a `v*` tag publishes it from the environment `nuget` (secret `NUGET_API_KEY`). Until the first release is on nuget.org, build from the source:

```
cargo build --release -p ricemath-qinfo-capi
dotnet build csharp/src/RiceMath.Qinfo.csproj -c Release
```

With a source build, the assembly finds the native library in this order:

1. The file named by the environment variable `RICEMATH_QINFO_LIB`.
2. The library of the package: `runtimes/<rid>/native/` or the folder of the assembly.
3. The system library search.

The file is `libricemath_qinfo_capi.so` on Linux, `libricemath_qinfo_capi.dylib` on macOS and `ricemath_qinfo_capi.dll` on Windows. When none of these works, the error names `RICEMATH_QINFO_LIB` and the file name it expected.

## Quick start

```csharp
using RiceMath.Qinfo;

double[] mixed = { 0.5, 0, 0, 0, 0, 0, 0.5, 0 };   // one qubit, half and half
Console.WriteLine(Qinfo.Purity(2, mixed).ToString("F4"));
Console.WriteLine(Qinfo.VonNeumannEntropy(2, mixed).ToString("F4"));
```

Output:

```
0.5000
1.0000
```

A complex matrix is a list of numbers in pairs (real part, imaginary part), row by row. The matrix above is 2 by 2, so it has 8 numbers. Entropies are in bits.

## Errors

Every error is one `QinfoException`. It has `Kind` (an `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`), `Position` (the place of the argument in the C call, from 0, or -1), `Field` (the name of the input at fault), `Reason`, and, when the library knows them, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` (-1 or NaN when not set). A status code of the C library never reaches your code as a number. The process goes on after an error.

```csharp
try
{
    Qinfo.Purity(2, new double[2]);   // a 2 by 2 matrix needs 8 numbers
}
catch (QinfoException e)
{
    Console.WriteLine($"{e.Kind} {e.Field}");
}
```

Output:

```
InvalidInput rho
```

## Functions

Every function of the C library is a static method of the class `Qinfo`. The name is the C name without `rm_qinfo_`, in PascalCase: `rm_qinfo_von_neumann_entropy` is `VonNeumannEntropy`. Each method takes `double` and has an overload with `float` (the C name with `_f32`). A list of numbers is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; an array converts to it. A result of one number is a `double` or `float`; a list is an array. A result that holds two parts is a `readonly record struct`: `Eigen<T>` (`Values`, `Vectors`) and `Counted<T>` (`Count`, `Out`). The choices are the enums `Subsystem` (`A`, `B`), `Pauli` (`I`, `X`, `Y`, `Z`) and `QubitChannel`. `Qinfo.Version()` gives the version of the native library.

The C library has no callback, so no method takes a delegate.

Two C functions have no C# method, because the exception carries what they give:

- `rm_qinfo_error_kind` (the kind of an error code): the exception has `Kind`.
- `rm_qinfo_error_kind_name` (the name of that kind): the enum `ErrorKind` has the names.

Methods: BlochVector, DensityFromBloch, PauliExpectation, GellMannVector, DensityFromGellMann, QubitChannelKraus, PauliChannelKraus, GeneralizedAmplitudeDampingKraus, ApplyKraus, Depolarize, ProcessFidelity, AverageGateFidelity, Kron, PartialTrace, PartialTraceMulti, PermuteSubsystems, Concurrence, EntanglementOfFormation, ConcurrencePure, IConcurrence, PartialTranspose, Negativity, LogNegativity, Realign, CcnrNorm, Fidelity, TraceDistance, BuresDistance, HilbertSchmidtDistance, JensenShannonDivergence, HermitianEigenvalues, HermitianEigen, PsdSqrt, ShannonEntropy, VonNeumannEntropy, RenyiEntropy, RelativeEntropy, ConditionalEntropy, MutualInformation, HaarState, HaarUnitary, ChoiFromKraus, SuperoperatorFromKraus, PtmFromKraus, KrausFromChoi, SuperoperatorFromChoi, ChoiFromSuperoperator, TracePreservingDefect, UnitalDefect, StinespringFromKraus, KrausFromStinespring, ComplementaryChannel, DensityFromKet, Purity.

### BlochVector

**In plain words:** Tells you where the state of one qubit sits in the Bloch ball. You need it when you want to see a qubit state as three simple numbers.

**Inputs:** `rho`: the density matrix of one qubit, 4 complex numbers, row-major, without units. All numbers must be finite. The table must be Hermitian.

**Result:** Three real numbers (x, y, z), without units. For a normal state each one is between -1 and 1.

**It fails when:** `rho` does not have 4 entries, an entry is not a finite number, or the table is not Hermitian.

### DensityFromBloch

**In plain words:** Builds the density matrix of one qubit from its three Bloch numbers. You need it when you start from a point in the Bloch ball.

**Inputs:** `r`: three finite real numbers (x, y, z), without units. A normal state has a length of at most 1, but the function does not check this. `out`: room for at least 4 complex numbers.

**Result:** The 4 entries of the 2 by 2 density matrix, written into `out`, row-major.

**It fails when:** a number of `r` is not finite, or `out` has fewer than 4 entries.

### PauliExpectation

**In plain words:** Tells you the average result of a Pauli measurement on a state. You need it when you measure X, Y or Z on each qubit and want the mean value.

**Inputs:** `paulis`: a list of 1 to 6 Pauli letters (I, X, Y or Z), one for each qubit. The first letter acts on the first qubit. `rho`: the density matrix, with 2 to the power of the list length on each side, row-major, finite and Hermitian, without units.

**Result:** One real number, without units. For a normal state it is between -1 and 1.

**It fails when:** the list of Pauli letters is empty or longer than 6, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### GellMannVector

**In plain words:** Tells you the coordinates of a state that has more than two levels. It does for a bigger system what the Bloch vector does for a qubit. This function is in the module `bloch`.

**Call:** `Qinfo.GellMannVector(int d, ReadOnlySpan<double> rho) -> double[]`

**Inputs:** `d`: the dimension, from 2 to 64. `rho`: the density matrix, `d` times `d` complex numbers, row-major, finite and Hermitian, without units.

**Result:** `d*d-1` real numbers. For `d` = 2 they are the three Bloch numbers.

**It fails when:** `d` is outside 2 to 64, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### DensityFromGellMann

**In plain words:** Builds a density matrix back from the coordinates of `gell_mann_vector`. You need it to return from the coordinates to the table. This function is in the module `bloch`.

**Call:** `Qinfo.DensityFromGellMann(int d, ReadOnlySpan<double> r) -> double[]`

**Inputs:** `d`: the dimension, from 2 to 64. `r`: `d*d-1` finite real numbers, without units.

**Result:** The density matrix with trace 1, row-major.

**It fails when:** `d` is outside 2 to 64, `r` has the wrong length or an entry that is not finite.

### Example: Qubit pictures and Pauli values

```csharp
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};   // the state |0>
double[] bloch = Qinfo.BlochVector(zero);
Console.WriteLine(bloch[2].ToString("F4"));
```

Output:

```
1.0000
```

### QubitChannelKraus

**In plain words:** Gives you the Kraus operators of a common kind of noise on one qubit. You need them when you want to apply that noise to a state.

**Inputs:** `channel`: the kind of noise (bit flip, phase flip, bit and phase flip, depolarizing, amplitude damping or phase damping). `p`: the strength of the noise, without units, from 0 to 1. `out`: room for at least 16 complex numbers.

**Result:** The number of operators (2 to 4). The operators are written into `out`, each as 4 numbers, row-major.

**It fails when:** `p` is not finite or is outside 0 to 1, or `out` has fewer than 16 entries.

### PauliChannelKraus

**In plain words:** Gives you the Kraus operators of noise that flips a qubit by X, Y or Z with chances that you choose. You need it when the three chances differ. This function is in the module `channel`.

**Call:** `Qinfo.PauliChannelKraus(double px, double py, double pz) -> Counted<double>`

**Inputs:** `px`, `py`, `pz`: the chances of X, Y and Z errors, without units, each from 0 to 1. Their sum must not be more than 1.

**Result:** The number of operators (4). They are listed, each as 4 numbers. The result is a `Counted` value: `Count` is the number and `Out` is the table.

**It fails when:** a chance is not finite or is outside 0 to 1, the sum is more than 1.

### GeneralizedAmplitudeDampingKraus

**In plain words:** Gives you the Kraus operators of a qubit that loses energy to a warm surrounding. You need it to model a qubit that relaxes toward a mixed state. This function is in the module `channel`.

**Call:** `Qinfo.GeneralizedAmplitudeDampingKraus(double gamma, double p) -> Counted<double>`

**Inputs:** `gamma`: the damping, without units, from 0 to 1. `p`: the share of the first level in the final state, without units, from 0 to 1.

**Result:** The number of operators (4). They are listed, each as 4 numbers. The result is a `Counted` value: `Count` is the number and `Out` is the table.

**It fails when:** `gamma` or `p` is not finite or is outside 0 to 1.

### ApplyKraus

**In plain words:** Applies a channel to a state and gives you the new state. You need it to see what a noise does to a state.

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators, one after the other, each `d` times `d` complex numbers, row-major, finite. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, is not a whole number of blocks, or has an entry that is not finite, `rho` has the wrong size or an entry that is not finite, or `out` or `work` is too short.

### Depolarize

**In plain words:** Mixes a state with pure noise. You need it to model white noise on a system of any size.

**Inputs:** `d`: the dimension, from 1 to 64. `p`: the share of noise, without units, from 0 to 1. 0 keeps the state and 1 gives the fully mixed state. `rho`: the state, `d*d` finite complex numbers. `out`: room for `d*d` entries.

**Result:** The new table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `p` is not finite or is outside 0 to 1, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

### ProcessFidelity

**In plain words:** Tells you how close a noisy channel is to the gate that you wanted. You need it to score a gate on real hardware. This function is in the module `channel`.

**Call:** `Qinfo.ProcessFidelity(int d, ReadOnlySpan<double> kraus, ReadOnlySpan<double> target) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `kraus`: the operators of the channel, `d` times `d` blocks, finite. `target`: the table of the wanted gate, `d*d` finite complex numbers.

**Result:** One real number, without units. 1 means the channel is the gate.

**It fails when:** `d` is outside 1 to 64, `kraus` is empty, incomplete or not finite, or `target` has the wrong size or an entry that is not finite.

### AverageGateFidelity

**In plain words:** Tells you how well a channel acts on an average input, compared with the gate that you wanted. You need it when you want the usual score for a gate. This function is in the module `channel`.

**Call:** `Qinfo.AverageGateFidelity(int d, ReadOnlySpan<double> kraus, ReadOnlySpan<double> target) -> double`

**Inputs:** The same as `process_fidelity`: `d`, `kraus` and `target`.

**Result:** One real number, without units. 1 means a perfect gate.

**It fails when:** the same inputs are wrong as for `process_fidelity`.

### Example: Noise and channels

```csharp
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};
double[] noisy = Qinfo.Depolarize(2, 0.5, zero);
Console.WriteLine(noisy[0].ToString("F4") + " " + noisy[6].ToString("F4"));
```

Output:

```
0.7500 0.2500
```

### Kron

**In plain words:** Joins two systems into one bigger system. You need it to describe two qubits when you know each qubit alone.

**Inputs:** `da`, `db`: the sizes of the two tables, at least 1, with `da*db` at most 64. A qubit has size 2. `a`, `b`: the two tables, row-major, finite. `out`: room for `(da*db)` squared entries.

**Result:** The joint table, written into `out`, row-major. The first system is the most significant.

**It fails when:** `da` or `db` is outside its range, `a` or `b` has the wrong size or an entry that is not finite, or `out` is too short.

### PartialTrace

**In plain words:** Cuts one part away from a two-part system and keeps the other. You need it to ask what the state of one part is when you ignore the other.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `keep`: the part to keep (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the kept table.

**Result:** The table of the kept part, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

### PartialTraceMulti

**In plain words:** Cuts away any set of parts from a system that has many parts. You need it when you have three or more parts. This function is in the module `composite`.

**Call:** `Qinfo.PartialTraceMulti(ReadOnlySpan<int> dims, ReadOnlySpan<bool> keep, ReadOnlySpan<double> rho) -> Counted<double>`

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `keep`: one yes or no for each part. `rho`: the joint table, finite.

**Result:** The size of the kept table, and the table itself, row-major. The result is a `Counted` value: `Count` is the number and `Out` is the table.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `keep` has a different length, `rho` has the wrong size or an entry that is not finite.

### PermuteSubsystems

**In plain words:** Changes the order of the parts of a system. You need it when a function expects the parts in another order. This function is in the module `composite`.

**Call:** `Qinfo.PermuteSubsystems(ReadOnlySpan<int> dims, ReadOnlySpan<int> perm, ReadOnlySpan<double> rho) -> double[]`

**Inputs:** `dims`: the size of each part, each at least 1, with a product of at most 64. `perm`: the new order. Output part `s` is input part `perm[s]`. `rho`: the table, finite.

**Result:** The reordered table, row-major.

**It fails when:** `dims` is empty, has a zero, or has a product above 64, `perm` is not a re-ordering of the numbers 0 up to the number of parts, `rho` has the wrong size or an entry that is not finite.

### Example: Joining and splitting systems

```csharp
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};
double[] half = { 0.5, 0, 0, 0, 0, 0, 0.5, 0 };
double[] joint = Qinfo.Kron(2, zero, 2, half);   // 4 by 4, so 32 numbers
Console.WriteLine(joint.Length + " " + joint[0].ToString("F4") + " " + joint[10].ToString("F4"));
```

Output:

```
32 0.5000 0.5000
```

### Concurrence

**In plain words:** Tells you how strongly two qubits are linked. You need it to check whether two qubits are entangled.

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1. 0 means no entanglement and 1 means the strongest link.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

### EntanglementOfFormation

**In plain words:** Tells you how many bits of entanglement two qubits hold. You need it when you want the link measured in bits.

**Inputs:** `rho`: the density matrix of two qubits, 16 complex numbers, row-major, finite and Hermitian, without units. `work`: work space of at least 64 entries.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has an eigenvalue that is clearly negative, `work` is too short, or the eigenvalue steps do not converge.

### ConcurrencePure

**In plain words:** Tells you how strongly two qubits are linked when you know their pure state exactly. You need it for a ket of two qubits. This function is in the module `concurrence`.

**Call:** `Qinfo.ConcurrencePure(ReadOnlySpan<double> psi) -> double`

**Inputs:** `psi`: the ket of two qubits, 4 finite complex numbers. They need not be normal.

**Result:** One real number from 0 to 1.

**It fails when:** `psi` does not have 4 entries, has an entry that is not finite, or has length zero.

### IConcurrence

**In plain words:** Tells you how strongly the two parts of a pure state are linked, when the parts can be larger than a qubit. This function is in the module `concurrence`.

**Call:** `Qinfo.IConcurrence(int da, int db, ReadOnlySpan<double> psi) -> double`

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1. `psi`: the ket, `da*db` finite complex numbers.

**Result:** One real number, without units.

**It fails when:** a size is not valid, or `psi` has the wrong length, has an entry that is not finite, or has length zero.

### PartialTranspose

**In plain words:** Flips one part of a two-part state and keeps the other. You need it as the first step of a test for entanglement.

**Inputs:** `da`, `db`: the sizes of part A and part B, at least 1, with `da*db` at most 64. `which`: the part to flip (A or B). `rho`: the joint table, `(da*db)` squared finite complex numbers. `out`: room for the same number of entries.

**Result:** The flipped table, written into `out`, row-major.

**It fails when:** `da` or `db` is outside its range, `rho` has the wrong size or an entry that is not finite, or `out` is too short.

### Negativity

**In plain words:** Tells you how entangled two parts are, for parts of any size. You need it when the concurrence does not apply, for example for two parts that are larger than a qubit.

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64. `rho`: the joint density matrix, finite and Hermitian, without units. `work`: work space of at least `2*(da*db)` squared entries.

**Result:** One real number, 0 or more, without units. 0 means that the test finds no entanglement.

**It fails when:** a size is outside its range, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

### LogNegativity

**In plain words:** Tells you the entanglement of two parts as a number of bits. You need it when you want a measure that adds up for independent pairs.

**Inputs:** The same as `negativity`: `da`, `db`, `rho` and `work`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `negativity`, or when the total size of all eigenvalues is zero.

### Realign

**In plain words:** Rearranges the entries of a two-part state into a new table. You need it as the first step of the realignment test for entanglement. This function is in the module `ppt`.

**Call:** `Qinfo.Realign(int da, int db, ReadOnlySpan<double> rho) -> double[]`

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with `da*db` at most 64 and `da*da` at most 64. `rho`: the joint table, finite and Hermitian.

**Result:** The new table, row-major.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### CcnrNorm

**In plain words:** Gives you a number that can show that a state is entangled. If the number is more than 1 for a state with trace 1, the state is entangled. This function is in the module `ppt`.

**Call:** `Qinfo.CcnrNorm(int da, int db, ReadOnlySpan<double> rho) -> double`

**Inputs:** `da`, `db`, `rho`: as for `realign`.

**Result:** One real number, 0 or more, without units.

**It fails when:** a size or `rho` is not valid, or the eigenvalue steps do not converge.

### Example: Entanglement of two parts

```csharp
double[] bell = {0.5, 0, 0, 0, 0, 0, 0.5, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0.5, 0, 0, 0, 0, 0, 0.5, 0};   // a Bell state
Console.WriteLine(Qinfo.Concurrence(bell).ToString("F4") + " " + Qinfo.Negativity(2, 2, bell).ToString("F4"));
```

Output:

```
1.0000 0.5000
```

### Fidelity

**In plain words:** Tells you how much two states look alike. You need it to compare the state that you made with the state that you wanted.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` complex numbers each, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to 1. 1 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

### TraceDistance

**In plain words:** Tells you how well an observer can tell two states apart. You need it when you want the best chance to see a difference.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units. `work`: work space of at least `2*d*d` entries.

**Result:** One real number from 0 to 1 for states. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, or is not Hermitian, `work` is too short, or the eigenvalue steps do not converge.

### BuresDistance

**In plain words:** Tells you how far apart two states are, as a true distance that comes from the fidelity. You need it when you want a distance that follows how much states look alike.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units. `work`: work space of at least `4*d*d` entries.

**Result:** One real number from 0 to the square root of 2. 0 means that the states are equal.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the eigenvalue steps do not converge.

### HilbertSchmidtDistance

**In plain words:** Tells you how far apart two tables are, entry by entry. You need it for a quick distance without work space. This function is in the module `distance`.

**Call:** `Qinfo.HilbertSchmidtDistance(int d, ReadOnlySpan<double> rho, ReadOnlySpan<double> sigma) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two Hermitian tables, `d*d` finite complex numbers each, without units.

**Result:** One real number, 0 or more. 0 means that the tables are equal.

**It fails when:** `d` is not valid, or a table has the wrong size, has an entry that is not finite, or is not Hermitian.

### JensenShannonDivergence

**In plain words:** Tells you how different two states are, on a scale from 0 to 1 bit. You need it when you want a smooth number that is the same in both directions. This function is in the module `distance`.

**Call:** `Qinfo.JensenShannonDivergence(int d, ReadOnlySpan<double> rho, ReadOnlySpan<double> sigma) -> double`

**Inputs:** `d`: the dimension, from 1 to 64. `rho`, `sigma`: two density matrices, finite, Hermitian and positive semidefinite, without units.

**Result:** One real number from 0 to 1, in bits.

**It fails when:** `d` is not valid, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the eigenvalue steps do not converge.

### Example: Closeness of states

```csharp
double[] zero = {1, 0, 0, 0, 0, 0, 0, 0};
double[] one = { 0, 0, 0, 0, 0, 0, 1, 0 };   // the state |1>
Console.WriteLine(Qinfo.Fidelity(2, zero, zero).ToString("F4") + " " + Qinfo.TraceDistance(2, zero, one).ToString("F4"));
```

Output:

```
1.0000 1.0000
```

### HermitianEigenvalues

**In plain words:** Gives you the eigenvalues of a Hermitian table, from small to large. You need it when you want only the numbers and not the directions.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, row-major. `values`: room for `d` real numbers. `work`: work space of at least `d*d` entries.

**Result:** The `d` eigenvalues, in `values`, from small to large. They have the same unit as the entries of `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, `values` or `work` is too short, or the steps do not converge.

### HermitianEigen

**In plain words:** Gives you the eigenvalues and the eigenvectors of a Hermitian table. You need it when you also want the special directions.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers. `values`: room for `d` real numbers. `vectors`: room for `d*d` entries. `work`: work space of at least `d*d` entries.

**Result:** The eigenvalues in `values`, from small to large. The eigenvectors are the columns of `vectors`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, or is not Hermitian, one of the output lists is too short, or the steps do not converge.

### PsdSqrt

**In plain words:** Gives you the square root of a table that has no negative eigenvalue. You need it for formulas that use the square root of a state.

**Inputs:** `d`: the size, from 1 to 64. `a`: the Hermitian table, `d*d` finite complex numbers, positive semidefinite. `out`: room for `d*d` entries. `work`: work space of at least `2*d*d` entries.

**Result:** The square root table, written into `out`, row-major. Multiplied by itself, it gives `a`.

**It fails when:** `d` is outside 1 to 64, `a` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

### Example: Eigenvalues and matrix roots

```csharp
double[] quarter = { 0.25, 0, 0, 0, 0, 0, 0.25, 0 };
double[] root = Qinfo.PsdSqrt(2, quarter);
Console.WriteLine(root[0].ToString("F4"));
```

Output:

```
0.5000
```

### ShannonEntropy

**In plain words:** Tells you how uncertain a set of chances is. You need it for ordinary chances, for example the results of a measurement.

**Inputs:** `p`: a list of chances, finite, not negative, without units. The list must not be empty. They should add up to 1, but the function does not check this.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `p` is empty, has an entry that is not finite, or has a negative entry.

### VonNeumannEntropy

**In plain words:** Tells you how mixed a quantum state is. 0 means that you know the state exactly. You need it to measure how much information a state lacks.

**Inputs:** `d`: the size, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits.

**It fails when:** `d` is outside 1 to 64, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

### RenyiEntropy

**In plain words:** Tells you how mixed a state is, with a setting that you choose. A high setting looks at the biggest eigenvalues. A low setting looks at all of them. You need it when one number is not enough.

**Inputs:** `d`: the size, from 1 to 64. `alpha`: the setting, finite and more than 0, without units. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian. `work`: work space of at least `d*d` entries.

**Result:** One real number, 0 or more, in bits. For `alpha` = 1 it is the von Neumann entropy.

**It fails when:** `d` is outside 1 to 64, `alpha` is not finite or is 0 or less, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

### RelativeEntropy

**In plain words:** Tells you how bad it is to take one state for another. You need it to compare a real state with a model of it. The order of the two states matters.

**Inputs:** `d`: the size, from 1 to 64. `rho`, `sigma`: two density matrices, `d*d` finite complex numbers each, Hermitian, without units. `work`: work space of at least `3*d*d` entries.

**Result:** One real number, 0 or more, in bits. It can be infinite when `rho` has weight where `sigma` has none.

**It fails when:** `d` is outside 1 to 64, a table has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `work` is too short, or the steps do not converge.

### ConditionalEntropy

**In plain words:** Tells you how much uncertainty is left in part A when you know part B. The result can be negative for entangled states. This function is in the module `entropy`.

**Call:** `Qinfo.ConditionalEntropy(int da, int db, ReadOnlySpan<double> rho) -> double`

**Inputs:** `da`, `db`: the sizes of the two parts, at least 1, with a product of at most 64. `rho`: the joint density matrix, finite, Hermitian and positive semidefinite.

**Result:** One real number, in bits.

**It fails when:** a size is not valid, `rho` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, or the steps do not converge.

### MutualInformation

**In plain words:** Tells you how much part A and part B know about each other. You need it to measure all links between two parts. This function is in the module `entropy`.

**Call:** `Qinfo.MutualInformation(int da, int db, ReadOnlySpan<double> rho) -> double`

**Inputs:** The same as `conditional_entropy`: `da`, `db` and `rho`.

**Result:** One real number, 0 or more, in bits.

**It fails when:** the same inputs are wrong as for `conditional_entropy`.

### Example: Entropy

```csharp
double[] bell = {0.5, 0, 0, 0, 0, 0, 0.5, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0.5, 0, 0, 0, 0, 0, 0.5, 0};   // a Bell state
Console.WriteLine(Qinfo.MutualInformation(2, 2, bell).ToString("F4"));   // in bits
```

Output:

```
2.0000
```

### HaarState

**In plain words:** Turns random numbers into a random pure state of a system. You need it to test a method on states that are chosen in the fairest way. The library makes no random numbers, so you give them.

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d` complex numbers.

**Result:** A ket of length 1, written into `out`.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d` finite numbers, `out` is too short, or all the numbers are zero.

### HaarUnitary

**In plain words:** Turns random numbers into a random rotation of a system. A rotation is a table that keeps all lengths. You need it to test a method on rotations that are chosen in the fairest way.

**Inputs:** `d`: the dimension, from 1 to 64. `normals`: exactly `2*d*d` finite random numbers from the standard normal distribution (mean 0, spread 1), without units. `out`: room for `d*d` complex numbers.

**Result:** A unitary table, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `normals` does not have exactly `2*d*d` finite numbers, `out` is too short, or two columns depend on each other, so that one has length zero after the other is removed.

### Example: Random states

```csharp
double[] normals = { 1, 0, 0, 0 };   // 2*d numbers for d = 2
double[] ket = Qinfo.HaarState(2, normals);
Console.WriteLine(ket[0].ToString("F4"));
```

Output:

```
1.0000
```

### ChoiFromKraus

**In plain words:** Turns the Kraus operators of a channel into one big table, the Choi matrix. You need it to study a channel as one table.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The Choi matrix, written into `out`, row-major. It is not divided by `d`.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

### SuperoperatorFromKraus

**In plain words:** Turns the Kraus operators of a channel into a table that you can multiply by a state. You need it when you want to apply a channel as one multiplication.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `kraus`: the operators, each `d*d` finite complex numbers, row-major. `out`: room for `d` to the fourth power entries.

**Result:** The table, written into `out`, row-major. It works on a state that is stored column by column.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `kraus` is empty, incomplete or not finite, or `out` is too short.

### PtmFromKraus

**In plain words:** Turns the Kraus operators of a channel on qubits into a table of real numbers, the Pauli transfer matrix. You need it to see what a channel does to X, Y and Z.

**Inputs:** `n_qubits`: the number of qubits, from 1 to 3. `kraus`: the operators, each `2^n` by `2^n` finite complex numbers. `out`: room for `d` to the fourth power real numbers, with `d` = 2 to the power `n_qubits`. `work`: work space of `3*d*d` entries.

**Result:** The real table, written into `out`, row-major.

**It fails when:** `n_qubits` is outside 1 to 3, `kraus` is empty, incomplete or not finite, or `out` or `work` is too short.

### KrausFromChoi

**In plain words:** Turns the Choi matrix of a channel back into Kraus operators. You need it when you have the big table and want operators.

**Inputs:** `d`: the dimension, from 1 to 8 (`d*d` at most 64). `choi`: the Choi matrix, `d` to the fourth power finite complex numbers, Hermitian. `out`: room for `d` to the fourth power entries. `work`: work space of twice that size.

**Result:** The number of operators, and the operators in `out`. The operators are not unique.

**It fails when:** `d` is less than 1 or `d*d` is more than 64, `choi` has the wrong size, has an entry that is not finite, is not Hermitian, or has a clearly negative eigenvalue, `out` or `work` is too short, or the steps do not converge.

### SuperoperatorFromChoi

**In plain words:** Changes the Choi matrix of a channel into its superoperator. You need it to move between the two forms. This function is in the module `represent`.

**Call:** `Qinfo.SuperoperatorFromChoi(int d, ReadOnlySpan<double> choi) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: `d` to the fourth power finite complex numbers.

**Result:** The superoperator.

**It fails when:** `d` is not valid, `choi` has the wrong size or an entry that is not finite.

### ChoiFromSuperoperator

**In plain words:** Changes the superoperator of a channel into its Choi matrix. It is the inverse of `superoperator_from_choi`. This function is in the module `represent`.

**Call:** `Qinfo.ChoiFromSuperoperator(int d, ReadOnlySpan<double> superop) -> double[]`

**Inputs:** `d`: the dimension, from 1 to 8. `superop`: `d` to the fourth power finite complex numbers.

**Result:** The Choi matrix.

**It fails when:** `d` is not valid, `superop` has the wrong size or an entry that is not finite.

### TracePreservingDefect

**In plain words:** Tells you how far a channel is from keeping the total chance equal to 1. 0 means that the channel is exact. This function is in the module `represent`.

**Call:** `Qinfo.TracePreservingDefect(int d, ReadOnlySpan<double> choi) -> double`

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

### UnitalDefect

**In plain words:** Tells you how far a channel is from keeping the fully mixed state unchanged. 0 means that it does. This function is in the module `represent`.

**Call:** `Qinfo.UnitalDefect(int d, ReadOnlySpan<double> choi) -> double`

**Inputs:** `d`: the dimension, from 1 to 8. `choi`: the Choi matrix, `d` to the fourth power finite complex numbers.

**Result:** One real number, 0 or more, without units.

**It fails when:** `d` is not valid, or `choi` has the wrong size or an entry that is not finite.

### StinespringFromKraus

**In plain words:** Packs the Kraus operators of a channel into one tall table. The tall table shows the channel as a rotation of a larger system. This function is in the module `represent`.

**Call:** `Qinfo.StinespringFromKraus(int d, ReadOnlySpan<double> kraus) -> Counted<double>`

**Inputs:** `d`: the dimension. `kraus`: the operators, each `d*d` finite complex numbers.

**Result:** The number of operators, and the tall table. The result is a `Counted` value: `Count` is the number and `Out` is the table.

**It fails when:** `d` is not valid, `kraus` is empty, incomplete or not finite.

### KrausFromStinespring

**In plain words:** Takes the Kraus operators back out of the tall table of `stinespring_from_kraus`. This function is in the module `represent`.

**Call:** `Qinfo.KrausFromStinespring(int d, int n, ReadOnlySpan<double> v) -> double[]`

**Inputs:** `d`: the dimension. `n`: the number of operators. `v`: the tall table, `n*d` by `d`, finite.

**Result:** The `n` operators.

**It fails when:** `d` or `n` is not valid, `v` has the wrong size or an entry that is not finite.

### ComplementaryChannel

**In plain words:** Tells you what the surroundings of a system learn when a channel acts on it. This function is in the module `represent`.

**Call:** `Qinfo.ComplementaryChannel(int d, ReadOnlySpan<double> kraus, ReadOnlySpan<double> rho) -> Counted<double>`

**Inputs:** `d`: the dimension. `kraus`: the operators, finite. `rho`: the state, `d*d` finite complex numbers.

**Result:** The number of operators `n`, and the `n` by `n` table. The result is a `Counted` value: `Count` is the number and `Out` is the table.

**It fails when:** an input is not valid.

### Example: Channel forms

```csharp
double[] identity = { 1, 0, 0, 0, 0, 0, 1, 0 };   // one Kraus operator
double[] choi = Qinfo.ChoiFromKraus(2, identity);
Console.WriteLine(Qinfo.TracePreservingDefect(2, choi).ToString("F4"));
```

Output:

```
0.0000
```

### DensityFromKet

**In plain words:** Turns the list of numbers of a pure state into its density matrix. You need it when other functions ask for a density matrix and you have a ket.

**Inputs:** `d`: the dimension, from 1 to 64. `ket`: exactly `d` finite complex numbers, without units. Make the length 1 first if you want trace 1. `out`: room for `d*d` entries.

**Result:** The density matrix, written into `out`, row-major.

**It fails when:** `d` is outside 1 to 64, `ket` does not have `d` entries or has an entry that is not finite, or `out` is too short.

### Purity

**In plain words:** Tells you how pure a state is. 1 means that you know the state exactly. You need it as a quick check of how much noise a state has.

**Inputs:** `d`: the dimension, from 1 to 64. `rho`: the density matrix, `d*d` finite complex numbers, Hermitian, without units.

**Result:** One real number. For a normal state it is from 1 divided by `d` up to 1.

**It fails when:** `d` is outside 1 to 64, or `rho` has the wrong size, has an entry that is not finite, or is not Hermitian.

### Example: States

```csharp
double[] rho = Qinfo.DensityFromKet(2, new double[] { 1, 0, 0, 0 });
double[] zero = { 1, 0, 0, 0, 0, 0, 0, 0 };
Console.WriteLine(rho[0].ToString("F4") + " " + Qinfo.Purity(2, zero).ToString("F4"));
```

Output:

```
1.0000 1.0000
```

## F#

```fsharp
open System
open RiceMath.Qinfo

let mixed = [| 0.5; 0.0; 0.0; 0.0; 0.0; 0.0; 0.5; 0.0 |]
printfn "%.4f" (Qinfo.Purity(2, ReadOnlySpan<float>(mixed)))
```

Output: `0.5000`

## Visual Basic

```vb
Imports RiceMath.Qinfo

Module Example
    Sub Main()
        Dim mixed As Double() = {0.5, 0, 0, 0, 0, 0, 0.5, 0}
        Console.WriteLine(Qinfo.Purity(2, mixed).ToString("F4"))
    End Sub
End Module
```

Output: `0.5000`

## Threads

Each call uses its own memory and keeps none, so many threads can call at once.

## Release notes

- Version 0.1 of the C# binding. Not on nuget.org yet.

## Technical notes

- The tests are a console program in `csharp/tests/` with no test package. It returns a non-zero exit code on a failure. It lists the functions of the C header and fails when one has neither a method nor a reason above, replays the reference table of the repository, checks the errors and runs 4 threads.
- The gate builds with warnings as errors, restores from no package source, checks the format and runs the tests; build output goes under `target/`.
- Source: https://github.com/ricemath/ricemath-qinfo/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-qinfo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
