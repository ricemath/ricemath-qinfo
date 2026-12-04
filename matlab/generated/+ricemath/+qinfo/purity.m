function varargout = purity(rho)
% PURITY  Call rm_qinfo_purity of the C library.
%   result = ricemath.qinfo.purity(rho)
%   Inputs: rho; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('purity', rho);
end
