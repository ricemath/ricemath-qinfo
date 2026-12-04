function result = trace_distance(rho, sigma)
% TRACE_DISTANCE  Call rm_qinfo_trace_distance of the C library.
%   result = ricemath.qinfo.trace_distance(rho, sigma)
%   Inputs: rho, sigma; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Errors: ricemath:qinfo:invalid_input, no_value, null_pointer, panic, unknown_error.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_qinfo_call('trace_distance', rho, sigma);
end
