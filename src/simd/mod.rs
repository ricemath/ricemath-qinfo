//! Feature-gated SIMD kernels. Scalar functions define each lane.

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(target_arch = "aarch64")]
mod aarch64;

/// True when the architecture supports its kernel and the scalar test hook is unset.
pub(crate) fn available() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        std::is_x86_feature_detected!("avx2")
            && option_env!("RICEMATH_QINFO_FORCE_SCALAR").is_none()
    }
    #[cfg(target_arch = "aarch64")]
    {
        option_env!("RICEMATH_QINFO_FORCE_SCALAR").is_none()
    }
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    false
}

/// Runs full vectors and returns the number of lanes processed.
pub(crate) fn run<T: crate::Float>(
    input: &[crate::Complex<T>],
    out: &mut [T],
    status: &mut [Result<(), crate::Error>],
    stride: usize,
) -> usize {
    #[cfg(target_arch = "x86_64")]
    if available() {
        // SAFETY: available checks AVX2; the batch caller checked all slice lengths.
        return unsafe { x86_64::run(input, out, status, stride) };
    }
    #[cfg(target_arch = "aarch64")]
    if available() {
        // SAFETY: ARM64 has NEON; the batch caller checked all slice lengths.
        return unsafe { aarch64::run(input, out, status, stride) };
    }
    let _ = (input, out, status, stride);
    0
}
