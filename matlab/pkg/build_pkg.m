function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage a prebuilt Octave MEX package outside the checkout.
    %   archive = build_pkg(out_dir, mex_file) returns the tar.gz pathname.
    %   Errors: output in the checkout, missing inputs, or a failed generator.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    root = canonicalize_file_name(root);
    parent = make_absolute_filename(out_dir);
    while ~exist(parent, 'dir')
        parent = fileparts(parent);
    end
    parent = canonicalize_file_name(parent);
    assert(~strcmp(parent, root) && ~strncmp(parent, [root filesep], numel(root) + 1), ...
           'build_pkg: output must be outside the checkout');
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, 'missing MEX file');
    mkdir(out_dir);
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: (\S+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    cargo_version = regexp(cargo, '(?m)^version = "([^"]+)"', 'tokens', 'once');
    assert(version{1}, cargo_version{1}, 'package version differs from Cargo.toml');
    name = ['ricemath-qinfo-' version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'gateway'));
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_qinfo_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(['python3 -I ' shell_quote(generator) ' --list']);
    assert(status, 0, 'cannot list exports');
    names = [strsplit(strtrim(names), newline), {'version'}];
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'cannot write INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-qinfo >> Quantum information\nQuantum information\n');
    for k = 1:numel(names)
        fprintf(fid, ' ricemath.qinfo.%s\n', names{k});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    command = ['tar -czf ' shell_quote(archive) ' -C ' shell_quote(stage) ' ' shell_quote(name)];
    assert(system(command), 0, 'cannot create package archive');
end

function quoted = shell_quote(value)
    % Quote one shell argument, including embedded apostrophes.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end
