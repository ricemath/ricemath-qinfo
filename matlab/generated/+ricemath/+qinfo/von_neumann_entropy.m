function varargout = von_neumann_entropy(rho)
% VON_NEUMANN_ENTROPY  Call rm_qinfo_von_neumann_entropy of the C library.
%   result = ricemath.qinfo.von_neumann_entropy(rho)
%   Inputs: rho; a double or single array (matrices are d x d, unitless).
%   Output: result, in the class of the inputs (bits); buffers are C-order columns.
%   Optional final err output returns C status and detail; [] means success.
%   Without err, C failures throw ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('von_neumann_entropy', rho);
end
