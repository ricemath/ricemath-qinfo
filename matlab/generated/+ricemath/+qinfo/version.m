function varargout = version()
% VERSION  Version text of the ricemath-qinfo core behind the C library.
%   text = ricemath.qinfo.version()
%   Output: text, a character row vector.
%   Errors: none.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_qinfo_call('version');
end
