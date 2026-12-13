# Pure Go package

`go/` ports every public computation function of the Rust crate to package `qinfo`. It uses only the Go standard library
and does not call the C library.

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
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/qinfo`; the package name is `qinfo`.
There are no third-party dependencies and no `go.sum`.

The Go module is not released. Build and test a checkout:

```sh
git clone https://github.com/ricemath/ricemath-qinfo
cd ricemath-qinfo/go
go test ./...
```

In your own module, use the checkout as a local dependency:

```sh
go mod edit -require ricemath.com/qinfo@v0.0.0 -replace ricemath.com/qinfo=/path/to/ricemath-qinfo/go
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).

## API

`Float` admits `float32`, `float64` and named types with those underlying types.
Choose precision through inputs or type arguments, such as `qinfo.ComplexZero[float32]()`.
`Complex[T]` stores `Re` and `Im`. Matrices are row-major; Kraus operators are consecutive `d*d` blocks.
Dimensions satisfy `1 <= d <= MaxDim` (64); Choi and superoperator conversions require `d*d <= 64`.
Follow function comments for slice lengths, buffer overlap and input checks.

The 54 functions below map directly to Rust. Entropies, logarithmic negativity, entanglement of formation
and Jensen-Shannon divergence use bits. Dimensions, counts, probabilities and normalized-state results are unitless.
For arbitrary operators, eigenvalues and partial traces retain input units; Kronecker products multiply units;
square roots take square-root units. `DensityFromKet` and `Purity` square amplitude and matrix units respectively.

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

The three enum types also have `String` methods. Generic functions return an `error`, or `(value, error)` for scalar
results and operator counts. A Bloch vector is returned as `([3]T, error)`. Matrix results go into supplied slices.

## Errors

Use `errors.Is` with sentinels `ErrInvalidInput` and `ErrNoValue`, including for wrapped errors.
Use `errors.As` with `*qinfo.InvalidInputError` (`Name`, `Reason`) or `*qinfo.NoValueError` (`Reason`) for details.
`Name` identifies the first invalid argument; no-value reasons include nonconvergence and unsupported relative entropy.

The error texts are the Rust `Display` texts:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Results and bits

Go functions take the steps of the Rust code, including rounding and evaluation order. Go's `math`
transcendental algorithms differ from Rust's `libm`; `float32` versions evaluate in `float64` before rounding.
Results can differ in the last bits and are not guaranteed bit-identical to Rust results.

Go tests hold every replayed result within its fixture row's tolerance, using the same bounds as Rust tests.
Route O checks `max |y-o| <= k*epsilon*scale`; route X adds the oracle's O-to-X difference to that bound.
Both precisions replay their corresponding tables; property tests check identities and edge cases.
Products feeding a sum use `T(x*y) + z`: explicit rounding prevents architecture-dependent FMA fusion.

## Tests

The tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus these pairs under `tests/data/` (each also has
an `_f32.tsv` version): `gell_mann.tsv`, `pauli_channels.tsv`, `gate_fidelity.tsv`, `multipartite.tsv`,
`pure_concurrence.tsv`, `bipartite_entropy.tsv`, `hs_jensen_shannon.tsv`, `realignment.tsv`, `choi_superop.tsv` and
`stinespring.tsv`. Fixtures come from `tools/oracle/`; tests never regenerate them.

Run the repository gate from the root:

```sh
nice -n 10 tools/gate.sh
```

The Go gate steps run the following commands when their tools are installed. Formatters must print nothing;
`golangci-lint` reads `go/.golangci.yml` when run inside `go/`. The gate does not install tools or dependencies.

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

The last target checks big-endian builds. Without a C compiler, the gate uses `CGO_ENABLED=0 go test -count=1 ./...` and
the same benchmark command without the race detector. The pure Go package itself requires no C compiler.

## Example

Use these function bodies from `go/example_test.go` with imports for `fmt`, `errors` and `qinfo`.
Five examples print numbers with ten significant digits (`%.10g`). Inputs use the first corresponding rows of
`tests/fixtures/values.tsv`, except Pauli channels (`tests/data/pauli_channels.tsv`).
`TestDocsGoHoldsTheExample` checks both snippets and output; `TestDocsGoNamesEveryFunction` checks all 54 mappings.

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

## cgo package

The optional package `ricemath.com/qinfo/cgo` (package `qinfocgo`) returns the Rust results
through the C library. Build the static library from the repository root before building a cgo caller:

```sh
cargo build --release -p ricemath-qinfo-capi
```

A C compiler and cgo are required. Import the existing `qinfo` package for complex numbers and enum types.
All 54 computation functions currently declared in the C header have wrappers: unsuffixed functions use `float64`,
and the `F32` suffix selects `float32`. The header has grown beyond the earlier 34-function scope; no current
computation function is restricted to pure Go. Error types and input names are those of `qinfo`.
Each call owns its error record; callers supply output and scratch slices, which must not overlap mutable buffers.
With `CGO_ENABLED=0`, only the package documentation is built and no C archive is linked.

The agreement test replays all 505 main fixture rows in both precisions against the oracle and pure Go.
Of the 411 value rows per precision, 348 in float64 and 369 in float32 had identical result bits in this run.
Kraus decompositions are compared through the Choi matrices they rebuild, as specified by the fixtures.
The test also checks invalid-input names and no-value errors, and eight concurrent callers check per-call details.

One run with `go test -run '^$' -bench . -benchtime 1x ./cgo/` on an Intel(R) Xeon(R) CPU E5-2650 v4 @ 2.20GHz:

| Benchmark | ns/op |
| --- | ---: |
| BlochVectorGo | 11978 |
| BlochVectorCgo | 21755 |
| SuperoperatorFromChoiGo | 1991 |
| SuperoperatorFromChoiCgo | 31771 |

The timed loops call the functions directly; fixture loading and buffer creation happen before timing.
Bloch uses the first good row in `values.tsv`; reshuffling uses the first good row in `tests/data/choi_superop.tsv`,
because it has no row in `values.tsv`. A single iteration includes first-call costs and does not predict steady-state speed.
Choose pure Go by default for simple builds, portability and small-call overhead. Choose cgo when exact Rust
computation results are needed and a host C toolchain and the Rust static archive are available.
