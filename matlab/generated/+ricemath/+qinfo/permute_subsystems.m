function varargout = permute_subsystems(dims, perm, rho)
% PERMUTE_SUBSYSTEMS  C-order arguments, with dimensions and enum codes explicit.
%   Real slices use real vectors; complex matrices may be square arrays or C-order vectors.
%   Buffer outputs are columns in C order; optional output is count or eigenvectors.
%   Precision follows single inputs; errors use ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('permute_subsystems', dims, perm, rho);
end
