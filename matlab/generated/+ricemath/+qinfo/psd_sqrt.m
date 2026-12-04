function varargout = psd_sqrt(a)
% PSD_SQRT  Call rm_qinfo_psd_sqrt of the C library.
%   result = ricemath.qinfo.psd_sqrt(a)
%   Inputs: a; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('psd_sqrt', a);
end
