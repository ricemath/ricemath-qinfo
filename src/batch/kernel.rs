//! The lane kernels of the batch functions. This kernel is scalar: each lane calls the scalar
//! function, so the bits and the errors are those of the scalar function.

use crate::error::Error;

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use.
///
/// # Usage
///
/// Call it to see which kernel the batch functions use. It is `"scalar"` in this version.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_qinfo::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// - [`bloch_vector_batch`](crate::batch::bloch_vector_batch): a batch function.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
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
