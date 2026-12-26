function [result, err] = stats_merge()
    % STATS_MERGE  stats_merge
    %
    %   result = ricemath.psychro.stats_merge()
    %   [result, err] = ricemath.psychro.stats_merge()
    %
    %   Inputs
    %
    %   Outputs
    %     result: struct with the fields below, each the shape of the input
    %      [1]: 
    %      [1]: 
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [result, err] = ricemath_psychro_call('stats_merge');
    else
      result = ricemath_psychro_call('stats_merge');
    end
    end
