//! Batch timings and checks of the benchmark document. No benchmark dependency is used.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[test]
fn benchmark_table_is_complete() -> Result<(), Box<dyn core::error::Error>> {
    // Given the document, when read, then each function, type and size has three timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains(
        "| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |"
    ));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 12);
    for function in ["bloch_vector_batch", "concurrence_pure_batch"] {
        for ty in ["f32", "f64"] {
            for count in [64, 1_000, 100_000] {
                let prefix = format!("| `{function}` | {ty} | {count} |");
                let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                let row = matching.first().ok_or("missing measurement")?;
                let cells: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for cell in cells.iter().skip(4).take(3) {
                    let timing: f64 = cell.parse()?;
                    assert!(timing.is_finite() && timing > 0.0);
                }
            }
        }
    }
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch"));
    assert!(doc.contains("RICEMATH_QINFO_FORCE_SCALAR=1"));
    assert!(doc.contains("rustc 1."));
    assert!(doc.contains("Processor family:"));
    Ok(())
}

#[test]
fn readme_explains_simd() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README, when read, then it gives the feature switch and the bit guarantee.
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar functions"));
    assert!(readme.contains("docs/benchmarks.md"));
    Ok(())
}

use core::hint::black_box;
use core::time::Duration;
use ricemath_qinfo::batch::{batch_kernel, bloch_vector_batch, concurrence_pure_batch};
use ricemath_qinfo::concurrence::concurrence_pure;
use ricemath_qinfo::{Complex, Error, Float, bloch_vector};
use std::io::{self, Write};
use std::time::Instant;

#[derive(Clone, Copy)]
enum Function {
    Bloch,
    Concurrence,
}

impl Function {
    fn name(self) -> &'static str {
        match self {
            Self::Bloch => "bloch_vector_batch",
            Self::Concurrence => "concurrence_pure_batch",
        }
    }

    fn stride(self) -> usize {
        match self {
            Self::Bloch => 3,
            Self::Concurrence => 1,
        }
    }

    fn scalar<T: Float>(self, input: &[Complex<T>], out: &mut [T]) -> Result<(), Error> {
        match self {
            Self::Bloch => {
                for (slot, value) in out.iter_mut().zip(bloch_vector(input)?) {
                    *slot = value;
                }
            }
            Self::Concurrence => {
                let value = concurrence_pure(input)?;
                out.fill(value);
            }
        }
        Ok(())
    }

    fn batch<T: Float>(
        self,
        input: &[Complex<T>],
        out: &mut [T],
        status: &mut [Result<(), Error>],
    ) -> Result<(), Box<dyn core::error::Error>> {
        match self {
            Self::Bloch => bloch_vector_batch(input, out, status)?,
            Self::Concurrence => concurrence_pure_batch(input, out, status)?,
        }
        Ok(())
    }
}

fn inputs<T: Float>(function: Function, count: usize) -> Vec<Complex<T>> {
    (0..count)
        .flat_map(|i| {
            let a = T::from_f64(0.25) + T::from_usize(i % 16) / T::from_f64(64.0);
            let b = Complex::new(T::from_f64(0.125), T::from_f64(0.0625));
            match function {
                Function::Bloch => [Complex::real(a), b.conj(), b, Complex::real(T::ONE - a)],
                Function::Concurrence => [Complex::real(a), b, b.conj(), Complex::real(T::HALF)],
            }
        })
        .collect()
}

fn median_ns(
    mut run: impl FnMut() -> Result<(), Box<dyn core::error::Error>>,
) -> Result<f64, Box<dyn core::error::Error>> {
    run()?; // Warm up before the samples.
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        let mut iterations = 0_u32;
        loop {
            run()?;
            iterations += 1;
            if start.elapsed() >= Duration::from_millis(30) {
                break;
            }
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(iterations);
    }
    samples.sort_by(f64::total_cmp);
    samples
        .get(3)
        .copied()
        .ok_or_else(|| "missing sample".into())
}

fn measure<T: Float>(ty: &str, writer: &mut impl Write) -> Result<(), Box<dyn core::error::Error>> {
    for function in [Function::Bloch, Function::Concurrence] {
        for count in [64, 1_000, 100_000] {
            let input = inputs::<T>(function, count);
            let mut scalar_out = vec![T::ZERO; count * function.stride()];
            let mut batch_out = scalar_out.clone();
            let mut status = vec![Ok(()); count];
            let mut scalar_status = status.clone();
            let mut scalar = || {
                for ((lane, out), status) in black_box(&input)
                    .chunks_exact(4)
                    .zip(scalar_out.chunks_exact_mut(function.stride()))
                    .zip(&mut scalar_status)
                {
                    *status = function.scalar(lane, out);
                }
                black_box((&scalar_out, &scalar_status));
                Ok(())
            };
            let scalar_ns = median_ns(&mut scalar)?;
            let batch_ns = median_ns(|| {
                function.batch(black_box(&input), &mut batch_out, &mut status)?;
                black_box((&batch_out, &status));
                Ok(())
            })?;
            assert!(status.iter().all(Result::is_ok));
            assert_eq!(status, scalar_status);
            for (scalar, batch) in scalar_out.iter().zip(&batch_out) {
                assert_eq!(scalar.to_f64().to_bits(), batch.to_f64().to_bits());
            }
            writeln!(
                writer,
                "| `{}` | {ty} | {count} | {} | {scalar_ns:.0} | {batch_ns:.0} |",
                function.name(),
                batch_kernel()
            )?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "timing run: use --release --ignored --nocapture"]
fn measurements() -> Result<(), Box<dyn core::error::Error>> {
    let mut writer = io::stdout().lock();
    writeln!(
        writer,
        "| Function | Type | Elements | Kernel | Scalar loop (ns) | Batch (ns) |"
    )?;
    measure::<f32>("f32", &mut writer)?;
    measure::<f64>("f64", &mut writer)
}
