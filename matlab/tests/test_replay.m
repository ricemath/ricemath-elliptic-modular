function test_replay()
    % Replay C-exported R lines of the Rust fixture results through the wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function text = results_text()
%!  path = getenv('RICEMATH_ELLIPTIC_MODULAR_RESULTS');
%!  if isempty(path)
%!    error('test_replay:unset', 'RICEMATH_ELLIPTIC_MODULAR_RESULTS is not set');
%!  end
%!  text = fileread(path);
%!endfunction

%!function names = function_names()
%!  % The order of FUNCTION_NAMES in wasm/src/lib.rs gives the number of each function.
%!  source = fileread('wasm/src/lib.rs');
%!  start = strfind(source, 'FUNCTION_NAMES: ');
%!  source = source(start(1):end);
%!  stop = strfind(source, '];');
%!  tokens = regexp(source(1:stop(1)), 'c"([a-z0-9_]+)",', 'tokens');
%!  names = cellfun(@(t) t{1}, tokens, 'UniformOutput', false);
%!endfunction

%!function layout = layout_of(name)
%!  % One letter per argument: r real, c complex struct.
%!  layout = 'r';
%!  one = {'dedekind_eta', 'eisenstein_e2', 'eisenstein_e4', 'eisenstein_e6', ...
%!         'modular_discriminant', 'klein_j', 'weierstrass_g2', 'weierstrass_g3', 'reduce_tau'};
%!  if any(strcmp(name, one))
%!    layout = 'c';
%!  elseif ~isempty(regexp(name, '^jacobi_(sn|cn|dn|sn_cn_dn)_complex$', 'once'))
%!    layout = 'cr';
%!  elseif ~isempty(regexp(name, ['^(theta[1-4](_prime)?|theta_tau|', ...
%!                                'weierstrass_(p|p_prime|zeta|sigma))$'], 'once'))
%!    layout = 'cc';
%!  elseif any(strcmp(name, {'ellipk', 'ellipe', 'nome', 'parameter_from_nome'}))
%!    layout = 'r';
%!  elseif ~isempty(regexp(name, '^(carlson_r[fdcjg]|ellippi_incomplete)$', 'once'))
%!    layout = repmat('r', 1, 3 + strcmp(name, 'carlson_rj') - strcmp(name, 'carlson_rc'));
%!  else
%!    layout = 'rr';
%!  end
%!  if strcmp(name, 'ellippi_incomplete')
%!    layout = 'rrr';
%!  end
%!endfunction

%!function values = hex_values(text, single_mode)
%!  values = [];
%!  if ~strcmp(text, '-')
%!    values = cellfun(@hex2num, strsplit(text, ','));
%!    if single_mode
%!      values = single(values);
%!    end
%!  end
%!endfunction

%!function bits = flat_bits(value)
%!  bits = {};
%!  if isstruct(value)
%!    for name = fieldnames(value)'
%!      bits = [bits, flat_bits(value.(name{1}))];
%!    end
%!  else
%!    bits = cellstr(num2hex(double(value(:))))';
%!  end
%!endfunction

%!function status = c_status(status, layout)
%!  % Rust's result stream counts complex parts; C counts each struct as one argument.
%!  position = floor(status / 256);
%!  if position > 0
%!    starts = cumsum([1, 1 + (layout(1:end - 1) == 'c')]);
%!    argument = find(starts == position);
%!    assert(numel(argument), 1, 'status position is not an argument start');
%!    status = mod(status, 256) + 256 * argument;
%!  end
%!endfunction

%!function problem = compare_row(cols, name)
%!  single_mode = strcmp(cols{2}, 'f32');
%!  args = hex_values(cols{5}, single_mode);
%!  layout = layout_of(name);
%!  problem = '';
%!  if numel(args) ~= sum(layout == 'r') + 2 * sum(layout == 'c')
%!    problem = sprintf('argument count %d for layout %s', numel(args), layout);
%!    return;
%!  end
%!  inputs = cell(1, numel(layout));
%!  at = 1;
%!  for j = 1:numel(layout)
%!    if layout(j) == 'c'
%!      inputs{j} = struct('re', args(at), 'im', args(at + 1));
%!      at = at + 2;
%!    else
%!      inputs{j} = args(at);
%!      at = at + 1;
%!    end
%!  end
%!  status = 0;
%!  field = '-';
%!  bits = {};
%!  try
%!    bits = flat_bits(feval(['ricemath.ellipticmodular.' name], inputs{:}));
%!  catch fault
%!    pattern = ['^(?:invalid input |unsupported input )?([^:]*): ', ...
%!               '.* \(code (\d+)\)$'];
%!    parts = regexp(fault.message, pattern, 'tokens', 'once');
%!    if isempty(parts)
%!      problem = ['unexpected error: ' fault.message];
%!      return;
%!    end
%!    status = str2double(parts{2});
%!    field = parts{1};
%!    if any(strcmp(fault.identifier(numel('ricemath:ellipticmodular:') + 1:end), ...
%!                  {'no_value', 'no_convergence'})) || isempty(field)
%!      field = '-';
%!    end
%!  end
%!  want_bits = {};
%!  if ~strcmp(cols{6}, '-')
%!    want_bits = strsplit(cols{6}, ',');
%!  end
%!  want_status = c_status(str2double(cols{7}), layout);
%!  if status ~= want_status
%!    problem = sprintf('status %d, expected %d', status, want_status);
%!  elseif ~strcmp(field, cols{8})
%!    problem = sprintf('detail field %s, expected %s', field, cols{8});
%!  elseif ~isequal(bits, want_bits)
%!    problem = sprintf('bits %s, expected %s', strjoin(bits, ','), cols{6});
%!  end
%!endfunction

%!function [count, endcount, diffs, seen, core_only] = replay_all(text)
%!  rows = strsplit(text, "\n");
%!  names = function_names();
%!  count = 0;
%!  endcount = -1;
%!  diffs = {};
%!  seen = {};
%!  core_only = 0;
%!  for k = 1:numel(rows)
%!    row = rows{k};
%!    if isempty(row)
%!      continue;
%!    end
%!    if strncmp(row, 'END ', 4)
%!      endcount = str2double(row(5:end));
%!      continue;
%!    end
%!    cols = strsplit(row, char(9));
%!    assert(numel(cols) == 8 && strcmp(cols{1}, 'R'), 'line %d is not an R line', k);
%!    count = count + 1;
%!    name = names{str2double(cols{3}) + 1};
%!    seen{end + 1} = [cols{2} ':' name];
%!    % E2 is a core-only function: the C header has no export to wrap.
%!    if strcmp(name, 'eisenstein_e2')
%!      core_only = core_only + 1;
%!      continue;
%!    end
%!    problem = compare_row(cols, name);
%!    if ~isempty(problem)
%!      diffs{end + 1} = sprintf('line %d, %s: %s', k, name, problem);
%!    end
%!  end
%!endfunction

%!test
%! % Given flattened argument positions, when converted, then C struct positions are used.
%! for kind = 1:2
%!   assert(c_status(3 * 256 + kind, 'cr'), 2 * 256 + kind);
%!   assert(c_status(3 * 256 + kind, 'cc'), 2 * 256 + kind);
%!   assert(c_status(256 + kind, 'cc'), 256 + kind);
%!   assert(c_status(3 * 256 + kind, 'rrr'), 3 * 256 + kind);
%! end
%! assert(c_status(0, 'cc'), 0);
%! assert(c_status(3, 'r'), 3);
%! assert(c_status(4, 'cc'), 4);

%!test
%! % Given RICEMATH_ELLIPTIC_MODULAR_RESULTS unset, then the failure message names it.
%! saved = getenv('RICEMATH_ELLIPTIC_MODULAR_RESULTS');
%! setenv('RICEMATH_ELLIPTIC_MODULAR_RESULTS', '');
%! message = '';
%! try
%!   results_text();
%! catch fault
%!   message = fault.message;
%! end
%! setenv('RICEMATH_ELLIPTIC_MODULAR_RESULTS', saved);
%! assert(~isempty(strfind(message, 'RICEMATH_ELLIPTIC_MODULAR_RESULTS')));

%!test
%! % Given fixture results, when C-exported rows run, then status, bits and field match.
%! [count, endcount, diffs, seen, core_only] = replay_all(results_text());
%! printf('read %d R lines (END %d), replayed %d, %d core-only E2 lines, %d differences\n', ...
%!        count, endcount, count - core_only, core_only, numel(diffs));
%! for k = 1:min(10, numel(diffs))
%!   printf('difference: %s\n', diffs{k});
%! end
%! assert(numel(diffs), 0);
%! assert(count, endcount);
%! bound = ricemath_ellipticmodular_mex('functions');
%! assert(~any(strcmp(bound, 'eisenstein_e2')), 'E2 is now exported: enable its replay');
%! assert(core_only, sum(strcmp(seen, 'f64:eisenstein_e2')) ...
%!                   + sum(strcmp(seen, 'f32:eisenstein_e2')));
%! for name = function_names()
%!   if ~strcmp(name{1}, 'automorphy_factor')
%!     assert(strcmp(name{1}, 'eisenstein_e2') || any(strcmp(bound, name{1})));
%!     assert(any(strcmp(seen, ['f64:' name{1}])), 'no f64 line for %s', name{1});
%!     assert(any(strcmp(seen, ['f32:' name{1}])), 'no f32 line for %s', name{1});
%!   end
%! end
