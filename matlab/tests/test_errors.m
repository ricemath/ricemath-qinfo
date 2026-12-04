function test_errors()
    % TEST_ERRORS  Error forms retain the Rust Display text and C detail fields.
    %   test_errors() runs the Octave blocks below.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_errors');
end

% Given invalid input, when either output form runs, then details and text survive.
%!test
%! for convert = {@double, @single}
%!   rho = convert{1}(NaN(2));
%!   message = 'invalid input rho: each entry must be finite';
%!   try
%!     ricemath.qinfo.purity(rho);
%!     error('expected invalid input');
%!   catch err
%!     assert(err.identifier, 'ricemath:qinfo:invalid_input');
%!     assert(err.message, message);
%!   end
%!   [r, err] = ricemath.qinfo.purity(rho);
%!   assert(isempty(r));
%!   assert(err.status, 513);
%!   assert(err.kind_name, 'invalid_input');
%!   assert(err.message, message);
%!   assert(err.field, 'rho');
%!   assert(err.reason, 'each entry must be finite');
%!   assert(err.set, 0);
%! end

% Given disjoint supports, when either output form runs, then no_value is retained.
%!test
%! for convert = {@double, @single}
%!   rho = convert{1}(diag([1 0]));
%!   sigma = convert{1}(diag([0 1]));
%!   [r, err] = ricemath.qinfo.relative_entropy(rho, sigma);
%!   assert(isempty(r));
%!   assert(err.status, 2);
%!   assert(err.kind_name, 'no_value');
%!   assert(err.field, '');
%!   assert(err.set, 0);
%!   assert(err.message, ['no value: ' err.reason]);
%!   try
%!     ricemath.qinfo.relative_entropy(rho, sigma);
%!     error('expected no value');
%!   catch thrown
%!     assert(thrown.identifier, 'ricemath:qinfo:no_value');
%!     assert(thrown.message, err.message);
%!   end
%! end
