Implement the numbered WebAssembly C ABI for calls 0 through 13 within the assigned paths.
Read the plan and C boundary contracts before implementing; use native tests to establish dispatch and exact results.
Verify the focused crate tests, WebAssembly imports when available, and the repository gate.
Base focused test fails because no wasm package exists; wrote native tests first for dispatch, core bits, errors and metadata. Implementing the C buffer adapter next.
