function test_comfort_u()
    % TEST_COMFORT_U  Replay of the uncertain comfort reference rows (run by run_tests).
    %
    %   The rows are in tests/fixtures/comfort/comfort.tsv; test('test_comfort_u') runs them.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_comfort_u'')');
end

%!test
%! % Given the reference rows, when a _u function runs, then the deviation agrees to 1e-8.
%! path = fullfile(pwd, 'tests', 'fixtures', 'comfort', 'comfort.tsv');
%! lines = strsplit(strtrim(fileread(path)), "\n");
%! names = {'heat_index_f_u', 'wind_chill_f_u', 'wind_chill_c_u', 'humidex_u'};
%! count = 0;
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if lines{k}(1) == '#' || ~any(strcmp(f{1}, names))
%!     continue
%!   end
%!   x = str2double(f(2:7));
%!   r = ricemath.psychro.(f{1})(x(1), x(3), x(2), x(4), x(5));
%!   assert(abs(r.result_std_dev - x(6)) <= 1e-8 * max(abs(x(6)), 1e-3));
%!   count = count + 1;
%! end
%! assert(count, 200);

%!test
%! r = ricemath.psychro.heat_index_c_u(35, 0.5, 0.6, 0.03, 0.7);
%! assert(r.result_value, ricemath.psychro.heat_index_c(35, 0.6));
%! assert(r.result_std_dev >= 0.7);
%! r = ricemath.psychro.humidex_from_rh_u(30, 0.5, 0.6, 0.03, 0);
%! assert(r.result_std_dev > 0);
%! s = ricemath.psychro.humidex_u_f32(30, 0.5, 15, 1, 0);
%! assert(class(s.result_value), 'single');

%!test
%! r = ricemath.psychro.mix_streams_u(1, 0.01, 5, 0.2, 0.004, 0.0002, ...
%!                                     2, 0.01, 25, 0.2, 0.010, 0.0002, 101325);
%! assert(r.t_dry_bulb.std_dev > 0);
%! assert(abs(r.dry_air_flow.std_dev - sqrt(2) * 0.01) < 1e-6);
%! c = ricemath.psychro.coil_loads_u(1, 0.01, 30, 0.2, 0.014, 0.0002, ...
%!                                   12, 0.2, 0.0085, 0.0002, 12, 0.5);
%! assert(c.total.std_dev > 0);

%!test
%! % Given a negative standard deviation, when a function runs, then it throws the usual error.
%! names = {'heat_index_f_u', 'heat_index_c_u', 'wind_chill_f_u', 'wind_chill_c_u', ...
%!          'humidex_u', 'humidex_from_rh_u'};
%! for k = 1:numel(names)
%!   assert_error = false;
%!   try
%!     ricemath.psychro.(names{k})(10, -1, 0.5, 0, 0);
%!   catch caught
%!     assert_error = strcmp(caught.identifier, 'ricemath:psychro:bad_std_dev');
%!   end
%!   assert(assert_error);
%! end
%! [r, err] = ricemath.psychro.humidex_u(10, -1, 5, 0, 0);
%! assert(isempty(r));
%! assert(err.kind_name, 'bad_std_dev');
%! assert(err.input, 't_c');
%! try
%!   ricemath.psychro.mix_streams_u(1, -1, 5, 0, 0.004, 0, 2, 0, 25, 0, 0.01, 0, 101325);
%!   error('no error');
%! catch caught
%!   assert(caught.identifier, 'ricemath:psychro:bad_std_dev');
%! end
%! try
%!   ricemath.psychro.coil_loads_u(1, 0, 30, 0, 0.014, 0, 12, 0, 0.0085, 0, 12, -1);
%!   error('no error');
%! catch caught
%!   assert(caught.identifier, 'ricemath:psychro:bad_std_dev');
%! end
