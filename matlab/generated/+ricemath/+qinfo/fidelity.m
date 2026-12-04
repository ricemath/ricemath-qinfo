function varargout = fidelity(rho, sigma)
% FIDELITY  Call rm_qinfo_fidelity of the C library.
%   result = ricemath.qinfo.fidelity(rho, sigma)
%   Inputs: rho, sigma; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('fidelity', rho, sigma);
end
