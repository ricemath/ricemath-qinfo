# C library

See [the C API page](../docs/c-api.md) for pointer contracts and examples.

## Number types

The plain functions take `double`. The `_f32` functions take `float`, including the real and
imaginary parts of complex buffers, and return `float` results. For example,
`rm_qinfo_shannon_entropy_f32` with probabilities `{0.5f, 0.5f}` returns `1.0f` bit.
An input above the range of `float` becomes infinity in C; the library rejects it as a nonfinite input.

The `_ratio` functions take `rm_ratio { int64_t num; int64_t den; }` for each scalar real input.
A denominator of zero is an error. Nonintegral ratios are rounded once to `double`; integral ratios
must be representable without rounding. Their results use the plain function's output type because
these indexed functions have rounded results. For example, `rm_qinfo_qubit_channel_kraus_ratio`
with channel `RM_QINFO_CHANNEL_BIT_FLIP` and probability `{1, 4}` returns count `2` and Kraus matrices
`sqrt(3/4) I` and `0.5 X`. Supply storage for 16 complex entries, as for the plain function.

The `_i64` functions take `int64_t` for each scalar real input and use the same result type as `_ratio`.
C silently converts an `int64_t` to `double`, including values above 2^53; these forms check that
conversion. An `int32_t` fits in `_i64` without loss. For example,
`rm_qinfo_qubit_channel_kraus_i64` with bit flip and probability `1` returns count `2`, a zero matrix
and `X`. The integer 9007199254740993 is rejected, also when supplied as `{9007199254740993, 1}`.

The generated [C form table](../docs/c-number-forms.tsv) lists availability and the reason for each omission.
Ratio and integer forms are absent for `shannon_entropy`, `haar_state`, `haar_unitary` and
`density_from_gell_mann`: their real input lists need conversion workspace that the present C
binding cannot carry. Functions whose index says `-` have no ratio or integer form; complex matrix
inputs and fixed arrays keep their native float forms. `bloch_vector_batch`,
`concurrence_pure_batch` and `batch_kernel` have no C binding. The measured-number forms belong
to a separate binding task. The generator reads `docs/number-forms.tsv` and checks this table.
