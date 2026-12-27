function test_bulk()
    % TEST_BULK  Octave tests of the bulk call with statistics (run by run_tests).
    %
    %   Inputs come from a counter (no stored fixture values); every 7th row is NaN and
    %   fails. The reference is a second pass over the plain column.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_bulk'')');
end

%!function [t, w, ids] = bulk_rows()
%!  i = 0:999;
%!  t = mod(i, 45);
%!  t(mod(i, 7) == 3) = NaN;
%!  w = 0.002 + 0.00001 * mod(i, 100);
%!  ids = mod(i, 2);

%!test
%! % Present call: no option gives the columns only.
%! [t, w] = bulk_rows();
%! r = ricemath_psychro_bulk('moist_air_enthalpy', t, w);
%! assert(r.code, 0);
%! assert(isempty(r.stats));
%! assert(numel(r.values), 1000);
%! assert(sum(r.status ~= 0), sum(isnan(t)));
%! assert(all(isnan(r.values(r.status ~= 0))));

%!test
%! % Statistics agree with a second pass over the results.
%! [t, w, ids] = bulk_rows();
%! p = ricemath_psychro_bulk('moist_air_enthalpy', t, w);
%! good = p.values(p.status == 0);
%! r = ricemath_psychro_bulk('moist_air_enthalpy', t, w, 'Summary', true, 'Limits', 50000, ...
%!   'Histogram', [0 100000 10], 'Groups', ids, 'Values', false);
%! s = r.stats.summary;
%! assert(s.count, numel(good));
%! assert(s.failed, sum(p.status ~= 0));
%! assert(s.mean, mean(good), 1e-12 * abs(mean(good)));
%! assert(s.std_dev, std(good), 1e-12 * std(good));
%! assert(s.min, min(good));
%! assert(s.max, max(good));
%! assert(p.values(s.max_row + 1), s.max);
%! assert(r.stats.limits.below, sum(good < 50000));
%! assert(r.stats.limits.at_or_above, sum(good >= 50000));
%! h = r.stats.histogram;
%! assert(sum(h.counts) + h.below + h.above, numel(good));
%! assert(r.stats.groups{1}.count + r.stats.groups{2}.count, numel(good));
%! assert(isempty(r.values));

%!test
%! % Merge of two parts equals one call; an empty part changes nothing.
%! [t, w, ids] = bulk_rows();
%! o = {'Summary', true, 'Limits', [40000 60000], 'Histogram', [0 100000 8], 'Groups', ids, ...
%!      'NGroups', 2, 'Values', false};
%! whole = ricemath_psychro_bulk('moist_air_enthalpy', t, w, o{:});
%! a = ricemath_psychro_bulk('moist_air_enthalpy', t(1:400), w(1:400), o{:});
%! b = ricemath_psychro_bulk('moist_air_enthalpy', t(401:end), w(401:end), o{:}, 'FirstRow', 400);
%! m = ricemath_psychro_bulk_merge(a, b);
%! for f = {'count', 'failed', 'min', 'min_row', 'max', 'max_row'}
%!   assert(m.stats.summary.(f{1}), whole.stats.summary.(f{1}));
%! end
%! assert(m.stats.summary.mean, whole.stats.summary.mean, 1e-12 * whole.stats.summary.mean);
%! assert(m.stats.limits.below, whole.stats.limits.below);
%! assert(m.stats.histogram.counts, whole.stats.histogram.counts);
%! assert(m.stats.groups{2}.count, whole.stats.groups{2}.count);
%! e = ricemath_psychro_bulk('moist_air_enthalpy', zeros(1, 0), zeros(1, 0), o{:});
%! m2 = ricemath_psychro_bulk_merge(whole, e);
%! assert(m2.stats.summary.count, whole.stats.summary.count);
%! assert(m2.stats.summary.mean, whole.stats.summary.mean);

%!test
%! % Status codes of the C library: a refused histogram range throws its kind;
%! % a failed row has a status.
%! [t, w] = bulk_rows();
%! id = '';
%! msg = '';
%! try
%!   ricemath_psychro_bulk('moist_air_enthalpy', t, w, 'Summary', true, 'Histogram', [5 1 4]);
%! catch caught
%!   id = caught.identifier;
%!   msg = caught.message;
%! end
%! assert(~isempty(strfind(id, 'ricemath:psychro:')));
%! assert(~isempty(strfind(msg, 'status 11')));
%! r = ricemath_psychro_bulk('moist_air_enthalpy', [25 NaN], [0.01 0.01], 'Summary', true);
%! assert(r.status(1), int32(0));
%! assert(r.status(2) ~= 0);
%! assert(r.stats.summary.failed, 1);
