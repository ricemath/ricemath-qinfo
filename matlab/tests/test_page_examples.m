function test_page_examples(document)
    % TEST_PAGE_EXAMPLES  Run each example block of docs/matlab.md and compare its output.
    %   test_page_examples() reads docs/matlab.md; test_page_examples(text) checks a candidate.
    %   A matlab block that is followed at once by a text block is an example.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    pairs = regexp(document, '```matlab\n([^`]*)```\n\s*```text\n([^`]*)```', 'tokens');
    assert(numel(pairs) >= 50, 'too few example blocks on the page');
    for k = 1:numel(pairs)
        actual = evalc(pairs{k}{1});
        if ~strcmp(strtrim(actual), strtrim(pairs{k}{2}))
            error('ricemath:docs:output', 'example %d of docs/matlab.md: output differs', k);
        end
    end
end

% Given the page, when each example runs, then its output equals the block after it.
%!test
%! test_page_examples();

% Given one altered output block, when checked, then fail with the example number.
%!test
%! root = fileparts(fileparts(fileparts(which('test_page_examples'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! at = strfind(document, sprintf('```text\n'));
%! changed = [document(1:at(1) + 7), 'changed ', document(at(1) + 8:end)];
%! try
%!   test_page_examples(changed);
%!   error('expected output mismatch');
%! catch err
%!   assert(err.identifier, 'ricemath:docs:output');
%! end
