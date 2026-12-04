function text = version()
% VERSION  Version text of the ricemath-qinfo core behind the C library.
%   text = ricemath.qinfo.version()
%   Output: text, a character row vector.
%   Errors: none.
% Copyright (c) 2026 Kevin J. Rice
text = ricemath_qinfo_call('version');
end
