//! Batch functions: many inputs in one call, slices in and slices out.
//!
//! Each `<name>_batch` gives, for each lane, the bits and the error of the scalar function.
//! The caller gives the number of lanes by the length of `status`. The input and output slices
//! hold that many lanes, side by side. A wrong slice length gives a [`BatchError`] and nothing
//! is written. A lane with a bad input writes its [`Error`] to `status`, leaves its output lane
//! unchanged and does not stop the other lanes. Lanes run in chunks of at most 64 on the
//! stack. Nothing is allocated.

use core::fmt;

use crate::bloch::{bloch_vector, density_from_bloch};
use crate::complex::Complex;
use crate::concurrence::concurrence_pure;
use crate::error::Error;
use crate::float::Float;

mod kernel;

pub use kernel::batch_kernel;

/// A slice of a batch call has the wrong length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slice `name` has `got` entries, and `expected` are needed for the lane count.
    Length {
        /// The name of the argument.
        name: &'static str,
        /// The length needed.
        expected: usize,
        /// The length given.
        got: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::Length {
            name,
            expected,
            got,
        } = self;
        write!(
            f,
            "batch argument {name}: length {got}, expected {expected}"
        )
    }
}

impl core::error::Error for BatchError {}

/// Checks that `name` has `lanes * stride` entries.
fn check_len(
    name: &'static str,
    len: usize,
    lanes: usize,
    stride: usize,
) -> Result<(), BatchError> {
    let expected = lanes.saturating_mul(stride);
    if len == expected {
        Ok(())
    } else {
        Err(BatchError::Length {
            name,
            expected,
            got: len,
        })
    }
}

/// [`bloch_vector`] for many qubit matrices.
///
/// `rho` holds 4 entries for each lane, and `out` holds 3 values for each lane.
///
/// # Usage
///
/// Use it for many qubit matrices in one call. The values have the units and the meaning of the scalar function.
///
/// # Errors
///
/// [`BatchError::Length`] when `rho` has not `4 * status.len()` entries, or `out` has not
/// `3 * status.len()`. The error of [`bloch_vector`] for a lane goes to `status`.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, Error};
/// use ricemath_qinfo::batch::bloch_vector_batch;
/// let rho = [Complex::new(0.5_f64, 0.0); 4];
/// let mut out = [0.0; 3];
/// let mut status = [Ok::<(), Error>(()); 1];
/// bloch_vector_batch(&rho, &mut out, &mut status)?;
/// assert!(status[0].is_ok() && out[0] > 0.99);
/// # Ok::<(), ricemath_qinfo::batch::BatchError>(())
/// ```
///
/// # See also
///
/// - [`bloch_vector`]: the scalar function, which defines each lane.
/// - [`batch_kernel`]: the name of the kernel in use.
pub fn bloch_vector_batch<T: Float>(
    rho: &[Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), Error>],
) -> Result<(), BatchError> {
    check_len("rho", rho.len(), status.len(), 4)?;
    check_len("out", out.len(), status.len(), 3)?;
    kernel::run(rho, 4, out, 3, status, |x, y| {
        let r = bloch_vector(x)?;
        for (slot, v) in y.iter_mut().zip(r) {
            *slot = v;
        }
        Ok(())
    });
    Ok(())
}

/// [`density_from_bloch`] for many Bloch vectors.
///
/// `r` holds 3 values for each lane, and `out` holds 4 entries for each lane.
///
/// # Usage
///
/// Use it for many Bloch vectors in one call. The values have the units and the meaning of the scalar function.
///
/// # Errors
///
/// [`BatchError::Length`] when `r` has not `3 * status.len()` values, or `out` has not
/// `4 * status.len()` entries. The error of [`density_from_bloch`] for a lane goes to `status`.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, Error};
/// use ricemath_qinfo::batch::density_from_bloch_batch;
/// let mut out = [Complex::zero(); 4];
/// let mut status = [Ok::<(), Error>(()); 1];
/// density_from_bloch_batch(&[0.0_f64, 0.0, 1.0], &mut out, &mut status)?;
/// assert!(status[0].is_ok() && out[0].re > 0.99);
/// # Ok::<(), ricemath_qinfo::batch::BatchError>(())
/// ```
///
/// # See also
///
/// - [`density_from_bloch`]: the scalar function, which defines each lane.
/// - [`batch_kernel`]: the name of the kernel in use.
pub fn density_from_bloch_batch<T: Float>(
    r: &[T],
    out: &mut [Complex<T>],
    status: &mut [Result<(), Error>],
) -> Result<(), BatchError> {
    check_len("r", r.len(), status.len(), 3)?;
    check_len("out", out.len(), status.len(), 4)?;
    kernel::run(r, 3, out, 4, status, |x, y| {
        let v = <[T; 3]>::try_from(x).map_err(|_| Error::NoValue {
            reason: "lane of the wrong size",
        })?;
        density_from_bloch(v, y)
    });
    Ok(())
}

/// [`concurrence_pure`] for many two-qubit kets.
///
/// `psi` holds 4 amplitudes for each lane, and `out` holds 1 value for each lane.
///
/// # Usage
///
/// Use it for many two-qubit kets in one call. The values have the units and the meaning of the scalar function.
///
/// # Errors
///
/// [`BatchError::Length`] when `psi` has not `4 * status.len()` entries, or `out` has not
/// `status.len()`. The error of [`concurrence_pure`] for a lane goes to `status`.
///
/// # Examples
///
/// ```
/// use ricemath_qinfo::{Complex, Error};
/// use ricemath_qinfo::batch::concurrence_pure_batch;
/// let psi = [Complex::real(0.5_f64), Complex::zero(), Complex::zero(), Complex::real(0.5)];
/// let mut out = [0.0];
/// let mut status = [Ok::<(), Error>(()); 1];
/// concurrence_pure_batch(&psi, &mut out, &mut status)?;
/// assert!((out[0] - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_qinfo::batch::BatchError>(())
/// ```
///
/// # See also
///
/// - [`concurrence_pure`]: the scalar function, which defines each lane.
/// - [`batch_kernel`]: the name of the kernel in use.
pub fn concurrence_pure_batch<T: Float>(
    psi: &[Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), Error>],
) -> Result<(), BatchError> {
    check_len("psi", psi.len(), status.len(), 4)?;
    check_len("out", out.len(), status.len(), 1)?;
    kernel::run(psi, 4, out, 1, status, |x, y| {
        let c = concurrence_pure(x)?;
        for slot in y {
            *slot = c;
        }
        Ok(())
    });
    Ok(())
}
