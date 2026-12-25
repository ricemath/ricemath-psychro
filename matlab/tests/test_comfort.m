function test_comfort()
    % TEST_COMFORT  Replay of the reference rows of the comfort functions (run by run_tests).
    %
    %   The rows are in tests/fixtures/comfort/comfort.tsv; test('test_comfort') runs them.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_comfort'')');
end

%!test
%! path = fullfile(pwd, 'tests', 'fixtures', 'comfort', 'comfort.tsv');
%! lines = strsplit(strtrim(fileread(path)), "\n");
%! plain = {'heat_index_f', 'heat_index_c', 'wind_chill_f', 'wind_chill_c', 'humidex'};
%! count = 0;
%! for k = 1:numel(lines)
%!   if lines{k}(1) == '#'
%!     continue
%!   end
%!   f = strsplit(lines{k}, "\t");
%!   if ~any(strcmp(f{1}, plain))
%!     continue
%!   end
%!   got = ricemath.psychro.(f{1})(str2double(f{2}), str2double(f{3}));
%!   want = str2double(f{4});
%!   assert(abs(got - want) <= 1e-9 * max(abs(want), 1e-3));
%!   count = count + 1;
%! end
%! assert(count > 0);

%!test
%! r = ricemath.psychro.humidify_adiabatic_si(30, 0.005, 0.8, 101325);
%! assert(isfield(r, 'hum_ratio'));
%! assert(ricemath.psychro.humidex_band(35), 2);
