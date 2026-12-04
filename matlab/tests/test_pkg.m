function test_pkg(isolated)
    % TEST_PKG  Build, install, and load a binary package with isolated pkg state.
    %   test_pkg() restores paths and package settings even after a failure.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        here = fileparts(mfilename('fullpath'));
        command = sprintf(['octave --no-gui --no-window-system --norc --quiet ' ...
                           '--eval "addpath(''%s''); test_pkg(true)"'], here);
        assert(system(command), 0, 'isolated package test failed');
        return
    end
    assert(isolated);
    scratch = tempname();
    mkdir(scratch);
    pkg('prefix', fullfile(scratch, 'prefix'), fullfile(scratch, 'arch'));
    pkg('local_list', fullfile(scratch, 'local-list'));
    pkg('global_list', fullfile(scratch, 'global-list'));
    cleanup = onCleanup(@() restore_pkg(scratch));
    addpath(fullfile(root, 'matlab', 'pkg'));
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    mex_file = which('ricemath_qinfo_mex');
    archive = build_pkg(fullfile(scratch, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(mex_file));
    clear ricemath_qinfo_mex;
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-qinfo');
    assert(strncmp(which('ricemath_qinfo_mex'), scratch, numel(scratch)));
    assert(strncmp(which('ricemath_qinfo_call'), scratch, numel(scratch)));
    assert(ricemath.qinfo.purity(eye(2) / 2), 0.5);
    assert(class(ricemath.qinfo.purity(single(eye(2) / 2))), 'single');
    pkg('unload', 'ricemath-qinfo');
    pkg('uninstall', '-local', 'ricemath-qinfo');
    assert(isempty(pkg('list')));
end

function restore_pkg(scratch)
    % The child process has only temporary package lists and installation paths.
    packages = pkg('list');
    if ~isempty(packages)
        pkg('unload', 'ricemath-qinfo');
        pkg('uninstall', '-local', 'ricemath-qinfo');
    end
    clear ricemath_qinfo_mex;
    rmdir(scratch, 's');
end

% Given build_pkg, when installed in isolation, then load and computation work.
%!test
%! test_pkg();
