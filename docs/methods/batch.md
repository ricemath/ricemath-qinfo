# Methods: batch

## batch_kernel

**Calculates:** the name of the kernel that the batch functions use: `"avx2"`, `"neon"` or `"scalar"`.

**Equation:** none. The result is a fixed text, not a number.

**Steps:** with the feature `simd`, the function asks `crate::simd::available()`. If it is true, the result is `"neon"` on ARM64 and `"avx2"` otherwise. In every other case the result is `"scalar"`. Setting `RICEMATH_QINFO_FORCE_SCALAR` at build time forces the scalar kernel for tests.

**Range and errors:** no input and no error.

**Definition:** the result names the code path that is in use. It is a helper, and it has no source.
