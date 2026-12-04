function varargout = renyi_entropy(rho, alpha)
% RENYI_ENTROPY  Call rm_qinfo_renyi_entropy of the C library.
%   result = ricemath.qinfo.renyi_entropy(rho, alpha)
%   Inputs: rho, alpha; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs (bits); buffers are C-order columns.
%   Optional final err output returns C status and detail; [] means success.
%   Without err, C failures throw ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('renyi_entropy', rho, alpha);
end
