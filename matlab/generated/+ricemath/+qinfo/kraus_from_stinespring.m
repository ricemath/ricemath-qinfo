function varargout = kraus_from_stinespring(d, n, v)
% KRAUS_FROM_STINESPRING  C-order arguments, with dimensions and enum codes explicit.
%   Real slices use vectors; complex matrices use square arrays or C-order vectors.
%   Buffer outputs are columns in C order; optional output is count or eigenvectors.
%   Precision follows single inputs; optional final err returns C status and detail.
%   Without err, C failures throw ricemath:qinfo:<kind>.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('kraus_from_stinespring', d, n, v);
end
