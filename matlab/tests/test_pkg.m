function test_pkg()
    % Build and install in isolated package directories, then restore Octave state.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function restore_package(saved, folder)
%!  cd(saved.cwd);
%!  pkg('local_list', saved.list);
%!  pkg('global_list', saved.global_list);
%!  pkg('prefix', saved.prefix, saved.arch);
%!  path(saved.path);
%!  if exist(folder, 'dir')
%!    rmdir(folder, 's');
%!  end
%!endfunction

%!test
%! % Given a built MEX, when installed in a temporary prefix, then only that copy runs.
%! root = pwd();
%! saved.cwd = root;
%! saved.path = path();
%! saved.list = pkg('local_list');
%! saved.global_list = pkg('global_list');
%! [saved.prefix, saved.arch] = pkg('prefix');
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() restore_package(saved, folder));
%! addpath(fullfile(root, 'matlab/pkg'));
%! mex_file = fullfile(root, 'target/matlab/ricemath_ellipticmodular_mex.mex');
%! archive = build_pkg(fullfile(folder, 'build'), mex_file);
%! assert(exist(archive, 'file'), 2);
%! pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
%! pkg('local_list', fullfile(folder, 'packages'));
%! pkg('global_list', fullfile(folder, 'global_packages'));
%! pkg('install', '-local', archive);
%! rmpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
%!         fullfile(root, 'target/matlab'));
%! cd(folder);
%! clear ricemath_ellipticmodular_mex;
%! pkg('load', 'ricemath-ellipticmodular');
%! assert(strncmp(which('ricemath_ellipticmodular_mex'), folder, numel(folder)));
%! assert(strncmp(which('ricemath_ellipticmodular_call'), folder, numel(folder)));
%! assert(ricemath.ellipticmodular.ellipe(1), 1);
%! assert(isa(ricemath.ellipticmodular.ellipk(single(0)), 'single'));
%! pkg('unload', 'ricemath-ellipticmodular');
%! clear ricemath_ellipticmodular_mex;
%! pkg('uninstall', '-local', 'ricemath-ellipticmodular');
%! assert(isempty(pkg('list')));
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
