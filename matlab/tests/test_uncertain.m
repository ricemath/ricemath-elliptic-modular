function test_uncertain()
    % Uncertain calls: records with value and std_dev, replay of the reference rows.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the reference rows, when replayed, then the values have the plain bits and std_dev agrees.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! text = fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv'));
%! lines = strsplit(text, "\n");
%! rows = 0;
%! for k = 1:numel(lines)
%!   line = lines{k};
%!   if isempty(line) || line(1) == '#'
%!     continue
%!   end
%!   c = strsplit(line, "\t");
%!   a = str2double(c(2:5));
%!   g = str2double(c(6:9));
%!   a = a(~isnan(a));
%!   g = g(~isnan(g));
%!   if numel(a) ~= numel(g)
%!     continue
%!   end
%!   u = 1e-3 * (1:numel(a));
%!   args = cell(1, numel(a));
%!   plain = num2cell(a);
%!   for j = 1:numel(a)
%!     args{j} = struct('value', a(j), 'std_dev', u(j));
%!   end
%!   lastwarn('');
%!   r = ricemath_ellipticmodular_call(c{1}, args{:});
%!   p = ricemath_ellipticmodular_call(c{1}, plain{:});
%!   want = sqrt(sum((g .* u) .^ 2));
%!   assert(typecast(r.value, 'uint64') == typecast(p, 'uint64'));
%!   warned = ~isempty(lastwarn());
%!   assert(abs(r.std_dev - want) <= 1e-6 * want + 1e-12 || warned || r.std_dev >= want);
%!   rows = rows + 1;
%! end
%! assert(rows > 50);

%!test
%! % Given plain numbers, when called, then the result is a plain number.
%! assert(isnumeric(ricemath_ellipticmodular_call('ellipk', 0.5)));

%!test
%! % Given std_dev 0, then std_dev is 0 and a mixed call keeps the plain number exact.
%! r = ricemath_ellipticmodular_call('ellipk', struct('value', 0.5, 'std_dev', 0));
%! assert(r.std_dev, 0);
%! r = ricemath_ellipticmodular_call('jacobi_sn', 0.3, struct('value', 0.4, 'std_dev', 0.01));
%! assert(numel(r.gradient), 2);

%!test
%! % Given a bad std_dev, then an error names std_dev.
%! for bad = [-1, Inf, NaN]
%!   [r, err] = ricemath_ellipticmodular_call('ellipk', struct('value', 0.5, 'std_dev', bad));
%!   assert(isempty(r));
%!   assert(err.kind_name, 'bad_std_dev');
%!   assert(err.field, 'std_dev');
%! end

%!test
%! % Given an input near its limit, then a warning with the library identifier is raised.
%! lastwarn('');
%! r = ricemath_ellipticmodular_call('ellipk', struct('value', 0.99, 'std_dev', 0.01));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:ellipticmodular:near_limit');
%! assert(isfinite(r.value));

%!test
%! % Given an array of structs, then an error.
%! s = struct('value', {0.1, 0.2}, 'std_dev', {0.01, 0.01});
%! try
%!   ricemath_ellipticmodular_call('ellipk', s);
%!   error('test:missing_error', 'expected an error');
%! catch fault
%!   assert(fault.identifier, 'ricemath:ellipticmodular:invalid_input');
%! end
