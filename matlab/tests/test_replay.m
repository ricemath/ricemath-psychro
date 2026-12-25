function test_replay()
    % TEST_REPLAY  Octave replay of every row of the fixture results (run by run_tests).
    %
    %   The gate writes the native results of the Rust core, one row for each fixture case, to
    %   the file named by the environment variable RICEMATH_PSYCHRO_RESULTS. A row has eight
    %   fields: precision (F64 or F32), function, system, input bits, status code (0 or the
    %   error kind), output bits, error kind name or -, input name or -. The last line is
    %   END and the count of the rows. Every row is replayed through the public wrappers,
    %   with the two-output form, and must give the same status, bits and detail field.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_replay'')');
end

%!function path = results_path()
%!  path = getenv('RICEMATH_PSYCHRO_RESULTS');
%!  if isempty(path)
%!    error('test_replay: the environment variable RICEMATH_PSYCHRO_RESULTS is not set');
%!  end
%!endfunction

%!function [rows, count] = read_rows(path)
%!  lines = strsplit(strtrim(fileread(path)), "\n");
%!  count = sscanf(lines{end}, 'END %d');
%!  rows = cellfun(@(l) strsplit(l, ' '), lines(1:end - 1), 'UniformOutput', false);
%!endfunction

%!function bits = result_bits(res, cls)
%!  if isstruct(res)
%!    res = struct2cell(res);
%!  else
%!    res = {res};
%!  end
%!  bits = cellfun(@(x) num2hex(feval(cls, x)), res, 'UniformOutput', false);
%!  bits = bits(:)';
%!endfunction

%!function ok = same_bits(want, got, hex_in)
%!  % The fixture lists an echoed input among the outputs; the C struct has none.
%!  ok = isequal(want, got);
%!  for k = find(ismember(want, hex_in))
%!    if numel(want) > numel(got) && ~ok
%!      one = want;
%!      one(k) = [];
%!      ok = isequal(one, got);
%!    end
%!  end
%!endfunction

%!function why = compare_row(row)
%!  kinds = {'out_of_range', 'inconsistent_inputs', 'no_convergence', 'non_finite'};
%!  cls = 'double';
%!  name = [row{2} '_' row{3}];
%!  if strcmp(row{1}, 'F32')
%!    cls = 'single';
%!    name = [name '_f32'];
%!  end
%!  hex_in = strsplit(row{4}, ',');
%!  args = cellfun(@(h) hex2num(h, cls), hex_in, 'UniformOutput', false);
%!  [res, err] = feval(['ricemath.psychro.' name], args{:});
%!  code = str2double(row{5});
%!  why = '';
%!  if code == 0
%!    want = strsplit(row{6}, ',');
%!    got = result_bits(res, cls);
%!    if ~isempty(err)
%!      why = 'unexpected error';
%!    end
%!    if isempty(why) && ~same_bits(want, got, hex_in)
%!      why = 'result bits differ';
%!    end
%!  elseif isempty(err) || ~isempty(res)
%!    why = 'no error';
%!  elseif ~strcmp(err.kind_name, kinds{code})
%!    why = ['kind ' err.kind_name];
%!  else
%!    why = compare_detail(err, row{8});
%!  end
%!endfunction

%!function why = compare_detail(err, want)
%!  why = '';
%!  % A field of - means none; it is not a number in hex.
%!  if strcmp(want, '-')
%!    if isfield(err, 'input')
%!      why = 'detail input set';
%!    end
%!  elseif ~isfield(err, 'input') || ~strcmp(err.input, want)
%!    why = ['detail input is not ' want];
%!  end
%!endfunction

%!test
%! % Given the results file, when every row is replayed, then status, bits and detail agree.
%! tic;
%! [rows, count] = read_rows(results_path());
%! assert(numel(rows), count);
%! bad = {};
%! for k = 1:numel(rows)
%!   why = compare_row(rows{k});
%!   if ~isempty(why)
%!     bad{end + 1} = sprintf('line %d, %s_%s: %s', k, rows{k}{2}, rows{k}{3}, why);
%!   end
%! end
%! printf('replayed %d rows of %d, %d differences, %.1f s\n', numel(rows), count, numel(bad), toc);
%! printf('%s\n', bad{1:min(10, numel(bad))});
%! assert(numel(bad), 0);

%!test
%! % Given the results file, when the bound functions are listed, then each has a row.
%! rows = read_rows(results_path());
%! have = cellfun(@(r) [r{2} '_' r{3}], rows, 'UniformOutput', false);
%! f32 = cellfun(@(r) strcmp(r{1}, 'F32'), rows);
%! have(f32) = strcat(have(f32), '_f32');
%! names = ricemath_psychro_mex('functions');
%! % The comfort and air process functions have no bit rows; test_comfort replays their own
%! % reference rows (tests/fixtures/comfort and tests/fixtures/process).
%! own = ['^(heat_index|wind_chill|humidex|mix_|sensible_heat|coil_|humidify_|' ...
%!        'bypass_factor|dry_air_mass_flow)'];
%! names = names(cellfun(@isempty, regexp(names, own, 'once')));
%! % The forms with an uncertainty (_u) have no bit rows; test_uncertain checks each against
%! % the plain function and reads the C header for coverage.
%! names = names(cellfun(@isempty, regexp(names, '_u$', 'once')));
%! missing = names(~ismember(names, have));
%! printf('%d bound functions, %d without a row\n', numel(names), numel(missing));
%! if ~isempty(missing)
%!   printf('no row: %s\n', missing{:});
%! end
%! assert(numel(missing), 0);

%!test
%! % Given RICEMATH_PSYCHRO_RESULTS unset, when the replay starts, then it names the variable.
%! old = getenv('RICEMATH_PSYCHRO_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_PSYCHRO_RESULTS', '');
%!   msg = '';
%!   try
%!     results_path();
%!   catch caught
%!     msg = caught.message;
%!   end
%! unwind_protect_cleanup
%!   setenv('RICEMATH_PSYCHRO_RESULTS', old);
%! end_unwind_protect
%! assert(~isempty(strfind(msg, 'RICEMATH_PSYCHRO_RESULTS')));
