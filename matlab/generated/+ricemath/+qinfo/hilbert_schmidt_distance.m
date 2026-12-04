function varargout = hilbert_schmidt_distance(rho, sigma)
% HILBERT_SCHMIDT_DISTANCE  Call rm_qinfo_hilbert_schmidt_distance of the C library.
%   result = ricemath.qinfo.hilbert_schmidt_distance(rho, sigma)
%   Inputs: rho, sigma; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Optional final err output returns C status and detail; [] means success.
%   Without err, C failures throw ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('hilbert_schmidt_distance', rho, sigma);
end
