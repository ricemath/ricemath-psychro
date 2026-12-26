function [result, err] = ricemath_psychro_call(name, varargin)
    % RICEMATH_PSYCHRO_CALL  Call one export of the C library through the MEX gateway.
    %
    %   result = ricemath_psychro_call(name, in1, in2, ...)
    %   [result, err] = ricemath_psychro_call(name, in1, in2, ...)
    %
    %   Inputs are real arrays, broadcast against each other. The names that end in _f32 take
    %   and give single; all other names take and give double.
    %
    %   One output: a C status throws ricemath:psychro:<kind name>; the message has the
    %   words of the Rust error text.
    %
    %   Two outputs: a C status never throws. result is [] and err is a struct with the
    %   fields status, kind_name, message and, when set, input (the name of the input),
    %   input_index (from 0) and element (from 1, in the broadcast array). On success err
    %   is []. A wrong argument (type or size) always throws.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    single_form = ~isempty(regexp(name, '_f32(_u)?$', 'once'));
    measured = ~isempty(regexp(name, '_u$', 'once'));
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
    err = [];
    try
        result = ricemath_psychro_mex(name, args{:});
    catch caught
        err = status_struct(name, caught);
        if isempty(err)
            rethrow(caught);
        end
        result = [];
        if nargout < 2
            error(err.identifier, '%s', err.message);
        end
        err = rmfield(err, 'identifier');
        return
    end
    if measured
        result = group_measured(result);
    end
    if single_form
        result = to_single(result);
    end
end

function result = group_measured(result)
    % Group the flat fields (name_value, name_std_dev, name_note) into one struct per output.
    names = fieldnames(result);
    if numel(names) == 3
        return
    end
    grouped = struct();
    k = 1;
    while k <= numel(names)
        if k + 2 > numel(names) || isempty(regexp(names{k}, '_value$', 'once'))
            % A plain field (the fog flag of mix_streams_u) stays as it is.
            grouped.(names{k}) = result.(names{k});
            k = k + 1;
            continue
        end
        base = names{k}(1:end - numel('_value'));
        grouped.(base) = struct('value', result.(names{k}), 'std_dev', result.(names{k + 1}), ...
                                'note', result.(names{k + 2}));
        k = k + 3;
    end
    result = grouped;
end

function result = to_single(result)
    % Narrow a result (array or struct of arrays) to single.
    if isstruct(result)
        for key = fieldnames(result)'
            result.(key{1}) = to_single(result.(key{1}));
        end
    else
        result = single(result);
    end
end

function err = status_struct(name, caught)
    % Build the error struct from the gateway message; [] when it is not a C status.
    err = [];
    tok = regexp(caught.message, 'status (\d+), input (\d+), element (\d+)', 'tokens', 'once');
    prefix = 'ricemath:psychro:';
    if isempty(tok) || ~strncmp(caught.identifier, prefix, numel(prefix))
        return
    end
    err.status = str2double(tok{1});
    err.kind_name = caught.identifier(numel(prefix) + 1:end);
    index = str2double(tok{2}) - 1;
    names = input_names(name);
    if index >= 0
        err.input_index = index;
        if index < numel(names)
            err.input = names{index + 1};
        end
    end
    err.element = str2double(tok{3});
    err.message = error_text(err);
    err.identifier = caught.identifier;
end

function names = input_names(name)
    % The input names are those of the wrapper signature.
    names = {};
    file = which(['ricemath.psychro.' name]);
    if isempty(file)
        return
    end
    head = strsplit(fileread(file), "\n"){1};
    tok = regexp(head, '\(([^)]*)\)', 'tokens', 'once');
    if ~isempty(tok) && ~isempty(strtrim(tok{1}))
        names = strtrim(strsplit(tok{1}, ','));
    end
    if ~isempty(regexp(name, '_u$', 'once'))
        names = names(1:2:end);
    end
end

function text = error_text(err)
    % The words of the Rust Display text of the error.
    what = struct('out_of_range', 'is out of range', ...
                  'inconsistent_inputs', 'is inconsistent with the other inputs', ...
                  'no_convergence', 'did not give a converged solution', ...
                  'non_finite', 'is not a finite number', ...
                  'bad_std_dev', 'has a standard deviation that is not valid', ...
                  'bad_correlation', 'has a correlation that is not valid', ...
                  'unavailable', 'gives no result');
    if isfield(what, err.kind_name)
        words = what.(err.kind_name);
    else
        words = ['failed with ' err.kind_name];
    end
    if isfield(err, 'input')
        text = sprintf('input `%s` %s', err.input, words);
    else
        text = sprintf('an input %s', words);
    end
end
