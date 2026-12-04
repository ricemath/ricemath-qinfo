function varargout = shannon_entropy(p)
% SHANNON_ENTROPY  Call rm_qinfo_shannon_entropy of the C library.
%   result = ricemath.qinfo.shannon_entropy(p)
%   Inputs: p; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs (bits); buffers are C-order columns.
%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('shannon_entropy', p);
end
