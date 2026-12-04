function varargout = hermitian_eigenvalues(a)
% HERMITIAN_EIGENVALUES  Call rm_qinfo_hermitian_eigenvalues of the C library.
%   result = ricemath.qinfo.hermitian_eigenvalues(a)
%   Inputs: a; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('hermitian_eigenvalues', a);
end
