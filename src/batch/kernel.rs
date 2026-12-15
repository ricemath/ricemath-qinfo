//! The lane kernels of the batch functions. This kernel is scalar: each lane calls the scalar
//! function, so the bits and the errors are those of the scalar function.

use crate::error::Error;
use crate::{Complex, Float};

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use.
///
/// # Usage
///
/// Call it to see which kernel the batch functions use. It is `"avx2"` with AVX2, `std` and `simd`; otherwise it is `"scalar"`.
/// Set `RICEMATH_QINFO_FORCE_SCALAR` to force the scalar kernel for tests.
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
    if crate::simd::available() {
        return "avx2";
    }
    "scalar"
}

/// Runs `lane` on each lane, in chunks of at most [`CHUNK`] lanes. The caller has checked that
/// the slices hold `status.len()` lanes of the given strides. A lane that fails writes its
/// error to `status` and leaves its output lane unchanged.
pub(crate) fn run<T: Float, F>(
    input: &[Complex<T>],
    in_stride: usize,
    out: &mut [T],
    out_stride: usize,
    status: &mut [Result<(), Error>],
    lane: F,
) where
    F: Fn(&[Complex<T>], &mut [T]) -> Result<(), Error>,
{
    #[cfg(not(feature = "simd"))]
    let done = 0;
    #[cfg(feature = "simd")]
    let done = crate::simd::run(input, out, status, out_stride);
    let input = input.get(done * in_stride..).unwrap_or_default();
    let out = out.get_mut(done * out_stride..).unwrap_or_default();
    let status = status.get_mut(done..).unwrap_or_default();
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
