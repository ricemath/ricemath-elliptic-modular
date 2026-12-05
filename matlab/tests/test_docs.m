function test_docs()
    % Check the documented script, output and complete public function list.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function check_output(document, actual)
%!  marker = '<!-- expected output of matlab/examples/example.m -->';
%!  block = regexp(document, [marker '\s*```text\n(.*?)```'], 'tokens', 'once');
%!  assert(~isempty(block), 'missing example output block');
%!  wanted = strsplit(block{1}, '\n', 'collapsedelimiters', false);
%!  found = strsplit(actual, '\n', 'collapsedelimiters', false);
%!  for line = 1:max(numel(wanted), numel(found))
%!    assert(line <= numel(wanted) && line <= numel(found), ...
%!           'example output line %d: line count differs', line);
%!    assert(strcmp(wanted{line}, found{line}), ...
%!           'example output line %d: expected <%s>, got <%s>', ...
%!           line, wanted{line}, found{line});
%!  end
%!endfunction

%!test
%! % Given the document, when the example runs, then script and output match exactly.
%! document = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! block = regexp(document, '```matlab\n(.*?)```', 'tokens');
%! assert(any(cellfun(@(b) strcmp(b{1}, script), block)), 'documented script differs');
%! actual = evalc("run('matlab/examples/example.m')");
%! check_output(document, actual);
%! % Given one changed output line, when compared, then the diagnostic names that line.
%! changed = strrep(document, 'ellipk: ', 'ellipk changed: ');
%! caught = false;
%! try
%!   check_output(changed, actual);
%! catch fault
%!   caught = true;
%!   assert(~isempty(strfind(fault.message, 'example output line 1:')));
%! end
%! assert(caught, 'a changed output line was accepted');

%!test
%! % Given --list, when documentation is checked, then every function has an API row.
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! document = fileread('docs/matlab.md');
%! for name = strsplit(strtrim(listing), '\n')
%!   assert(~isempty(strfind(document, ['`ricemath.ellipticmodular.' name{1} '('])), ...
%!          'missing API function %s', name{1});
%! end
