function test_part1()
    % Check dispatch, Rust bits, broadcasting, errors and generated coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given native Rust fixture_results from one run, compare three modules by bits.
%! rows = strsplit(fileread(getenv('RICEMATH_ELLIPTIC_MODULAR_RESULTS')), '\n');
%! names = {'ellipk', 'nome', 'jacobi_sn'};
%! ids = [0, 2, 4];
%! for precision = {'f64', 'f32'}
%!     for k = 1:3
%!         prefix = sprintf('R\t%s\t%d\t', precision{1}, ids(k));
%!         candidates = rows(strncmp(rows, prefix, numel(prefix)));
%!         columns = cellfun(@(r) strsplit(r, '\t'), candidates, 'UniformOutput', false);
%!         valid = cellfun(@(c) strcmp(c{7}, '0') && isfinite(hex2num(c{6})) ...
%!                         && hex2num(c{6}) ~= 0, columns);
%!         row = columns{find(valid, 1)};
%!         args = cellfun(@hex2num, strsplit(row{5}, ','), 'UniformOutput', false);
%!         expected = hex2num(row{6});
%!         if strcmp(precision{1}, 'f32')
%!             args = cellfun(@single, args, 'UniformOutput', false);
%!             expected = single(expected);
%!         end
%!         actual = feval(['ricemath.ellipticmodular.' names{k}], args{:});
%!         assert(strcmp(class(actual), class(expected)));
%!         assert(isequal(typecast(actual, 'uint8'), typecast(expected, 'uint8')));
%!     end
%! end

%!test
%! actual = ricemath.ellipticmodular.jacobi_sn([0; 0.3], [0, 0.5, 0.9]);
%! assert(size(actual), [2, 3]);
%! assert(actual(2, 2), ricemath.ellipticmodular.jacobi_sn(0.3, 0.5));
%! assert(size(ricemath.ellipticmodular.nome(zeros(0, 3))), [0, 3]);
%! result = ricemath.ellipticmodular.reduce_tau(struct('re', [0, 0.2], 'im', 1));
%! assert(size(result.tau.re), [1, 2]);
%! assert(isa(result.a, 'int64'));
%! factor = ricemath.ellipticmodular.automorphy_factor(result, struct('re', 0, 'im', 1));
%! assert(size(factor.re), [1, 2]);

%!test
%! try
%!     ricemath.ellipticmodular.ellipk(2);
%!     error('test:missing_error', 'expected an input error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:ellipticmodular:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'm')));
%! end

%!test
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.ellipticmodular.version(), version{1});
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), '\n');
%! assert(sort(names), sort(ricemath_ellipticmodular_mex('functions')));
%! for name = names
%!     assert(exist(fullfile('matlab/generated/+ricemath/+ellipticmodular', ...
%!                           [name{1} '.m']), 'file'), 2);
%! end

%!error <incompatible shapes> ricemath.ellipticmodular.jacobi_sn(zeros(2, 2), zeros(3, 1))
%!error <dense real> ricemath.ellipticmodular.ellipk(sparse(0.5))
%!error <wrong argument count> ricemath_ellipticmodular_mex('ellipk')
%!error <unknown function> ricemath_ellipticmodular_mex('unknown')
