function varargout = bloch_vector(rho)
% BLOCH_VECTOR  Call rm_qinfo_bloch_vector of the C library.
%   result = ricemath.qinfo.bloch_vector(rho)
%   Inputs: rho; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('bloch_vector', rho);
end
