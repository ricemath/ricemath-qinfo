Will inspect the plan and existing MATLAB slice bindings to identify unfinished work.
Will keep changes within the named MATLAB files and generator, plus this required work record.
Will add failing coverage first where coverage is missing, then run focused checks and the project gate.
Existing slice implementation and test_shapes are already present; inspecting shape validation and precision coverage before focused execution.
Added a regression for a Kraus operator count above MAX_DIM: the gateway treats every size_t scalar as a bounded dimension, although the count is not a system dimension.
Removed the speculative count regression after the Rust precondition confirmed d*n <= MAX_DIM. Added a failing test for actual buffer inconsistency: psd_sqrt and density_from_bloch return square matrices instead of C-order columns.
