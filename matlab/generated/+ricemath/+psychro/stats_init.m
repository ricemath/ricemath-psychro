function [s, err] = stats_init(size)
    % STATS_INIT  stats_init
    %
    %   s = ricemath.psychro.stats_init(size)
    %   [s, err] = ricemath.psychro.stats_init(size)
    %
    %   Inputs
    %     size [1]: size
    %
    %   Outputs
    %     s [1]: s
    %
    %   Real arrays are broadcast; inputs and outputs are double.
    %   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,
    %   non_finite (the C status of the call, with the detail text). With two outputs the
    %   call never throws for a C status: the result is [] and err is a struct.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
      [s, err] = ricemath_psychro_call('stats_init', size);
    else
      s = ricemath_psychro_call('stats_init', size);
    end
    end
