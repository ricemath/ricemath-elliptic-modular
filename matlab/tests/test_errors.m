function test_errors()
    % Check both error output forms for each error kind that the fixtures hold.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function check_kind(name, args, kind, code, field, words)
%!  % Two-output form: no throw, r is [], err holds the detail fields.
%!  [r, err] = ricemath_ellipticmodular_call(name, args{:});
%!  assert(isempty(r));
%!  assert(err.kind_name, kind);
%!  assert(bitand(err.status, 255), code);
%!  assert(err.field, field);
%!  assert(~isempty(err.reason));
%!  assert(strncmp(err.message, words, numel(words)));
%!  % One-output form: the public wrapper throws with the kind in the identifier.
%!  try
%!    feval(['ricemath.ellipticmodular.' name], args{:});
%!    error('test:missing_error', 'expected a C status');
%!  catch fault
%!    assert(fault.identifier, ['ricemath:ellipticmodular:' kind]);
%!    assert(strncmp(fault.message, words, numel(words)));
%!    assert(~isempty(regexp(fault.message, sprintf('\\(code %d\\)$', err.status), 'once')));
%!  end
%!endfunction

%!test
%! % Given a MEX status, when both forms run, then no gateway prefix enters the detail.
%! [r, err] = ricemath_ellipticmodular_call('ellipk', NaN);
%! assert(isempty(r));
%! assert(err.field, 'm');
%! assert(err.message, ['invalid input m: ' err.reason]);
%! assert(isempty(strfind(err.reason, '(code ')));
%! assert(isempty(strfind(err.message, 'ricemath_ellipticmodular_mex:')));
%! try
%!   ricemath.ellipticmodular.ellipk(NaN);
%!   error('test:missing_error', 'expected a C status');
%! catch fault
%!   assert(fault.message, sprintf('%s (code %d)', err.message, err.status));
%! end

%!test
%! % Given a NaN parameter, when ellipk runs, then invalid_input names the field m.
%! check_kind('ellipk', {NaN}, 'invalid_input', 1, 'm', 'invalid input m: ');

%!test
%! % Given a nome above THETA_Q_MAX, when theta1 runs, then unsupported names the field q.
%! z = struct('re', 0.5, 'im', 0.5);
%! q = struct('re', 0.61, 'im', 0);
%! check_kind('theta1', {z, q}, 'unsupported', 2, 'q', 'unsupported input q: ');

%!test
%! % Given m equal to 1, when ellipk runs, then no_value has no field.
%! check_kind('ellipk', {1}, 'no_value', 3, '', 'no value: ');

%!test
%! % Given a valid input, when the two-output form runs, then err is [] and r holds the value.
%! [r, err] = ricemath_ellipticmodular_call('ellipk', 0.5);
%! assert(isempty(err));
%! assert(r, ricemath.ellipticmodular.ellipk(0.5));

%!test
%! % Given a bad shape, when the two-output form runs, then it still throws (not a C status).
%! try
%!   [r, err] = ricemath_ellipticmodular_call('ellipk', sparse(0.5));
%!   error('test:missing_error', 'expected a gateway error');
%! catch fault
%!   assert(fault.identifier, 'ricemath:ellipticmodular:invalid_input');
%! end
