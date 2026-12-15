//! Feature-gated SIMD kernels. Scalar functions define each lane.

#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86_64;

/// True when the runtime supports AVX2 and the scalar test hook is unset.
pub(crate) fn available() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        std::is_x86_feature_detected!("avx2")
            && std::env::var_os("RICEMATH_QINFO_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    false
}

/// Runs full vectors and returns the number of lanes processed.
pub(crate) fn run<T: crate::Float>(
    input: &[crate::Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), crate::Error>],
    stride: usize,
) -> usize {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if available() {
        // SAFETY: available checks AVX2; the batch caller checked all slice lengths.
        return unsafe { x86_64::run(input, out, status, stride) };
    }
    let _ = (input, out, status, stride);
    0
}
