function test_pkg()
    % TEST_PKG  Build, install, and load a binary package with isolated pkg state.
    %   test_pkg() restores paths and package settings even after a failure.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved.path = path();
    saved.local = pkg('local_list');
    saved.global = pkg('global_list');
    [saved.prefix, saved.arch] = pkg('prefix');
    scratch = tempname();
    mkdir(scratch);
    cleanup = onCleanup(@() restore_pkg(saved, scratch));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_qinfo_mex');
    archive = build_pkg(fullfile(scratch, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(scratch, 'prefix'), fullfile(scratch, 'arch'));
    pkg('local_list', fullfile(scratch, 'local-list'));
    pkg('global_list', fullfile(scratch, 'global-list'));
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

function restore_pkg(saved, scratch)
    % Restore caller settings before deleting only this test's temporary directory.
    if ~strcmp(pkg('local_list'), saved.local)
        packages = pkg('list');
        if ~isempty(packages)
            pkg('unload', 'ricemath-qinfo');
            pkg('uninstall', '-local', 'ricemath-qinfo');
        end
    end
    clear ricemath_qinfo_mex;
    pkg('local_list', saved.local);
    pkg('global_list', saved.global);
    pkg('prefix', saved.prefix, saved.arch);
    path(saved.path);
    rmdir(scratch, 's');
end

% Given build_pkg, when installed in isolation, then load and computation work.
%!test
%! test_pkg();
