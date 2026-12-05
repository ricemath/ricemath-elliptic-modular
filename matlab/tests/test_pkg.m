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
%! addpath(fullfile(pwd(), 'matlab/pkg'));
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! mex_file = fullfile(pwd(), 'target/matlab/ricemath_ellipticmodular_mex.mex');
%! archive = build_pkg(fullfile(folder, 'build'), mex_file);
%! assert(exist(archive, 'file'), 2);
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
%! addpath('matlab/pkg');
%! caught = false;
%! try
%!   build_pkg(pwd(), fullfile(pwd(), 'target/matlab/ricemath_ellipticmodular_mex.mex'));
%! catch fault
%!   caught = true;
%!   assert(fault.identifier, 'build_pkg:output_in_tree');
%! end
%! assert(caught);
