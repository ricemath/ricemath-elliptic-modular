function archive = build_pkg(out_dir, mex_file)
    % Build a local binary Octave package, writing only below out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    % Resolve missing output directories through their nearest existing parent.
    destination = absolute_destination(out_dir);
    if strcmp(destination, root) || strncmp(destination, [root filesep], numel(root) + 1)
        error('build_pkg:output_in_tree', 'out_dir must be outside the checkout');
    end
    if ~exist(mex_file, 'file')
        error('build_pkg:missing_mex', 'MEX file does not exist: %s', mex_file);
    end
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'package and crate versions differ');
    command = ['python3 -I ' shell_quote(fullfile(root, 'tools/matlab/gen_mex.py')) ' --list'];
    [status, listing] = system(command);
    assert(status == 0, 'could not list the public functions');
    mkdir(destination);
    staging = tempname(destination);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-ellipticmodular-' version{1}];
    package = fullfile(staging, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    mkdir(fullfile(package, 'doc'));
    copyfile(fullfile(root, 'matlab/src'), fullfile(package, 'doc/src'));
    copyfile(fullfile(root, 'matlab/src/ricemath_ellipticmodular_call.m'), inst);
    copyfile(fullfile(root, 'matlab/generated/+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_ellipticmodular_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    names = strsplit(strtrim(listing), '\n');
    index = sprintf('ricemath-ellipticmodular >> Elliptic and modular functions\nFunctions\n');
    for k = 1:numel(names)
        index = [index sprintf(' ricemath.ellipticmodular.%s\n', names{k})];
    end
    write_text(fullfile(package, 'INDEX'), index);
    archive = fullfile(destination, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function destination = absolute_destination(value)
    % Canonicalize existing ancestors, including symbolic links.
    if isempty(value)
        error('build_pkg:empty_output', 'out_dir must not be empty');
    end
    [parent, name, extension] = fileparts(value);
    destination = canonicalize_file_name(value);
    if ~isempty(destination)
        return
    end
    if isempty(parent)
        parent = pwd();
    end
    destination = absolute_destination(parent);
    leaf = [name extension];
    if strcmp(leaf, '..')
        destination = fileparts(destination);
    elseif ~strcmp(leaf, '.')
        destination = fullfile(destination, leaf);
    end
end

function value = shell_quote(value)
    % Quote one POSIX shell argument, including embedded apostrophes.
    quote = char(39);
    value = [quote strrep(value, quote, [quote '"' quote '"' quote]) quote];
end

function write_text(filename, text)
    file = fopen(filename, 'w');
    assert(file >= 0, 'cannot write package metadata');
    cleanup = onCleanup(@() fclose(file));
    fprintf(file, '%s', text);
end
