function test_docs(document)
    % TEST_DOCS  Check the published script, output lines, and complete API names.
    %   test_docs() reads docs/matlab.md; test_docs(text) checks a candidate document.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    marker = '<!-- expected output of matlab/examples/example.m -->';
    at = strfind(document, marker);
    assert(numel(at), 1, 'expected exactly one output marker');
    blocks = regexp(document(1:at - 1), '```matlab\n(.*?)```', 'tokens');
    assert(~isempty(blocks), 'missing example script block');
    assert(blocks{end}{1}, script, 'documented script differs from example.m');
    tail = document(at:end);
    [start, ~, token] = regexp(tail, '```text\n(.*?)```', 'start', 'end', 'tokens', 'once');
    assert(~isempty(start), 'missing example output block');
    output_line = sum(document(1:at + start - 2) == newline) + 2;
    actual = evalc('run(fullfile(root, ''matlab'', ''examples'', ''example.m''))');
    expected = strsplit(token{1}, newline, 'collapsedelimiters', false);
    actual = strsplit(actual, newline, 'collapsedelimiters', false);
    for k = 1:max(numel(expected), numel(actual))
        if k > numel(expected) || k > numel(actual) || ~strcmp(expected{k}, actual{k})
            error('ricemath:docs:output', 'docs/matlab.md line %d: example output differs', ...
                  output_line + k - 1);
        end
    end
    command = sprintf('python3 -I "%s" --list', ...
                      fullfile(root, 'tools', 'matlab', 'gen_mex.py'));
    [status, names] = system(command);
    assert(status, 0);
    names = [strsplit(strtrim(names), newline), {'version'}];
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['`rm_qinfo_' names{k} '`'])), ...
               ['missing C export ' names{k}]);
        assert(~isempty(strfind(document, ['q.' names{k} '('])), ...
               ['missing MATLAB call ' names{k}]);
    end
end

% Given the document, when checked, then the example and all exports agree.
%!test
%! test_docs();

% Given one altered output line, when checked, then fail and name its document line.
%!test
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! at = strfind(document, marker);
%! start = strfind(document(at:end), sprintf('```text\n')) + at - 1;
%! line = sum(document(1:start - 1) == newline) + 2;
%! changed = [document(1:start + 7), 'changed ', document(start + 8:end)];
%! try
%!   test_docs(changed);
%!   error('expected output mismatch');
%! catch err
%!   assert(err.identifier, 'ricemath:docs:output');
%!   assert(~isempty(strfind(err.message, sprintf('line %d:', line))));
%! end
