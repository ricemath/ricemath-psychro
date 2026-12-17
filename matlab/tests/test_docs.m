function test_docs()
    % TEST_DOCS  Keep docs/matlab.md equal to the example and the exports (run by run_tests).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_docs'')');
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_docs'))));
%!endfunction

%!function lines = read_lines(file)
%!  lines = strsplit(strrep(fileread(file), "\r", ''), "\n", 'CollapseDelimiters', false);
%!endfunction

%!function [block, first] = fenced(lines, from, step, lang)
%!  % The fenced block of lang that is next to line from (step 1: after, -1: before).
%!  k = from;
%!  if step < 0
%!    while ~strcmp(lines{k}, ['```' lang])
%!      k = k - 1;
%!    end
%!  else
%!    while ~strcmp(lines{k}, ['```' lang])
%!      k = k + 1;
%!    end
%!  end
%!  first = k + 1;
%!  last = first;
%!  while ~strcmp(lines{last}, '```')
%!    last = last + 1;
%!  end
%!  block = lines(first:last - 1);
%!endfunction

%!function k = marker_line(lines)
%!  k = find(strcmp(lines, '<!-- expected output of matlab/examples/example.m -->'));
%!  assert(numel(k), 1);
%!endfunction

%!function compare_output(lines, got)
%!  % Fail with the line number and text of the first line that differs.
%!  [want, first] = fenced(lines, marker_line(lines), 1, 'text');
%!  for k = 1:max(numel(want), numel(got))
%!    if k > numel(want) || k > numel(got) || ~strcmp(want{k}, got{k})
%!      text = '';
%!      if k <= numel(want)
%!        text = want{k};
%!      end
%!      error('docs/matlab.md line %d differs from the example output: %s', first + k - 1, text);
%!    end
%!  end
%!endfunction

%!function got = example_output()
%!  script = fullfile(repo_root(), 'matlab', 'examples', 'example.m');
%!  % source, not run: run changes the folder, and the path may hold relative folders.
%!  out = evalc(sprintf('source(''%s'')', script));
%!  got = strsplit(regexprep(out, "\n$", ''), "\n", 'CollapseDelimiters', false);
%!endfunction

%!test
%! lines = read_lines(fullfile(repo_root(), 'docs', 'matlab.md'));
%! compare_output(lines, example_output());

%!test
%! % A changed output line fails, and the message names the line.
%! lines = read_lines(fullfile(repo_root(), 'docs', 'matlab.md'));
%! [~, first] = fenced(lines, marker_line(lines), 1, 'text');
%! lines{first + 1} = 'wet bulb: 0 degF';
%! message = '';
%! try
%!   compare_output(lines, example_output());
%! catch caught
%!   message = caught.message;
%! end
%! assert(~isempty(strfind(message, sprintf('line %d ', first + 1))));
%! assert(~isempty(strfind(message, 'wet bulb: 0 degF')));

%!test
%! % The matlab block before the marker is the script.
%! lines = read_lines(fullfile(repo_root(), 'docs', 'matlab.md'));
%! block = fenced(lines, marker_line(lines), -1, 'matlab');
%! script = read_lines(fullfile(repo_root(), 'matlab', 'examples', 'example.m'));
%! assert(block, script(1:end - 1));

%!test
%! % The document names every export.
%! doc = fileread(fullfile(repo_root(), 'docs', 'matlab.md'));
%! list = fullfile(repo_root(), 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(sprintf('python3 -I "%s" --list', list));
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names) > 0);
%! missing = names(cellfun(@(n) isempty(strfind(doc, ['ricemath.psychro.' n '('])), names));
%! assert(isempty(missing), 'docs/matlab.md does not name: %s', strjoin(missing, ', '));
