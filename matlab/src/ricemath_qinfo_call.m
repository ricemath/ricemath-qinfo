function varargout = ricemath_qinfo_call(name, varargin)
    % RICEMATH_QINFO_CALL  Call one function of the C library through the MEX gateway.
    %   result = ricemath_qinfo_call(name, arg1, arg2, ...)
    %   Inputs: name, the Rust function name; the arguments of the wrapper (double or single).
    %   Output: the result of the gateway, in the class of the inputs.
    %   Errors: ricemath:qinfo:<kind name> with the error detail text of the C library.
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_qinfo_mex(name, varargin{:});
end
