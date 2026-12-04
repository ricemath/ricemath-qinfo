function test_shapes()
    % TEST_SHAPES  Slice and caller-buffer binding checks.
    %   test_shapes() runs the Octave blocks below.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_shapes');
end

% Given a ket, when bound, then its density buffer is a column in C order.
%!test
%! r = ricemath.qinfo.density_from_ket(2, [1; 0]);
%! assert(size(r), [4 1]);
%! assert(r, [1; 0; 0; 0]);

% Given a wrong slice length, when called, then the C error identifier survives.
%!test
%! try
%!   ricemath.qinfo.density_from_ket(2, [1; 0; 0]);
%!   error('expected invalid input');
%! catch err
%!   assert(err.identifier, 'ricemath:qinfo:invalid_input');
%! end
