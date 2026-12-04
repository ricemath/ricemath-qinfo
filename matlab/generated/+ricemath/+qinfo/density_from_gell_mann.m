function varargout = density_from_gell_mann(d, r)
% DENSITY_FROM_GELL_MANN  C-order arguments, with dimensions and enum codes explicit.
%   Real slices use real vectors; complex matrices may be square arrays or C-order vectors.
%   Buffer outputs are columns in C order; optional output is count or eigenvectors.
%   Precision follows single inputs; errors use ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('density_from_gell_mann', d, r);
end
