//! The lane kernels of the batch functions. The scalar kernel calls the scalar function for
//! each lane, so the bits and the errors are those of the scalar function. With the feature
//! `simd`, a SIMD kernel runs when the processor has it.

use crate::bloch::bloch_vector;
use crate::complex::Complex;
use crate::concurrence::concurrence_pure;
use crate::error::Error;
use crate::float::Float;

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use.
///
/// # Usage
///
/// Call it to see which kernel the batch functions use. It is `"scalar"`, or `"avx2"` with the
/// feature `simd` on a processor with AVX2.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_qinfo::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// - [`bloch_vector_batch`](crate::batch::bloch_vector_batch): a batch function.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if let Some(name) = crate::simd::name() {
        return name;
    }
    "scalar"
}

/// The scalar lane of `bloch_vector_batch`.
pub(crate) fn bloch_lane<T: Float>(x: &[Complex<T>], y: &mut [T]) -> Result<(), Error> {
    let r = bloch_vector(x)?;
    for (slot, v) in y.iter_mut().zip(r) {
        *slot = v;
    }
    Ok(())
}

/// The scalar lane of `concurrence_pure_batch`.
pub(crate) fn concurrence_lane<T: Float>(x: &[Complex<T>], y: &mut [T]) -> Result<(), Error> {
    let c = concurrence_pure(x)?;
    for slot in y {
        *slot = c;
    }
    Ok(())
}

/// The kernel of `bloch_vector_batch`: the SIMD kernel when there is one, else the scalar one.
pub(crate) fn bloch<T: Float>(rho: &[Complex<T>], out: &mut [T], status: &mut [Result<(), Error>]) {
    #[cfg(feature = "simd")]
    if crate::simd::bloch(rho, out, status) {
        return;
    }
    run(rho, 4, out, 3, status, bloch_lane);
}

/// The kernel of `concurrence_pure_batch`: the SIMD kernel when there is one, else the scalar one.
pub(crate) fn concurrence<T: Float>(
    psi: &[Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), Error>],
) {
    #[cfg(feature = "simd")]
    if crate::simd::concurrence(psi, out, status) {
        return;
    }
    run(psi, 4, out, 1, status, concurrence_lane);
}

/// Runs `lane` on each lane, in chunks of at most [`CHUNK`] lanes. The caller has checked that
/// the slices hold `status.len()` lanes of the given strides. A lane that fails writes its
/// error to `status` and leaves its output lane unchanged.
pub(crate) fn run<A, B, F>(
    input: &[A],
    in_stride: usize,
    out: &mut [B],
    out_stride: usize,
    status: &mut [Result<(), Error>],
    lane: F,
) where
    F: Fn(&[A], &mut [B]) -> Result<(), Error>,
{
    let chunks = input
        .chunks(CHUNK * in_stride)
        .zip(out.chunks_mut(CHUNK * out_stride))
        .zip(status.chunks_mut(CHUNK));
    for ((in_chunk, out_chunk), status_chunk) in chunks {
        let lanes = in_chunk
            .chunks_exact(in_stride)
            .zip(out_chunk.chunks_exact_mut(out_stride));
        for ((x, y), s) in lanes.zip(status_chunk.iter_mut()) {
            *s = lane(x, y);
        }
    }
}
