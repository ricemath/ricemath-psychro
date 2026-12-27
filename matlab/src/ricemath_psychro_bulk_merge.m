function merged = ricemath_psychro_bulk_merge(a, b)
    % RICEMATH_PSYCHRO_BULK_MERGE  Merge two bulk results made with the same statistics options.
    %
    %   merged = ricemath_psychro_bulk_merge(a, b)
    %
    %   Use it for two threads or two chunks; either part may have no rows. The merge is done
    %   in the C library. The counts, the extremes and their rows are the same as one call
    %   over all rows. A merge of different options throws ricemath:psychro:argument.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if ~isfield(a, 'stats') || ~isfield(b, 'stats') || isempty(a.stats) || isempty(b.stats)
        error('ricemath:psychro:argument', 'both parts must be bulk results with statistics');
    end
    stats = ricemath_psychro_mex('bulk_merge', a.stats, b.stats, a.options);
    if ~isstruct(stats)
        error('ricemath:psychro:argument', ...
              'the statistics differ in their options (status %d)', stats);
    end
    merged = struct('code', 0, 'values', [], 'status', [], 'stats', stats, 'options', a.options);
end
