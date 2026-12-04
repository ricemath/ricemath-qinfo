function varargout = ricemath_qinfo_call(name, varargin)
    % RICEMATH_QINFO_CALL  Preserve C status and detail in either public error form.
    %   Values precede err; omitted err makes a C failure throw.
    % Copyright (c) 2026 Kevin J. Rice
    fixed = {'version', 'functions', 'error_kind'};
    if any(strcmp(name, fixed))
        varargout = {ricemath_qinfo_mex(name, varargin{:}), []};
        return
    end
    multiple = {'hermitian_eigen', 'qubit_channel_kraus', 'kraus_from_choi', ...
                'pauli_channel_kraus', 'generalized_amplitude_damping_kraus', ...
                'partial_trace_multi', 'stinespring_from_kraus', 'complementary_channel'};
    outputs = 1 + any(strcmp(name, multiple));
    values = cell(1, outputs + 1);
    [values{:}] = ricemath_qinfo_mex(['status:' name], varargin{:});
    err = values{end};
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = sprintf('invalid input %s: %s', err.field, err.reason);
        elseif strcmp(err.kind_name, 'no_value')
            err.message = ['no value: ' err.reason];
        else
            err.message = err.reason;
        end
        if nargout <= outputs
            error(['ricemath:qinfo:' err.kind_name], '%s', err.message);
        end
    end
    values{end} = err;
    varargout = values(1:max(nargout, 1));
end
