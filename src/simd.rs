//! The SIMD kernels of the batch functions. They are compiled only with the cargo feature
//! `simd`. The scalar function defines each lane: a SIMD kernel gives the same bits.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::complex::Complex;
use crate::error::Error;
use crate::float::Float;

#[cfg(all(target_arch = "x86_64", feature = "std"))]
#[expect(
    unsafe_code,
    reason = "AVX2 intrinsics and slice casts; each unsafe block has a SAFETY comment"
)]
mod x86_64;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`).
///
/// # Usage
///
/// Call it in a test, to compare the SIMD kernel with the scalar kernel. It acts on the
/// whole process.
///
/// # Examples
///
/// ```
/// ricemath_qinfo::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_qinfo::batch::batch_kernel(), "scalar");
/// ricemath_qinfo::batch::force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// - [`batch_kernel`](crate::batch::batch_kernel): the name of the kernel in use.
pub fn force_scalar_kernel(force: bool) {
    FORCE_SCALAR.store(force, Ordering::Relaxed);
}

/// The name of the SIMD kernel in use, or `None` for the scalar kernel.
pub(crate) fn name() -> Option<&'static str> {
    if FORCE_SCALAR.load(Ordering::Relaxed) {
        return None;
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if std::is_x86_feature_detected!("avx2") {
        return Some("avx2");
    }
    None
}

/// Runs the SIMD kernel of `bloch_vector_batch`. It gives `false` when it did nothing.
pub(crate) fn bloch<T: Float>(
    rho: &[Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), Error>],
) -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if name().is_some() {
        return x86_64::bloch(rho, out, status);
    }
    let _ = (rho, out, status);
    false
}

/// Runs the SIMD kernel of `concurrence_pure_batch`. It gives `false` when it did nothing.
pub(crate) fn concurrence<T: Float>(
    psi: &[Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), Error>],
) -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if name().is_some() {
        return x86_64::concurrence(psi, out, status);
    }
    let _ = (psi, out, status);
    false
}
