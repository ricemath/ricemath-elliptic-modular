function test_pkg(folder, archive)
    % Run package installation in a child process with isolated package state.
    % Copyright (c) 2026 Kevin J. Rice
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    pkg('install', '-local', archive);
    cd(folder);
    pkg('load', 'ricemath-ellipticmodular');
    assert(strncmp(which('ricemath_ellipticmodular_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath_ellipticmodular_call'), folder, numel(folder)));
    assert(ricemath.ellipticmodular.ellipe(1), 1);
    assert(isa(ricemath.ellipticmodular.ellipk(single(0)), 'single'));
    pkg('unload', 'ricemath-ellipticmodular');
    clear ricemath_ellipticmodular_mex;
    pkg('uninstall', '-local', 'ricemath-ellipticmodular');
    assert(isempty(pkg('list')));
end

%!test
%! % Given a MEX, when built and installed outside the tree, then the installed copy runs.
%! saved_path = path();
%! restore = onCleanup(@() path(saved_path));
%! paths = cellfun(@make_absolute_filename, strsplit(path(), pathsep()), ...
%!                 'UniformOutput', false);
%! path(strjoin(paths, pathsep()));
%! addpath(fullfile(pwd(), 'matlab/pkg'));
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! mex_file = fullfile(pwd(), 'target/matlab/ricemath_ellipticmodular_mex.mex');
%! archive = build_pkg(fullfile(folder, 'build'), mex_file);
%! assert(exist(archive, 'file'), 2);
%! % The builder removes staging; both licences and the full generated index travel together.
%! entries = dir(fullfile(folder, 'build'));
%! assert(sum(~ismember({entries.name}, {'.', '..'})), 1);
%! unpacked = fullfile(folder, 'unpacked');
%! untar(archive, unpacked);
%! packages = dir(fullfile(unpacked, 'ricemath-ellipticmodular-*'));
%! assert(numel(packages), 1);
%! package = fullfile(unpacked, packages(1).name);
%! assert(fileread(fullfile(package, 'LICENSE-MIT')), fileread('LICENSE-MIT'));
%! assert(fileread(fullfile(package, 'COPYING')), fileread('LICENSE-MIT'));
%! assert(fileread(fullfile(package, 'LICENSE-APACHE')), fileread('LICENSE-APACHE'));
%! description = fileread(fullfile(package, 'DESCRIPTION'));
%! copyright = regexp(fileread('LICENSE-MIT'), 'Copyright[^\n]+', 'match', 'once');
%! assert(~isempty(strfind(description, ['Author: ' copyright])));
%! assert(~isempty(strfind(description, ['Maintainer: ' copyright])));
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! index = fileread(fullfile(package, 'INDEX'));
%! for name = strsplit(strtrim(names), '\n')
%!   assert(~isempty(strfind(index, [' ricemath.ellipticmodular.' name{1} char(10)])));
%! end
%! quote = char(39);
%! literal = @(s) [quote strrep(s, quote, [quote quote]) quote];
%! code = ['addpath(' literal(fullfile(pwd(), 'matlab/tests')) '); test_pkg(' ...
%!         literal(folder) ',' literal(archive) ');'];
%! shell_code = [quote strrep(code, quote, [quote '"' quote '"' quote]) quote];
%! [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
%!                            shell_code]);
%! assert(status == 0, '%s', output);
%! clear cleanup;
%! assert(~exist(folder, 'dir'));

%!test
%! % Given an output path in the checkout, when building, then no staging is written.
%! saved_path = path();
%! restore = onCleanup(@() path(saved_path));
%! addpath('matlab/pkg');
%! destinations = {pwd(), fullfile(pwd(), 'absent-staging', '..', 'pkg-output')};
%! for destination = destinations
%!   caught = false;
%!   try
%!     build_pkg(destination{1}, ...
%!               fullfile(pwd(), 'target/matlab/ricemath_ellipticmodular_mex.mex'));
%!   catch fault
%!     caught = true;
%!     assert(fault.identifier, 'build_pkg:output_in_tree');
%!   end
%!   assert(caught);
%! end

%!test
%! % Given a missing MEX, when building, then the output directory is not created.
%! saved_path = path();
%! restore = onCleanup(@() path(saved_path));
%! addpath('matlab/pkg');
%! folder = tempname();
%! caught = false;
%! try
%!   build_pkg(folder, fullfile(folder, 'missing.mex'));
%! catch fault
%!   caught = true;
%!   assert(fault.identifier, 'build_pkg:missing_mex');
%! end
%! assert(caught);
%! assert(~exist(folder, 'dir'));
