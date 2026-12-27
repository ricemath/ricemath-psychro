function result = ricemath_psychro_bulk(name, varargin)
    % RICEMATH_PSYCHRO_BULK  Bulk call of one function (SI units) with optional statistics.
    %
    %   r = ricemath_psychro_bulk(name, in1, in2, ...)
    %   r = ricemath_psychro_bulk(name, in1, in2, ..., 'Summary', true, 'Limits', [50000], ...
    %           'Histogram', [low high bins], 'Groups', ids, 'NGroups', n, 'FirstRow', k, ...
    %           'Values', false)
    %
    %   name is one of moist_air_enthalpy, t_dry_bulb_from_enthalpy_and_hum_ratio,
    %   moist_air_volume, moist_air_density, dry_air_density, hum_ratio_from_vap_pres.
    %   With no option the call gives only the columns. The result has the fields code,
    %   values, status (0 is a good row; a failed row has NaN and is left out of the
    %   statistics) and stats (the fields summary, limits, histogram and groups, for the parts
    %   that were asked for) and options. The statistics are calculated in the C library.
    %   Groups: the group number (0, 1, ...) of each row of the whole file. A call that the C
    %   library rejects throws ricemath:psychro:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    n_in = 0;
    while n_in < numel(varargin) && ~ischar(varargin{n_in + 1})
        n_in = n_in + 1;
    end
    inputs = cellfun(@double, varargin(1:n_in), 'UniformOutput', false);
    opt = struct('summary', 0, 'limits', [], 'histogram', [], 'ids', [], ...
                 'n_groups', 0, 'first_row', 0, 'values', 1);
    keys = varargin(n_in + 1:2:end);
    vals = varargin(n_in + 2:2:end);
    if numel(keys) ~= numel(vals)
        error('ricemath:psychro:argument', 'options are name and value pairs');
    end
    for k = 1:numel(keys)
        switch lower(keys{k})
            case 'summary'
                opt.summary = double(logical(vals{k}));
            case 'limits'
                opt.limits = double(vals{k}(:).');
            case 'histogram'
                opt.histogram = double(vals{k}(:).');
            case 'groups'
                opt.ids = double(vals{k}(:).');
                if opt.n_groups == 0
                    opt.n_groups = max(opt.ids) + 1;
                end
            case 'ngroups'
                opt.n_groups = double(vals{k});
            case 'firstrow'
                opt.first_row = double(vals{k});
            case 'values'
                opt.values = double(logical(vals{k}));
            otherwise
                error('ricemath:psychro:argument', 'unknown option %s', keys{k});
        end
    end
    inputs = cellfun(@(x) x(:).', inputs, 'UniformOutput', false);
    result = ricemath_psychro_mex('bulk', name, opt, inputs{:});
    result.options = opt;
end
