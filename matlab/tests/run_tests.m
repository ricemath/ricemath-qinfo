function failures = run_tests()
    % RUN_TESTS  Run the %!test blocks of every matlab/tests/test_*.m file.
    %   failures = run_tests()
    %   Output: the number of test files with a failed block (0 is a pass).
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [n, nmax] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, n, nmax);
        failures = failures + (n ~= nmax);
    end
end
