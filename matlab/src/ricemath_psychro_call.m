function result = ricemath_psychro_call(name, varargin)
    % RICEMATH_PSYCHRO_CALL  Call one export of the C library through the MEX gateway.
    %
    %   result = ricemath_psychro_call(name, in1, in2, ...)
    %
    %   Inputs are real arrays, broadcast against each other. The names that end in _f32 take
    %   and give single; all other names take and give double. A C status throws
    %   ricemath:psychro:<kind name>.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    single_form = numel(name) > 4 && strcmp(name(end - 3:end), '_f32');
    args = cell(size(varargin));
    for k = 1:numel(varargin)
        x = varargin{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            error('ricemath:psychro:argument', '%s: input %d must be a real array', name, k);
        end
        if single_form
            x = single(x);
        end
        args{k} = double(x);
    end
    result = ricemath_psychro_mex(name, args{:});
    if single_form
        if isstruct(result)
            result = structfun(@single, result, 'UniformOutput', false);
        else
            result = single(result);
        end
    end
end
