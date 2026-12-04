function test_pkg(isolated)
    % TEST_PKG  Build, install, and load a binary package with isolated pkg state.
    %   test_pkg() restores paths and package settings even after a failure.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        here = fileparts(mfilename('fullpath'));
        command = sprintf(['octave --no-gui --no-window-system --norc --quiet ' ...
                           '--eval "try; addpath(''%s''); test_pkg(true); ' ...
                           'catch err; disp(err.message); exit(1); end; exit(0)"'], here);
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
    archive = build_pkg(fullfile(scratch, 'build output'), mex_file);
    assert(exist(archive, 'file'), 2);
    assert(numel(dir(fullfile(scratch, 'build output'))), 3, 'staging folder remains');
    check_archive(archive, scratch, root);
    forbidden = fullfile(root, 'matlab', 'pkg', 'must-not-create');
    fail('build_pkg(forbidden, mex_file)', 'outside the checkout');
    assert(~exist(forbidden, 'dir'), 'builder wrote into the checkout');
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

function check_archive(archive, scratch, root)
    % Check staged inputs and generated INDEX independently of installation.
    unpacked = fullfile(scratch, 'unpacked');
    mkdir(unpacked);
    copyfile(archive, fullfile(scratch, 'package.tar.gz'));
    untar(fullfile(scratch, 'package.tar.gz'), unpacked);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: (\S+)', 'tokens', 'once');
    package = fullfile(unpacked, ['ricemath-qinfo-' version{1}]);
    assert(fileread(fullfile(package, 'DESCRIPTION')), description);
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, name{1})), fileread(fullfile(root, name{1})));
    end
    copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
                       'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ['Author: ' copyright])));
    assert(~isempty(strfind(description, ['Maintainer: ' copyright])));
    assert(~isempty(strfind(description, 'License: MIT OR Apache-2.0')));
    assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));
    assert(fileread(fullfile(package, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    index = fileread(fullfile(package, 'INDEX'));
    names = [ricemath_qinfo_call('functions'); {'version'}];
    for k = 1:numel(names)
        assert(~isempty(strfind(index, [' ricemath.qinfo.' names{k} newline])));
        wrapper = fullfile('inst', '+ricemath', '+qinfo', [names{k} '.m']);
        assert(exist(fullfile(package, wrapper), 'file'), 2);
    end
    assert(exist(fullfile(package, 'gateway', 'mex_core.c'), 'file'), 2);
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
