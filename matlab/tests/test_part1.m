function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the ricemath.qinfo wrappers (part 1).
    %   test_part1()  runs the blocks below through test().
    %   Errors: the first failed block.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_part1');
end

%!function bits = hex_bits(x)
%!  bits = dec2hex(typecast(x, 'uint64'), 16);
%!endfunction

% The expected bits below are the exact IEEE values of the Rust results
% (purity of I/2 is 0.5, the entropy of (1/2, 1/2) is 1 bit, a distance to self is 0).
%!test
%! rho = eye(2) / 2;
%! assert(hex_bits(ricemath.qinfo.purity(rho)), '3FE0000000000000');
%!test
%! assert(hex_bits(ricemath.qinfo.shannon_entropy([0.5 0.5])), '3FF0000000000000');
%!test
%! rho = eye(2) / 2;
%! assert(hex_bits(ricemath.qinfo.trace_distance(rho, rho)), '0000000000000000');

% Broadcast over an array parameter keeps its shape.
%!test
%! rho = eye(2) / 2;
%! alpha = [0.5 2; 3 4];
%! r = ricemath.qinfo.renyi_entropy(rho, alpha);
%! assert(size(r), [2 2]);
%! assert(r, ones(2, 2), 1e-12);

% A single input calls the f32 export and gives single.
%!test
%! assert(class(ricemath.qinfo.purity(single(eye(2) / 2))), 'single');

% An invalid input throws its identifier.
%!test
%! try
%!   ricemath.qinfo.purity(ones(2, 3));
%!   error('expected invalid input');
%! catch err
%!   assert(err.identifier, 'ricemath:qinfo:invalid_input');
%! end
%!test
%! try
%!   ricemath.qinfo.purity(NaN(2));
%!   error('expected invalid input');
%! catch err
%!   assert(err.identifier, 'ricemath:qinfo:invalid_input');
%! end

% The version equals the one in Cargo.toml.
%!test
%! root = fullfile(fileparts(which('run_tests')), '..', '..');
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, '(?m)^version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.qinfo.version(), tok{1});

% Every bound name has a wrapper.
%!test
%! names = ricemath_qinfo_call('functions');
%! assert(numel(names) > 0);
%! dir_qinfo = fullfile(fileparts(which('run_tests')), '..', 'generated', '+ricemath', '+qinfo');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(dir_qinfo, [names{k} '.m']), 'file'), 2);
%! end

% Given gateway commands, when extra inputs or outputs are supplied, then reject them.
%!test
%! calls = {@() ricemath_qinfo_mex("version", 1), ...
%!          @() ricemath_qinfo_mex("functions", 1)};
%! for k = 1:numel(calls)
%!   try
%!     calls{k}();
%!     error("expected invalid input");
%!   catch err
%!     assert(err.identifier, "ricemath:qinfo:invalid_input");
%!   end
%! end

% Given a single-result wrapper, when two outputs are requested, then reject them.
%!test
%! try
%!   [a, b] = ricemath_qinfo_mex("purity", eye(2) / 2);
%!   error("expected invalid input");
%! catch err
%!   assert(err.identifier, "ricemath:qinfo:invalid_input");
%! end

% Given generated output, when edited or stale, then --check fails with a diff.
%!test
%! root = fullfile(fileparts(which("run_tests")), "..", "..");
%! scratch = tempname(fullfile(root, "target", "matlab"));
%! unwind_protect
%!   mkdir(fullfile(scratch, "tools", "matlab"));
%!   mkdir(fullfile(scratch, "capi", "include"));
%!   copyfile(fullfile(root, "tools", "matlab", "gen_mex.py"), ...
%!            fullfile(scratch, "tools", "matlab"));
%!   copyfile(fullfile(root, "capi", "include", "ricemath_qinfo.h"), ...
%!            fullfile(scratch, "capi", "include"));
%!   command = sprintf("python3 -I \"%s\"", ...
%!                     fullfile(scratch, "tools", "matlab", "gen_mex.py"));
%!   assert(system(command), 0);
%!   assert(system([command " --check"]), 0);
%!   wrapper = fullfile(scratch, "matlab", "generated", "+ricemath", "+qinfo", "purity.m");
%!   fid = fopen(wrapper, "a");
%!   fprintf(fid, "%% test edit\n");
%!   fclose(fid);
%!   [status, output] = system([command " --check"]);
%!   assert(status, 1);
%!   assert(~isempty(strfind(output, "--- ")));
%!   assert(~isempty(strfind(output, "-%% test edit")) || ...
%!          ~isempty(strfind(output, "-% test edit")));
%!   assert(system(command), 0);
%!   stale = fullfile(scratch, "matlab", "generated", "stale.h");
%!   fid = fopen(stale, "w");
%!   fprintf(fid, "/* stale generated output */\n");
%!   fclose(fid);
%!   [status, output] = system([command " --check"]);
%!   assert(status, 1);
%!   assert(~isempty(strfind(output, "--- ")));
%!   assert(~isempty(strfind(output, "-/* stale generated output */")));
%! unwind_protect_cleanup
%!   if exist(scratch, "dir")
%!     rmdir(scratch, "s");
%!   end
%! end_unwind_protect
