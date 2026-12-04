function test_replay()
    % TEST_REPLAY  Replay the native producer through every represented public wrapper.
    %   test_replay() requires RICEMATH_QINFO_RESULTS and compares IEEE bits.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_QINFO_RESULTS');
    assert(~isempty(path), 'RICEMATH_QINFO_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), '\n');
    counts = [0 0];
    seen = {};
    differences = {};
    ended = false;
    for line = 1:numel(lines)
        text = lines{line};
        if strncmp(text, 'END ', 4)
            assert(~ended && line == numel(lines), 'duplicate END or rows after END');
            assert(sum(counts), str2double(text(5:end)), 'END count');
            ended = true;
            continue
        end
        fields = strsplit(text, '\t', 'collapsedelimiters', false);
        assert(numel(fields) == 9 && strcmp(fields{1}, 'R'), 'malformed native row');
        precision = find(strcmp(fields{2}, {'f64', 'f32'}));
        assert(numel(precision), 1);
        counts(precision) = counts(precision) + 1;
        seen{end + 1} = [fields{2} ':' fields{3}];
        try
            replay_row(fields);
        catch err
            differences{end + 1} = sprintf('line %d %s: %s', line, fields{3}, err.message);
        end
    end
    assert(ended, 'missing END');
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(isempty(differences), 'native replay differs');
    check_coverage(unique(seen));
end

function replay_row(fields)
    % Decode native double bits even for f32, whose results are widened by the producer.
    ints = decode_list(fields{5}, false);
    args = decode_list(fields{6}, true);
    if strcmp(fields{2}, 'f32')
        args = single(args);
    end
    [inputs, complex_output, counted] = wrapper_inputs(fields{3}, ints, args);
    fn = str2func(['ricemath.qinfo.' fields{3}]);
    if counted
        [result, count, err] = fn(inputs{:});
    else
        [result, err] = fn(inputs{:});
    end
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        assert(err.code, status);
        assert(err.set, 0);
        if ~isempty(err.field)
            field = err.field;
        end
        assert(isempty(result));
    end
    assert(status, str2double(fields{7}), 'status');
    assert(field, fields{9}, 'detail field');
    if status == 0
        result = double(result(:));
        if complex_output
            result = reshape([real(result).'; imag(result).'], [], 1);
        end
        if counted
            if strcmp(fields{3}, 'hermitian_eigen')
                z = double(count(:));
                result = [result; reshape([real(z).'; imag(z).'], [], 1)];
            else
                result = [count; result];
            end
        end
        expected = decode_list(fields{8}, true);
        assert(typecast(result(:), 'uint64'), typecast(expected(:), 'uint64'), 'result bits');
    end
end

function values = decode_list(text, bits)
    % A dash denotes an absent field, never a hexadecimal value.
    values = [];
    if ~strcmp(text, '-')
        parts = strsplit(text, ',');
        if bits
            values = hex2num(char(parts));
        else
            values = cellfun(@str2double, parts);
        end
    end
end

function [inputs, cplx, counted] = wrapper_inputs(name, ints, args)
    % Adapt the native dispatcher's explicit metadata to the public MATLAB signatures.
    cplx = false;
    counted = any(strcmp(name, {'qubit_channel_kraus', 'kraus_from_choi', 'hermitian_eigen'}));
    inputs = {complex_args(args)};
    switch name
        case 'shannon_entropy'
            inputs = {args};
        case 'density_from_bloch'
            inputs = {args};
            cplx = true;
        case 'renyi_entropy'
            inputs = {complex_args(args(2:end)), args(1)};
        case {'relative_entropy', 'fidelity', 'trace_distance', 'bures_distance'}
            split = 2 * ints(1)^2;
            inputs = {complex_args(args(1:split)), complex_args(args(split + 1:end))};
        case 'kron'
            split = 2 * ints(1)^2;
            inputs = {ints(1), complex_args(args(1:split)), ints(2), ...
                      complex_args(args(split + 1:end))};
            cplx = true;
        case {'partial_trace', 'partial_transpose'}
            inputs = {ints(1), ints(2), ints(3), complex_args(args)};
            cplx = true;
        case {'negativity', 'log_negativity'}
            inputs = {ints(1), ints(2), complex_args(args)};
        case 'pauli_expectation'
            inputs = {ints, complex_args(args)};
        case 'qubit_channel_kraus'
            inputs = {ints(1), args(1)};
            cplx = true;
        case 'apply_kraus'
            split = numel(args) - 2 * ints(1)^2;
            inputs = {ints(1), complex_args(args(1:split)), ...
                      complex_args(args(split + 1:end))};
            cplx = true;
        case 'depolarize'
            inputs = {ints(1), args(1), complex_args(args(2:end))};
            cplx = true;
        case {'hermitian_eigen', 'density_from_ket', 'choi_from_kraus', ...
              'superoperator_from_kraus', ...
              'kraus_from_choi', 'ptm_from_kraus'}
            inputs = {ints(1), complex_args(args)};
            cplx = ~any(strcmp(name, {'ptm_from_kraus', 'hermitian_eigen'}));
        case {'haar_state', 'haar_unitary'}
            inputs = {ints(1), args};
            cplx = true;
        case 'psd_sqrt'
            cplx = true;
    end
end

function values = complex_args(args)
    % Keep complex entries in C order as a column.
    values = complex(args(1:2:2 * floor(numel(args) / 2)), args(2:2:end));
end

function check_coverage(seen)
    % Freeze producer gaps explicitly so additions require a replay decision.
    missing = {'average_gate_fidelity', 'ccnr_norm', 'choi_from_superoperator', ...
               'complementary_channel', 'concurrence_pure', 'conditional_entropy', ...
               'density_from_gell_mann', 'error_kind', 'gell_mann_vector', ...
               'generalized_amplitude_damping_kraus', ...
               'hilbert_schmidt_distance', 'i_concurrence', 'jensen_shannon_divergence', ...
               'kraus_from_stinespring', 'mutual_information', 'partial_trace_multi', ...
               'pauli_channel_kraus', 'permute_subsystems', 'process_fidelity', ...
               'realign', 'stinespring_from_kraus', 'superoperator_from_choi', ...
               'trace_preserving_defect', 'unital_defect'};
    wide = cellfun(@(n) ['f64:' n], ricemath_qinfo_call('functions'), ...
                   'UniformOutput', false);
    narrow = strrep(wide, 'f64:', 'f32:');
    bound = [wide; narrow];
    missing = [cellfun(@(n) ['f64:' n], missing(:), 'UniformOutput', false); ...
               cellfun(@(n) ['f32:' n], missing(:), 'UniformOutput', false)];
    assert(setdiff(bound, seen), sort(missing(:)), 'functions without producer rows');
    assert(isempty(setdiff(seen, bound)), 'producer functions without bindings');
end

% Given native results, when replay runs, then status, bits, field and END agree.
%!test
%! test_replay();

% Given no results path, when replay runs, then the message names the variable.
%!test
%! saved = getenv('RICEMATH_QINFO_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_QINFO_RESULTS', '');
%!   fail('test_replay()', 'RICEMATH_QINFO_RESULTS');
%! unwind_protect_cleanup
%!   setenv('RICEMATH_QINFO_RESULTS', saved);
%! end_unwind_protect
