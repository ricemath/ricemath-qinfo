Will inspect the plan and existing MATLAB slice bindings to identify unfinished work.
Will keep changes within the named MATLAB files and generator, plus this required work record.
Will add failing coverage first where coverage is missing, then run focused checks and the project gate.
Existing slice implementation and test_shapes are already present; inspecting shape validation and precision coverage before focused execution.
Added a regression for a Kraus operator count above MAX_DIM: the gateway treats every size_t scalar as a bounded dimension, although the count is not a system dimension.
Removed the speculative count regression after the Rust precondition confirmed d*n <= MAX_DIM. Added a failing test for actual buffer inconsistency: psd_sqrt and density_from_bloch return square matrices instead of C-order columns.
Captured the additional 15 f64/f32 Rust results through the C ABI; Renyi and relative entropy preserve negative zero. Extended exact bit checks to f32 and verified the table covers every computation wrapper.
Buffer shape regression failed before the source fix as expected. Both old buffer functions now return C-order columns; running all MATLAB tests, generated-file checks, and lint.
The first gate reached Go lint but staticcheck could not write its default cache in the read-only home directory. Will rerun with XDG_CACHE_HOME inside target; no gate changes.
