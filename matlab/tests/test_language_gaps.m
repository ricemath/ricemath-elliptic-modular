function test_language_gaps()
    % Replay the missing C bindings and check integer and array boundaries.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = curve_rows(kind)
%!  lines = strsplit(fileread('tests/data/curve.tsv'), '\n');
%!  lines = lines(strncmp(lines, [kind char(9)], numel(kind) + 1));
%!  columns = cellfun(@(line) strsplit(line, char(9)), lines, 'UniformOutput', false);
%!  rows = cellfun(@(parts) str2double(parts(2:end)), columns, 'UniformOutput', false);
%!endfunction

%!test
%! % Given generated counts, when both methods run, then each count and prime agree.
%! rows = curve_rows('count');
%! assert(~isempty(rows));
%! for row = rows
%!   r = row{1};
%!   assert(ricemath.ellipticmodular.curve_is_prime(uint64(r(3))), int32(1));
%!   work = ricemath.ellipticmodular.curve_point_count_work_len(uint64(r(3)));
%!   assert(isa(work, 'uint64') && isscalar(work));
%!   for name = {'curve_point_count', 'curve_point_count_bsgs'}
%!     actual = feval(['ricemath.ellipticmodular.' name{1}], r(1), r(2), uint64(r(3)));
%!     assert(actual, uint64(r(4)));
%!   end
%! end

%!test
%! % Given eta-product coefficients, when reconstructed and summed, then oracle rows match.
%! rows = curve_rows('coef11a1');
%! assert(~isempty(rows));
%! expected = int64(cellfun(@(r) r(2), rows));
%! bad = zeros(size(expected), 'uint8');
%! conductor_rows = curve_rows('lvalue11a1');
%! conductor = conductor_rows{1}(1);
%! bad(conductor) = 1;
%! coeffs = ricemath.ellipticmodular.l_coefficients(expected, bad);
%! assert(coeffs, expected);
%! assert(ricemath.ellipticmodular.l_coefficients(expected', bad'), expected');
%! for row = curve_rows('lseries')
%!   r = row{1};
%!   actual = ricemath.ellipticmodular.l_series(coeffs(1:r(2)), r(1));
%!   assert(abs(actual.value - r(3)) <= 64 * eps * max(1, abs(r(3))));
%!   assert(actual.tail_bound >= 0);
%! end
%! for row = conductor_rows
%!   r = row{1};
%!   actual = ricemath.ellipticmodular.l_value_at_1(coeffs(1:r(3)), uint64(r(1)), r(2));
%!   assert(abs(actual.value - r(4)) <= 64 * eps * max(1, abs(r(4))));
%!   assert(actual.tail_bound >= 0);
%!   zero = ricemath.ellipticmodular.l_value_at_1(coeffs, uint64(r(1)), -1);
%!   assert(zero.value, 0);
%! end

%!test
%! % Given full-width unsigned inputs, when tested for primality, then no signed cast occurs.
%! largest = intmax('uint64');
%! assert(ricemath.ellipticmodular.curve_is_prime([uint64(0), uint64(1), largest]), ...
%!        int32([0, 0, 0]));
%! assert(isempty(ricemath.ellipticmodular.curve_is_prime(zeros(0, 2, 'uint64'))));
%! assert(size(ricemath.ellipticmodular.curve_point_count_work_len(uint64([5; 7]))), [2, 1]);

%!test
%! % Given public limits, when the theta boundary is used, then its documented domain holds.
%! q = ricemath.ellipticmodular.theta_q_max();
%! steps = ricemath.ellipticmodular.reduce_max_steps();
%! assert(isa(q, 'double') && isscalar(q) && q > 0 && q < 1);
%! assert(isa(steps, 'uint64') && isscalar(steps) && steps > 0);
%! value = ricemath.ellipticmodular.theta3(struct('re', 0, 'im', 0), ...
%!                                               struct('re', q, 'im', 0));
%! assert(isfinite(value.re));
%! [value, err] = ricemath_ellipticmodular_call('theta3', struct('re', 0, 'im', 0), ...
%!                                          struct('re', q + eps(q), 'im', 0));
%! assert(isempty(value) && strcmp(err.kind_name, 'unsupported'));

%!error <unsigned> ricemath.ellipticmodular.curve_is_prime(-1)
%!error <exact integers> ricemath.ellipticmodular.curve_is_prime(1.5)
%!error <same length> ricemath.ellipticmodular.l_coefficients(int64([1, 2]), uint8(0))
%!error <vector> ricemath.ellipticmodular.l_series(ones(2, 2, 'int64'), 2)
%!error <scalar> ricemath.ellipticmodular.l_series(int64(1), [2, 3])
%!error <root_number> ricemath.ellipticmodular.l_value_at_1(int64(1), 11, 2^32 + 1)
%!error <bad> ricemath.ellipticmodular.l_coefficients(int64([1, 2]), uint8([0, 2]))
%!error <p> ricemath.ellipticmodular.curve_point_count(1, 1, 4)
%!error <p> ricemath.ellipticmodular.curve_point_count_bsgs(1, 1, 4)
