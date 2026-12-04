function varargout = fidelity(rho, sigma)
% FIDELITY  Call rm_qinfo_fidelity of the C library.
%   result = ricemath.qinfo.fidelity(rho, sigma)
%   Inputs: rho, sigma; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs; buffers are C-order columns.
%   Optional final err output returns C status and detail; [] means success.
%   Without err, C failures throw ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('fidelity', rho, sigma);
end
