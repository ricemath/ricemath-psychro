function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the generated wrappers (run by run_tests).
    %
    %   The expected bits come from one run of the native fixture producer (the example
    %   fixture_bits of the wasm crate): the gate writes its rows to the file named by the
    %   environment variable RICEMATH_PSYCHRO_RESULTS and these tests read the rows from it.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_part1'')');
end

%!function row = fixture_row(prec, fn, sys)
%!  lines = strsplit(fileread(getenv('RICEMATH_PSYCHRO_RESULTS')), "\n");
%!  row = {};
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, ' ');
%!    if numel(f) >= 6 && strcmp(f{1}, prec) && strcmp(f{2}, fn) && strcmp(f{3}, sys) ...
%!        && strcmp(f{5}, '0')
%!      row = f;
%!      return;
%!    end
%!  end
%!endfunction

%!function want = drop_echo(want, hex_in, count)
%!  % The fixture lists an echoed input among the outputs; the C struct has none.
%!  if numel(want) > count
%!    want(ismember(want, hex_in)) = [];
%!  end
%!endfunction
%!
%!function check_row(prec, fn, sys)
%!  row = fixture_row(prec, fn, sys);
%!  assert(~isempty(row), 'no fixture row for %s %s %s', prec, fn, sys);
%!  cls = 'double';
%!  name = [fn '_' sys];
%!  if strcmp(prec, 'F32')
%!    cls = 'single';
%!    name = [name '_f32'];
%!  end
%!  hex_in = strsplit(row{4}, ',');
%!  args = cell(size(hex_in));
%!  for k = 1:numel(hex_in)
%!    args{k} = hex2num(hex_in{k}, cls);
%!  end
%!  res = feval(['ricemath.psychro.' name], args{:});
%!  if isstruct(res)
%!    res = struct2cell(res);
%!  else
%!    res = {res};
%!  end
%!  want = drop_echo(strsplit(row{6}, ','), hex_in, numel(res));
%!  assert(numel(res), numel(want));
%!  for k = 1:numel(want)
%!    assert(class(res{k}), cls);
%!    assert(num2hex(res{k}), want{k});
%!  end
%!endfunction

%!test
%! check_row('F64', 'calc_from_rel_hum', 'si');
%! check_row('F32', 'calc_from_rel_hum', 'si');

%!test
%! check_row('F64', 'sat_vap_pres', 'ip');
%! check_row('F32', 'sat_vap_pres', 'ip');

%!test
%! check_row('F64', 'standard_atm_pressure', 'si');
%! check_row('F32', 'standard_atm_pressure', 'si');

%!test
%! t = [-10 0 10; 20 30 40];
%! r = ricemath.psychro.sat_vap_pres_si(t);
%! assert(size(r), size(t));
%! s = ricemath.psychro.calc_from_rel_hum_si(t, 0.5, 101325);
%! assert(size(s.hum_ratio), size(t));
%! assert(ricemath.psychro.sat_vap_pres_si(t(1, 2)), r(1, 2));

%!test
%! id = '';
%! try
%!   ricemath.psychro.sat_vap_pres_si(-500);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:psychro:out_of_range');

%!error <real array> ricemath.psychro.sat_vap_pres_si('a')

%!test
%! text = fileread(fullfile(pwd, 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.psychro.version(), tok{1});

%!test
%! names = ricemath_psychro_mex('functions');
%! assert(numel(names) > 0);
%! pkg = fullfile(pwd, 'matlab', 'generated', '+ricemath', '+psychro');
%! for k = 1:numel(names)
%!   % The comfort and process uncertain wrappers are in matlab/src (tools/matlab/gen_mex_u.py).
%!   alt = fullfile(pwd, 'matlab', 'src', '+ricemath', '+psychro');
%!   found = exist(fullfile(pkg, [names{k} '.m']), 'file') + ...
%!           exist(fullfile(alt, [names{k} '.m']), 'file');
%!   assert(found, 2);
%! end
