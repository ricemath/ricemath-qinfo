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
%!   assert(err.code, err.status);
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
%!   assert(err.code, err.status);
%!   assert(err.kind_name, 'no_value');
%!   assert(err.field, '');
%!   assert(err.set, 0);
%!   assert(err.reason, 'rho lies outside the support of sigma');
%!   assert(err.message, 'no value: rho lies outside the support of sigma');
%!   assert(sort(fieldnames(err)), ...
%!          sort({'status'; 'code'; 'kind_name'; 'field'; 'reason'; 'set'; 'message'}));
%!   try
%!     ricemath.qinfo.relative_entropy(rho, sigma);
%!     error('expected no value');
%!   catch thrown
%!     assert(thrown.identifier, 'ricemath:qinfo:no_value');
%!     assert(thrown.message, err.message);
%!   end
%! end

% Given success, when err is requested, then it is empty and values keep their shape.
%!test
%! [r, err] = ricemath.qinfo.renyi_entropy(eye(2) / 2, [0.5 2; 3 4]);
%! assert(isempty(err));
%! assert(size(r), [2 2]);
%! [values, vectors, err] = ricemath.qinfo.hermitian_eigen(2, diag([1 2]));
%! assert(isempty(err));
%! assert(values, [1; 2]);
%! assert(reshape(vectors, 2, 2).', eye(2));
%! [text, err] = ricemath.qinfo.version();
%! assert(ischar(text) && isempty(err));
%! [kind, err] = ricemath.qinfo.error_kind(513);
%! assert(kind, 1);
%! assert(isempty(err));

% Given a C length error, when the third output is requested, then both values are empty.
%!test
%! for convert = {@double, @single}
%!   [r, v, err] = ricemath.qinfo.hermitian_eigen(2, convert{1}([1; 0; 0]));
%!   assert(isempty(r) && isempty(v));
%!   assert(err.status, 513);
%!   assert(err.code, 513);
%!   assert(err.kind_name, 'invalid_input');
%!   assert(err.field, 'a');
%!   assert(err.set, 0);
%!   try
%!     [r, v] = ricemath.qinfo.hermitian_eigen(2, convert{1}([1; 0; 0]));
%!     error('expected invalid input');
%!   catch thrown
%!     assert(thrown.identifier, 'ricemath:qinfo:invalid_input');
%!     assert(thrown.message, err.message);
%!   end
%! end

% Given a broadcast with an invalid element, when err is requested, then no partial result escapes.
%!test
%! [r, err] = ricemath.qinfo.renyi_entropy(eye(2) / 2, [2 NaN]);
%! assert(isempty(r));
%! assert(err.status, 513);
%! assert(err.field, 'alpha');
%! assert(err.message, ['invalid input alpha: ' err.reason]);

% Given channel wrappers with counts, when err is requested, then count precedes err.
%!test
%! for convert = {@double, @single}
%!   unit = convert{1}(eye(2));
%!   rho = convert{1}(eye(2) / 2);
%!   [v, count, err] = ricemath.qinfo.stinespring_from_kraus(2, unit);
%!   assert(isempty(err));
%!   assert(count, 1);
%!   assert(v, unit(:));
%!   [r, count, err] = ricemath.qinfo.complementary_channel(2, unit, rho);
%!   assert(isempty(err));
%!   assert(count, 1);
%!   assert(r, convert{1}(1));
%! end
