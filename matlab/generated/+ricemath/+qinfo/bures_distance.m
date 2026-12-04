function varargout = bures_distance(rho, sigma)
% BURES_DISTANCE  Call rm_qinfo_bures_distance of the C library.
%   result = ricemath.qinfo.bures_distance(rho, sigma)
%   Inputs: rho, sigma; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Optional final err output returns C status and detail; [] means success.
%   Without err, C failures throw ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('bures_distance', rho, sigma);
end
