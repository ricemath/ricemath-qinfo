function test_shapes()
    % TEST_SHAPES  Slice and caller-buffer binding checks.
    %   test_shapes() runs the Octave blocks below.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_shapes');
end

% Given a ket, when bound, then its density buffer is a column in C order.
%!test
%! r = ricemath.qinfo.density_from_ket(2, [1; 0]);
%! assert(size(r), [4 1]);
%! assert(r, [1; 0; 0; 0]);

% Given a wrong slice length, when called, then the C error identifier survives.
%!test
%! try
%!   ricemath.qinfo.density_from_ket(2, [1; 0; 0]);
%!   error('expected invalid input');
%! catch err
%!   assert(err.identifier, 'ricemath:qinfo:invalid_input');
%! end

% Octave canonicalizes signed zero in an all-zero imaginary buffer.
% Expected IEEE bits captured in one run of each Rust function through the C ABI.
% Given each new wrapper, when called, then both precisions retain those bits.
%!test
%! h = { ...
%!   '0000000000000000';
%!   '3FF0000000000000';
%!   '3FE0000000000000';
%!   '8000000000000000';
%! };
%! pure = [1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0];
%! choi = [1 0 0 1 0 0 0 0 0 0 0 0 1 0 0 1];
%! unit = [1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1];
%! cases = { ...
%!   'hermitian_eigenvalues', {[1 0 0 0]}, 'AB', 'AA', 1;
%!   'psd_sqrt', {[1 0 0 0]}, 'BAAA', 'AAAA', 1;
%!   'purity', {[1 0 0 0]}, 'B', 'A', 1;
%!   'bloch_vector', {[1 0 0 0]}, 'AAB', 'AAA', 1;
%!   'density_from_bloch', {[0 0 1]}, 'BAAA', 'ADAA', 1;
%!   'concurrence', {pure}, 'A', 'A', 1;
%!   'entanglement_of_formation', {pure}, 'A', 'A', 1;
%!   'shannon_entropy', {[1]}, 'A', 'A', 1;
%!   'von_neumann_entropy', {[1 0 0 0]}, 'A', 'A', 1;
%!   'renyi_entropy', {[1 0 0 0], 2}, 'D', 'A', 1;
%!   'relative_entropy', {[1 0 0 0], [1 0 0 0]}, 'D', 'A', 1;
%!   'fidelity', {[1 0 0 0], [1 0 0 0]}, 'B', 'A', 1;
%!   'trace_distance', {[1 0 0 0], [1 0 0 0]}, 'A', 'A', 1;
%!   'bures_distance', {[1 0 0 0], [1 0 0 0]}, 'A', 'A', 1;
%!   'hilbert_schmidt_distance', {[1 0 0 0], [1 0 0 0]}, 'A', 'A', 1;
%!   'hermitian_eigen', {2, [1 0 0 0]}, 'AB', 'AA', 2;
%!   'density_from_ket', {2, [1 0]}, 'BAAA', 'AAAA', 2;
%!   'kron', {2, [1 0 0 0], 2, [1 0 0 0]}, 'BAAAAAAAAAAAAAAA', 'AAAAAAAAAAAAAAAA', 4;
%!   'partial_trace', {2, 2, 0, pure}, 'BAAA', 'AAAA', 4;
%!   'partial_transpose', {2, 2, 1, pure}, 'BAAAAAAAAAAAAAAA', 'AAAAAAAAAAAAAAAA', 4;
%!   'negativity', {2, 2, pure}, 'A', 'A', 3;
%!   'log_negativity', {2, 2, pure}, 'A', 'A', 3;
%!   'pauli_expectation', {[3], [1 0 0 0]}, 'B', 'A', 2;
%!   'qubit_channel_kraus', {0, 0}, 'BAABAAAA', 'AAAAAAAA', 0;
%!   'apply_kraus', {2, [1 0 0 1], [1 0 0 0]}, 'BAAA', 'AAAA', 3;
%!   'depolarize', {2, 0, [1 0 0 0]}, 'BAAA', 'AAAA', 3;
%!   'choi_from_kraus', {2, [1 0 0 1]}, 'BAABAAAAAAAABAAB', 'AAAAAAAAAAAAAAAA', 2;
%!   'superoperator_from_kraus', {2, [1 0 0 1]}, 'BAAAABAAAABAAAAB', 'AAAAAAAAAAAAAAAA', 2;
%!   'ptm_from_kraus', {1, [1 0 0 1]}, 'BAAAABAAAABAAAAB', 'AAAAAAAAAAAAAAAA', 2;
%!   'kraus_from_choi', {2, choi}, 'BAAB', 'AAAA', 2;
%!   'haar_state', {2, [1 0 0 0]}, 'BA', 'AA', 2;
%!   'haar_unitary', {2, [1 0 0 0 0 0 1 0]}, 'BAAB', 'AAAA', 2;
%!   'gell_mann_vector', {2, [1 0 0 0]}, 'AAB', 'AAA', 2;
%!   'density_from_gell_mann', {2, [0 0 0]}, 'CAAC', 'ADAA', 2;
%!   'pauli_channel_kraus', {0, 0, 0}, 'BAABAAAAAAAAAAAD', 'AAAAAAAAADAAAAAA', 0;
%!   'generalized_amplitude_damping_kraus', {0, 0}, 'AAAAAAAABAABAAAA', 'AAAAAAAAAAAAAAAA', 0;
%!   'process_fidelity', {2, [1 0 0 1], [1 0 0 1]}, 'B', 'A', 3;
%!   'average_gate_fidelity', {2, [1 0 0 1], [1 0 0 1]}, 'B', 'A', 3;
%!   'partial_trace_multi', {[2 2], [1 0], pure}, 'BAAA', 'AAAA', 3;
%!   'permute_subsystems', {[2 2], [1 0], pure}, 'BAAAAAAAAAAAAAAA', 'AAAAAAAAAAAAAAAA', 3;
%!   'concurrence_pure', {[1 0 0 0]}, 'A', 'A', 1;
%!   'i_concurrence', {2, 2, [1 0 0 0]}, 'A', 'A', 3;
%!   'conditional_entropy', {2, 2, pure}, 'A', 'A', 3;
%!   'mutual_information', {2, 2, pure}, 'A', 'A', 3;
%!   'jensen_shannon_divergence', {2, [1 0 0 0], [1 0 0 0]}, 'A', 'A', 3;
%!   'realign', {2, 2, pure}, 'BAAAAAAAAAAAAAAA', 'ADAADDDDAAAAADAA', 3;
%!   'ccnr_norm', {2, 2, pure}, 'B', 'A', 3;
%!   'superoperator_from_choi', {2, choi}, 'BAAAABAAAABAAAAB', 'AAAAAAAAAAAAAAAA', 2;
%!   'choi_from_superoperator', {2, unit}, 'BAABAAAAAAAABAAB', 'AAAAAAAAAAAAAAAA', 2;
%!   'trace_preserving_defect', {2, choi}, 'A', 'A', 2;
%!   'unital_defect', {2, choi}, 'A', 'A', 2;
%!   'stinespring_from_kraus', {2, [1 0 0 1]}, 'BAAB', 'AAAA', 2;
%!   'kraus_from_stinespring', {2, 1, [1 0 0 1]}, 'BAAB', 'AAAA', 3;
%!   'complementary_channel', {2, [1 0 0 1], [1 0 0 0]}, 'B', 'A', 3;
%!   'error_kind', {257}, 'B', 'A', 0;
%! };
%! h32 = {'00000000'; '3F800000'; '3F000000'; '80000000'};
%! assert(numel(ricemath_qinfo_call('functions')), rows(cases));
%! for k = 1:rows(cases)
%!   fn = str2func(['ricemath.qinfo.' cases{k, 1}]);
%!   args = cases{k, 2};
%!   r = fn(args{:});
%!   assert(columns(r), 1);
%!   rbits = reshape(dec2hex(typecast(real(r(:)), 'uint64'), 16).', 1, []);
%!   assert(rbits, strjoin(h(cases{k, 3} - 'A' + 1), ''));
%!   ibits = reshape(dec2hex(typecast(imag(r(:)), 'uint64'), 16).', 1, []);
%!   expected = strrep(cases{k, 4}, 'D', 'A');
%!   assert(ibits, strjoin(h(expected - 'A' + 1), ''));
%!   if ~strcmp(cases{k, 1}, 'error_kind')
%!     r32 = fn(cellfun(@single, args, 'UniformOutput', false){:});
%!     assert(class(r32), 'single');
%!     rbits32 = reshape(dec2hex(typecast(real(r32(:)), 'uint32'), 8).', 1, []);
%!     expected32 = strjoin(h32(cases{k, 3} - 'A' + 1), '');
%!     if strcmp(cases{k, 1}, 'kraus_from_choi')
%!       % Captured from the f32 Rust C export: rounding gives the predecessor of one.
%!       expected32 = strrep(expected32, '3F800000', '3F7FFFFF');
%!     end
%!     assert(rbits32, expected32);
%!     ibits32 = reshape(dec2hex(typecast(imag(r32(:)), 'uint32'), 8).', 1, []);
%!     assert(ibits32, strjoin(h32(expected - 'A' + 1), ''));
%!   end
%!   j = cases{k, 5};
%!   if j > 0
%!     args{j} = args{j}(1:end-1);
%!   else
%!     args{1} = [args{1}, args{1}];
%!   end
%!   try
%!     fn(args{:});
%!     error('expected invalid input');
%!   catch err
%!     assert(err.identifier, 'ricemath:qinfo:invalid_input');
%!   end
%! end

% Given caller buffers, when multiple outputs are requested, then counts trim the data.
%!test
%! [ops, count] = ricemath.qinfo.qubit_channel_kraus(0, 0);
%! assert(count, 2);
%! assert(size(ops), [8 1]);
%! [values, vectors] = ricemath.qinfo.hermitian_eigen(2, diag([1 2]));
%! assert(values, [1; 2]);
%! assert(reshape(vectors, 2, 2).', eye(2));
%! [reduced, dim] = ricemath.qinfo.partial_trace_multi([2 2], [1 0], diag([1 0 0 0]));
%! assert(dim, 2);
%! assert(reduced, [1; 0; 0; 0]);

% Given complex square input and mixed precision, when packed, then C order and values survive.
%!test
%! ket = [1; 1i] / sqrt(2);
%! rho = ricemath.qinfo.density_from_ket(2, ket);
%! assert(rho, [0.5; -0.5i; 0.5i; 0.5], 1e-15);
%! assert(ricemath.qinfo.bloch_vector(reshape(rho, 2, 2).'), [0; 1; 0], 1e-15);
%! out = ricemath.qinfo.apply_kraus(2, single([1 0 0 1]), reshape(rho, 2, 2).');
%! assert(class(out), 'single');
%! assert(out, single(rho));

% Given malformed metadata or storage, when called, then reject before borrowing the C buffers.
%!test
%! calls = {@() ricemath.qinfo.density_from_ket(2.5, [1 0]), ...
%!          @() ricemath.qinfo.haar_state(2, [1i 0 0 0]), ...
%!          @() ricemath.qinfo.partial_trace_multi([2 2], [0.5 1], eye(4)), ...
%!          @() ricemath.qinfo.density_from_ket(2, sparse([1 0]))};
%! for k = 1:numel(calls)
%!   try
%!     calls{k}();
%!     error('expected invalid input');
%!   catch err
%!     assert(err.identifier, 'ricemath:qinfo:invalid_input');
%!   end
%! end

% Given caller-buffer functions from the first wrapper group, when called, then their
% results follow the same C-order column convention as the remaining buffer functions.
%!test
%! rho = ricemath.qinfo.density_from_bloch([0 0 1]);
%! root = ricemath.qinfo.psd_sqrt(diag([1 0]));
%! assert(size(rho), [4 1]);
%! assert(size(root), [4 1]);
%! assert(rho, [1; 0; 0; 0]);
%! assert(root, [1; 0; 0; 0]);
