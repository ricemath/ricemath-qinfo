# Pure Go package

`go/` ports every public computation function of the Rust crate to package
`qinfo`. It uses only the Go standard library and does not call the C library.
The module is not published.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Module, numeric types, errors and shared helpers | done |
| 2 | Hermitian eigenvalues, eigenvectors and PSD square root | done |
| 3 | Bloch coordinates and Haar sampling | done |
| 4 | Channels and composite systems | done |
| 5 | Entropies, distances and concurrence | done |
| 6 | Partial transpose, negativity and realignment | done |
| 7 | Channel representations and state functions; complete API coverage | done |
| 8 | User guide, checked examples and README link | done |
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-qinfo-rust/go`; the package name is `qinfo`.
There are no third-party dependencies and no `go.sum`.

Until publication, use a local clone. In your application's `go.mod`, add a
requirement and a replacement pointing to the clone's `go/` directory:

```go
require github.com/ricemath/ricemath-qinfo-rust/go v0.0.0

replace github.com/ricemath/ricemath-qinfo-rust/go => /path/to/ricemath-qinfo-rust/go
```

Import the package with:

```go
import "github.com/ricemath/ricemath-qinfo-rust/go"
```

## API

The type set `Float` admits `float32` and `float64`, including named types
with those underlying types. Select precision through inputs or an explicit
argument such as `qinfo.ComplexZero[float32]()`. `Complex[T]` stores `Re` and
`Im`; it is separate from Go's built-in complex types.

Matrices are row-major slices of `Complex[T]`. General dimensions satisfy
`1 <= d <= MaxDim` (64); Choi and superoperator conversions need `d*d <= 64`.
A bipartite basis index is `i*db+k`, with A most significant. Kraus operators
are consecutive `d*d` blocks. Inputs have exactly the lengths in the Go
function comments; output and work slices need at least the documented lengths.
Caller-owned output and scratch buffers must be disjoint from inputs and each
other where required. Functions preserve unused output tails. Hermitian
routines check symmetry, then read the lower triangle and real diagonal.
There is no automatic normalization; consult each function's input checks.

The 54 computation functions below map directly to Rust free functions.
Entropy, logarithmic negativity, entanglement of formation and Jensen-Shannon
divergence use bits (base-two logarithms). Dimensions, counts and probabilities
are unitless; quantum states, channels, coordinates, fidelities, distances and
concurrences are dimensionless under their usual normalized-state conventions.
For arbitrary operators, eigenvalues and partial traces retain input units,
Kronecker products multiply units, and square roots take square-root units.
`DensityFromKet` and `Purity` square amplitude and matrix units respectively.
Other scaling details are in the Go function comments, matching the Rust docs.

| Rust function | Go function |
| --- | --- |
| `bloch_vector` | `BlochVector` |
| `density_from_bloch` | `DensityFromBloch` |
| `pauli_expectation` | `PauliExpectation` |
| `gell_mann_vector` | `GellMannVector` |
| `density_from_gell_mann` | `DensityFromGellMann` |
| `qubit_channel_kraus` | `QubitChannelKraus` |
| `pauli_channel_kraus` | `PauliChannelKraus` |
| `generalized_amplitude_damping_kraus` | `GeneralizedAmplitudeDampingKraus` |
| `apply_kraus` | `ApplyKraus` |
| `depolarize` | `Depolarize` |
| `process_fidelity` | `ProcessFidelity` |
| `average_gate_fidelity` | `AverageGateFidelity` |
| `kron` | `Kron` |
| `partial_trace` | `PartialTrace` |
| `partial_trace_multi` | `PartialTraceMulti` |
| `permute_subsystems` | `PermuteSubsystems` |
| `concurrence` | `Concurrence` |
| `concurrence_pure` | `ConcurrencePure` |
| `i_concurrence` | `IConcurrence` |
| `entanglement_of_formation` | `EntanglementOfFormation` |
| `fidelity` | `Fidelity` |
| `trace_distance` | `TraceDistance` |
| `bures_distance` | `BuresDistance` |
| `hilbert_schmidt_distance` | `HilbertSchmidtDistance` |
| `jensen_shannon_divergence` | `JensenShannonDivergence` |
| `hermitian_eigen` | `HermitianEigen` |
| `hermitian_eigenvalues` | `HermitianEigenvalues` |
| `psd_sqrt` | `PsdSqrt` |
| `shannon_entropy` | `ShannonEntropy` |
| `von_neumann_entropy` | `VonNeumannEntropy` |
| `renyi_entropy` | `RenyiEntropy` |
| `relative_entropy` | `RelativeEntropy` |
| `conditional_entropy` | `ConditionalEntropy` |
| `mutual_information` | `MutualInformation` |
| `haar_state` | `HaarState` |
| `haar_unitary` | `HaarUnitary` |
| `partial_transpose` | `PartialTranspose` |
| `negativity` | `Negativity` |
| `log_negativity` | `LogNegativity` |
| `realign` | `Realign` |
| `ccnr_norm` | `CcnrNorm` |
| `superoperator_from_choi` | `SuperoperatorFromChoi` |
| `choi_from_superoperator` | `ChoiFromSuperoperator` |
| `trace_preserving_defect` | `TracePreservingDefect` |
| `unital_defect` | `UnitalDefect` |
| `choi_from_kraus` | `ChoiFromKraus` |
| `superoperator_from_kraus` | `SuperoperatorFromKraus` |
| `ptm_from_kraus` | `PtmFromKraus` |
| `kraus_from_choi` | `KrausFromChoi` |
| `stinespring_from_kraus` | `StinespringFromKraus` |
| `kraus_from_stinespring` | `KrausFromStinespring` |
| `complementary_channel` | `ComplementaryChannel` |
| `density_from_ket` | `DensityFromKet` |
| `purity` | `Purity` |

Types, constants, constructors and methods use these names:

| Rust name | Go name |
| --- | --- |
| `Float` (`f32`, `f64`) | `Float` (`float32`, `float64`) |
| `Complex<T>` (`re`, `im`) | `Complex[T]` (`Re`, `Im`) |
| `Complex::new`, `real`, `zero`, `one` | `NewComplex`, `ComplexReal`, `ComplexZero`, `ComplexOne` |
| `conj`, `norm_sqr`, `abs`, `scale`, `is_finite` | `Conj`, `NormSqr`, `Abs`, `Scale`, `IsFinite` |
| Complex `+`, `-`, `*`, unary `-` | `Add`, `Sub`, `Mul`, `Neg` methods |
| `Subsystem::{A, B}` | `Subsystem`, `SubsystemA`, `SubsystemB` |
| `Pauli::{I, X, Y, Z}` | `Pauli`, `PauliI`, `PauliX`, `PauliY`, `PauliZ` |
| `QubitChannel::BitFlip` | `QubitChannel`, `QubitChannelBitFlip` |
| `QubitChannel::PhaseFlip` | `QubitChannelPhaseFlip` |
| `QubitChannel::BitPhaseFlip` | `QubitChannelBitPhaseFlip` |
| `QubitChannel::Depolarizing` | `QubitChannelDepolarizing` |
| `QubitChannel::AmplitudeDamping` | `QubitChannelAmplitudeDamping` |
| `QubitChannel::PhaseDamping` | `QubitChannelPhaseDamping` |
| `MAX_DIM` | `MaxDim` |
| Crate version | `Version` |
| `Error` | Go `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` |

The three enum types also have `String` methods. Generic functions return an
`error`, or `(value, error)` for scalar results and operator counts. A Bloch
vector is returned as `([3]T, error)`. Matrix results go into supplied slices.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use
`errors.Is(err, qinfo.ErrInvalidInput)` or `errors.Is(err, qinfo.ErrNoValue)`
to identify the category, including through wrapped errors. Use `errors.As`
with a variable of type `*qinfo.InvalidInputError` or `*qinfo.NoValueError`
to read the details. `InvalidInputError` holds the first invalid argument's
`Name` and `Reason`; `NoValueError` holds `Reason` (for example, failed Jacobi
convergence or a relative entropy outside the second state's support).

The error texts are the Rust `Display` texts:

```text
invalid input {name}: {reason}
no value: {reason}
```

The checked error example below demonstrates both `errors.Is` and `errors.As`.

## Results and bits

Go functions take the steps of the Rust code, including precision rounding
and evaluation order. Go's `math` transcendental functions use algorithms
that differ from Rust's `libm`, and the `float32` versions evaluate in
`float64` before rounding. Results can therefore differ in the last bits;
Go results are not guaranteed bit-identical to Rust results.

The Go tests hold every replayed result within the tolerance of its fixture
row, using the same bounds as the Rust tests. Route O checks
`max |y-o| <= k*epsilon*scale`; route X permits that bound plus the oracle's
O-to-X difference. Both precisions replay their corresponding tables;
property tests check identities and edge cases independently.

Products that feed a sum are written `T(x*y) + z`. This explicit rounding
prevents an architecture from fusing the product and sum into an FMA.

## Tests

The tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus these
pairs under `tests/data/` (each also has an `_f32.tsv` version):
`gell_mann.tsv`, `pauli_channels.tsv`, `gate_fidelity.tsv`, `multipartite.tsv`,
`pure_concurrence.tsv`, `bipartite_entropy.tsv`, `hs_jensen_shannon.tsv`,
`realignment.tsv`, `choi_superop.tsv` and `stinespring.tsv`.
Fixtures come from `tools/oracle/`; tests never regenerate them.

Run the repository gate from the root:

```sh
nice -n 10 tools/gate.sh
```

The Go gate steps run the following commands when their tools are installed.
Formatters must print nothing; `golangci-lint` reads `go/.golangci.yml` when
run inside `go/`. The gate does not install tools or dependencies.

```sh
gofumpt -l go
goimports -l go
cd go
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The last target checks big-endian builds. Without a C compiler, the gate uses
`CGO_ENABLED=0 go test -count=1 ./...` and the same benchmark command without
the race detector. The pure Go package itself requires no C compiler.

## Example

These snippets are function bodies from `go/example_test.go`; use them in a
function with imports for `fmt`, `errors` (the error example) and `qinfo`.
The five Go examples print numbers with ten significant digits (`%.10g`).
The Bloch, eigenvalue, fidelity and error inputs are the first corresponding
successful or error rows of `tests/fixtures/values.tsv`. Pauli-channel rows
are in `tests/data/pauli_channels.tsv`; that example uses its first successful
row, the identity channel with zero Pauli probabilities.

`TestDocsGoHoldsTheExample` keeps both marked snippets and their combined
output equal to this guide. `TestDocsGoNamesEveryFunction` checks the 54
function mappings against the port map. Run these checks and all examples:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

```go
rho := []qinfo.Complex[float64]{{Re: 1.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}, {Re: 0.0, Im: 0.0}}
r, err := qinfo.BlochVector(rho)
if err != nil {
	panic(err)
}
fmt.Printf("Bloch: %.10g %.10g %.10g\n", r[0], r[1], r[2])
```

```go
err := qinfo.HermitianEigenvalues[float64](0, nil, nil, nil)
fmt.Printf("Invalid input: %t\n", errors.Is(err, qinfo.ErrInvalidInput))
var detail *qinfo.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("Error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
Bloch: 0 0 1
Invalid input: true
Argument: d; reason: must be in 1 ..= MAX_DIM
Error: invalid input d: must be in 1 ..= MAX_DIM
```
