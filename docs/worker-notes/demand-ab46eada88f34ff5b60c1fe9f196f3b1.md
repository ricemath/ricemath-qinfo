Read the plan and existing SIMD dispatch before making changes.
Add ARM64 NEON kernels that preserve scalar operation order and result bits.
Add mandatory cross-tool checks and ARM64 lint and batch execution steps.
Run focused tests and the declared gate; record any unavailable prerequisites.
Existing AVX2 kernels and cross tools are present; added ARM64 dispatch expectation and vector-width boundary cases before implementation.
ARM64 dispatch test failed with scalar as expected; implemented two f64 and four f32 lanes with separate NEON arithmetic and mandatory gate checks.
