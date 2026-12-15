# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64 with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Measured on 2026-12-14 with the release profile and default target flags.

Each number is nanoseconds per call for the full batch. Lower is faster.
Each call processes the number of elements in the Elements column.
The scalar loop calls the scalar function once per element.
The scalar batch uses the batch API with its scalar kernel.
The SIMD batch uses the same API with its AVX2 kernel.

| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |
| --- | --- | --- | --- | --- | --- |
| `bloch_vector_batch` | f32 | 64 | 1786 | 1855 | 1878 |
| `bloch_vector_batch` | f32 | 1000 | 28001 | 27172 | 31752 |
| `bloch_vector_batch` | f32 | 100000 | 2993810 | 2896507 | 3340879 |
| `concurrence_pure_batch` | f32 | 64 | 2422 | 2260 | 2429 |
| `concurrence_pure_batch` | f32 | 1000 | 32202 | 33918 | 48971 |
| `concurrence_pure_batch` | f32 | 100000 | 3308910 | 3362325 | 5350973 |
| `bloch_vector_batch` | f64 | 64 | 3323 | 3217 | 2293 |
| `bloch_vector_batch` | f64 | 1000 | 46237 | 53463 | 27229 |
| `bloch_vector_batch` | f64 | 100000 | 5616777 | 6585213 | 3841489 |
| `concurrence_pure_batch` | f64 | 64 | 2752 | 2567 | 2513 |
| `concurrence_pure_batch` | f64 | 1000 | 62814 | 40615 | 35134 |
| `concurrence_pure_batch` | f64 | 100000 | 4027862 | 3745641 | 3615952 |

SIMD gives no general speed gain in this run. The f32 SIMD batches are
slower than the scalar batches in all measured cases. The f64 Bloch batches
are about 1.4 to 2.0 times faster than the scalar batches. The f64 concurrence
gain is small, about 1.0 to 1.2 times. These gains are smaller than a SIMD
lane count might suggest. Use measurements for your own inputs.
These timings do not establish NEON speed on ARM64.

## Repeat the measurements

Run these commands from the repository root. No new dependency is needed.
Run the two measurements in sequence. Do not run other builds at the same time.

```sh
rustc --version
RICEMATH_QINFO_FORCE_SCALAR=1 nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- measurements --ignored --nocapture
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- measurements --ignored --nocapture
```

Keep `RICEMATH_QINFO_FORCE_SCALAR` unset for the second command.
Check the Kernel column: the first run must say `scalar`. The second must say
`avx2` or `neon` to measure SIMD. A scalar fallback is not a SIMD measurement.
Use the scalar loop and batch columns from the first run, and the batch column
from the second run, to fill the table above. Both runs also print a scalar
loop time. Changes in that time show run variation.

The program uses varied finite inputs. Bloch inputs are Hermitian qubit states.
Concurrence inputs are nonzero kets; the scalar function normalizes them.
Inputs, output buffers and status buffers are made before timing starts.
Both paths write outputs and a status for each element. Results pass through
`black_box`. The program checks the output bits and statuses after timing.
Each path has one warm-up call, then seven samples of at least 30 ms each.
The reported time is the median sample time per call. There is no speed threshold.

Run the document checks without the timing loop:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

The gate runs these checks. They check the table shape, all twelve cases,
positive finite timings, repeat commands and the README feature instructions.
